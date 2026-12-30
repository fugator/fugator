//! One pass of the card: a shader that computes something for every lane, what it is given, and where its results go.

use std::any::Any;
use std::rc::Rc;
use std::sync::Arc;

use fugator::kernel::{Channel, Computed, Refusal, Slice, There};
use wgpu::BufferUsages;

use crate::blocks;
use crate::came;
use crate::card::{Card, OnTheCard, Words, lanes_of, texels_of};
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
    /// of them is not finite, as [`There::beyond`] reads it.
    pub(crate) together: usize,
    /// Whether the CPU asks at once what it says, and waits for it. Else it does so once it needs that.
    pub(crate) asks: bool,
    /// Whether the results stay on the device.
    pub(crate) stay: bool,
}

impl Card {
    pub(crate) fn is_too_large(&self, bytes: u64) -> bool {
        let limits = self.device.limits();
        bytes > limits.max_storage_buffer_binding_size || bytes > limits.max_buffer_size
    }

    /// The results of a pass, and what it says for all lanes together where that is asked for at once.
    pub(crate) fn run(self: &Arc<Card>, pass: Pass<'_>) -> Result<(Results, Vec<u32>), Error> {
        self.ask(|| self.pass(pass))
    }

    fn pass(self: &Arc<Card>, pass: Pass<'_>) -> Result<(Results, Vec<u32>), Error> {
        let Pass { lanes, results, .. } = pass;
        let device = &self.device;
        let ends = pass.rasters.iter().map(|(of, first)| first + of.len());
        let given = 4 * ends.fold(pass.given.len(), usize::max) as u64;
        let bytes = 4 * (lanes as u64).saturating_mul(results.len() as u64);
        let too_large = [given, bytes].map(|bytes| self.is_too_large(bytes));
        let groups = groups(device, pass.groups).filter(|_| !too_large.contains(&true));
        let (across, down) = groups.ok_or(Error::TooLarge)?;
        let mut rasters = pass.rasters.iter();
        let is_filled = rasters.any(|(of, _)| !matches!(of, Slice::There(_)));
        let usage = BufferUsages::STORAGE | BufferUsages::COPY_DST;
        let there = match is_filled {
            true => self.lend_to_fill(usage, given)?,
            false => self.lend(usage, given)?,
        };
        // The first words come by a buffer of their own, so that this large one can be the one of the pass before.
        let head = BufferUsages::COPY_SRC | BufferUsages::COPY_DST;
        let head = self.lend_to_fill(head, 4 * pass.given.len() as u64)?;
        self.write_words(&head, pass.given);
        let mut copies = vec![(&*head, 0, 0, pass.given.len())];
        for &(of, first) in pass.rasters {
            let Slice::There(of) = of else {
                self.write(&there, first, of);
                continue;
            };
            let of = of.as_any().downcast_ref::<OnTheCard>();
            let of = of.expect("others were read before");
            copies.push((of.result.buffer()?, of.first, first, of.len));
        }
        let result = self.lend(BufferUsages::STORAGE | BufferUsages::COPY_SRC, bytes)?;
        let pipeline = self.pipeline(&pass.shader);
        let said = self.add_a_pass(pass.together, |work, said| {
            for (of, from, to, words) in copies {
                let [from, to, bytes] = [from, to, words].map(|words| 4 * words as u64);
                work.copy_buffer_to_buffer(of, from, &there, to, bytes);
            }
            // The shader counts its lanes by how much it gets.
            let entries = [
                (&*there, given),
                (&*result, bytes),
                (said, 4 * pass.together as u64),
            ];
            let entries = [0, 1, 2].map(|k| wgpu::BindGroupEntry {
                binding: k as u32,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: entries[k].0,
                    offset: 0,
                    size: wgpu::BufferSize::new(entries[k].1),
                }),
            });
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("kernel"),
                layout: &self.layout,
                entries: &entries,
            });
            let mut pass = work.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(across, down, 1);
        })?;
        self.is_filled(head.size() + if is_filled { there.size() } else { 0 })?;
        let of_all = || said.words.get().expect("the device has done it").clone();
        if pass.stay {
            if pass.asks {
                self.answer(&[], |_| ())?;
            }
            let words = if pass.asks { of_all() } else { Vec::new() };
            let result = Rc::new(Words {
                there: result,
                said,
            });
            let results = results.iter().enumerate().map(|(k, &kind)| OnTheCard {
                card: Arc::clone(self),
                result: Rc::clone(&result),
                first: k * lanes,
                len: lanes,
                kind,
            });
            return Ok((Results::There(results.collect()), words));
        }
        let results = self.answer(&[(&result, 0, lanes * results.len())], |words| {
            let results = results.iter().zip(words.chunks(lanes));
            let results = results.map(|(&kind, words)| lanes_of(kind, words));
            Results::Here(results.collect())
        })?;
        Ok((results, of_all()))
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
        let is_there = |kept: &Rc<Words>| kept.is_on(self) && !kept.are_gone();
        if let Some((picture, number)) = channel.packed() {
            let kept = channel.all_kept();
            let kept = kept.and_then(|kept| kept.downcast::<Words>().ok());
            let made = match kept.filter(is_there) {
                Some(kept) => Ok(kept),
                None => blocks::unpacked(self, picture),
            };
            match made {
                Ok(made) => {
                    channel.keep_all(Rc::clone(&made) as Rc<dyn Any>);
                    return Ok(self.of_a_channel(made, number, channel.len()));
                }
                // Then the CPU unpacks it.
                Err(Error::TooLarge) => {}
                Err(error) => return Err(refused(error)),
            }
        }
        let kept = channel
            .kept()
            .and_then(|kept| kept.downcast::<Words>().ok());
        let result = match kept.filter(is_there) {
            Some(kept) => kept,
            None => {
                let made = self.ask(|| came::unpacked(self, channel.halves()));
                let made = Rc::new(made.map_err(refused)?);
                channel.keep(Rc::clone(&made) as Rc<dyn Any>);
                made
            }
        };
        Ok(self.of_a_channel(result, 0, channel.len()))
    }

    /// The channel of this number among those that lie there one after the other, each of so many texels.
    fn of_a_channel(self: &Arc<Card>, result: Rc<Words>, number: usize, len: usize) -> OnTheCard {
        OnTheCard {
            card: Arc::clone(self),
            result,
            first: number * len,
            len,
            kind: Kind::Float,
        }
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
