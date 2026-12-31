//! One pass of the card: a shader that computes something for every lane, what it is given, and where its results go.

use std::any::Any;
use std::rc::Rc;
use std::sync::Arc;

use fugator::kernel::{Beyond, Channel, Computed, Refusal, Slice, There};
use wgpu::BufferUsages;

use crate::came;
use crate::card::{Card, Lent, OnTheCard, lanes_of, texels_of};
use crate::gpu::{Error, slice};
use crate::lanes::{Kind, Lanes};

/// What one pass computes.
pub(crate) struct Pass<'a> {
    pub(crate) shader: String,
    /// The first words that the shader is given, of which the first two are 0.
    pub(crate) given: &'a [u32],
    /// The rasters among the words behind them, each with the first word where it goes.
    pub(crate) rasters: &'a [(Slice<'a>, usize)],
    /// How many workgroups compute it.
    pub(crate) groups: usize,
    pub(crate) lanes: usize,
    /// The types of the words that it gives for each lane: the first of all lanes come first.
    pub(crate) results: &'a [Kind],
    /// How many words it says for all lanes together, which it finds as 0: the first one, of numbers that stay there, what
    /// of them is not finite, as [`Beyond`] numbers it.
    pub(crate) together: usize,
    /// Whether the results stay on the device.
    pub(crate) stay: bool,
}

impl Card {
    pub(crate) fn is_too_large(&self, bytes: u64) -> bool {
        let limits = self.device.limits();
        bytes > limits.max_storage_buffer_binding_size || bytes > limits.max_buffer_size
    }

    /// The results of a pass, and what it says for all lanes together.
    pub(crate) fn run(self: &Arc<Card>, pass: Pass<'_>) -> Result<(Results, Vec<u32>), Error> {
        self.ask(|| self.pass(pass))
    }

    fn pass(self: &Arc<Card>, pass: Pass<'_>) -> Result<(Results, Vec<u32>), Error> {
        let Pass { lanes, results, .. } = pass;
        let device = &self.device;
        let ends = pass.rasters.iter().map(|(of, first)| first + of.len());
        let given = 4 * ends.fold(pass.given.len(), usize::max) as u64;
        let bytes = 4 * (lanes as u64).saturating_mul(results.len() as u64);
        let more = 4 * (pass.together as u64 + 1);
        let too_large = [given, bytes].map(|bytes| self.is_too_large(bytes));
        let read_back = bytes.saturating_add(more) > device.limits().max_buffer_size;
        let groups =
            groups(device, pass.groups).filter(|_| !read_back && !too_large.contains(&true));
        let (across, down) = groups.ok_or(Error::TooLarge)?;
        let mut work = device.create_command_encoder(&Default::default());
        let to_read = BufferUsages::STORAGE | BufferUsages::COPY_DST;
        let there = self.lend(to_read, given)?;
        self.write_words(&there, pass.given);
        for &(of, first) in pass.rasters {
            let Slice::There(of) = of else {
                self.write(&there, first, of);
                continue;
            };
            let of = of.as_any().downcast_ref::<OnTheCard>();
            let of = of.expect("others were read before");
            let (from, to) = (4 * of.first as u64, 4 * first as u64);
            work.copy_buffer_to_buffer(&of.result, from, &there, to, 4 * of.len as u64);
        }
        let computed = BufferUsages::STORAGE | BufferUsages::COPY_SRC;
        let result = self.lend(computed, bytes)?;
        let said = self.lend(computed | BufferUsages::COPY_DST, more)?;
        self.write_words(&said, &vec![0; pass.together]);
        // The shader counts its lanes by how much it gets.
        let sizes = [given, bytes, more - 4];
        let entries = [&there, &result, &said];
        let entries = [0, 1, 2].map(|k| wgpu::BindGroupEntry {
            binding: k as u32,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: entries[k],
                offset: 0,
                size: wgpu::BufferSize::new(sizes[k]),
            }),
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kernel"),
            layout: &self.layout,
            entries: &entries,
        });
        let pipeline = self.pipeline(&pass.shader);
        {
            let mut pass = work.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(across, down, 1);
        }
        let of_all =
            |words: &[[u8; 4]]| words.iter().map(|&word| u32::from_le_bytes(word)).collect();
        if pass.stay {
            let said: Vec<u32> = self.answer(work, &[(&said, 0, pass.together)], of_all)?;
            let result = Rc::new(result);
            let beyond = match said[0] {
                0 => Beyond::Nothing,
                1 => Beyond::Some,
                _ => Beyond::Never,
            };
            let results = results.iter().enumerate().map(|(k, &kind)| OnTheCard {
                result: Rc::clone(&result),
                first: k * lanes,
                len: lanes,
                kind,
                beyond,
            });
            return Ok((Results::There(results.collect()), said));
        }
        let words = lanes * results.len();
        let from = [(&*result, 0, words), (&*said, 0, pass.together)];
        self.answer(work, &from, |all| {
            let (words, said) = all.split_at(words);
            let results = results.iter().zip(words.chunks(lanes));
            let results = results.map(|(&kind, words)| lanes_of(kind, words));
            (Results::Here(results.collect()), of_all(said))
        })
    }

    /// The texels of those rasters that lie on another device or have come from outside, each with its place among these.
    pub(crate) fn brought(
        self: &Arc<Card>,
        rasters: &[(Slice<'_>, usize)],
    ) -> Result<Vec<(usize, Computed)>, Refusal> {
        let mut brought = Vec::new();
        for (place, (of, _)) in rasters.iter().enumerate() {
            let Slice::There(of) = of else {
                continue;
            };
            let known = of.as_any().downcast_ref::<OnTheCard>();
            if known.is_some_and(|known| known.is_on(self)) {
                continue;
            }
            let texels = match of.as_any().downcast_ref::<Channel>() {
                Some(channel) => Computed::There(Rc::new(self.of_a_picture(channel)?)),
                None => Computed::Here(of.read().map_err(Refusal::Lost)?),
            };
            brought.push((place, texels));
        }
        Ok(brought)
    }

    /// A channel of a picture that came from outside, on this card. It goes there once, as it came, for all kernels that
    /// read it.
    fn of_a_picture(self: &Arc<Card>, channel: &Channel) -> Result<OnTheCard, Refusal> {
        let kept = channel.kept().and_then(|kept| kept.downcast::<Lent>().ok());
        let result = match kept.filter(|kept| kept.is_on(self)) {
            Some(kept) => kept,
            None => {
                let made = self.ask(|| came::unpacked(self, channel.halves()));
                let made = Rc::new(made.map_err(refused)?);
                channel.keep(Rc::clone(&made) as Rc<dyn Any>);
                made
            }
        };
        Ok(OnTheCard {
            result,
            first: 0,
            len: channel.len(),
            kind: Kind::Float,
            beyond: Beyond::Nothing,
        })
    }
}

/// Why a kernel is not computed.
pub(crate) fn refused(error: Error) -> Refusal {
    match error {
        Error::Lost(why) => Refusal::Lost(why),
        Error::TooLarge => Refusal::TooLarge,
        Error::NoDevice(_) => unreachable!("there is one"),
    }
}

/// How many groups of lanes are computed beside each other in each of two directions, so that there are so many groups;
/// none where the device does not take as many.
pub(crate) fn groups(device: &wgpu::Device, groups: usize) -> Option<(u32, u32)> {
    let row = device.limits().max_compute_workgroups_per_dimension;
    let groups = groups as u64;
    let (across, down) = match groups <= row.into() {
        true => (groups as u32, 1),
        false => (row, groups.div_ceil(row.into())),
    };
    let down = u32::try_from(down).ok()?;
    (down <= row).then_some((across, down))
}

/// What a pass gives, for each result the values of all lanes.
pub(crate) enum Results {
    Here(Vec<Lanes>),
    There(Vec<OnTheCard>),
}

impl Results {
    pub(crate) fn computed(self) -> Vec<Computed> {
        match self {
            Results::Here(results) => {
                let results = results.into_iter().map(texels_of);
                results.map(Computed::Here).collect()
            }
            Results::There(results) => {
                let results = results.into_iter();
                results.map(|of| Computed::There(Rc::new(of))).collect()
            }
        }
    }
}

/// What was brought here, as a pass reads it.
pub(crate) fn slice_of(texels: &Computed) -> Slice<'_> {
    match texels {
        Computed::Here(texels) => slice(texels),
        Computed::There(there) => Slice::There(there),
    }
}
