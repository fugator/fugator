//! A picture that came from a file or a camera on its way to the card: its channels go up as they came, in binary16, and a
//! shader makes the words of them that a kernel reads.

use std::rc::Rc;
use std::sync::Arc;

use fugator::kernel::{Channel, There};
use wgpu::BufferUsages;

use crate::card::{Card, Words};
use crate::gpu::Error;
use crate::pass::groups;
use crate::wgsl::WORKGROUP;

/// The bits of binary32 for those of binary16. WGSL has a function for it, but lets a GPU take the smallest numbers as
/// zero there. None of them is infinite or no number.
const SHADER: &str = "
@group(0) @binding(0) var<storage, read> halves: array<u32>;
@group(0) @binding(1) var<storage, read_write> words: array<u32>;

fn word(half: u32) -> u32 {
    let sign = (half & 0x8000) << 16;
    let size = half & 0x7fff;
    if size >= 0x400 {
        return sign | ((size << 13) + (112 << 23));
    }
    if size == 0 {
        return sign;
    }
    // The first digit of one of the smallest stands for itself in no other format.
    let first = firstLeadingBit(size);
    return sign | ((first + 103) << 23) | ((size << (23 - first)) & 0x7fffff);
}

@compute @workgroup_size(WORKGROUP)
fn unpack(@builtin(global_invocation_id) at: vec3u, @builtin(num_workgroups) groups: vec3u) {
    let k = at.y * groups.x * WORKGROUP + at.x;
    if k < arrayLength(&halves) {
        words[2 * k] = word(halves[k] & 0xffff);
        words[2 * k + 1] = word(halves[k] >> 16);
    }
}
";

/// What a channel keeps: the words in which it lies, and the first one.
pub(crate) struct Came {
    pub(crate) words: Rc<Words>,
    pub(crate) first: usize,
}

/// Where a channel lies on this card; none where it does not.
pub(crate) fn kept(card: &Arc<Card>, channel: &Channel) -> Option<Rc<Came>> {
    let kept = channel.kept()?.downcast::<Came>().ok()?;
    kept.words.are_on(card).then_some(kept)
}

/// Brings these channels of one picture to the card, where they lie one after the other then. Those that came before for
/// another kernel lie elsewhere there, and the card copies them.
pub(crate) fn bring(card: &Arc<Card>, channels: &[&Channel]) -> Result<(), Error> {
    let is_new = |of: &&&Channel| kept(card, of).is_none();
    let (new, known): (Vec<&Channel>, Vec<_>) = channels.iter().partition(is_new);
    let of_each = new[0].len().next_multiple_of(2);
    let words = Rc::new(card.ask(|| together(card, &new, &known, of_each))?);
    for (k, channel) in new.into_iter().chain(known).enumerate() {
        channel.keep(Rc::new(Came {
            words: Rc::clone(&words),
            first: k * of_each,
        }));
    }
    Ok(())
}

/// The words of these channels, each of which begins so many words behind the one before.
fn together(
    card: &Arc<Card>,
    new: &[&Channel],
    known: &[&Channel],
    of_each: usize,
) -> Result<Words, Error> {
    let device = &card.device;
    let bytes = |channels: usize| 4 * (channels * of_each) as u64;
    if card.is_too_large(bytes(new.len() + known.len())) {
        return Err(Error::TooLarge);
    }
    // They come two by two.
    let lanes = new.len() * of_each / 2;
    let (across, down) = groups(device, lanes.div_ceil(WORKGROUP)).ok_or(Error::TooLarge)?;
    let usage = BufferUsages::STORAGE | BufferUsages::COPY_DST;
    let halves = card.lend_to_fill(usage, bytes(new.len()) / 2)?;
    for (k, channel) in new.iter().enumerate() {
        card.write_halves(&halves, k * of_each / 2, channel.halves());
    }
    let usage = BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST;
    let words = card.lend(usage, bytes(new.len() + known.len()))?;
    let pipeline = card.unpacks(compiled);
    let entries = [(&halves, bytes(new.len()) / 2), (&words, bytes(new.len()))];
    let entries = [0, 1].map(|k| wgpu::BindGroupEntry {
        binding: k as u32,
        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
            buffer: entries[k].0,
            offset: 0,
            size: wgpu::BufferSize::new(entries[k].1),
        }),
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("channel"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    let known: Vec<_> = known.iter().filter_map(|of| kept(card, of)).collect();
    let said = card.add_a_pass(0, |work, _| {
        for (k, of) in (new.len()..).zip(&known) {
            let from = 4 * of.first as u64;
            work.copy_buffer_to_buffer(&of.words.there, from, &words, bytes(k), bytes(1));
        }
        let mut pass = work.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(across, down, 1);
    })?;
    card.has_copied(bytes(known.len()));
    card.is_filled(halves.size())?;
    Ok(Words { there: words, said })
}

fn compiled(device: &wgpu::Device) -> wgpu::ComputePipeline {
    let shader = SHADER.replace("WORKGROUP", &WORKGROUP.to_string());
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("channel"),
        source: wgpu::ShaderSource::Wgsl(shader.into()),
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("channel"),
        layout: None,
        module: &module,
        entry_point: Some("unpack"),
        compilation_options: Default::default(),
        cache: None,
    })
}
