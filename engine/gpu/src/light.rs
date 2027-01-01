//! Light passes. An operator over whole rasters is a pass of its own, and often it computes less than the card does to write
//! its texels down and to read them again. So such a pass waits until something needs what it gives. Where that is another pass
//! over as many texels that reads each at its own place, this one computes them itself, and there is one pass less. All else
//! lets the card compute it as it is ([`Words::buffer`]).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use fugator::kernel::{Inner, Kernel, Outside, Raster, Refusal, Scalar, Slice, Step, There};

use crate::brought::Pairs;
use crate::card::{Card, Lent, OnTheCard, Said, Shares, Words};
use crate::gpu::Error;
use crate::known::{AllKnown, Known, Sort};
use crate::lanes::Kind;
use crate::lately::Lately;
use crate::own::{Own, have_their_own, of_three};
use crate::pass::{groups, refused, slice_of};
use crate::wgsl::WORKGROUP;

/// How many steps a light pass has at most, with those of others that it computes itself.
const LIGHT: usize = 1 << 7;
/// How many steps of light ones a pass computes at most.
const MOST_STEPS: usize = 1 << 9;
/// So many steps cost as much as to read a word or to write one.
const OF_A_WORD: usize = 1 << 4;

/// A pass that waits, at the latest until the next tick ends.
pub(crate) struct Light {
    card: Arc<Card>,
    /// For whom it counts.
    shares: Shares,
    sides: Vec<u32>,
    /// It as it is. The light ones that it reads may wait, too.
    alone: Work,
    /// The same with their steps in its own, where it reads some.
    whole: Option<Work>,
    /// How many passes compute it themselves.
    readers: AtomicUsize,
    /// How many ticks had ended when it came.
    tick: u64,
}

/// A kernel with what it takes from outside.
struct Work {
    known: Arc<Known>,
    values: Vec<Scalar>,
    rasters: Vec<Held>,
}

/// A raster from outside, which stays as long as this one.
struct Held {
    /// How many texels it has in each of so many directions.
    sides: [u32; 3],
    directions: usize,
    texels: Texels,
}

#[derive(Clone)]
enum Texels {
    There(Arc<dyn There>),
    /// No step reads them.
    None(Kind),
}

/// A light pass whose texels another one reads, each at its own place.
pub(crate) struct Found {
    words: Arc<Words>,
    light: Arc<Light>,
    /// The numbers of the rasters there, each with which of its values they are.
    gives: Vec<(usize, usize)>,
}

/// A pass with the steps of light ones in its own.
#[derive(Clone, Default)]
pub(crate) struct Joint {
    /// None where it takes in none of them.
    known: Option<Arc<Known>>,
    /// Which of them it does.
    takes: Vec<bool>,
}

/// What these are only hangs on the kernels, so that it stays from tick to tick.
#[derive(Default)]
pub(crate) struct Joints(Lately<Key, Joint>);

#[derive(PartialEq, Eq, Hash)]
struct Key {
    outer: Same,
    inner: Vec<(Same, Vec<(usize, usize)>)>,
}

/// The same place in memory: as long as someone holds it, no other one lies there.
struct Same(Arc<Known>);

impl PartialEq for Same {
    fn eq(&self, other: &Same) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Same {}

impl Hash for Same {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.0).hash(state);
    }
}

impl fmt::Debug for Light {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Light").finish_non_exhaustive()
    }
}

/// What a light pass costs for a texel.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Weight {
    steps: usize,
    /// How many words it reads, and how many it gives.
    reads: usize,
    gives: usize,
}

impl Weight {
    /// Whether one more pass may compute it itself, after so many: that costs what it reads, less what it gives, and it saves
    /// writing that down and reading it again. This goes on until all that it cost is as much as that.
    fn may_go_in(self, readers: usize) -> bool {
        let costs = self.reads + self.steps / OF_A_WORD;
        readers * costs.saturating_sub(self.gives) < costs + 2 * self.gives
    }
}

/// What a kernel costs that gives so many words; none where one of its steps is no light one, as it calls a function in many steps
/// or goes through a loop, or where it says something of all texels together. So is what a cell takes: it is computed in any case,
/// and whoever reads it in this tick need not compute it once more.
pub(crate) fn weight(kernel: &Kernel, pairs: &Pairs, gives: usize) -> Option<Weight> {
    let is_heavy = |step: &Step| {
        use Step::{After, Loop, Mark, Next, Noise, State, While, Words};
        matches!(
            step,
            Noise(..) | Words(..) | Loop(_) | State(..) | While(..) | Next(..) | After(..) | Mark
        )
    };
    let is_heavy =
        kernel.is_for_a_cell() || kernel.calls_near() || kernel.steps().iter().any(is_heavy);
    (!is_heavy).then(|| {
        let used = kernel.steps().iter().zip(kernel.used());
        let used: Vec<&Step> = used
            .filter(|(_, used)| *used)
            .map(|(step, _)| step)
            .collect();
        // Both of a pair lie in one word.
        let word = |raster: usize| pairs.with(raster).map_or(raster, |([first, _], _)| first);
        let reads = used.iter().filter_map(|step| match step {
            Step::Texel(raster) => Some((word(*raster), &[][..])),
            Step::Read(read) => Some((word(read.raster), &read.at[..])),
            _ => None,
        });
        Weight {
            steps: used.len(),
            reads: reads.collect::<HashSet<_>>().len(),
            gives,
        }
    })
}

/// A raster that no step reads.
fn none(kind: Kind) -> Slice<'static> {
    match kind {
        Kind::Int => Slice::Int(&[]),
        Kind::Float => Slice::Float(&[]),
        Kind::Bool => Slice::Bool(&[]),
    }
}

impl Work {
    fn rasters(&self) -> impl Iterator<Item = Raster<'_>> {
        self.rasters.iter().map(|of| Raster {
            sides: &of.sides[..of.directions],
            texels: match &of.texels {
                Texels::There(there) => Slice::There(there),
                Texels::None(kind) => none(*kind),
            },
        })
    }
}

impl Light {
    /// What a pass computes that takes this one in.
    fn work(&self) -> &Work {
        self.whole.as_ref().unwrap_or(&self.alone)
    }

    /// Whether another pass may take it in: what many read is worth a pass of its own.
    fn may_go_in(&self) -> bool {
        let weight = self.work().known.weight.expect("it is a light one");
        weight.may_go_in(self.readers.load(Relaxed))
    }

    /// Whether no other pass has taken it in yet.
    pub(crate) fn is_for_none(&self) -> bool {
        self.readers.load(Relaxed) == 0
    }

    pub(crate) fn is_on(&self, card: &Arc<Card>) -> bool {
        Arc::ptr_eq(&self.card, card)
    }

    /// The rasters on the card that it has, one of them once or twice.
    fn has(&self) -> impl Iterator<Item = (&Arc<dyn There>, &OnTheCard)> {
        let works = [Some(&self.alone), self.whole.as_ref()];
        let rasters = works.into_iter().flatten().flat_map(|work| &work.rasters);
        rasters.filter_map(|of| match &of.texels {
            Texels::There(there) => Some((there, there.as_any().downcast_ref()?)),
            Texels::None(_) => None,
        })
    }

    /// Lets the card compute it. Where the shader with the steps of the others is not compiled yet, these are passes of their
    /// own, too, and it asks for that shader if this says so.
    pub(crate) fn computed(&self, asks: bool) -> Result<(Lent, Arc<Said>), Error> {
        let whole = self.whole.as_ref();
        let whole = whole.filter(|whole| self.card.is_ready(&whole.known.shader, asks));
        let work = whole.unwrap_or(&self.alone);
        for raster in &work.rasters {
            if let Texels::There(there) = &raster.texels
                && let Some(of) = there.as_any().downcast_ref::<OnTheCard>()
            {
                of.result.are_computed(asks)?;
            }
        }
        // By itself it only counts for its own.
        let shares = match whole {
            Some(_) => &self.shares[..],
            None => &self.shares[..self.shares.len().min(1)],
        };
        let rasters: Vec<Raster<'_>> = work.rasters().collect();
        let outside = Outside {
            values: &work.values,
            rasters: &rasters,
        };
        let computed = self.card.counts_for(shares, || {
            self.card
                .of_a_raster(&work.known, &self.sides, outside, true, |pass| {
                    self.card.ask(|| self.card.begun(&pass))
                })
        });
        match computed {
            Ok(computed) => Ok(computed),
            Err(Refusal::Lost(why)) => Err(Error::Lost(why)),
            // [`later`] has seen that it fits.
            Err(refusal) => Err(Error::Lost(format!("{refusal:?}"))),
        }
    }
}

/// How many bytes on the card only these passes that wait still keep there, and which of them do.
pub(crate) fn kept(all: &[Arc<Light>]) -> (u64, HashSet<*const Light>) {
    // Of each raster how many others have it, then of the words where all of its numbers lie.
    let mut rasters = HashMap::new();
    for (there, of) in all.iter().flat_map(|light| light.has()) {
        let new = || (Arc::strong_count(there), of);
        let others = rasters.entry(Arc::as_ptr(there).cast::<()>());
        others.or_insert_with(new).0 -= 1;
    }
    let mut words = HashMap::new();
    for (_, of) in rasters.values().filter(|(others, _)| *others == 0) {
        if let Some(bytes) = of.result.bytes() {
            let new = || (Arc::strong_count(&of.result), bytes);
            words.entry(Arc::as_ptr(&of.result)).or_insert_with(new).0 -= 1;
        }
    }
    words.retain(|_, (others, _)| *others == 0);
    let keeps = |light: &Arc<Light>| {
        let mut has = light.has();
        has.any(|(_, of)| words.contains_key(&Arc::as_ptr(&of.result)))
    };
    let keep = all.iter().filter(|light| keeps(light)).map(Arc::as_ptr);
    let keep = keep.collect();
    (words.values().map(|(_, bytes)| bytes).sum(), keep)
}

/// The light passes that wait whose texels this kernel reads each at its own place, and nowhere else. Those of the tick before are
/// none: the next value of a feedback would have the steps of the last one in it, with those of the one before, and each tick
/// would need another shader.
pub(crate) fn found(
    card: &Arc<Card>,
    known: &Known,
    sides: &[u32],
    outside: Outside<'_>,
) -> Vec<Found> {
    let there = |k: usize| match outside.rasters[k].texels {
        Slice::There(there) => there.as_any().downcast_ref::<OnTheCard>(),
        _ => None,
    };
    let lanes: usize = sides.iter().map(|&side| side as usize).product();
    let ticks = card.ticks();
    let mut found: Vec<Found> = Vec::new();
    for &k in &known.at_its_place {
        let is_as_large = outside.rasters[k].sides == sides;
        let of = there(k).filter(|of| is_as_large && of.is_on(card));
        let Some(of) = of else {
            continue;
        };
        let place = found
            .iter()
            .position(|other| Arc::ptr_eq(&other.words, &of.result));
        let place = place.or_else(|| {
            let light = of.result.light();
            let light = light.filter(|light| light.tick == ticks && light.may_go_in())?;
            debug_assert_eq!(
                light.sides, sides,
                "a raster is as large as the pass that computes it"
            );
            found.push(Found {
                words: Arc::clone(&of.result),
                light,
                gives: Vec::new(),
            });
            Some(found.len() - 1)
        });
        if let Some(place) = place {
            let known = &found[place].light.alone.known;
            let value = known.value(of.first / lanes, of.lay);
            found[place].gives.push((k, value));
        }
    }
    let elsewhere = (0..outside.rasters.len()).filter(|k| !known.at_its_place.contains(k));
    let elsewhere: Vec<_> = elsewhere.filter_map(there).collect();
    let is_read_elsewhere = |of: &Found| {
        let mut elsewhere = elsewhere.iter();
        elsewhere.any(|there| Arc::ptr_eq(&there.result, &of.words))
    };
    found.retain(|of| !is_read_elsewhere(of));
    found
}

impl Joints {
    /// Of a pass and those light ones that it reads the one that it is with their steps, for a device whose shaders can have so
    /// many buffers of their own: it reads all its rasters there.
    pub(crate) fn of(
        &mut self,
        outer: &Arc<Known>,
        found: &[Found],
        all: &mut AllKnown,
        most: usize,
    ) -> Joint {
        if found.is_empty() {
            return Joint::default();
        }
        let inner = found.iter().map(|of| {
            let known = Arc::clone(&of.light.work().known);
            (Same(known), of.gives.clone())
        });
        let key = Key {
            outer: Same(Arc::clone(outer)),
            inner: inner.collect(),
        };
        if let Some(joint) = self.0.get(&key) {
            return joint.clone();
        }
        let joint = joined(&key, all, most);
        self.0.put(key, joint.clone());
        joint
    }

    pub(crate) fn end_a_tick(&mut self) {
        self.0.end_a_tick();
    }
}

fn joined(key: &Key, all: &mut AllKnown, most: usize) -> Joint {
    let Key { outer, inner } = key;
    let outer = &outer.0;
    let (mut takes, mut steps, mut kernel) = (vec![false; inner.len()], 0, None);
    let (mut values, mut rasters) = (outer.values().to_vec(), outer.rasters().to_vec());
    let mut taken = Vec::new();
    for (k, (Same(known), gives)) in inner.iter().enumerate() {
        let more = known.weight.expect("only a light one waits").steps;
        if steps + more > MOST_STEPS {
            continue;
        }
        taken.push(Inner {
            kernel: known.kernel(),
            takes: [known.values().len(), known.rasters().len()],
            gives,
        });
        let takes_of = [outer.values().len(), outer.rasters().len()];
        let whole = outer.kernel().with_inner(takes_of, &taken);
        if Own::needs(&whole) > most {
            taken.pop();
            continue;
        }
        takes[k] = true;
        steps += more;
        values.extend_from_slice(known.values());
        rasters.extend_from_slice(known.rasters());
        kernel = Some(whole);
    }
    let known = kernel.map(|kernel| {
        let sort = Sort::with(Cow::Owned(kernel), [values, rasters], outer.widens());
        all.of(sort, most)
    });
    Joint { known, takes }
}

impl Joint {
    /// Those of these that it takes in. The others are passes of their own now.
    pub(crate) fn takes(&self, found: Vec<Found>) -> Result<Vec<Found>, Error> {
        let mut taken = Vec::new();
        for (of, &takes) in found.into_iter().zip(&self.takes) {
            match takes {
                true => taken.push(of),
                false => {
                    of.words.are_computed(true)?;
                }
            }
        }
        Ok(taken)
    }

    pub(crate) fn known(&self) -> Option<&Arc<Known>> {
        self.known.as_ref()
    }
}

/// What a pass takes from outside with these light ones in it: behind its own what each of them does.
pub(crate) fn with_them<'a>(
    outside: Outside<'a>,
    found: &'a [Found],
) -> (Vec<Scalar>, Vec<Raster<'a>>) {
    let works = || found.iter().map(|of| of.light.work());
    let more = works().map(|work| work.values.len()).sum::<usize>();
    let mut values = Vec::with_capacity(outside.values.len() + more);
    values.extend_from_slice(outside.values);
    let more = works().map(|work| work.rasters.len()).sum::<usize>();
    let mut rasters = Vec::with_capacity(outside.rasters.len() + more);
    rasters.extend_from_slice(outside.rasters);
    for of in found {
        for &(k, _) in &of.gives {
            rasters[k].texels = none(rasters[k].texels.kind());
        }
        let work = of.light.work();
        values.extend_from_slice(&work.values);
        rasters.extend(work.rasters());
        of.light.readers.fetch_add(1, Relaxed);
    }
    (values, rasters)
}

/// Who shares a pass with these light ones in it: each by its steps, where someone asks how long the passes of this one take.
pub(crate) fn shares(card: &Card, known: &Known, found: &[Found]) -> Shares {
    let Some(number) = card.number() else {
        return Vec::new();
    };
    let others = found.iter().flat_map(|of| of.light.shares.iter().copied());
    [(number, known.steps)].into_iter().chain(others).collect()
}

/// Lets these compute as they are, for a pass that cannot take them in yet.
pub(crate) fn alone(found: &[Found]) -> Result<(), Error> {
    let mut found = found.iter();
    found.try_for_each(|of| of.words.are_computed(false))
}

/// The same pass once something needs what it gives, where it is a light one and all that it reads stays on the card; else none.
pub(crate) fn later(
    card: &Arc<Card>,
    known: &Arc<Known>,
    joint: &Joint,
    (sides, lanes): (&[u32], usize),
    outside: Outside<'_>,
    found: &[Found],
) -> Result<Option<Vec<OnTheCard>>, Refusal> {
    let whole = joint.known().unwrap_or(known);
    if whole.weight.is_none_or(|weight| weight.steps > LIGHT) {
        return Ok(None);
    }
    let bytes = (4 * lanes as u64).saturating_mul(known.gives.len() as u64);
    if card.is_too_large(bytes) || groups(&card.device, lanes.div_ceil(WORKGROUP)).is_none() {
        return Err(Refusal::TooLarge);
    }
    let mut rasters = outside.rasters.to_vec();
    for &(k, _) in found.iter().flat_map(|of| &of.gives) {
        rasters[k].texels = none(rasters[k].texels.kind());
    }
    let texels: Vec<Slice<'_>> = rasters.iter().map(|raster| raster.texels).collect();
    let brought = card.brought(&texels, &known.own.pairs)?;
    for (place, texels) in &brought {
        rasters[*place].texels = slice_of(texels);
    }
    // Then it takes no more room than its shader and what it gives, whenever that is.
    if !have_their_own(&rasters, &known.own) {
        return Ok(None);
    }
    let held = |raster: &Raster<'_>| Held {
        sides: of_three(raster.sides),
        directions: raster.sides.len(),
        texels: match raster.texels {
            Slice::There(there) => Texels::There(Arc::clone(there)),
            of => Texels::None(of.kind()),
        },
    };
    let mut alone: Vec<Held> = rasters.iter().map(held).collect();
    for of in &alone {
        if let Texels::There(there) = &of.texels
            && let Some(of) = there.as_any().downcast_ref::<OnTheCard>()
        {
            of.result.are_computed(true).map_err(refused)?;
        }
    }
    let whole = joint.known().map(|known| {
        let (values, rasters) = with_them(outside, found);
        let mut all: Vec<Held> = rasters.iter().map(held).collect();
        for (all, alone) in all.iter_mut().zip(&alone) {
            all.texels = alone.texels.clone();
        }
        Work {
            known: Arc::clone(known),
            values,
            rasters: all,
        }
    });
    for &(k, _) in found.iter().flat_map(|of| &of.gives) {
        alone[k] = held(&outside.rasters[k]);
    }
    let light = Light {
        card: Arc::clone(card),
        shares: shares(card, known, found),
        sides: sides.to_vec(),
        alone: Work {
            known: Arc::clone(known),
            values: outside.values.to_vec(),
            rasters: alone,
        },
        whole,
        readers: AtomicUsize::new(0),
        tick: card.ticks(),
    };
    let reads = light.has().map(|(_, of)| 4 * of.len as u64).sum();
    let words = Arc::new(Words::later(Arc::new(light)));
    card.may_wait(&words, reads);
    Ok(Some(card.lie(&words, lanes, &known.gives)))
}
