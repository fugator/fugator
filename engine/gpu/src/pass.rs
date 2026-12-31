//! One pass of the card: a shader that computes something for every lane, what it is given, and where its results go.

use std::sync::Arc;

use fugator::Texels;
use fugator::kernel::{Computed, Outside, Refusal, Slice};
use wgpu::BufferUsages;

use crate::bound::Wish;
use crate::card::{Card, Lay, Lent, OnTheCard, ROOM, Said, Words};
use crate::gpu::{Error, slice};
use crate::known::Known;
use crate::lanes::Kind;
use crate::own::{Lying, Put, laid_out, of_three};
use crate::standing::{Filling, Lies};
use crate::wgsl::{Shader, WORKGROUP};

/// What one pass computes.
pub(crate) struct Pass<'a> {
    pub(crate) shader: Shader,
    /// The first words that the shader is given, of which the first two are 0.
    pub(crate) given: &'a [u32],
    /// The rasters among the words behind them, each with the first word where it goes.
    pub(crate) rasters: &'a [(Put<'a>, usize)],
    /// What each buffer that the shader has of its own for rasters stands for: these words, or else what it is given.
    pub(crate) own: &'a [Option<Lying>],
    /// How many workgroups compute it.
    pub(crate) groups: usize,
    pub(crate) lanes: usize,
    /// The words that it gives for each lane: the first of all lanes come first.
    pub(crate) results: &'a [Plane],
    /// How many words it says for all lanes together, which it finds as 0: the first one, of numbers that stay there, what
    /// of them is not finite, as [`There::beyond`] reads it.
    pub(crate) together: usize,
    /// Whether the CPU asks at once what it says, and waits for it. Else it does so once it needs that.
    pub(crate) asks: bool,
    /// Whether the results stay on the device.
    pub(crate) stay: bool,
}

/// A word for each lane that a shader gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Plane {
    /// One value of this type.
    Of(Kind),
    /// Two numbers of binary16, two results of the pass.
    Halves,
}

impl Plane {
    /// The type and the place of each value in the word.
    pub(crate) fn values(self) -> Vec<(Kind, Lay)> {
        match self {
            Plane::Of(kind) => vec![(kind, Lay::Whole)],
            Plane::Halves => Lay::HALVES.map(|lay| (Kind::Float, lay)).to_vec(),
        }
    }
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
pub(crate) type Part<'a> = (&'a wgpu::Buffer, u64, u64);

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
    /// Lets this do the pass that computes a raster of these sides, whose texels stay there or not.
    pub(crate) fn of_a_raster<T>(
        self: &Arc<Card>,
        known: &Known,
        sides: &[u32],
        outside: Outside<'_>,
        stay: bool,
        pass: impl FnOnce(Pass<'_>) -> Result<T, Error>,
    ) -> Result<T, Refusal> {
        let lanes: usize = sides.iter().map(|&side| side as usize).product();
        let mut given = vec![0, 0];
        given.extend(of_three(sides));
        given.extend(outside.values.iter().map(|value| value.bits()));
        let texels = outside.rasters.iter().map(|raster| raster.texels);
        let texels: Vec<Slice<'_>> = texels.collect();
        let brought = self.brought(&texels, &known.own.pairs)?;
        let mut rasters = outside.rasters.to_vec();
        for (place, texels) in &brought {
            rasters[*place].texels = slice_of(texels);
        }
        let laid = laid_out(&rasters, &known.own, 0, &mut given)?;
        let done = pass(Pass {
            shader: known.shader.clone(),
            given: &given,
            rasters: &laid.rasters,
            own: &laid.own,
            groups: lanes.div_ceil(WORKGROUP),
            lanes,
            results: &known.gives,
            together: 1 + known.asks,
            asks: !stay || known.asks > 0,
            stay,
        });
        done.map_err(refused)
    }

    pub(crate) fn is_too_large(&self, bytes: u64) -> bool {
        let limits = self.device.limits();
        bytes > limits.max_storage_buffer_binding_size || bytes > limits.max_buffer_size
    }

    /// The results of a pass, and what it says for all lanes together where that is asked for at once.
    pub(crate) fn run(self: &Arc<Card>, pass: Pass<'_>) -> Result<(Results, Vec<u32>), Error> {
        self.ask(|| self.pass(pass))
    }

    /// What a pass gives and what it says for all lanes together, which it does once the device gets the work that waits.
    pub(crate) fn begun(self: &Arc<Card>, pass: &Pass<'_>) -> Result<(Lent, Arc<Said>), Error> {
        let bytes = 4 * (pass.lanes as u64).saturating_mul(pass.results.len() as u64);
        let groups = groups(&self.device, pass.groups).filter(|_| !self.is_too_large(bytes));
        let (across, down) = groups.ok_or(Error::TooLarge)?;
        let pipeline = self.pipeline(&pass.shader);
        let own = pass.own.iter().map(|of| match of {
            Some(Lying { words, end }) => Ok(Some((words.buffer()?, 0, 4 * *end as u64))),
            None => Ok(None),
        });
        let own = own.collect::<Result<Vec<_>, _>>()?;
        let turn = self.bound().comes(&pipeline, &own);
        let mut given = self.filled(pass.given, pass.rasters, turn.of(0))?;
        let usage = BufferUsages::STORAGE | BufferUsages::COPY_SRC;
        let result = self.lend_for(turn.of(1), usage, bytes)?;
        let together = 4 * pass.together as u64;
        let said = self.add_a_pass(pass.together, turn.of(2), |work, said, how| {
            self.copy(&mut given, work);
            // The shader counts its lanes by how much it gets.
            let there: Part<'_> = (&given.there, 0, given.bytes);
            let first = [there, (&result, 0, bytes), (said, 0, together)];
            let own = own.iter().map(|of| of.unwrap_or(there));
            let parts: Vec<_> = first.into_iter().chain(own).collect();
            let own = [given.there.number, result.number, said.number];
            let group = self.bound().of(&turn, own, &parts, || self.group(&parts));
            let mut pass = work.begin_compute_pass(how);
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(across, down, 1);
        })?;
        self.is_filled(given.filled)?;
        Ok((result, said))
    }

    fn pass(self: &Arc<Card>, pass: Pass<'_>) -> Result<(Results, Vec<u32>), Error> {
        if pass.asks {
            self.begins_with_all();
        }
        let (result, said) = self.begun(&pass)?;
        let Pass { lanes, results, .. } = pass;
        let of_all = || said.words.get().expect("the device has done it").clone();
        if pass.stay {
            if pass.asks {
                self.answer(&[], |_| ())?;
            }
            let words = if pass.asks { of_all() } else { Vec::new() };
            let results = self.lie(&Arc::new(Words::new((result, said))), lanes, results);
            return Ok((Results::There(results), words));
        }
        let results = self.answer(&[(&result, 0, lanes * results.len())], |words| {
            let results = results.iter().zip(words.chunks(lanes));
            let results = results.flat_map(|(plane, words)| {
                let values = plane.values().into_iter();
                values.map(|(kind, lay)| lay.texels(kind, words))
            });
            Results::Here(results.collect())
        })?;
        Ok((results, of_all()))
    }

    /// The values that these planes hold for so many lanes, one after the other in these words.
    pub(crate) fn lie(
        self: &Arc<Card>,
        words: &Arc<Words>,
        lanes: usize,
        planes: &[Plane],
    ) -> Vec<OnTheCard> {
        let values = planes.iter().enumerate().flat_map(|(k, plane)| {
            let values = plane.values().into_iter();
            values.map(move |value| (k * lanes, value))
        });
        let values = values.map(|(first, value)| OnTheCard::new(self, words, first, lanes, value));
        values.collect()
    }

    /// A buffer with these words, and behind them each raster from its word on; it is the one that this wishes, if that will do.
    fn filled<'a>(
        self: &Arc<Card>,
        given: &[u32],
        rasters: &[(Put<'a>, usize)],
        wish: Wish,
    ) -> Result<Filled<'a>, Error> {
        let ends = rasters.iter().map(|(of, first)| first + of.len());
        let bytes = 4 * ends.fold(given.len(), usize::max) as u64;
        if self.is_too_large(bytes) {
            return Err(Error::TooLarge);
        }
        let usage = BufferUsages::STORAGE | BufferUsages::COPY_DST;
        // Of a raster that no step reads nothing comes.
        if rasters.iter().all(|(of, _)| of.is_empty()) {
            let there = self.lend_to_fill(wish, usage, bytes)?;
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
            let Put::One(Slice::There(of)) = of else {
                sent.push((of, first));
                continue;
            };
            let of = of.as_any().downcast_ref::<OnTheCard>();
            let of = of.expect("others were read before");
            from.push(of.result.buffer()?);
            lies.push(Lies {
                of: Arc::downgrade(of.result.said()?),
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
                    true => self.lend_to_fill(wish, usage, bytes)?,
                    false => self.lend_for(wish, usage, bytes)?,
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
        let head = self.lend_to_fill(Wish::default(), to_copy, 4 * words as u64)?;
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
    fn group(&self, buffers: &[Part<'_>]) -> wgpu::BindGroup {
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
        rasters: &[(Put<'_>, usize)],
        stages: &[Stage],
        words: usize,
    ) -> Result<Arc<Words>, Error> {
        self.ask(|| self.all(given, rasters, stages, words))
    }

    fn all(
        self: &Arc<Card>,
        given: &[u32],
        rasters: &[(Put<'_>, usize)],
        stages: &[Stage],
        words: usize,
    ) -> Result<Arc<Words>, Error> {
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
        let mut given = self.filled(given, rasters, Wish::default())?;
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
        let own = self.lend_to_fill(Wish::default(), usage, 4 * alone.len() as u64)?;
        self.write_words(&own, &alone);
        let result = self.lend(BufferUsages::STORAGE | BufferUsages::COPY_SRC, bytes)?;
        let pipelines = stages.iter().map(|stage| self.pipeline(&stage.shader));
        let pipelines: Vec<_> = pipelines.collect();
        let said = self.add_a_pass(SAYS, Wish::default(), |work, said, how| {
            self.copy(&mut given, work);
            let mut pass = work.begin_compute_pass(how);
            for ((place, pipeline), &(across, down)) in places.iter().zip(&pipelines).zip(&groups) {
                let given = match place {
                    Some((begin, bytes)) => (&*own, *begin, *bytes),
                    None => (&**given.there, 0, given.bytes),
                };
                let group = self.group(&[given, (&result, 0, bytes), (said, 0, 4 * SAYS as u64)]);
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, &group, &[]);
                pass.dispatch_workgroups(across, down, 1);
            }
        })?;
        self.is_filled(given.filled + own.size())?;
        Ok(Arc::new(Words::new((result, said))))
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
    Here(Vec<Texels>),
    There(Vec<OnTheCard>),
}

impl Results {
    pub(crate) fn computed(self) -> Vec<Computed> {
        match self {
            Results::Here(results) => results.into_iter().map(Computed::Here).collect(),
            Results::There(results) => {
                let results = results.into_iter();
                results.map(|of| Computed::There(Arc::new(of))).collect()
            }
        }
    }

    /// Those of a pass whose results stay.
    pub(crate) fn there(self) -> Vec<OnTheCard> {
        match self {
            Results::There(results) => results,
            Results::Here(_) => unreachable!("they were to stay there"),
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
