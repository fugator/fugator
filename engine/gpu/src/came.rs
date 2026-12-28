//! A picture that came from a file or a camera on its way to the card: a channel of it goes up as it came, in binary16, and
//! a shader makes the words of it that a kernel reads.

use std::sync::Arc;

use wgpu::BufferUsages;

use crate::card::{Card, Lent};
use crate::gpu::{Error, groups};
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

/// The words of these numbers, on the card.
pub(crate) fn unpacked(
    card: &Arc<Card>,
    unpacks: &mut Option<wgpu::ComputePipeline>,
    numbers: &[u16],
) -> Result<Lent, Error> {
    let device = &card.device;
    // They come two by two.
    let pairs = numbers.len().div_ceil(2);
    let bytes = 8 * pairs as u64;
    let (across, down) = groups(device, pairs.div_ceil(WORKGROUP)).ok_or(Error::TooLarge)?;
    let halves = card.lend(BufferUsages::STORAGE | BufferUsages::COPY_DST, bytes / 2)?;
    card.write_halves(&halves, numbers);
    let words = card.lend(BufferUsages::STORAGE | BufferUsages::COPY_SRC, bytes)?;
    let pipeline = unpacks.get_or_insert_with(|| compiled(device));
    let entries = [(&halves, bytes / 2), (&words, bytes)];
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
    let mut work = device.create_command_encoder(&Default::default());
    {
        let mut pass = work.begin_compute_pass(&Default::default());
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(across, down, 1);
    }
    // Whoever reads it there asks the card whether it has come.
    card.queue.submit([work.finish()]);
    Ok(words)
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
