//! One pass of the card: a shader that computes something for every lane, what it is given, and where its results go.

use std::any::Any;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use fugator::kernel::{Channel, Computed, Refusal, Slice, There};
use wgpu::BufferUsages;

use crate::blocks;
use crate::came;
use crate::card::{Card, Lent, OnTheCard, ROOM, Words, lanes_of, texels_of};
use crate::gpu::{Error, slice};
use crate::lanes::{Kind, Lanes};
use crate::own::{Lying, memory};
use crate::standing::{Filling, Lies};
use crate::wgsl::Shader;

/// What one pass computes.
pub(crate) struct Pass<'a> {
    pub(crate) shader: Shader,
    /// The first words that the shader is given, of which the first two are 0.
    pub(crate) given: &'a [u32],
    /// The rasters among the words behind them, each with the first word where it goes.
    pub(crate) rasters: &'a [(Slice<'a>, usize)],
    /// What each buffer that the shader has of its own for rasters stands for: these words, or else what it is given.
    pub(crate) own: &'a [Option<Lying>],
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

/// One of several shaders that work on the same words.
pub(crate) struct Stage {
    pub(crate) shader: Shader,
    /// What it is given alone, two 0 first, and none where that is what all of them are given.
    pub(crate) given: Option<Vec<u32>>,
    pub(crate) lanes: usize,
}

/// How many buffers each shader has: what it is given, what it gives, and what it says for all lanes together. Behind them come
/// its own for rasters.
pub(crate) const OF_EACH: usize = 3;

/// A buffer, and of it so many bytes from this one on.
type Part<'a> = (&'a wgpu::Buffer, u64, u64);

/// How many lanes of such a shader make a workgroup.
pub(crate) const OF_A_STAGE: usize = 64;

/// A buffer that a shader is given, before the device has copied into it what lies there already.
struct Filled<'a> {
    there: Arc<Lent>,
    bytes: u64,
    /// The first words, and what else the CPU sends that does not go into the large buffer itself; none where that has no more
    /// than the first words.
    head: Option<Lent>,
    /// Where that goes, and what comes from other buffers: from which word on, to which one, and how many.
    own: Vec<[usize; 3]>,
    copies: Vec<(&'a wgpu::Buffer, [usize; 3])>,
    /// How many bytes the CPU sends.
    filled: u64,
    /// What lies in it then of other buffers.
    filling: Option<Filling>,
}

impl Card {
    /// Lets the device copy it before a pass reads it. From then on another pass can find it again.
    fn copy(&self, filled: &mut Filled<'_>, work: &mut wgpu::CommandEncoder) {
        let head = filled.head.iter().flat_map(|head| {
            let own = filled.own.iter();
            own.map(|&words| (&**head, words))
        });
        for (of, words) in head.chain(filled.copies.iter().copied()) {
            let [from, to, bytes] = words.map(|words| 4 * words as u64);
            work.copy_buffer_to_buffer(of, from, &filled.there, to, bytes);
        }
        let words = filled.copies.iter().map(|&(_, [.., words])| words);
        self.has_copied(4 * words.sum::<usize>() as u64);
        if let Some(filling) = filled.filling.take() {
            self.standing().put(filling);
        }
    }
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
        let bytes = 4 * (lanes as u64).saturating_mul(results.len() as u64);
        let groups = groups(&self.device, pass.groups).filter(|_| !self.is_too_large(bytes));
        let (across, down) = groups.ok_or(Error::TooLarge)?;
        let mut given = self.filled(pass.given, pass.rasters)?;
        let own = pass.own.iter().map(|of| match of {
            Some(Lying { words, end }) => Ok(Some((words.buffer()?, 0, 4 * *end as u64))),
            None => Ok(None),
        });
        let own = own.collect::<Result<Vec<_>, _>>()?;
        let result = self.lend(BufferUsages::STORAGE | BufferUsages::COPY_SRC, bytes)?;
        let pipeline = self.pipeline(&pass.shader);
        let said = self.add_a_pass(pass.together, |work, said| {
            self.copy(&mut given, work);
            // The shader counts its lanes by how much it gets.
            let there: Part<'_> = (&given.there, 0, given.bytes);
            let first = [
                there,
                (&result, 0, bytes),
                (said, 0, 4 * pass.together as u64),
            ];
            let own = own.iter().map(|of| of.unwrap_or(there));
            let group = self.bound(&first.into_iter().chain(own).collect::<Vec<_>>());
            let mut pass = work.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(across, down, 1);
        })?;
        self.is_filled(given.filled)?;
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

    /// A buffer with these words, and behind them each raster from its word on.
    fn filled<'a>(
        self: &Arc<Card>,
        given: &[u32],
        rasters: &[(Slice<'a>, usize)],
    ) -> Result<Filled<'a>, Error> {
        let ends = rasters.iter().map(|(of, first)| first + of.len());
        let bytes = 4 * ends.fold(given.len(), usize::max) as u64;
        if self.is_too_large(bytes) {
            return Err(Error::TooLarge);
        }
        let usage = BufferUsages::STORAGE | BufferUsages::COPY_DST;
        // Of a raster that no step reads nothing comes.
        if rasters.iter().all(|(of, _)| of.is_empty()) {
            let there = self.lend_to_fill(usage, bytes)?;
            self.write_words(&there, given);
            return Ok(Filled {
                filled: there.size(),
                there: Arc::new(there),
                bytes,
                head: None,
                own: Vec::new(),
                copies: Vec::new(),
                filling: None,
            });
        }
        let of_some = rasters.iter().filter(|(of, _)| !of.is_empty());
        let (mut sent, mut lies, mut from) = (Vec::new(), Vec::new(), Vec::new());
        for &(of, first) in of_some {
            let Slice::There(of) = of else {
                sent.push((of, first));
                continue;
            };
            let of = of.as_any().downcast_ref::<OnTheCard>();
            let of = of.expect("others were read before");
            from.push(of.result.buffer()?);
            lies.push(Lies {
                of: Arc::downgrade(&of.result.said),
                from: of.first,
                to: first,
                words: of.len,
            });
        }
        // The buffer is kept only from the second time on, as in many programs nothing stands.
        let mut stays = false;
        let known = {
            let mut standing = self.standing();
            let known = standing.take(bytes, &lies);
            if let Some(known) = &known {
                stays = known.there.is_some() || standing.has_room(bytes);
            }
            known
        };
        // The queue fills it before the work that waits begins. That may read one that stays.
        let is_sent = !stays && !sent.is_empty();
        let (there, before) = match known {
            Some(Filling {
                there: Some(there),
                lies,
                ..
            }) => (there, lies),
            _ => {
                let there = match is_sent {
                    true => self.lend_to_fill(usage, bytes)?,
                    false => self.lend(usage, bytes)?,
                };
                if stays {
                    self.leave_room(ROOM / 2)?;
                }
                (Arc::new(there), Vec::new())
            }
        };
        // The first words come by a buffer of their own, so that this large one can be the one of the pass before.
        let mut own = vec![[0, 0, given.len()]];
        let mut words = given.len();
        if !is_sent {
            for (of, first) in &sent {
                own.push([words, *first, of.len()]);
                words += of.len();
            }
        }
        let to_copy = BufferUsages::COPY_SRC | BufferUsages::COPY_DST;
        let head = self.lend_to_fill(to_copy, 4 * words as u64)?;
        self.write_words(&head, given);
        for (k, &(of, first)) in sent.iter().enumerate() {
            match own.get(1 + k) {
                Some(&[from, ..]) => self.write(&head, from, of),
                None => self.write(&there, first, of),
            }
        }
        let is_there = |k: usize, of: &Lies| before.get(k).is_some_and(|before| before.is(of));
        let copies = lies.iter().zip(from).enumerate();
        let copies = copies.filter(|&(k, (of, _))| !is_there(k, of));
        let copies = copies.map(|(_, (of, buffer))| (buffer, [of.from, of.to, of.words]));
        let copies = copies.collect();
        let filled = head.size() + if is_sent { there.size() } else { 0 };
        let filling = Filling {
            bytes,
            lies,
            there: stays.then(|| Arc::clone(&there)),
        };
        Ok(Filled {
            there,
            bytes,
            head: Some(head),
            own,
            copies,
            filled,
            filling: Some(filling),
        })
    }

    /// The buffers of a shader in their order: first those that each has ([`OF_EACH`]).
    fn bound(&self, buffers: &[Part<'_>]) -> wgpu::BindGroup {
        let entries = (0..).zip(buffers);
        let entries = entries.map(|(binding, &(buffer, offset, bytes))| wgpu::BindGroupEntry {
            binding,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer,
                offset,
                size: wgpu::BufferSize::new(bytes),
            }),
        });
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kernel"),
            layout: &self.layouts[buffers.len() - OF_EACH],
            entries: &entries.collect::<Vec<_>>(),
        })
    }

    /// So many words that these shaders make one after the other, each from what those before it have left there. They stay
    /// there, and what the shaders say together, two words, one hears when the CPU waits the next time.
    pub(crate) fn run_all(
        self: &Arc<Card>,
        given: &[u32],
        rasters: &[(Slice<'_>, usize)],
        stages: &[Stage],
        words: usize,
    ) -> Result<Rc<Words>, Error> {
        self.ask(|| self.all(given, rasters, stages, words))
    }

    fn all(
        self: &Arc<Card>,
        given: &[u32],
        rasters: &[(Slice<'_>, usize)],
        stages: &[Stage],
        words: usize,
    ) -> Result<Rc<Words>, Error> {
        const SAYS: usize = 3;
        let bytes = 4 * words as u64;
        if self.is_too_large(bytes) {
            return Err(Error::TooLarge);
        }
        let groups = stages.iter().map(|stage| {
            let groups = groups(&self.device, stage.lanes.div_ceil(OF_A_STAGE));
            groups.ok_or(Error::TooLarge)
        });
        let groups = groups.collect::<Result<Vec<_>, _>>()?;
        let mut given = self.filled(given, rasters)?;
        // What single stages are given lies in one buffer, where each may begin.
        let step = self.device.limits().min_storage_buffer_offset_alignment as usize / 4;
        let mut alone = Vec::new();
        let places = stages.iter().map(|stage| {
            let words = stage.given.as_ref()?;
            let begin = alone.len();
            alone.extend(words);
            alone.resize(alone.len().next_multiple_of(step), 0);
            Some((4 * begin as u64, 4 * words.len() as u64))
        });
        let places: Vec<_> = places.collect();
        let usage = BufferUsages::STORAGE | BufferUsages::COPY_DST;
        let own = self.lend_to_fill(usage, 4 * alone.len() as u64)?;
        self.write_words(&own, &alone);
        let result = self.lend(BufferUsages::STORAGE | BufferUsages::COPY_SRC, bytes)?;
        let pipelines = stages.iter().map(|stage| self.pipeline(&stage.shader));
        let pipelines: Vec<_> = pipelines.collect();
        let said = self.add_a_pass(SAYS, |work, said| {
            self.copy(&mut given, work);
            let mut pass = work.begin_compute_pass(&Default::default());
            for ((place, pipeline), &(across, down)) in places.iter().zip(&pipelines).zip(&groups) {
                let given = match place {
                    Some((begin, bytes)) => (&*own, *begin, *bytes),
                    None => (&**given.there, 0, given.bytes),
                };
                let group = self.bound(&[given, (&result, 0, bytes), (said, 0, 4 * SAYS as u64)]);
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, &group, &[]);
                pass.dispatch_workgroups(across, down, 1);
            }
        })?;
        self.is_filled(given.filled + own.size())?;
        Ok(Rc::new(Words {
            there: result,
            said,
        }))
    }

    /// Those of these texels that lie on another device or have come from outside, each with its place among them.
    pub(crate) fn brought<'r>(
        self: &Arc<Card>,
        rasters: impl Iterator<Item = Slice<'r>>,
    ) -> Result<Vec<(usize, Rc<Computed>)>, Refusal> {
        let away = rasters.enumerate().filter_map(|(place, of)| match of {
            Slice::There(there) => Some((place, memory(of), there)),
            _ => None,
        });
        let away: Vec<_> = away.collect();
        let channels = away.iter().map(|(.., of)| of.as_any().downcast_ref());
        let channels: Vec<Option<&Channel>> = channels.collect();
        let mut brought = Vec::new();
        let mut known = HashMap::new();
        for (k, (place, memory, of)) in away.iter().enumerate() {
            let lies = of.as_any().downcast_ref::<OnTheCard>();
            if lies.is_some_and(|lies| lies.is_on(self)) {
                continue;
            }
            // One that is there twice comes once.
            let texels = match (known.get(memory), channels[k]) {
                (Some(texels), _) => Rc::clone(texels),
                (None, Some(channel)) => {
                    let others = channels[k..].iter().copied().flatten();
                    let there = self.of_a_picture(channel, others)?;
                    Rc::new(Computed::There(Rc::new(there)))
                }
                (None, None) => Rc::new(Computed::Here(of.read().map_err(Refusal::Lost)?)),
            };
            known.insert(*memory, Rc::clone(&texels));
            brought.push((*place, texels));
        }
        Ok(brought)
    }

    /// A channel of a picture that came from outside, on this card. It goes there once, as it came, for all kernels that read
    /// it, and together with those of these others that belong to the same picture.
    fn of_a_picture<'r>(
        self: &Arc<Card>,
        channel: &'r Channel,
        others: impl Iterator<Item = &'r Channel>,
    ) -> Result<OnTheCard, Refusal> {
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
                    return Ok(self.of_a_channel(made, number * channel.len(), channel.len()));
                }
                // Then the CPU unpacks it.
                Err(Error::TooLarge) => {}
                Err(error) => return Err(refused(error)),
            }
        }
        let kept = |channel: &Channel| {
            let kept = channel.kept()?.downcast::<Came>().ok()?;
            is_there(&kept.words).then_some(kept)
        };
        if let Some(came) = kept(channel) {
            return Ok(self.of_a_channel(Rc::clone(&came.words), came.first, channel.len()));
        }
        let mut these = vec![channel];
        for other in others {
            let is_new = || !these.iter().any(|&one| std::ptr::eq(one, other));
            if other.is_beside(channel) && kept(other).is_none() && is_new() {
                these.push(other);
            }
        }
        let unpacked = |these: &[&Channel]| {
            let halves = these.iter().map(|of| of.halves()).collect::<Vec<_>>();
            self.ask(|| came::unpacked(self, &halves))
        };
        let made = match unpacked(&these) {
            // Then each comes alone.
            Err(Error::TooLarge) if these.len() > 1 => {
                these.truncate(1);
                unpacked(&these)
            }
            made => made,
        };
        let (words, of_each) = made.map_err(refused)?;
        let words = Rc::new(words);
        for (k, channel) in these.iter().enumerate() {
            channel.keep(Rc::new(Came {
                words: Rc::clone(&words),
                first: k * of_each,
            }));
        }
        Ok(self.of_a_channel(words, 0, channel.len()))
    }

    /// The channel that begins with this word and has so many texels.
    fn of_a_channel(self: &Arc<Card>, result: Rc<Words>, first: usize, len: usize) -> OnTheCard {
        OnTheCard {
            card: Arc::clone(self),
            result,
            first,
            len,
            kind: Kind::Float,
        }
    }
}

/// What a channel of a picture keeps: the words in which it lies, and the first one.
struct Came {
    words: Rc<Words>,
    first: usize,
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
