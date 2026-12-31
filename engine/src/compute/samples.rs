//! The ticks of an island in the clock of samples, many at once (`60-islands`). The walk goes through the
//! program anew for each sample, and nearly all of its time goes there. So the body of the island becomes
//! a kernel ([`super::kernel`]), as that of a `for-each` does for one element with state ([`super::pooled`]):
//! what the cells hold comes in as texels, and beside its values it says what they hold from then on. Of that
//! a list of small steps is made, which goes from sample to sample with its numbers in one row and brings
//! what it leaves back to the cells only at the end.
//!
//! It computes the samples up to the end of the block, or up to one that reads something new. The first tick of an
//! island, a sample that reads events, one that brings a number that is not finite to a cell or out of the
//! island, and one whose lists have other elements ([`super::unrolled`]) computes the walk, and so do all of an
//! island for whose body there is no such kernel. Both give the same bits.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::ahead::{Ahead, Beside, MOST_OPEN};
use super::alone::{self, List};
use super::cells::{Branch, Cells, ElementKey, Key, off};
use super::collections::empty_lists;
use super::costs::{OfSmall, of_small};
use super::effect::Place;
use super::held::{Held, What};
use super::identity::before_the_salts;
use super::in_words::{are_of_a_time, of_parts, units_of, words_of};
use super::instances::TOP;
use super::kernel::{At, Body, Builder, MOST_IN_A_SAMPLE, NO_KERNEL, Ready, Slower};
use super::medium::{Reads, duration, time_of};
use super::pooled::{After, Elements, Notes, OUTSIDE_ALL, State, Wrote};
use super::renew::OUTERMOST;
use super::small::{Code, Small, bits_of, go, kind_of, scalar, small_of};
use super::stateful::covered;
use super::unrolled::{Keyed, MOST_ITEMS};
use super::{Task, Walk};
use crate::check::{Typed, Unfinished};
use crate::column::{Column, Data, Lists, Names, named_as};
use crate::effect::Goal;
use crate::island::{Lapse, SECOND};
use crate::kernel::{Kind, Need, Scalar, Step, Words};
use crate::library::{Generic, Head, Vector};
use crate::medium::{Fit, Look, Medium};
use crate::op::Op;
use crate::port::Turn;
use crate::read::Tree;
use crate::scope::{Role, Scoped};
use crate::time::{self, Moment};
use crate::{Effect, Value};

/// For fewer samples no kernel is made or taken up.
const FEWEST: u64 = 16;

/// How often the making of a kernel begins again at most, since it needs what is not computed yet.
const MOST_TIMES: usize = 8;

/// An island whose kernel could not be made waits for twice as many blocks each time, at most for two to the power of
/// this.
const MOST_BLOCKS: u32 = 6;

/// Why there is no kernel for the next sample, though there may be one for that after it.
pub(super) const NOT_NOW: &str = "no kernel for this sample";

/// Why there is no kernel with loops, though there may be one without them.
pub(super) const LOOPS: &str = "no kernel with these loops";

/// How many steps the loops of a tick, or of a sample, make at most. The walk computes those that make more, and
/// counts them in its own way.
pub(super) const MOST_IN_LOOPS: u64 = 1 << 22;

/// Where kernels end after few samples again and again, the walk computes at most as many samples before the next one as
/// that takes to make, times two to the power of this.
const MOST_SHORT: u32 = 4;

/// To make a kernel takes as long as the walk needs for about one sample for so many small steps.
const STEPS_FOR_A_SAMPLE: u64 = 16;

/// What a sample reads anew.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Feed {
    /// Whether the cell at this place holds a value.
    Holds(At),
    /// The part of this number of what it holds.
    Part(At, usize),
    /// The part of this number of what this reader of a port gets, which is the same for all samples up to the next message.
    Port(usize, usize),
    /// The word of this number of `now`, the lowest first.
    Now(usize),
    /// What this reader of a microphone hears, on the left side or, with a 1, on the right one.
    Hears(usize, usize),
    /// What this place hears of a source, on the left side or, with a 1, on the right one.
    Plays(Plays, usize),
    /// Whether that source is over by now.
    IsOver(usize),
    /// Whether an event has come to the `:on` of this `audio` before.
    GoesOn(At),
    /// Whether the island enters this branch if it takes it.
    Enters(At),
    /// Whether a `pulse-every` beats: every so many times, and which of them.
    Beats(At, u64, u64),
    /// What a `random` at this call site mixes before its salts.
    Salts(u32),
    /// What the walk has computed for this node, which reads nothing but the time ([`super::ahead`]).
    OfTheTime(usize),
    /// The same for one that reads nothing but the length of the tick.
    OfTheLength(usize),
    /// Whether the walk asks for what this expression gives.
    IsAsked(usize),
    /// The word of this number of `tick-dt`, the lowest first.
    Length(usize),
    /// `tick-dt` in seconds.
    Seconds,
    /// How much of the way a `smooth` goes that takes so many seconds: the bits of these.
    Covers(u32),
}

impl Feed {
    /// Whether it is the same in the next tick if that is as long.
    fn hangs_on_the_length(self) -> bool {
        matches!(
            self,
            Feed::OfTheLength(_) | Feed::Length(_) | Feed::Seconds | Feed::Covers(_)
        )
    }
}

/// How long the ticks were that a row has seen, as far as what an `every-when` adds up asks for it.
///
/// The row counts ticks of one length (`OfAnEvery::since`). Wherever another one begins, what each `every-when` has added up by
/// then is noted here, and in place of its count the row has a bit that stands for that sum. It goes where the count goes: it
/// is gone once the body has run or its state begins anew, and an `every-when` in that body, which adds up what the one around
/// it had, takes the bit over with the count.
#[derive(Clone, Default)]
pub(super) struct Lasted {
    /// So long was each one since then.
    length: Lapse,
    /// What each `every-when` of the way had added up before.
    so_far: Vec<Lapse>,
    /// Whether a gap is among these that may count for one in the body of another or not ([`OfAnEvery::hands_to_a_branch`]).
    has_a_gap: bool,
}

/// A count of ticks has so many bits, and those above stand for the sums before, that of an outermost `every-when` first.
const OF_A_COUNT: u32 = 23;
/// So deep lie `every-when` in one another at most.
pub(super) const DEEPEST: usize = 31 - OF_A_COUNT as usize;
/// So many samples or ticks a row counts at most before the cells take over what it has added up.
const MOST_COUNTED: u32 = 1 << OF_A_COUNT;
const _: () = assert!(MOST_OPEN < MOST_COUNTED);

impl Lasted {
    /// Whether the last tick was as long.
    pub(super) fn is_as_long(&self, length: Lapse) -> bool {
        self.length == length
    }

    /// Behind the ticks that this row has seen comes one of this length.
    pub(super) fn goes_on(&mut self, way: &Way, row: &mut [u32], length: Lapse) {
        // Of what begins to compute behind a gap only the row of that tick says it, and of what takes one over the row of the
        // tick in which it does.
        let is_alone = self.length.gap() > 0 || self.has_a_gap;
        if is_alone || self.length != length {
            *self = Lasted::behind(self.added_up(way, row).collect(), way, length);
            way.begins_to_count(row);
        }
    }

    /// The same before the first of the ticks of this length.
    fn behind(so_far: Vec<Lapse>, way: &Way, length: Lapse) -> Lasted {
        let mut lasted = Lasted {
            length,
            so_far,
            has_a_gap: false,
        };
        let has_a_gap = lasted.with_a_gap(way).next().is_some();
        lasted.has_a_gap = has_a_gap;
        lasted
    }

    /// Those of which one in their body may take over a gap or not, as that hangs on the sample or the tick in which they run.
    fn with_a_gap<'w>(&'w self, way: &'w Way) -> impl Iterator<Item = &'w OfAnEvery> {
        let sums = way.everies.iter().zip(&self.so_far);
        let sums = sums.filter(|(of, so_far)| of.hands_to_a_branch && so_far.gap() > 0);
        sums.map(|(of, _)| of)
    }

    /// What each `every-when` has added up by now.
    fn added_up(&self, way: &Way, row: &[u32]) -> impl Iterator<Item = Lapse> {
        let now = row[way.number as usize];
        let begins = move |of: &OfAnEvery| {
            let mut inside = of.inside.iter();
            inside.any(|&branch| row[way.branches[branch].entered as usize] == now)
        };
        way.everies.iter().map(move |of| {
            let since = row[of.since as usize];
            let mut sum = self.length.times((since % (1 << OF_A_COUNT)).into());
            for &k in &of.around {
                let of = &way.everies[k];
                // A branch that is entered only in the last tick has seen no gap before that (LAG-15).
                if sum.gap() > 0 && begins(of) {
                    sum = sum.of_what_begins();
                }
                if since & of.before() != 0 {
                    sum = sum + self.so_far.get(k).copied().unwrap_or_default();
                }
            }
            sum
        })
    }
}

/// The source of an `audio`, by its number, and the `audio` itself where the time counts from an event on (FILE-17), else
/// from the start of the show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Plays {
    of: usize,
    on: Option<At>,
}

/// What the builder notes while it makes the kernel of a sample.
#[derive(Default)]
pub(super) struct Fed {
    /// Of the rasters from outside, each of one texel, those that stand for something of the sample.
    feeds: BTreeMap<usize, Feed>,
    /// The raster that stands for each of them.
    rasters: BTreeMap<Feed, usize>,
    /// The `send`s: the place, where it goes, its value, its mark and its parts.
    sends: Vec<(At, Goal, Held, usize, Vec<usize>)>,
    /// The readers of ports, by their numbers, and those of them that get nothing but numbers.
    reads: BTreeSet<usize>,
    numbers: BTreeSet<usize>,
    /// The sources that it reads.
    sources: BTreeSet<usize>,
    /// The numbers of the steps so far in the next sample, and of which kind each is.
    now: (Row, Vec<Kind>),
    /// What the kernel was made for: beside a mark steps, and what each gives in every sample that it can compute.
    expects: Vec<(usize, Vec<usize>, Vec<Scalar>)>,
    /// Of the lists that a cell holds the lengths, in the order of its parts.
    lengths: BTreeMap<At, Vec<usize>>,
    /// Which element of a `for-each` each of these bodies computes, and the elements whose state the cells hold.
    lies: BTreeMap<usize, Lies>,
    keyed: Vec<Keyed>,
    /// Where it is no sample, but a tick of `main`, what the walk computes of that.
    pub(super) beside: Option<Beside>,
}

impl Fed {
    pub(super) fn of_a_tick(beside: Beside) -> Fed {
        Fed {
            beside: Some(beside),
            ..Fed::default()
        }
    }
}

/// Whose state the state of a body is.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Lies {
    /// That of the island, or of whoever calls the body.
    WithItsCall,
    /// That of the element of a `for-each` with this key and this rank.
    Element(ElementKey, usize),
    /// That of an element whose state the cells do not hold.
    Nowhere,
    /// No one's: the elements have none.
    Stateless,
}

impl<'t> Builder<'_, 't, '_, '_> {
    /// What this step gives in the next sample. Of what only the sample itself reads, such as a sound, it is any
    /// number.
    pub(super) fn now(&mut self, step: usize) -> Result<Scalar, &'static str> {
        let fed = self.fed.as_mut().expect("it is one of a sample");
        let (mut row, mut kinds) = std::mem::take(&mut fed.now);
        for k in kinds.len()..=step {
            let of = |step: usize| (step as u32, kinds[step]);
            let known = match &self.steps[k] {
                Step::Literal(value) => Some(*value),
                Step::Outside(outside) => Some(self.outside[*outside]),
                Step::Texel(raster) => {
                    Some(texel(self.rasters[*raster].texels()).ok_or(NO_KERNEL)?)
                }
                Step::Mark => Some(Scalar::Bool(true)),
                _ => None,
            };
            let kind = match (known, &self.steps[k]) {
                (Some(value), _) => {
                    row.push(bits_of(value));
                    kind_of(value)
                }
                (None, Step::With(value, _)) => {
                    row.push(row[*value]);
                    kinds[*value]
                }
                (None, Step::Words(Words::Sound(..), _)) => {
                    row.push(0);
                    Kind::Float
                }
                (None, step) => {
                    row.push(0);
                    let (small, kind) = small_of(step, of, k as u32).ok_or(NO_KERNEL)?;
                    go::<1>(&[small], row.as_chunks_mut().0);
                    kind
                }
            };
            kinds.push(kind);
        }
        let value = scalar(row[step], kinds[step]);
        let fed = self.fed.as_mut().expect("it is one of a sample");
        fed.now = (row, kinds);
        Ok(value)
    }

    /// The kernel can compute a sample that needs this mark where these steps give this. A tick leaves such to the
    /// walk, for the next one may give something else.
    pub(super) fn expects(
        &mut self,
        mark: usize,
        steps: Vec<usize>,
        now: Vec<Scalar>,
    ) -> Result<(), &'static str> {
        let fed = self.fed.as_mut().expect("it is one of a sample");
        if fed.is_of_a_tick() {
            return Err(NO_KERNEL);
        }
        fed.expects.push((mark, steps, now));
        Ok(())
    }

    pub(super) fn are_keyed(&mut self, elements: Keyed) {
        let fed = self.fed.as_mut().expect("it is one of a sample");
        fed.keyed.push(elements);
    }

    pub(super) fn lies(&mut self, body: usize, lies: Lies) {
        let fed = self.fed.as_mut().expect("it is one of a sample");
        fed.lies.insert(body, lies);
    }

    /// What the cell at this place holds, which is like this value and, if it holds one by now, this one; so many
    /// of its parts are read.
    fn in_a_cell(
        &mut self,
        at: At,
        (now, like): (Option<&Data>, &Held),
        parts: &mut usize,
    ) -> Result<Held, &'static str> {
        self.more_parts(1)?;
        if let Some((_, words)) = now.and_then(words_of) {
            let first = *parts;
            *parts += words.len();
            return self.words_fed_by(&words, |k| Feed::Part(at, first + k));
        }
        match (now, &like.what) {
            (Some(Data::Record(of)), _) => {
                let names = Arc::clone(of.names());
                let fields = now.expect("it is there").fields().iter();
                let fields = fields.map(|of| self.in_a_cell(at, (Some(of), like), parts));
                let fields = fields.collect::<Result<_, _>>()?;
                self.record(names, fields)
            }
            (Some(Data::List(of)), _) => {
                let (begin, length) = of.spans[0];
                self.has_a_list(at, length)?;
                let elements = (begin..begin + length).map(|k| {
                    let element = of.of.pick(&[k]);
                    self.in_a_cell(at, (Some(&element), like), parts)
                });
                let elements = elements.collect::<Result<_, _>>()?;
                self.items(elements)
            }
            (None, What::Record(of)) => {
                let fields = of.fields.iter();
                let fields = fields.map(|of| self.in_a_cell(at, (None, of), parts));
                let fields = fields.collect::<Result<_, _>>()?;
                self.record(Arc::clone(&of.names), fields)
            }
            (None, What::Items(of)) => {
                self.has_a_list(at, of.elements.len())?;
                let elements = of.elements.iter();
                let elements = elements.map(|of| self.in_a_cell(at, (None, of), parts));
                let elements = elements.collect::<Result<_, _>>()?;
                self.items(elements)
            }
            _ => {
                let any = match now {
                    Some(now) => now.clone(),
                    None => self.anything_like(like)?.ok_or(NO_KERNEL)?,
                };
                if texel(&any).is_none() {
                    return Err(NO_KERNEL);
                }
                *parts += 1;
                let part = self.fed_by(Feed::Part(at, *parts - 1), any)?;
                Ok(Held::of_step(part))
            }
        }
    }

    /// A time whose words a sample reads anew.
    fn words_fed_by(
        &mut self,
        now: &[i32],
        feed: impl Fn(usize) -> Feed,
    ) -> Result<Held, &'static str> {
        let words = now.iter().enumerate();
        let words = words.map(|(k, &word)| self.fed_by(feed(k), Data::Int(vec![word].into())));
        let words: Vec<usize> = words.collect::<Result<_, _>>()?;
        self.of_words(&words)
    }

    /// `now`, which is another time in each sample.
    pub(super) fn now_of_a_sample(&mut self) -> Result<Held, &'static str> {
        let clock = self.walk.now().turn.clock;
        let now = Data::ShowTime(vec![clock.time(self.walk.now().turn.k)]);
        let (_, words) = words_of(&now).expect("it is a time");
        self.words_fed_by(&words, Feed::Now)
    }

    /// `tick-dt` in a tick outside the clock of samples, where no two need to have the same length.
    pub(super) fn length_of_a_tick(&mut self) -> Result<Held, &'static str> {
        let length = time::bounded(self.walk.now().turn.lapse().dt);
        let (_, words) = words_of(&Data::Duration(vec![length])).expect("it is a time");
        self.words_fed_by(&words, Feed::Length)
    }

    /// The same in seconds.
    pub(super) fn seconds_of_this_tick(&mut self) -> Result<usize, &'static str> {
        let length = time::in_seconds(self.walk.now().turn.lapse().dt);
        self.fed_by(Feed::Seconds, Data::Float(vec![length].into()))
    }

    /// How much of the way a `smooth` that takes so many seconds goes in it.
    pub(super) fn covers_in_this_tick(&mut self, time: f32) -> Result<usize, &'static str> {
        let share = covered(self.walk.now().turn.lapse().dt, time);
        let share = Data::Float(vec![share].into());
        self.fed_by(Feed::Covers(time.to_bits()), share)
    }

    fn has_a_list(&mut self, at: At, length: usize) -> Result<(), &'static str> {
        if length > MOST_ITEMS {
            return Err(NO_KERNEL);
        }
        let fed = self.fed.as_mut().expect("it is one of a sample");
        fed.lengths.entry(at).or_default().push(length);
        Ok(())
    }

    /// What the sample reads of this, which it gives a value of now.
    pub(super) fn fed_by(&mut self, feed: Feed, now: Data) -> Result<usize, &'static str> {
        let fed = self.fed.as_ref().expect("it is one of a sample");
        let raster = match fed.rasters.get(&feed) {
            Some(&raster) => raster,
            None => self.row(now)?,
        };
        let fed = self.fed.as_mut().expect("it is one of a sample");
        fed.feeds.insert(raster, feed);
        fed.rasters.insert(feed, raster);
        let round = std::mem::take(&mut self.round);
        let step = self.push(Step::Texel(raster));
        self.round = round;
        step
    }

    /// What the cell at this place holds, which is like this value, as [`Builder::cell_of_each`] says it.
    pub(super) fn cell_of_a_sample(
        &mut self,
        at: At,
        path: &str,
        like: &Held,
    ) -> Result<(usize, Held), &'static str> {
        if !path.is_empty() {
            return Err(NO_KERNEL);
        }
        let (body, node) = at;
        let state = self.bodies[body].state.ok_or(NO_KERNEL)?;
        let cells = &self.walk.now().cells;
        let cell = state
            .instance
            .and_then(|of| cells.values.get(&(of, node)))
            .filter(|cell| cell.active.get(state.lane) == Some(&true));
        let instance = state.instance.unwrap_or_default();
        if cell.is_some_and(|cell| {
            self.walk
                .now()
                .waits_for_parts((instance, node), &cell.data)
        }) {
            return Err(NO_KERNEL);
        }
        let holds = Data::Bool(vec![cell.is_some()].into());
        let now = cell.map(|cell| cell.data.pick(&[state.lane]));
        let round = std::mem::take(&mut self.round);
        let held = self.fed_by(Feed::Holds(at), holds)?;
        let held = self.unless_reset(at, held, false)?;
        let like = self.with_times_in_words(like)?;
        let value = self.in_a_cell(at, (now.as_ref(), &like), &mut 0)?;
        self.round = round;
        Ok((held, value))
    }

    /// Whether a swap does not know yet that this read of events runs.
    pub(super) fn is_the_first_run(&self, read: usize) -> bool {
        let read = &self.walk.scoped.outside.reads[read];
        !self.walk.now().turn.is_known_to_run(self.walk.scoped, read)
    }

    /// Whether a sample that reads this source asks someone to open its file ([`Walk::content_of`]).
    pub(super) fn asks_for(&self, of: usize) -> bool {
        self.walk.now().turn.content(self.walk.scoped, of).is_none()
    }

    /// What a port gives, if that is made of numbers alone: another message does not ask for another kernel then.
    pub(super) fn port_of_a_sample(
        &mut self,
        read: usize,
        there: &Data,
    ) -> Result<Option<Held>, &'static str> {
        let mut lengths = Vec::new();
        let is_fed = self.fed.is_some();
        if !is_fed || !parts_of(there, &mut Vec::new(), &mut lengths) || !lengths.is_empty() {
            return Ok(None);
        }
        let round = std::mem::take(&mut self.round);
        let of = &self.walk.scoped.outside.reads[read];
        let is_heard = self.walk.now().turn.is_heard(self.walk.scoped, of);
        let mut part = 0;
        let held = self.fed_by_a_port(there, &mut || {
            part += 1;
            match is_heard {
                true => Feed::Hears(read, part - 1),
                false => Feed::Port(read, part - 1),
            }
        });
        self.round = round;
        let fed = self.fed.as_mut().expect("it is one of a sample");
        fed.numbers.insert(read);
        held.map(Some)
    }

    /// This value of a port, each number in it by the next one of these feeds.
    fn fed_by_a_port(
        &mut self,
        there: &Data,
        next: &mut dyn FnMut() -> Feed,
    ) -> Result<Held, &'static str> {
        if let Data::Record(of) = there {
            let fields = there.fields().iter();
            let fields = fields.map(|field| self.fed_by_a_port(field, next));
            let fields = fields.collect::<Result<_, _>>()?;
            return self.record(Arc::clone(of.names()), fields);
        }
        let Some((_, words)) = words_of(there) else {
            return self.fed_by(next(), there.clone()).map(Held::of_step);
        };
        let words = words.into_iter();
        let words = words.map(|word| self.fed_by(next(), Data::Int(vec![word].into())));
        let words: Vec<usize> = words.collect::<Result<_, _>>()?;
        self.of_words(&words)
    }

    /// `(silence)`: a sample in which nothing is heard (FILE-21).
    pub(super) fn silent_in_a_sample(&mut self) -> Result<Held, &'static str> {
        if self.fed.is_none() {
            return Err(NO_KERNEL);
        }
        let zero = self.push(Step::Literal(Scalar::Float(0.0)))?;
        self.stereo_of([zero; 2])
    }

    fn stereo_of(&mut self, sides: [usize; 2]) -> Result<Held, &'static str> {
        let sides = sides.map(Held::of_step).to_vec();
        self.record(Vector::STEREO.names(), sides)
    }

    /// What a read of a source gives. The time since the start of the show is another one in each sample, and so is that
    /// since the last event; where the program computes one, the source is read as soon as its words are there.
    pub(super) fn looked_at_in_a_sample(
        &mut self,
        at: At,
        reads: Reads<'_>,
    ) -> Result<Held, &'static str> {
        let (body, _) = at;
        let of = reads.of.expect("the checker saw the source");
        let content = self.walk.now().turn.content(self.walk.scoped, of);
        let fed = self.fed.as_mut().expect("it is one of a sample");
        fed.sources.insert(of);
        let args: Vec<Held> = reads.args.iter().map(|&k| self.given((body, k))).collect();
        match reads.look {
            Look::Audio if args.is_empty() => {
                let (mut also, mut on) = (None, None);
                if let Some(events) = reads.on {
                    let events = self.given((body, events));
                    // The walk computes a sample that reads one.
                    let is_quiet = match &events.what {
                        What::Same(data) => {
                            matches!(&**data.read(), Data::Events(of) if of[0].values.is_empty())
                        }
                        _ => false,
                    };
                    // The runs of an `every-when` are the ticks in its body (EVERY-07).
                    if !is_quiet || self.slower(at).is_some() {
                        return Err(NO_KERNEL);
                    }
                    (also, on) = (events.step, Some(at));
                }
                let plays = Plays { of, on };
                let side = |builder: &mut Self, side: usize| {
                    builder.fed_by(Feed::Plays(plays, side), Data::Float(vec![0.0].into()))
                };
                let mut sides = [side(self, 0)?, side(self, 1)?];
                if on.is_some() {
                    let goes_on = self.fed_by(Feed::GoesOn(at), Data::Bool(vec![false].into()))?;
                    let goes_on = self.unless_reset(at, goes_on, false)?;
                    let zero = self.push(Step::Literal(Scalar::Float(0.0)))?;
                    for side in &mut sides {
                        *side = self.push(Step::If(goes_on, *side, zero))?;
                    }
                }
                let held = self.stereo_of(sides)?;
                self.with(held, also)
            }
            Look::Ended if args.is_empty() => {
                let is_over = self.fed_by(Feed::IsOver(of), Data::Bool(vec![false].into()))?;
                Ok(Held::of_step(is_over))
            }
            // The place is another one in each sample.
            Look::Audio => {
                let words = self.words_of_a_place(&args[0])?;
                let side = |builder: &mut Self, side: usize| {
                    builder.push(Step::Words(Words::Sound(of, side), words.clone()))
                };
                let sides = [side(self, 0)?, side(self, 1)?];
                let held = self.stereo_of(sides)?;
                self.with(held, args[0].step)
            }
            Look::Ended if self.hang_on_a_sample(&args) => {
                let held = match content.filter(|_| !self.walk.now().loops(of)) {
                    // It never is, or always (FILE-14, FILE-16).
                    None => {
                        let is_over = self.walk.now().turn.content(self.walk.scoped, of).is_none();
                        Held::of_step(self.push(Step::Literal(Scalar::Bool(is_over)))?)
                    }
                    Some(content) => {
                        let end = Held::the_same(Data::Duration(vec![content.duration()]));
                        let ends = [args[0].clone(), end];
                        self.operator(Op::Library(Head::AtLeast), &ends)?
                    }
                };
                self.with(held, args[0].step)
            }
            Look::Ended => {
                let loops = self.walk.now().loops(of);
                self.computed_before(&args, &mut |_, args| {
                    let time = time_of(args[0], 0);
                    let is_over = |of: &Arc<Medium>| of.is_over(time, loops);
                    Ok(Data::Bool(
                        vec![content.as_ref().is_none_or(is_over)].into(),
                    ))
                })
            }
            Look::Duration => self.computed_before(&args, &mut |_, _| {
                Ok(Data::Duration(vec![duration(content.as_ref())]))
            }),
            _ => Err(NO_KERNEL),
        }
    }

    pub(super) fn beats_of_a_sample(
        &mut self,
        at: At,
        (every, first): (usize, usize),
        now: bool,
    ) -> Result<usize, &'static str> {
        let feed = Feed::Beats(at, every as u64, first as u64);
        self.fed_by(feed, Data::Bool(vec![now].into()))
    }

    pub(super) fn enters_in_a_sample(
        &mut self,
        context: At,
        now: bool,
    ) -> Result<usize, &'static str> {
        self.fed_by(Feed::Enters(context), Data::Bool(vec![now].into()))
    }

    pub(super) fn salts_of_a_sample(&mut self, site: u32, now: i32) -> Result<usize, &'static str> {
        self.fed_by(Feed::Salts(site), Data::Int(vec![now].into()))
    }

    /// Whether what stands at this node says the same in each sample but for its feeds, and does nothing that no
    /// one notes.
    pub(super) fn can_be_in_a_sample(&mut self, at: At) -> Result<(), &'static str> {
        let (_, node) = at;
        let scoped = self.walk.scoped;
        self.can_be_in_a_tick(at)?;
        let is_one = |body: &[usize]| body.len() == 1;
        let can = match &scoped.roles[node] {
            Role::Read(read) | Role::Fired(read) => {
                let of = &scoped.outside.reads[*read];
                let output = of.output.ok_or(NO_KERNEL)?;
                let of = &scoped.outside.outputs[output];
                let fed = self.fed.as_mut().expect("it is one of a sample");
                fed.reads.insert(*read);
                of.owner != self.walk.now().turn.owner && self.walk.now().reads_now(*read).is_ok()
            }
            Role::Moment(Moment::Now) => !self.is_of_a_tick(),
            Role::Moment(of) => *of != Moment::WallClock,
            Role::EveryWhen { body, .. } | Role::ResetWhen { body, .. } => is_one(body),
            Role::Call { defop, .. } => is_one(&scoped.defops[*defop].body),
            Role::Prev { delay, .. } => delay.is_none(),
            Role::Entered { reader, .. } => reader.is_none(),
            Role::Literal
            | Role::Constant(_)
            | Role::Name(_)
            | Role::Named { .. }
            | Role::Operator(_)
            | Role::Apply(_)
            | Role::Arg
            | Role::Fn { .. }
            | Role::Bare { .. }
            | Role::Body { .. }
            | Role::If { .. }
            | Role::Pulse { .. }
            | Role::Stateful { .. }
            | Role::Nothing
            | Role::Look { .. }
            | Role::Silence
            | Role::Send { .. }
            | Role::Timed(_)
            | Role::Make(_)
            | Role::Record { .. }
            | Role::With { .. }
            | Role::Case { .. }
            | Role::Match { .. }
            | Role::Vector { .. }
            | Role::Operation { .. }
            | Role::Select { .. }
            | Role::Is { .. }
            | Role::List(_)
            | Role::Empty(_)
            | Role::ForEach { .. }
            | Role::Branch { .. } => true,
            Role::Generic { of, .. } => matches!(
                of,
                Generic::Some
                    | Generic::None
                    | Generic::IsNone
                    | Generic::OrElse
                    | Generic::Pair
                    | Generic::First
                    | Generic::Last
                    | Generic::At(_)
                    | Generic::Contains
            ),
            _ => false,
        };
        match can {
            true => Ok(()),
            false => Err(NO_KERNEL),
        }
    }

    /// A `send`, which has no value that anything reads.
    pub(super) fn sends(&mut self, at: At, value: usize, goal: Goal) -> Result<Held, &'static str> {
        let (body, _) = at;
        if self.round != 0
            || self.bodies[body].state.is_none()
            || self.walk.typed.on_the_gpu.contains_key(&value)
        {
            return Err(NO_KERNEL);
        }
        let held = self.given((body, value));
        let held = self.with_times_in_words(&held)?;
        if !held.can_be_given() {
            return Err(NO_KERNEL);
        }
        let (leaves, more) = self.leaves_that_count(&held)?.ok_or(NO_KERNEL)?;
        let leaves = self.with_the_first(leaves, more)?;
        let mark = self.mark()?;
        let sent = (at, goal, held, mark, leaves.clone());
        let fed = self.fed.as_mut().expect("it is one of a sample");
        fed.sends.push(sent);
        self.with(Held::of_step(mark), leaves)
    }
}

/// The kernel of a sample.
pub(super) struct OfASample {
    pub(super) ready: Ready,
    pub(super) after: Vec<After>,
    pub(super) calls: Vec<Option<At>>,
    pub(super) lies: Vec<Lies>,
    pub(super) fed: Fed,
}

enum Built {
    /// These expressions outside the island must be computed before.
    Needs(Vec<Task>),
    Kernel(Box<OfASample>),
}

impl Walk<'_, '_, '_> {
    /// The kernel of the island that stands at this node and computes these expressions.
    fn kernel_of_a_sample(&self, node: usize, roots: &[usize]) -> Result<Built, &'static str> {
        self.built(|mut builder| {
            builder.for_a_device = false;
            builder.is_on_the_gpu = false;
            builder.fed = Some(Fed::default());
            builder.most = MOST_IN_A_SAMPLE;
            builder.elements = Some(Elements::one());
            let code = node..self.scoped.ends[node];
            let island = Body::of_an_island(code, State::of(Some(TOP)));
            builder.bodies.push(island);
            for &root in roots {
                let walked = builder.walk_through((0, root));
                if !builder.needs.is_empty() {
                    return Ok(Built::Needs(builder.needs));
                }
                walked?;
            }
            let mut steps = Vec::new();
            for &root in roots {
                let held = builder.given((0, root));
                let (leaves, more) = builder.leaves_that_count(&held)?.ok_or(NO_KERNEL)?;
                steps.extend(leaves.into_iter().chain(more));
            }
            let gives = builder.with_the_first(Vec::new(), steps)?;
            let mut notes = builder.what_it_writes()?;
            let mut fed = builder.fed.take().expect("it is one of a sample");
            // In the order of their places (EFFECT-14, EFFECT-15).
            let mut sends = std::mem::take(&mut fed.sends);
            sends.sort_by_key(|&(at, ..)| builder.place_of_a_send(at));
            for (at, goal, held, mark, leaves) in sends {
                let parts = leaves.len();
                notes.add(mark, at, None, leaves, Wrote::Sent(goal, held, parts));
            }
            let of = builder.of_a_sample(gives, notes, fed)?;
            if !of.ready.missing.is_empty() {
                let missing = of.ready.missing.iter().map(|of| of.task.clone());
                return Ok(Built::Needs(missing.collect()));
            }
            if !of.ready.readers.is_empty() {
                return Err(NO_KERNEL);
            }
            Ok(Built::Kernel(Box::new(of)))
        })
    }
}

impl Builder<'_, '_, '_, '_> {
    /// The kernel that gives these steps and leaves this.
    pub(super) fn of_a_sample(
        self,
        gives: Vec<usize>,
        mut notes: Notes,
        mut fed: Fed,
    ) -> Result<OfASample, &'static str> {
        for (mark, steps, now) in std::mem::take(&mut fed.expects) {
            notes.add(mark, OUTSIDE_ALL, None, steps, Wrote::Expects(now));
        }
        let calls = self.bodies.iter();
        let calls = calls.map(|body| body.state.and_then(|state| state.call));
        let calls: Vec<Option<At>> = calls.collect();
        let lies = (0..calls.len()).map(|body| fed.lies.remove(&body));
        let lies = lies.map(|lies| lies.unwrap_or(Lies::WithItsCall)).collect();
        Ok(OfASample {
            ready: self.ready(gives, notes.notes)?,
            after: notes.after,
            calls,
            lies,
            fed,
        })
    }

    /// The place of what a `send` at this node does, as [`Walk::places`].
    fn place_of_a_send(&self, (mut body, node): At) -> Place {
        let step = |node: usize, number: usize| {
            let end = self.walk.scoped.ends[node];
            (end, std::cmp::Reverse(node), number)
        };
        let mut place = vec![step(node, 0)];
        while let Some(state) = self.bodies[body].state
            && let Some((around, call)) = state.call
        {
            place.push(step(call, state.number));
            body = around;
        }
        place.reverse();
        place
    }
}

/// The numbers of a sample.
pub(super) type Row = Vec<u32>;

/// When something is so in a sample: always, or where the number at this place of the row is 1.
#[derive(Clone, Copy, Debug, PartialEq)]
enum When {
    Always,
    If(u32),
}

/// A cell, and where the row has what it holds.
struct OfACell {
    at: At,
    held: Made,
    holds: u32,
    /// The number of the last sample that has written it, counted from 1; 0 for none of these.
    written: u32,
}

struct OfABranch {
    at: At,
    enters: u32,
    known: u32,
    /// The number of the sample that entered it last, counted from 1; 0 for none of these.
    entered: u32,
}

struct OfAPulse {
    at: At,
    every: u64,
    phase: u32,
    /// Whether it beats, which it does at this phase.
    beats: u32,
    first: u64,
    /// How many samples have counted.
    counted: u32,
}

/// An `audio` whose time counts from an event on.
struct OfASince {
    at: At,
    goes_on: u32,
    /// How many samples have computed it, and the number of the last one, since its state began.
    counted: u32,
    written: u32,
}

struct OfAnEvery {
    at: At,
    context: At,
    /// The one in whose body it stands.
    slower: Option<At>,
    /// The numbers of those in whose bodies it stands, the outermost first, and its own.
    around: Vec<usize>,
    /// Whether another one stands in its body behind a branch: if that is entered only as this one runs, it has seen no gap that
    /// was before (LAG-15).
    hands_to_a_branch: bool,
    /// Whether it was active since its state began, and how many samples count since its last run ([`Lasted`]).
    known: u32,
    since: u32,
    /// Whether this sample computes it, and whether it runs then; and the number of the last one that ran it, counted from 1.
    runs: (When, u32),
    ran: u32,
    /// The branches in which it stands in the body of the one around it, by their numbers in the way.
    inside: Vec<usize>,
}

impl OfAnEvery {
    /// The bit of `since` that stands for what it had added up before.
    fn before(&self) -> u32 {
        1 << (OF_A_COUNT as usize + self.around.len() - 1)
    }
}

struct OfASend {
    goal: Goal,
    when: When,
    value: Made,
}

/// Of which numbers of the row a value is made.
pub(super) enum Made {
    Number(u32, Kind),
    Record(Arc<Names>, Vec<Made>),
    List(Vec<Made>),
}

impl Made {
    /// How this value is made, if these are its parts.
    fn of(held: &Held, parts: &mut dyn Iterator<Item = (u32, Kind)>) -> Option<Made> {
        Some(match &held.what {
            What::Value => {
                let (place, kind) = parts.next()?;
                Made::Number(place, kind)
            }
            What::Record(of) => {
                let fields = of.fields.iter().map(|field| Made::of(field, parts));
                Made::Record(Arc::clone(&of.names), fields.collect::<Option<_>>()?)
            }
            What::Items(of) => {
                let elements = of.elements.iter().map(|of| Made::of(of, parts));
                Made::List(elements.collect::<Option<_>>()?)
            }
            _ => return None,
        })
    }

    /// The lengths of the lists in it, in the order of its parts.
    fn lengths(&self, out: &mut Vec<usize>) {
        let parts = match self {
            Made::Number(..) => return,
            Made::Record(_, fields) => fields,
            Made::List(elements) => {
                out.push(elements.len());
                elements
            }
        };
        parts.iter().for_each(|part| part.lengths(out));
    }

    pub(super) fn data(&self, row: &[u32]) -> Data {
        Made::column(&[self], row)
    }

    /// These values in a column, in a lane each. All of them are like the first one.
    fn column(all: &[&Made], row: &[u32]) -> Data {
        let of = |made: &Made| match made {
            Made::Number(place, _) => row[*place as usize],
            _ => unreachable!("one is a number and another one is none"),
        };
        match all[0] {
            Made::Number(_, Kind::Int) => {
                let numbers = all.iter().map(|made| of(made).cast_signed());
                Data::Int(numbers.collect::<Vec<_>>().into())
            }
            Made::Number(_, Kind::Float) => {
                let numbers = all.iter().map(|made| f32::from_bits(of(made)));
                Data::Float(numbers.collect::<Vec<_>>().into())
            }
            Made::Number(_, Kind::Bool) => {
                let numbers = all.iter().map(|made| of(made) != 0);
                Data::Bool(numbers.collect::<Vec<_>>().into())
            }
            Made::Record(names, fields) => {
                let fields = (0..fields.len()).map(|k| {
                    let of_each = all.iter().map(|made| match made {
                        Made::Record(_, fields) => &fields[k],
                        _ => unreachable!("one is a record and another one is none"),
                    });
                    Made::column(&of_each.collect::<Vec<_>>(), row)
                });
                of_parts(names, fields.collect(), all.len())
            }
            Made::List(_) => {
                let lists = all.iter().map(|made| match made {
                    Made::List(elements) => elements,
                    _ => unreachable!("one is a list and another one is none"),
                });
                let elements: Vec<&Made> = lists.clone().flatten().collect();
                if elements.is_empty() {
                    let Column { data, .. } = empty_lists(vec![true; all.len()].into());
                    return data;
                }
                let lengths: Vec<usize> = lists.map(Vec::len).collect();
                Data::List(Lists::of_lengths(lengths, Made::column(&elements, row)))
            }
        }
    }

    fn value(&self, row: &[u32]) -> Value {
        match self {
            Made::Number(place, kind) => match scalar(row[*place as usize], *kind) {
                Scalar::Int(x) => Value::Int(x),
                Scalar::Float(x) => Value::Float(x),
                Scalar::Bool(x) => Value::Bool(x),
            },
            Made::Record(names, _) if are_of_a_time(names) => self.data(row).value(0),
            Made::Record(names, fields) => {
                named_as(names, fields.iter().map(|of| of.value(row)).collect())
            }
            Made::List(elements) => Value::List(elements.iter().map(|of| of.value(row)).collect()),
        }
    }
}

/// What a microphone hears from the first sample of a segment on, of that a side, and where it goes.
type Hearing<'h> = (&'h [[f32; 2]], usize, u32);

/// What the samples of a segment read of a source.
struct Sound<'w> {
    content: &'w Arc<Medium>,
    loops: bool,
    rate: u32,
    /// How long after its beginning the first of them is, or, where the time counts from an event on, the sample before the
    /// first; and then the places that say whether it does and how many samples have counted.
    begins: i128,
    counts: Option<[u32; 2]>,
    /// How much later the next sample is.
    length: i128,
    to: To,
}

/// Where what a sample reads of a source goes: a side of it, or whether it is over.
enum To {
    Sides([Option<u32>; 2]),
    IsOver(u32),
}

impl Sound<'_> {
    /// Brings what the sample of this number reads into its row.
    fn feeds(&self, t: usize, row: &mut [u32]) {
        let count = match self.counts {
            None => t as i128,
            // Where no event has come, no step takes it.
            Some([goes_on, _]) if row[goes_on as usize] == 0 => return,
            Some([_, counted]) => i128::from(row[counted as usize]) + 1,
        };
        let time = self.begins + count * self.length;
        match self.to {
            To::Sides(places) => {
                let sample = self.content.sample_at(time, self.loops, self.rate);
                for (side, to) in sample.unwrap_or_default().iter().zip(places) {
                    if let Some(to) = to {
                        row[to as usize] = side.to_bits();
                    }
                }
            }
            To::IsOver(to) => row[to as usize] = self.content.is_over(time, self.loops).into(),
        }
    }
}

/// What the samples read of a source at a time that they compute.
struct AtATime {
    /// Before the step of this number it is read, as all that it needs is there then.
    before: usize,
    source: usize,
    /// Where the words of the time lie, the lowest first, and where the two sides go.
    time: [u32; 4],
    to: [Option<u32>; 2],
}

impl AtATime {
    /// These steps without those that read a source, and what these read, both sides at once. Over a loop a step jumps so
    /// many others, and so there they stay where they are.
    fn beside(steps: Vec<Small>, has_loops: bool) -> (Vec<Small>, Vec<AtATime>) {
        let mut others = Vec::with_capacity(steps.len());
        let mut places: Vec<AtATime> = Vec::new();
        for step in steps {
            if step.code != Code::Read {
                others.push(step);
                continue;
            }
            let [time @ .., source, side] = step.from;
            let (before, source, side) = (others.len(), source as usize, side as usize);
            let is_with = |of: &&mut AtATime| {
                (of.before, of.source, of.time) == (before, source, time) && of.to[side].is_none()
            };
            match places.last_mut().filter(is_with) {
                Some(of) => of.to[side] = Some(step.to),
                None => {
                    let mut to = [None; 2];
                    to[side] = Some(step.to);
                    places.push(AtATime {
                        before,
                        source,
                        time,
                        to,
                    });
                }
            }
            if has_loops {
                others.push(step);
            }
        }
        (others, places)
    }
}

/// The same with what stands in the source.
struct Sampled<'w> {
    of: &'w AtATime,
    content: &'w Arc<Medium>,
    loops: bool,
    rate: u32,
}

impl Sampled<'_> {
    /// What stands there at the time with these words.
    fn sample(&self, words: [u32; 4]) -> Option<[f32; 2]> {
        let time = units_of(words.into_iter());
        self.content.sample_at(time, self.loops, self.rate)
    }

    fn reads(&self, row: &mut [u32]) {
        let sample = self.sample(self.of.time.map(|place| row[place as usize]));
        for (side, to) in sample.unwrap_or_default().iter().zip(self.of.to) {
            if let Some(to) = to {
                row[to as usize] = side.to_bits();
            }
        }
    }
}

/// What such a step reads in a loop, where it stays among the others.
fn read_at(places: &[Sampled<'_>], step: &Small, row: &[[u32; 1]]) -> u32 {
    let [time @ .., source, side] = step.from;
    let mut places = places.iter();
    let there = places.find(|place| place.of.source == source as usize);
    let words = time.map(|place| row[place as usize][0]);
    let sample = there.and_then(|there| there.sample(words));
    sample.map_or(0, |sample| sample[side as usize].to_bits())
}

/// `now` in the samples of a segment.
struct Now {
    first: i128,
    /// From one sample to the next.
    length: i128,
    /// Which words of it a sample reads, and where they go.
    words: Vec<(usize, u32)>,
}

impl Now {
    fn feeds(&self, t: usize, row: &mut [u32]) {
        if !self.words.is_empty() {
            let now = self.first + t as i128 * self.length;
            for &(word, to) in &self.words {
                row[to as usize] = (now >> (32 * word)) as u32;
            }
        }
    }
}

/// What the samples of a segment read, which is another one in each of them.
struct Anew<'w> {
    /// What microphones hear.
    heard: Vec<Hearing<'w>>,
    sounds: Vec<Sound<'w>>,
    /// Whether an `every-when` runs whose gap one in its body may take over.
    gaps: Vec<(When, u32)>,
    places: Vec<Sampled<'w>>,
    now: Now,
}

/// Where the state of a body lies.
#[derive(Clone, Copy)]
struct OfABody {
    /// Its instance, if it has one by now.
    instance: Option<usize>,
    lane: usize,
    /// How many lanes that has.
    many: usize,
}

/// How the samples of an island are computed one after the other, in place of the walk.
pub(crate) struct Way {
    /// The row of the first sample, but for what it reads anew.
    first: Row,
    /// What a sample computes.
    steps: Vec<Small>,
    /// What it reads of sources between these steps, in their order.
    places: Vec<AtATime>,
    /// What it leaves for the next one, once no number in it is seen that the walk has to look at.
    behind: Vec<Small>,
    /// What each sample reads anew, and where that lies.
    feeds: Vec<(Feed, u32, Kind)>,
    /// The numbers that must be finite, each with when that counts.
    finite: Vec<(When, u32)>,
    /// The numbers that must be what they were when it was made, each with when that counts.
    expects: Vec<(When, u32, u32)>,
    /// The cells that would hold lists of another length after it than the ones that it reads there.
    others_in: Vec<At>,
    /// Where the number of the sample lies, counted from 1.
    number: u32,
    cells: Vec<OfACell>,
    branches: Vec<OfABranch>,
    pulses: Vec<OfAPulse>,
    everies: Vec<OfAnEvery>,
    sinces: Vec<OfASince>,
    /// Each `reset-when`: the body, the nodes in it, and whether a sample has reset it.
    resets: Vec<(usize, std::ops::Range<usize>, u32)>,
    /// The bodies that a call has begun, where another version may ask for that.
    called: Vec<(usize, u32)>,
    /// The reads of events that had not run before.
    heard: Vec<(usize, u32)>,
    /// The sources in which nothing stood, for each read of one.
    asked: Vec<(usize, u32)>,
    sends: Vec<OfASend>,
    calls: Vec<Option<At>>,
    /// Of each body whose state it has.
    lies: Vec<Lies>,
    /// The elements whose state the cells hold.
    keyed: Vec<Keyed>,
    /// Of the cells in which lists lie the lengths of these.
    lengths: BTreeMap<At, Vec<usize>>,
    /// The readers of ports.
    reads: Vec<usize>,
    /// What those got as it was made that get something else than numbers.
    others: Vec<(usize, Option<Value>)>,
    /// The sources, each with what stood in it as it was made.
    sources: Vec<(usize, Option<Arc<Medium>>)>,
    /// In a tick of `main` the expressions, each with what it gives, and how many of the steps compute no more than that:
    /// the others say when something is needed.
    given: Vec<Given>,
    values: usize,
    /// Whether some of the steps are a loop.
    has_loops: bool,
    /// From which nodes the steps come.
    origins: OfSmall,
    /// Of what it reads anew, what no sample leaves itself.
    anew: Vec<(Feed, u32, Kind)>,
    /// The same of what hangs only on how long a tick is.
    of_the_length: Vec<(Feed, u32, Kind)>,
    /// Whether some of the other lies in cells.
    reads_other_cells: bool,
}

/// An expression of `main` that a tick computes ahead.
pub(super) struct Given {
    pub(super) node: usize,
    pub(super) made: Made,
    /// Where the row says whether something needs it, if that is not so in every tick.
    asked: Option<u32>,
}

impl Given {
    /// Whether every tick needs it.
    pub(super) fn is_needed(&self) -> bool {
        self.asked.is_none()
    }
}

/// What a node leaves for the next sample: where it lies, when, what it is, and where its parts stand.
type Leaves = (At, When, Wrote, Vec<(u32, Kind)>);

/// A step that writes down what is there from the next sample on.
type Update = Box<dyn Fn(&mut Writer)>;

/// Writes the small steps down.
struct Writer<'k> {
    list: List<'k>,
    behind: Vec<Small>,
    /// Which places of the row a sample leaves something in for the next one, and where it is copied to before.
    kept: BTreeMap<u32, Option<u32>>,
    /// Where what it reads anew lies.
    feeds: BTreeMap<Feed, u32>,
}

impl Writer<'_> {
    fn place(&mut self, value: u32) -> u32 {
        self.list.place(value)
    }

    /// A place that lasts from sample to sample.
    fn lasting(&mut self, value: u32) -> u32 {
        let place = self.place(value);
        self.kept.insert(place, None);
        place
    }

    fn each(&mut self, code: Code, from: [u32; 3]) -> u32 {
        self.list.each(code, from)
    }

    /// What lies at this place while the sample is computed, also once it leaves something there.
    fn as_it_was(&mut self, place: u32) -> u32 {
        match self.kept.get(&place) {
            None => place,
            Some(Some(copy)) => *copy,
            Some(None) => {
                let copy = self.each(Code::Copy, [place, 0, 0]);
                self.kept.insert(place, Some(copy));
                copy
            }
        }
    }

    fn when_as_it_was(&mut self, when: When) -> When {
        match when {
            When::Always => When::Always,
            When::If(place) => When::If(self.as_it_was(place)),
        }
    }

    fn behind(&mut self, code: Code, [a, b, c]: [u32; 3], to: u32) {
        let from = [a, b, c, 0, 0, 0];
        self.behind.push(Small { code, from, to });
    }

    /// Leaves this there where that is so.
    fn leaves(&mut self, when: When, from: u32, to: u32) {
        match when {
            When::Always => self.behind(Code::Copy, [from, 0, 0], to),
            When::If(of) => self.behind(Code::If, [of, from, to], to),
        }
    }

    /// The same for a 1.
    fn sets(&mut self, when: When, to: u32) {
        match when {
            When::Always => {
                let one = self.place(1);
                self.behind(Code::Copy, [one, 0, 0], to);
            }
            When::If(of) => self.behind(Code::Or, [to, of, 0], to),
        }
    }

    /// Both of them.
    fn both(&mut self, a: When, b: When) -> When {
        match (a, b) {
            (When::Always, other) | (other, When::Always) => other,
            (When::If(a), When::If(b)) => When::If(self.each(Code::And, [a, b, 0])),
        }
    }
}

/// The one number of a texel of this kind.
fn texel(data: &Data) -> Option<Scalar> {
    Some(match data {
        Data::Int(of) => Scalar::Int(*of.first()?),
        Data::Float(of) => Scalar::Float(*of.first()?),
        Data::Bool(of) => Scalar::Bool(*of.first()?),
        _ => return None,
    })
}

/// The numbers that a value of one lane is made of, in the order of its parts, and the lengths of the lists in it;
/// none where something else lies in it.
fn parts_of(data: &Data, out: &mut Vec<Scalar>, lengths: &mut Vec<usize>) -> bool {
    match data {
        Data::Record(_) => {
            let mut fields = data.fields().iter();
            fields.all(|field| parts_of(field, out, lengths))
        }
        Data::ShowTime(_) | Data::Duration(_) => {
            let words = words_of(data).into_iter().flat_map(|(_, words)| words);
            out.extend(words.map(Scalar::Int));
            true
        }
        Data::List(of) => {
            let (begin, length) = of.spans[0];
            lengths.push(length);
            let mut elements = begin..begin + length;
            elements.all(|k| parts_of(&of.of.pick(&[k]), out, lengths))
        }
        _ => match texel(data) {
            Some(value) => {
                out.push(value);
                true
            }
            None => false,
        },
    }
}

impl Way {
    fn of(of: OfASample, walk: &Walk<'_, '_, '_>) -> Result<Way, &'static str> {
        let OfASample {
            ready,
            after,
            calls,
            lies,
            fed,
        } = of;
        let mut list = List::default();
        let mut of_feeds: BTreeMap<Feed, u32> = BTreeMap::new();
        let mut feeds: Vec<(Feed, u32, Kind)> = Vec::new();
        let places = list.take(&ready.kernel, false, |list, step| {
            let value = match step {
                Step::Literal(value) => *value,
                Step::Outside(outside) => ready.values[*outside],
                Step::Mark => Scalar::Bool(true),
                Step::Texel(raster) => {
                    let value = texel(ready.rasters[*raster].texels()).ok_or(NO_KERNEL)?;
                    let kind = kind_of(value);
                    let Some(feed) = fed.feeds.get(raster) else {
                        return Ok(Some((list.place(bits_of(value)), kind, true)));
                    };
                    let place = of_feeds.entry(*feed).or_insert_with(|| {
                        let place = list.place(0);
                        feeds.push((*feed, place, kind));
                        place
                    });
                    return Ok(Some((*place, kind, false)));
                }
                _ => return Ok(None),
            };
            Ok(Some((list.place(bits_of(value)), kind_of(value), true)))
        })?;
        let values = list.each.len();
        let origins = OfSmall::of(&ready.origins, &places, list.row.len());
        let has_loops = !ready.kernel.loops().is_empty();
        let mut writer = Writer {
            list,
            behind: Vec::new(),
            kept: feeds.iter().map(|&(_, place, _)| (place, None)).collect(),
            feeds: of_feeds,
        };
        let marks = after.iter().map(|of| ready.kernel.gives().1[of.note].mark);
        let needed = needed(&ready, marks, &places, &mut writer)?;

        let number = writer.lasting(0);
        let mut way = Way {
            first: Vec::new(),
            steps: Vec::new(),
            places: Vec::new(),
            behind: Vec::new(),
            feeds,
            finite: Vec::new(),
            expects: Vec::new(),
            others_in: Vec::new(),
            number,
            cells: Vec::new(),
            branches: Vec::new(),
            pulses: Vec::new(),
            everies: Vec::new(),
            sinces: Vec::new(),
            resets: Vec::new(),
            called: Vec::new(),
            heard: Vec::new(),
            asked: Vec::new(),
            sends: Vec::new(),
            calls,
            lies,
            keyed: fed.keyed,
            lengths: fed.lengths,
            reads: Vec::new(),
            others: Vec::new(),
            sources: Vec::new(),
            given: Vec::new(),
            values,
            has_loops,
            origins,
            anew: Vec::new(),
            of_the_length: Vec::new(),
            reads_other_cells: false,
        };
        // Of each note how many of the steps that it gives are taken.
        let (_, notes) = ready.kernel.gives();
        let mut taken = vec![0; notes.len()];
        let mut what: Vec<Leaves> = Vec::new();
        for of in after {
            let note = &notes[of.note];
            let mut when = needed[&note.mark];
            let mut next = |count: usize| -> Vec<(u32, Kind)> {
                let from = taken[of.note];
                taken[of.note] += count;
                let steps = note.gives[from..from + count].iter();
                steps
                    .map(|&step| (places[step].0, places[step].1))
                    .collect()
            };
            if of.under {
                when = writer.both(when, When::If(next(1)[0].0));
            }
            let parts = match &of.what {
                Wrote::Cell(held, parts) => {
                    let parts = next(*parts);
                    if !way.has_the_lengths(of.at, held, &parts)? {
                        // After a sample that needs this mark the cell holds other elements.
                        way.expects.push((when, writer.place(0), 1));
                        way.others_in.push(of.at);
                        continue;
                    }
                    parts
                }
                Wrote::Sent(.., parts) | Wrote::Given(_, parts) => next(*parts),
                Wrote::Branch | Wrote::Every(..) => next(1),
                Wrote::Reset
                | Wrote::Pulse
                | Wrote::Called
                | Wrote::Heard(_)
                | Wrote::Asked(_)
                | Wrote::Since => Vec::new(),
                Wrote::Expects(now) => {
                    let parts = next(now.len()).into_iter().zip(now);
                    let parts = parts.map(|((place, _), now)| (when, place, bits_of(*now)));
                    way.expects.extend(parts);
                    continue;
                }
                Wrote::Cases(_) | Wrote::Elements(_) => return Err(NO_KERNEL),
            };
            if let Wrote::Given(held, _) = &of.what {
                let made = Made::of(held, &mut parts.into_iter()).ok_or(NO_KERNEL)?;
                let node = of.at.1;
                let asked = writer.feeds.get(&Feed::IsAsked(node)).copied();
                way.given.push(Given { node, made, asked });
                continue;
            }
            // A `send` reads the row before the sample leaves anything.
            let is_sent = matches!(of.what, Wrote::Sent(..));
            let floats = parts.iter().filter(|(_, kind)| *kind == Kind::Float);
            if is_sent || walk.is_guarded && matches!(of.what, Wrote::Cell(..)) {
                way.finite.extend(floats.map(|&(place, _)| (when, place)));
            }
            let (when, parts) = match is_sent {
                true => (when, parts),
                false => {
                    let when = writer.when_as_it_was(when);
                    let parts = parts.iter();
                    let parts = parts.map(|&(place, kind)| (writer.as_it_was(place), kind));
                    (when, parts.collect())
                }
            };
            what.push((of.at, when, of.what, parts));
        }
        way.lay_out(what, &mut writer, walk)?;
        way.stands_in_branches(walk.tree);
        go::<1>(&writer.list.once, writer.list.row.as_chunks_mut().0);
        way.first = writer.list.row;
        (way.steps, way.places) = AtATime::beside(writer.list.each, has_loops);
        way.behind = writer.behind;
        let cells: BTreeSet<At> = way.cells.iter().map(|of| of.at).collect();
        let branches: BTreeSet<At> = way.branches.iter().map(|of| of.at).collect();
        let sinces: BTreeSet<At> = way.sinces.iter().map(|of| of.at).collect();
        let is_anew = |(feed, ..): &&(Feed, u32, Kind)| match feed {
            Feed::Holds(at) | Feed::Part(at, _) => !cells.contains(at),
            Feed::Enters(at) => !branches.contains(at),
            Feed::GoesOn(at) => !sinces.contains(at),
            Feed::Beats(..) => false,
            _ => true,
        };
        let anew = way.feeds.iter().filter(is_anew).copied();
        (way.of_the_length, way.anew) = anew.partition(|(feed, ..)| feed.hangs_on_the_length());
        way.reads_other_cells = way.anew.iter().any(|(feed, ..)| {
            matches!(
                feed,
                Feed::Holds(_) | Feed::Part(..) | Feed::Enters(_) | Feed::GoesOn(_)
            )
        });
        Ok(way)
    }

    /// Whether this place lies in this body between these nodes, or in one that is called from there.
    fn lies_in(&self, (body, nodes): (usize, &std::ops::Range<usize>), mut at: At) -> bool {
        if at == OUTSIDE_ALL {
            return false;
        }
        loop {
            if at.0 == body && nodes.contains(&at.1) {
                return true;
            }
            match self.calls[at.0] {
                Some(call) => at = call,
                None => return false,
            }
        }
    }

    /// Whether a body is one of an element without state, or is called from there.
    fn is_stateless(&self, mut body: usize) -> bool {
        loop {
            if self.lies[body] == Lies::Stateless {
                return true;
            }
            match self.calls[body] {
                Some((around, _)) => body = around,
                None => return false,
            }
        }
    }

    /// Whether the lists in this value of a cell, which is made of these parts, are as long as those that the sample reads
    /// there, if it reads any.
    fn has_the_lengths(
        &mut self,
        at: At,
        held: &Held,
        parts: &[(u32, Kind)],
    ) -> Result<bool, &'static str> {
        let made = Made::of(held, &mut parts.iter().copied()).ok_or(NO_KERNEL)?;
        let mut lengths = Vec::new();
        made.lengths(&mut lengths);
        let read = self.lengths.entry(at).or_insert_with(|| lengths.clone());
        Ok(*read == lengths)
    }

    /// Finds the place of a feed, or makes one where no step reads it.
    fn fed(&mut self, feed: Feed, kind: Kind, writer: &mut Writer<'_>) -> u32 {
        match writer.feeds.get(&feed) {
            Some(&place) => place,
            None => {
                let place = writer.lasting(0);
                writer.feeds.insert(feed, place);
                self.feeds.push((feed, place, kind));
                place
            }
        }
    }

    /// What each sample leaves: first where state is taken away, then the rest.
    fn lay_out(
        &mut self,
        what: Vec<Leaves>,
        writer: &mut Writer<'_>,
        walk: &Walk<'_, '_, '_>,
    ) -> Result<(), &'static str> {
        let mut resets = Vec::new();
        let mut updates: Vec<Update> = Vec::new();
        let mut cells = BTreeSet::new();
        for (at, when, wrote, parts) in what {
            let is_no_state = matches!(
                wrote,
                Wrote::Sent(..) | Wrote::Heard(_) | Wrote::Asked(_) | Wrote::Reset
            );
            if at != OUTSIDE_ALL && !is_no_state && self.is_stateless(at.0) {
                return Err(NO_KERNEL);
            }
            match wrote {
                Wrote::Reset => {
                    let scoped = walk.scoped;
                    let nodes = match &scoped.roles[at.1] {
                        Role::ResetWhen { body, .. } => body[0]..scoped.ends[at.1],
                        _ => return Err(NO_KERNEL),
                    };
                    let fired = writer.lasting(0);
                    self.resets.push((at.0, nodes.clone(), fired));
                    resets.push((at.0, nodes, when, fired));
                }
                Wrote::Cell(held, _) => {
                    if !cells.insert(at) {
                        return Err(NO_KERNEL);
                    }
                    let holds = self.fed(Feed::Holds(at), Kind::Bool, writer);
                    let more = Feed::Part(at, parts.len())..=Feed::Part(at, usize::MAX);
                    let reads_more = writer.feeds.range(more).next().is_some();
                    if reads_more {
                        return Err(NO_KERNEL);
                    }
                    let mut lies = Vec::new();
                    for (k, &(from, kind)) in parts.iter().enumerate() {
                        let to = self.fed(Feed::Part(at, k), kind, writer);
                        lies.push((to, kind));
                        updates.push(Box::new(move |writer| writer.leaves(when, from, to)));
                    }
                    let (written, number) = (writer.lasting(0), self.number);
                    updates.push(Box::new(move |writer| {
                        writer.sets(when, holds);
                        writer.leaves(when, number, written);
                    }));
                    self.cells.push(OfACell {
                        at,
                        held: Made::of(&held, &mut lies.into_iter()).ok_or(NO_KERNEL)?,
                        holds,
                        written,
                    });
                }
                Wrote::Branch => {
                    let enters = self.fed(Feed::Enters(at), Kind::Bool, writer);
                    let [known, entered] = [0; 2].map(|of| writer.lasting(of));
                    let (taking, number) = (parts[0].0, self.number);
                    updates.push(Box::new(move |writer| {
                        let now = writer.place(0);
                        writer.behind(Code::And, [taking, enters, 0], now);
                        if let When::If(ran) = when {
                            writer.behind(Code::And, [now, ran, 0], now);
                        }
                        writer.behind(Code::If, [now, number, entered], entered);
                        let not = writer.place(0);
                        writer.behind(Code::Not, [taking, 0, 0], not);
                        writer.leaves(when, not, enters);
                        writer.sets(when, known);
                    }));
                    self.branches.push(OfABranch {
                        at,
                        enters,
                        known,
                        entered,
                    });
                }
                Wrote::Pulse => {
                    let all = Feed::Beats(at, 0, 0)..=Feed::Beats(at, u64::MAX, u64::MAX);
                    let read = writer.feeds.range(all).next();
                    let Some((&Feed::Beats(_, every, begins), &beats)) = read else {
                        return Err(NO_KERNEL);
                    };
                    let [phase, counted] = [0; 2].map(|of| writer.lasting(of));
                    let one = writer.place(1);
                    let all = u32::try_from(every).map_err(|_| NO_KERNEL)?;
                    let [all, first] = [all, begins as u32].map(|of| writer.place(of));
                    updates.push(Box::new(move |writer| {
                        let next = writer.place(0);
                        writer.behind(Code::AddInt, [phase, one, 0], next);
                        writer.behind(Code::ModuloInt, [next, all, 0], next);
                        writer.leaves(when, next, phase);
                        writer.behind(Code::AddInt, [counted, one, 0], next);
                        writer.leaves(when, next, counted);
                        writer.behind(Code::EqualBits, [phase, first, 0], beats);
                    }));
                    self.pulses.push(OfAPulse {
                        at,
                        every,
                        phase,
                        beats,
                        first: begins,
                        counted,
                    });
                }
                Wrote::Every(context, slower) => {
                    let slower = match slower {
                        None => None,
                        Some(Slower::Inside(at)) => Some(at),
                        Some(Slower::Outside(..)) => return Err(NO_KERNEL),
                    };
                    let [known, since, ran] = [0; 3].map(|of| writer.lasting(of));
                    let (due, number) = (parts[0].0, self.number);
                    updates.push(Box::new(move |writer| {
                        writer.sets(when, known);
                        let runs = writer.place(0);
                        writer.behind(Code::Copy, [due, 0, 0], runs);
                        if let When::If(of) = when {
                            writer.behind(Code::And, [due, of, 0], runs);
                        }
                        writer.behind(Code::If, [runs, number, ran], ran);
                    }));
                    self.everies.push(OfAnEvery {
                        at,
                        context,
                        slower,
                        around: Vec::new(),
                        hands_to_a_branch: false,
                        known,
                        since,
                        runs: (when, due),
                        ran,
                        inside: Vec::new(),
                    });
                }
                Wrote::Since => {
                    let goes_on = self.fed(Feed::GoesOn(at), Kind::Bool, writer);
                    let [counted, written] = [0; 2].map(|of| writer.lasting(of));
                    let one = writer.place(1);
                    let number = self.number;
                    updates.push(Box::new(move |writer| {
                        let next = writer.place(0);
                        writer.behind(Code::AddInt, [counted, one, 0], next);
                        writer.leaves(when, next, counted);
                        writer.leaves(when, number, written);
                    }));
                    self.sinces.push(OfASince {
                        at,
                        goes_on,
                        counted,
                        written,
                    });
                }
                Wrote::Called => {
                    let called = writer.lasting(0);
                    updates.push(Box::new(move |writer| writer.sets(when, called)));
                    self.called.push((at.0, called));
                }
                Wrote::Heard(read) => {
                    let heard = writer.lasting(0);
                    updates.push(Box::new(move |writer| writer.sets(when, heard)));
                    self.heard.push((read, heard));
                }
                Wrote::Asked(of) => {
                    let asked = writer.lasting(0);
                    updates.push(Box::new(move |writer| writer.sets(when, asked)));
                    self.asked.push((of, asked));
                }
                Wrote::Sent(goal, held, _) => {
                    let value = Made::of(&held, &mut parts.into_iter()).ok_or(NO_KERNEL)?;
                    self.sends.push(OfASend { goal, when, value });
                }
                Wrote::Cases(_) | Wrote::Elements(_) | Wrote::Expects(_) | Wrote::Given(..) => {
                    return Err(NO_KERNEL);
                }
            }
        }
        let [zero, one] = [0, 1].map(|of| writer.place(of));
        for (body, nodes, when, fired) in resets {
            let inside = (body, &nodes);
            writer.sets(when, fired);
            let mut all: Vec<(u32, u32)> = Vec::new();
            let cells = self.cells.iter().filter(|of| self.lies_in(inside, of.at));
            all.extend(cells.map(|of| (zero, of.holds)));
            for of in self
                .branches
                .iter()
                .filter(|of| self.lies_in(inside, of.at))
            {
                all.extend([(one, of.enters), (zero, of.known), (zero, of.entered)]);
            }
            for of in self.pulses.iter().filter(|of| self.lies_in(inside, of.at)) {
                all.extend([(zero, of.phase), (zero, of.counted)]);
            }
            for of in self.sinces.iter().filter(|of| self.lies_in(inside, of.at)) {
                all.extend([(zero, of.goes_on), (zero, of.written)]);
            }
            for &(body, called) in &self.called {
                if self.calls[body].is_some_and(|call| self.lies_in(inside, call)) {
                    all.push((zero, called));
                }
            }
            for of in &self.everies {
                if self.lies_in(inside, of.at) {
                    all.extend([(zero, of.known), (zero, of.since)]);
                }
                if self.lies_in(inside, of.context) {
                    all.push((zero, of.ran));
                }
            }
            for (from, to) in all {
                writer.leaves(when, from, to);
            }
        }
        for update in updates {
            update(writer);
        }
        self.lie_in_one_another()?;
        self.count(writer);
        Ok(())
    }

    /// Finds for each `every-when` those in whose bodies it stands.
    fn lie_in_one_another(&mut self) -> Result<(), &'static str> {
        let numbers = self.everies.iter().enumerate();
        let numbers: BTreeMap<At, usize> = numbers.map(|(k, of)| (of.at, k)).collect();
        for k in 0..self.everies.len() {
            let mut around = vec![k];
            while let Some(at) = self.everies[around[around.len() - 1]].slower {
                around.push(*numbers.get(&at).ok_or(NO_KERNEL)?);
            }
            around.reverse();
            self.everies[k].around = around;
        }
        Ok(())
    }

    /// Counts for each `every-when`, which is active then and due there, the samples since its last run: one more, or for one
    /// in the body of another as many as that has counted when it runs.
    fn count(&self, writer: &mut Writer<'_>) {
        let [zero, one] = [0, 1].map(|of| writer.place(of));
        let mut all: Vec<usize> = (0..self.everies.len()).collect();
        all.sort_by_key(|&k| self.everies[k].around.len());
        let mut next = vec![0; all.len()];
        for k in all {
            let OfAnEvery {
                around,
                since,
                runs: (when, due),
                ..
            } = &self.everies[k];
            let more = match around[..] {
                [.., slower, _] => next[slower],
                _ => one,
            };
            next[k] = writer.place(0);
            writer.behind(Code::AddInt, [*since, more, 0], next[k]);
            let left = writer.place(0);
            writer.behind(Code::If, [*due, zero, next[k]], left);
            writer.leaves(*when, left, *since);
        }
    }

    /// From here on ticks of another length count, and what each `every-when` has added up before lies elsewhere ([`Lasted`]).
    fn begins_to_count(&self, row: &mut [u32]) {
        for of in &self.everies {
            row[of.since as usize] = of.before();
        }
    }
}

/// When a sample needs these marks.
fn needed(
    ready: &Ready,
    marks: impl Iterator<Item = usize>,
    places: &[(u32, Kind, bool)],
    writer: &mut Writer<'_>,
) -> Result<BTreeMap<usize, When>, &'static str> {
    let mut in_a_round = vec![None; places.len()];
    for of in ready.kernel.loops() {
        in_a_round[of.begin + 1..=of.next].fill(Some(of.begin));
    }
    let always = ready.kernel.always_needed(&ready.values);
    let needs = ready.kernel.needs();
    let mut all: BTreeSet<usize> = BTreeSet::new();
    let mut todo: Vec<usize> = marks.collect();
    let asked = todo.clone();
    while let Some(step) = todo.pop() {
        if all.insert(step) && !always[step] {
            // What a round has needed no one knows once the loop has ended.
            let is_in_a_round = |need: &Need| in_a_round[need.by].is_some_and(|of| of != step);
            if needs[step].iter().any(is_in_a_round) {
                return Err(LOOPS);
            }
            todo.extend(needs[step].iter().map(|need| need.by));
        }
    }
    let mut when: BTreeMap<usize, When> = BTreeMap::new();
    for &step in all.iter().rev() {
        if always[step] {
            when.insert(step, When::Always);
            continue;
        }
        let mut so_far: Option<When> = None;
        for &Need { by, under } in &needs[step] {
            let of = match (when[&by], under) {
                (of, None) => of,
                (When::Always, Some((condition, true))) => When::If(places[condition].0),
                (When::Always, Some((condition, false))) => {
                    When::If(writer.each(Code::Not, [places[condition].0, 0, 0]))
                }
                (When::If(of), Some((condition, holds))) => {
                    let code = if holds { Code::And } else { Code::AndNot };
                    When::If(writer.each(code, [of, places[condition].0, 0]))
                }
            };
            so_far = Some(match (so_far, of) {
                (None, of) => of,
                (Some(When::Always), _) | (_, When::Always) => When::Always,
                (Some(When::If(a)), When::If(b)) => When::If(writer.each(Code::Or, [a, b, 0])),
            });
        }
        let of = so_far.unwrap_or_else(|| When::If(writer.place(0)));
        when.insert(step, of);
    }
    let asked = asked.into_iter().map(|mark| (mark, when[&mark]));
    Ok(asked.collect())
}

/// What the samples of a segment have sent.
#[derive(Default)]
pub(crate) struct Sent {
    /// All of it, in its order.
    pub(crate) all: Vec<(Goal, Effect)>,
    /// Up to where in it that of each sample goes.
    pub(crate) ends: Vec<usize>,
}

/// The way of an island, and when one is looked for again after there was none.
#[derive(Default)]
pub(crate) struct Ways {
    way: Option<Box<Way>>,
    /// Before this tick no kernel is made.
    from: u64,
    /// How often in a row there was none.
    failed: u32,
    /// What a tick computes ahead, in an island that is not in the clock of samples.
    pub(super) ahead: Ahead,
    /// How often in a row one ended after few samples, as the lists in it were others than when it was made.
    short: u32,
}

/// Computes the next ticks of an island in the clock of samples, at most so many, and says what they have sent;
/// none where the walk has to compute the next one.
pub(crate) fn block(
    (tree, scoped, typed): (&Tree<'_>, &Scoped, &Typed),
    (node, roots): (usize, &[usize]),
    cells: &mut Cells,
    turn: &mut Turn<'_>,
    ways: &mut Ways,
    most: u64,
) -> Result<Option<Sent>, &'static str> {
    let can_be = cells.ran()
        && turn.k > 0
        && most >= FEWEST
        && turn.since >= ways.from
        && cells.forced.is_empty()
        && cells.unread.is_empty()
        && typed.unfinished == Unfinished::default()
        && turn.clock.step == 1
        && SECOND % turn.clock.rate == 0;
    if !can_be {
        return Ok(None);
    }
    if let Some(costs) = turn.costs {
        costs.begins(&mut turn.by);
    }
    let mut walk = Walk::new(tree, scoped, typed, cells, turn);
    let sent = walk.block(node, roots, ways, most);
    walk.cells.frames = std::mem::take(&mut walk.frames).at_the_end();
    if let (Some(costs), Ok(Some(sent))) = (turn.costs, &sent) {
        let many = sent.ends.len() as i128;
        costs.ends(&turn.by, many * turn.clock.lasts(turn.k));
    }
    sent
}

impl Ways {
    /// The kernel has computed so many samples from this one on, and can compute none after them. The walk has to compute
    /// the next one. Where the kernel has not computed as many as the walk does while a kernel is made, the walk goes on
    /// for that long, and for twice as long each time that comes again.
    fn ends(&mut self, since: u64, many: u64) {
        let steps = self.way.take().map_or(0, |way| way.steps.len() as u64);
        let to_make_one = FEWEST + steps / STEPS_FOR_A_SAMPLE;
        self.from = since + many + 1;
        if many >= to_make_one {
            self.short = 0;
            return;
        }
        self.from += to_make_one << self.short;
        self.short = (self.short + 1).min(MOST_SHORT);
    }
}

impl Walk<'_, '_, '_> {
    fn block(
        &mut self,
        node: usize,
        roots: &[usize],
        ways: &mut Ways,
        most: u64,
    ) -> Result<Option<Sent>, &'static str> {
        let k = self.turn.k;
        let most = most.min((MOST_COUNTED - 1).into());
        // Up to the sample that reads something else.
        let end = |walk: &Self, way: &Way| {
            let reads = way.reads.iter().map(|&read| {
                let read = &walk.scoped.outside.reads[read];
                walk.turn.reads_the_same_until(walk.tree, walk.scoped, read)
            });
            let sources = way.sources.iter();
            let sources =
                sources.map(|&(of, _)| walk.turn.has_the_same_content_until(walk.scoped, of));
            reads.chain(sources).fold(k + most, u64::min)
        };
        let is_long = |end: u64| end >= k + FEWEST;
        // A new kernel, too, needs enough samples that read the same.
        if ways
            .way
            .as_ref()
            .is_some_and(|way| !is_long(end(self, way)))
        {
            return Ok(None);
        }
        let mut row = None;
        if let Some(way) = &ways.way
            && self.is_the_same_way(way)
        {
            row = self.row_of(way);
        }
        if row.is_none() {
            ways.way = match self.way(node, roots) {
                Ok(way) => Some(Box::new(way)),
                Err(NOT_NOW) => {
                    ways.ends(self.turn.since, 0);
                    return Ok(None);
                }
                Err(_) => None,
            };
            row = ways.way.as_ref().and_then(|way| self.row_of(way));
        }
        let (Some(way), Some(row)) = (&ways.way, row) else {
            ways.failed = (ways.failed + 1).min(MOST_BLOCKS);
            ways.from = self.turn.since + (self.turn.clock.block() << ways.failed);
            return Ok(None);
        };
        ways.failed = 0;
        let end = end(self, way);
        if !is_long(end) {
            return Ok(None);
        }
        // No gap lies before this sample, but one may among what an `every-when` has added up: which of those in its body take that
        // over the walk says.
        let lasted = self.cells.lasted(way, self.turn.lapse());
        let gaps = lasted.with_a_gap(way).map(|of| of.runs);
        let sounds = way.sounds(self);
        let heard = way.feeds.iter().filter_map(|&(feed, to, _)| match feed {
            Feed::Hears(read, side) => {
                let read = &self.scoped.outside.reads[read];
                let samples = self.turn.hears_from_now_on(self.scoped, read);
                (!samples.is_empty()).then_some((samples, side, to))
            }
            _ => None,
        });
        let anew = Anew {
            heard: heard.collect(),
            sounds,
            gaps: gaps.collect(),
            places: way.places(self),
            now: way.now(self),
        };
        let (costs, by) = (self.turn.costs, &self.turn.by);
        let (since, many) = (self.turn.since, (end - k) as usize);
        let mut row = row;
        let read = |step: &Small, row: &[[u32; 1]]| read_at(&anew.places, step, row);
        let (sent, is_over) = of_small(costs, by, way.costs(), read, &mut row, |row| {
            way.go(row, &anew, since, many)
        });
        let many = sent.ends.len() as u64;
        if many > 0 {
            self.bring_back(way, &row, many, &lasted);
        }
        if is_over {
            ways.ends(self.turn.since, many);
        }
        if many == 0 {
            return Ok(None);
        }
        #[cfg(test)]
        tests::AT_ONCE.set(tests::AT_ONCE.get() + sent.ends.len());
        Ok(Some(sent))
    }

    /// Makes the way of this island.
    fn way(&mut self, node: usize, roots: &[usize]) -> Result<Way, &'static str> {
        for _ in 0..MOST_TIMES {
            match self.kernel_of_a_sample(node, roots)? {
                Built::Kernel(of) => return self.way_of(*of),
                Built::Needs(tasks) => {
                    if tasks.iter().any(|task| !self.is_constant(task.at.1)) {
                        return Err(NO_KERNEL);
                    }
                    self.compute_these(tasks)?;
                }
            }
        }
        Err(NO_KERNEL)
    }

    /// The way that goes by this kernel.
    pub(super) fn way_of(&self, of: OfASample) -> Result<Way, &'static str> {
        let reads: Vec<usize> = of.fed.reads.iter().copied().collect();
        let others = of.fed.reads.difference(&of.fed.numbers);
        let others = others.map(|&read| Ok((read, self.reads_now(read)?)));
        let others = others.collect::<Result<_, &'static str>>()?;
        let sources = of.fed.sources.iter();
        let sources = sources.map(|&of| (of, self.turn.content(self.scoped, of)));
        let sources = sources.collect();
        let mut way = Way::of(of, self)?;
        (way.reads, way.others, way.sources) = (reads, others, sources);
        Ok(way)
    }

    /// Whether what stands here is made of literals alone.
    fn is_constant(&self, node: usize) -> bool {
        self.scoped.roles[node..self.scoped.ends[node]]
            .iter()
            .all(|role| {
                matches!(
                    role,
                    Role::Literal | Role::Constant(_) | Role::Named { .. } | Role::Other
                )
            })
    }

    /// What this tick reads there; none where that is the start value.
    pub(super) fn reads_now(&self, read: usize) -> Result<Option<Value>, &'static str> {
        let read = &self.scoped.outside.reads[read];
        let there = self.turn.read(self.tree, self.scoped, read, &[true])?;
        // It is compared in every tick: a picture or a long list is no part of a kernel, but for the walk.
        let is_of_few = |there: &Column| there.data.is_of_few(0, &mut MOST_ITEMS.clone());
        if !there.as_ref().is_none_or(is_of_few) {
            return Err(NO_KERNEL);
        }
        Ok(there.map(|there| there.value(0)))
    }

    /// Whether the ports give the same as when it was made, but for the numbers, and the sources, too.
    pub(super) fn is_the_same_way(&self, way: &Way) -> bool {
        let mut others = way.others.iter();
        let mut sources = way.sources.iter();
        others.all(|(read, was)| self.reads_now(*read).as_ref() == Ok(was))
            && sources.all(
                |(of, was)| match (self.turn.content(self.scoped, *of), was) {
                    (Some(now), Some(was)) => Arc::ptr_eq(&now, was),
                    (now, was) => now.is_none() && was.is_none(),
                },
            )
    }

    /// The numbers before the next sample; none where the cells hold something of another kind than when it was
    /// made, or other elements.
    pub(super) fn row_of(&self, way: &Way) -> Option<Row> {
        let places = self.cells.bodies_now(way);
        for of in way.keyed.iter().filter(|of| of.are_there) {
            let (body, node) = of.at;
            let around = places[body]?;
            let instance = around.instance;
            let instance = instance.and_then(|of| self.cells.called_at((of, node)));
            if !self.cells.has_these(instance, around.lane, &of.keys) {
                return None;
            }
        }
        let mut row = way.first.clone();
        self.reads_into(&mut row, way, &way.feeds, &places)?;
        for of in &way.pulses {
            let count = places[of.at.0].and_then(|body| {
                let counts = self.cells.counts.get(&(body.instance?, of.at.1))?;
                counts.get(body.lane)
            });
            let phase = count.unwrap_or(&0) % of.every;
            row[of.phase as usize] = phase as u32;
            row[of.beats as usize] = (phase == of.first).into();
        }
        way.begins_to_count(&mut row);
        Some(row)
    }

    /// Brings to the row behind a tick what the next one reads that this has not left there; whether that is as long.
    pub(super) fn goes_on_with(&self, row: &mut Row, way: &Way, is_as_long: bool) -> Option<()> {
        let places = match way.reads_other_cells {
            true => self.cells.bodies_now(way),
            false => Vec::new(),
        };
        if !is_as_long {
            self.reads_into(row, way, &way.of_the_length, &places)?;
        }
        self.reads_into(row, way, &way.anew, &places)
    }

    /// Reads these anew; none where one is of another kind than when the way was made.
    fn reads_into(
        &self,
        row: &mut Row,
        way: &Way,
        feeds: &[(Feed, u32, Kind)],
        places: &[Option<OfABody>],
    ) -> Option<()> {
        let place = |(body, node): At| {
            let of = places[body]?;
            Some(((of.instance?, node), of.lane))
        };
        // What the cell at this place holds, if it holds something.
        let held = |at: At| {
            let (at, lane) = place(at)?;
            let cell = self.cells.values.get(&at)?;
            (cell.active.get(lane) == Some(&true)).then_some((cell, lane))
        };
        // The numbers in it, and the lengths of the lists.
        let taken_apart = |cell: &Column, lane: usize| {
            let (mut parts, mut lengths) = (Vec::new(), Vec::new());
            let are_numbers = parts_of(&cell.data.pick(&[lane]), &mut parts, &mut lengths);
            are_numbers.then_some((parts, lengths))
        };
        let mut numbers: BTreeMap<At, Vec<Scalar>> = BTreeMap::new();
        let length = self.turn.lapse();
        for &(feed, to, kind) in feeds {
            row[to as usize] = match feed {
                Feed::Holds(at) => {
                    if place(at).is_some_and(|(at, _)| self.cells.partly.contains(&at)) {
                        return None;
                    }
                    held(at).is_some().into()
                }
                Feed::Part(at, part) => match held(at) {
                    None => 0,
                    Some((cell, lane)) => {
                        let parts = match numbers.entry(at) {
                            Entry::Occupied(parts) => parts.into_mut(),
                            Entry::Vacant(place) => {
                                let (parts, lengths) = taken_apart(cell, lane)?;
                                if way.lengths.get(&at).is_some_and(|was| *was != lengths) {
                                    return None;
                                }
                                place.insert(parts)
                            }
                        };
                        let value = *parts.get(part)?;
                        if kind_of(value) != kind {
                            return None;
                        }
                        bits_of(value)
                    }
                },
                Feed::Enters(at) => {
                    let bit = place(at).and_then(|(at, lane)| {
                        let bits = self.cells.branches.get(&at)?;
                        bits.get(lane)
                    });
                    bit.is_none_or(|bit| !bit.was).into()
                }
                // Of a microphone that does not hear all samples up to the end read the same.
                Feed::Port(read, part) | Feed::Hears(read, part) => {
                    let read = &self.scoped.outside.reads[read];
                    let there = self.turn.read(self.tree, self.scoped, read, &[true]);
                    let mut parts = Vec::new();
                    let there = there.ok()??;
                    let are_numbers = parts_of(&there.data, &mut parts, &mut Vec::new());
                    let value = *parts.get(part).filter(|_| are_numbers)?;
                    if kind_of(value) != kind {
                        return None;
                    }
                    bits_of(value)
                }
                Feed::GoesOn(at) => {
                    let since = place(at).and_then(|at| self.cells.since_an_event(at));
                    since.is_some().into()
                }
                Feed::OfTheTime(node) | Feed::OfTheLength(node) => {
                    let of = self
                        .column((TOP, node))
                        .filter(|of| of.active[..] == [true]);
                    let value = of.and_then(|of| texel(&of.data))?;
                    if kind_of(value) != kind {
                        return None;
                    }
                    bits_of(value)
                }
                Feed::Salts(site) => before_the_salts(site, self.turn.since)
                    .int()
                    .cast_unsigned(),
                // So the row says whether each number that may come to a cell is finite.
                Feed::IsAsked(_) => 1,
                Feed::Length(word) => (time::bounded(length.dt) >> (32 * word)) as u32,
                Feed::Seconds => time::in_seconds(length.dt).to_bits(),
                Feed::Covers(time) => covered(length.dt, f32::from_bits(time)).to_bits(),
                // These the pulses say, the sources and the number of the sample.
                Feed::Beats(..) | Feed::Plays(..) | Feed::Now(_) => 0,
                // One that is not there is over (FILE-16).
                Feed::IsOver(_) => 1,
            };
        }
        Some(())
    }

    /// Brings to the cells what so many samples have left.
    fn bring_back(&mut self, way: &Way, row: &[u32], many: u64, lasted: &Lasted) {
        let begins = (self.cells.ticks, lasted);
        let adds_up = !self.scoped.slower.is_empty();
        self.cells.take_over(way, row, begins, adds_up);
        self.tells_others(way, row);
        self.cells.ticks += many;
        // What stands was computed from what the cells held before.
        self.cells.stood.clear();
        self.cells.restless.clear();
    }

    /// What the samples or the tick of this row have read for the first time, and what they ask for.
    pub(super) fn tells_others(&mut self, way: &Way, row: &[u32]) {
        let holds = |place: u32| row[place as usize] != 0;
        for &(read, heard) in &way.heard {
            if holds(heard) {
                let read = &self.scoped.outside.reads[read];
                self.turn.has_run(self.scoped, read);
            }
        }
        for &(of, asked) in &way.asked {
            if holds(asked) {
                self.content_of(of);
            }
        }
    }
}

impl Cells {
    /// What an `audio` has counted in this lane since its last event, if there was one.
    fn since_an_event(&self, (at, lane): (Key, usize)) -> Option<i128> {
        let cell = self.values.get(&at)?;
        match &cell.data {
            Data::ShowTime(sums) if cell.active.get(lane) == Some(&true) => Some(sums[lane]),
            _ => None,
        }
    }

    /// Where the state of each body lies: its instance, if it has one by now, its lane there and how many that has;
    /// none for a body whose state the cells do not hold.
    fn bodies_now(&self, way: &Way) -> Vec<Option<OfABody>> {
        let mut places: Vec<Option<OfABody>> = Vec::with_capacity(way.calls.len());
        for (call, lies) in way.calls.iter().zip(&way.lies) {
            let place = match call {
                None => Some(OfABody {
                    instance: Some(TOP),
                    lane: 0,
                    many: 1,
                }),
                // Each body stands behind the one that calls it.
                Some((around, call)) => places[*around].and_then(|around| {
                    let instance = around.instance;
                    let instance = instance.and_then(|of| self.called_at((of, *call)));
                    let (lane, many) = match lies {
                        Lies::WithItsCall => (around.lane, around.many),
                        Lies::Element(key, rank) => {
                            let key = (key.clone(), *rank);
                            self.lane_of(instance?, around.lane, &key)?
                        }
                        Lies::Nowhere | Lies::Stateless => return None,
                    };
                    Some(OfABody {
                        instance,
                        lane,
                        many,
                    })
                }),
            };
            places.push(place);
        }
        places
    }

    /// What each `every-when` of the way has added up before a row of its own that begins now with ticks of this length.
    pub(super) fn lasted(&self, way: &Way, length: Lapse) -> Lasted {
        let mut so_far = Vec::new();
        if !self.sums.is_empty() {
            let places = self.bodies_now(way);
            let sum = |of: &OfAnEvery| {
                let body = places[of.at.0]?;
                let sums = self.sums.get(&(body.instance?, of.at.1))?;
                *sums.get(body.lane)?
            };
            so_far.extend(way.everies.iter().map(|of| sum(of).unwrap_or_default()));
        }
        Lasted::behind(so_far, way, length)
    }

    /// What the samples have left in this row that lasted so long, before the first of which there were so many ticks.
    /// Whether what a slower part adds up may be asked for.
    pub(super) fn take_over(
        &mut self,
        way: &Way,
        row: &[u32],
        (before, lasted): (u64, &Lasted),
        adds_up: bool,
    ) {
        let holds = |place: u32| row[place as usize] != 0;
        let number = |place: u32| u64::from(row[place as usize]);
        let mut known = BTreeMap::from([(0, TOP)]);
        let top = (TOP, 0);
        // The elements stay where they are.
        let places = self.bodies_now(way);
        let is_there = |(body, _): At| places[body].is_some();
        let mut place = |cells: &mut Self, (body, node): At| {
            let of = places[body].expect("only what the cells hold leaves something");
            let instance = cells.instance_of_a_body(top, body, &way.calls, &mut known);
            let mut lanes = vec![false; of.many];
            lanes[of.lane] = true;
            ((instance, node), lanes, of.lane)
        };
        for (body, nodes, fired) in &way.resets {
            if holds(*fired) && is_there((*body, 0)) {
                let ((instance, _), lanes, _) = place(self, (*body, 0));
                self.begin_anew(instance, nodes.clone(), &lanes);
            }
        }
        for &(body, called) in &way.called {
            if holds(called) {
                place(self, (body, 0));
            }
        }
        for of in way
            .cells
            .iter()
            .filter(|of| holds(of.written) && holds(of.holds))
        {
            let (at, lanes, _) = place(self, of.at);
            let tick = before + number(of.written);
            self.leaves_in_a_cell(at, &of.held.data(row), (&lanes, tick), true);
        }
        for of in way.branches.iter().filter(|of| holds(of.known)) {
            let (at, lanes, lane) = place(self, of.at);
            let bits = self.branches.entry(at).or_default();
            bits.resize(bits.len().max(lanes.len()), Branch::default());
            let bit = &mut bits[lane];
            (bit.was, bit.known) = (!holds(of.enters), true);
            if holds(of.entered) {
                bit.entered = before + number(of.entered);
            }
        }
        for of in way.pulses.iter().filter(|of| holds(of.counted)) {
            let (at, lanes, lane) = place(self, of.at);
            let counts = self.counts.entry(at).or_default();
            counts.resize(counts.len().max(lanes.len()), 0);
            counts[lane] += number(of.counted);
        }
        for of in way.sinces.iter().filter(|of| holds(of.written)) {
            let (at, lanes, lane) = place(self, of.at);
            let goes_on = holds(of.goes_on);
            // Only samples have one of these, and all of a row are equally long.
            let sum = match self.since_an_event((at, lane)) {
                Some(before) if goes_on => before + lasted.length.times(number(of.counted)).whole,
                _ => 0,
            };
            let tick = before + number(of.written);
            self.leaves_in_a_cell(at, &Data::ShowTime(vec![sum]), (&lanes, tick), goes_on);
        }
        let adds_up = adds_up || self.keeps;
        let everies = way.everies.iter().zip(lasted.added_up(way, row));
        for (of, added_up) in everies.filter(|(of, _)| holds(of.known)) {
            let (at, lanes, lane) = place(self, of.at);
            let context: Key = match of.context {
                OUTSIDE_ALL => OUTERMOST,
                context => place(self, context).0,
            };
            let seen = self.seen.entry((context, at)).or_default();
            seen.resize(seen.len().max(lanes.len()), None);
            if holds(of.ran) {
                seen[lane] = Some(before + number(of.ran));
            }
            if adds_up {
                let sums = self.sums.entry(at).or_default();
                sums.resize(sums.len().max(lanes.len()), None);
                sums[lane] = Some(added_up);
            }
        }
    }

    /// Leaves this value of one lane in the cell at this place in the one of these lanes that is on, where it holds
    /// something from then on or not; the others hold on to what they have.
    fn leaves_in_a_cell(
        &mut self,
        at: Key,
        value: &Data,
        (lanes, tick): (&[bool], u64),
        holds: bool,
    ) {
        if self.keeps {
            self.computes(at, lanes, tick);
        }
        let value = Column::new(value.pick(&vec![0; lanes.len()]), lanes.to_vec());
        let cell = match self.values.entry(at) {
            Entry::Vacant(entry) => entry.insert(Arc::new(value)),
            Entry::Occupied(entry) => {
                let cell = entry.into_mut();
                Column::keep_in(cell, Arc::new(value));
                cell
            }
        };
        if !holds {
            off(Arc::make_mut(cell).lanes_mut(), lanes);
        }
    }

    /// Lets these cells of the top level hold what the row has for them.
    pub(super) fn shows(&mut self, way: &Way, row: &[u32], these: &[usize], tick: u64) {
        for of in these.iter().map(|&k| &way.cells[k]) {
            let at = (TOP, of.at.1);
            if row[of.holds as usize] != 0 {
                self.leaves_in_a_cell(at, &of.held.data(row), (&[true], tick), true);
            } else if let Some(cell) = self.values.get_mut(&at) {
                off(Arc::make_mut(cell).lanes_mut(), &[true]);
            }
        }
    }
}

impl Way {
    /// Computes the steps; not all of them, if its loops do not end soon.
    fn goes_through(&self, places: &[Sampled<'_>], row: &mut Row) -> bool {
        if self.has_loops {
            let mut left = MOST_IN_LOOPS;
            let read = |step: &Small, row: &[[u32; 1]]| read_at(places, step, row);
            return alone::run(&self.steps, row, &mut left, read);
        }
        let mut from = 0;
        for place in places {
            let before = place.of.before;
            go::<1>(&self.steps[from..before], row.as_chunks_mut().0);
            place.reads(row);
            from = before;
        }
        go::<1>(&self.steps[from..], row.as_chunks_mut().0);
        true
    }

    /// The steps, and whose they are, for whoever measures what they cost.
    pub(super) fn costs(&self) -> (&[Small], &OfSmall, bool) {
        (&self.steps, &self.origins, self.has_loops)
    }

    /// What a tick of `main` computes ahead: whether all numbers in it are finite that have to be.
    pub(super) fn begins(&self, row: &mut Row) -> bool {
        row[self.number as usize] += 1;
        if !self.goes_through(&[], row) {
            return false;
        }
        let is_finite = |&(when, place): &(When, u32)| {
            let is_so = match when {
                When::Always => true,
                When::If(place) => row[place as usize] != 0,
            };
            f32::from_bits(row[place as usize]).is_finite() || !is_so
        };
        self.finite.iter().all(is_finite)
    }

    /// What it leaves for the next tick, once the walk has asked for all that it needs: these of what it gives.
    pub(super) fn ends(&self, row: &mut Row, asked: &[bool]) {
        let mut is_less = false;
        for (of, &is_asked) in self.given.iter().zip(asked) {
            if let Some(place) = of.asked.filter(|_| !is_asked) {
                row[place as usize] = 0;
                is_less = true;
            }
        }
        if is_less {
            go::<1>(&self.steps[self.values..], row.as_chunks_mut().0);
        }
        go::<1>(&self.behind, row.as_chunks_mut().0);
    }

    /// How many ticks this row has seen.
    pub(super) fn many(&self, row: &Row) -> u32 {
        row[self.number as usize]
    }

    /// Of its cells on the top level those of these names.
    pub(super) fn cells_of(&self, names: &BTreeSet<usize>) -> Vec<usize> {
        let cells = self.cells.iter().enumerate();
        let cells = cells.filter(|(_, of)| of.at.0 == 0 && names.contains(&of.at.1));
        cells.map(|(k, _)| k).collect()
    }

    /// What it reads that the walk computes for it, in a tick that is as long as the one before or not.
    pub(super) fn of_the_time(&self, is_as_long: bool) -> impl Iterator<Item = usize> {
        self.feeds.iter().filter_map(move |&(feed, ..)| match feed {
            Feed::OfTheTime(node) => Some(node),
            Feed::OfTheLength(node) if !is_as_long => Some(node),
            _ => None,
        })
    }

    /// Notes for each `every-when` the branches around it, also around the calls of the bodies in which it stands, up to the
    /// one in whose body it stands.
    fn stands_in_branches(&mut self, tree: &Tree<'_>) {
        let branches = self.branches.iter().enumerate();
        let branches: BTreeMap<At, usize> = branches.map(|(k, of)| (of.at, k)).collect();
        for of in &mut self.everies {
            let mut at = Some(of.at);
            'bodies: while let Some((body, node)) = at {
                for node in std::iter::successors(Some(node), |&node| tree.around(node)) {
                    if of.slower == Some((body, node)) {
                        break 'bodies;
                    }
                    of.inside.extend(branches.get(&(body, node)));
                }
                at = self.calls[body];
            }
        }
        let behind_a_branch = self.everies.iter().filter(|of| !of.inside.is_empty());
        let around = behind_a_branch.flat_map(|of| &of.around[..of.around.len() - 1]);
        for of in around.copied().collect::<BTreeSet<usize>>() {
            self.everies[of].hands_to_a_branch = true;
        }
    }

    /// Where the expressions of the top level or its names stand that bring lists of another length to a cell than it
    /// reads there: such a tick only the walk can compute.
    pub(super) fn others_in(&self) -> Vec<usize> {
        let of_the_top = |&at: &At| {
            let mut at = at;
            while let Some(call) = self.calls[at.0] {
                at = call;
            }
            at.1
        };
        self.others_in.iter().map(of_the_top).collect()
    }

    /// The expressions whose values it gives.
    pub(super) fn given(&self) -> &[Given] {
        &self.given
    }

    /// How many steps it has.
    pub(super) fn many_steps(&self) -> u64 {
        self.steps.len() as u64
    }

    /// Whether it computes and leaves nothing.
    pub(super) fn is_empty(&self) -> bool {
        self.steps.is_empty() && self.behind.is_empty()
    }

    /// What the next samples read of the sources that are there; of one that is not, what is in the row by now stays.
    fn sounds(&self, walk: &Walk<'_, '_, '_>) -> Vec<Sound<'_>> {
        let clock = walk.turn.clock;
        let places = walk.cells.bodies_now(self);
        let place = |feed: Feed| {
            let mut feeds = self.feeds.iter();
            feeds.find_map(|&(of, place, _)| (of == feed).then_some(place))
        };
        let mut sounds = Vec::new();
        let mut done: Vec<Plays> = Vec::new();
        for &(feed, to, _) in &self.feeds {
            let (of, on, to) = match feed {
                Feed::IsOver(of) => (of, None, To::IsOver(to)),
                Feed::Plays(plays, _) if !done.contains(&plays) => {
                    done.push(plays);
                    let sides = [0, 1].map(|side| place(Feed::Plays(plays, side)));
                    (plays.of, plays.on, To::Sides(sides))
                }
                _ => continue,
            };
            let content = self.sources.iter().find(|(source, _)| *source == of);
            let content = content.and_then(|(_, content)| content.as_ref());
            let (Some(content), Ok(rate)) = (content, u32::try_from(clock.rate)) else {
                continue;
            };
            let since = self.sinces.iter().find(|of| Some(of.at) == on);
            let begins = match on {
                None => clock.time(walk.turn.k),
                Some((body, node)) => {
                    let since = places[body].and_then(|of| {
                        let at = (of.instance?, node);
                        walk.cells.since_an_event((at, of.lane))
                    });
                    since.unwrap_or_default()
                }
            };
            sounds.push(Sound {
                content,
                loops: walk.loops(of),
                rate,
                begins,
                counts: since.map(|of| [of.goes_on, of.counted]),
                length: clock.time(1),
                to,
            });
        }
        sounds
    }

    /// The sources that are there of those which it reads at a time that it computes, with what stands in them.
    fn places(&self, walk: &Walk<'_, '_, '_>) -> Vec<Sampled<'_>> {
        let Ok(rate) = u32::try_from(walk.turn.clock.rate) else {
            return Vec::new();
        };
        let places = self.places.iter().filter_map(|of| {
            let mut sources = self.sources.iter();
            let (_, content) = sources.find(|(source, _)| *source == of.source)?;
            Some(Sampled {
                of,
                content: content.as_ref()?,
                loops: walk.loops(of.source),
                rate,
            })
        });
        places.collect()
    }

    fn now(&self, walk: &Walk<'_, '_, '_>) -> Now {
        let words = self.feeds.iter().filter_map(|&(feed, to, _)| match feed {
            Feed::Now(word) => Some((word, to)),
            _ => None,
        });
        let clock = walk.turn.clock;
        Now {
            first: clock.time(walk.turn.k),
            length: clock.time(1),
            words: words.collect(),
        }
    }

    /// Computes at most so many samples from this row on, up to one that brings a number or a gap which the walk has to look
    /// at, or in which a list is another one than when this was made. The row is then as behind them. What they have sent, and
    /// whether no kernel but a new one can go on. The first one is of this number since the start of the island.
    fn go(&self, row: &mut Row, anew: &Anew<'_>, since: u64, many: usize) -> (Sent, bool) {
        let mut sent = Sent::default();
        let mut is_over = false;
        let salts = self.feeds.iter().filter_map(|&(feed, to, _)| match feed {
            Feed::Salts(site) => Some((site, to)),
            _ => None,
        });
        let salts: Vec<(u32, u32)> = salts.collect();
        for t in 0..many {
            row[self.number as usize] = t as u32 + 1;
            for &(site, to) in &salts {
                let hash = before_the_salts(site, since + t as u64);
                row[to as usize] = hash.int().cast_unsigned();
            }
            for &(samples, side, to) in &anew.heard {
                row[to as usize] = samples[t][side].to_bits();
            }
            for of in &anew.sounds {
                of.feeds(t, row);
            }
            anew.now.feeds(t, row);
            if !self.goes_through(&anew.places, row) {
                break;
            }
            let is_so = |when: When| match when {
                When::Always => true,
                When::If(place) => row[place as usize] != 0,
            };
            let is_finite = |&(when, place): &(When, u32)| {
                f32::from_bits(row[place as usize]).is_finite() || !is_so(when)
            };
            let is_other =
                |&(when, place, was): &(When, u32, u32)| row[place as usize] != was && is_so(when);
            let runs = |&(when, due): &(When, u32)| row[due as usize] != 0 && is_so(when);
            is_over = self.expects.iter().any(is_other);
            if is_over || !self.finite.iter().all(is_finite) || anew.gaps.iter().any(runs) {
                break;
            }
            for of in self.sends.iter().filter(|of| is_so(of.when)) {
                let effect = Effect {
                    target: String::new(),
                    value: of.value.value(row),
                    is_shown: false,
                    fit: Fit::default(),
                    is_sent_out: false,
                };
                sent.all.push((of.goal, effect));
            }
            sent.ends.push(sent.all.len());
            go::<1>(&self.behind, row.as_chunks_mut().0);
        }
        (sent, is_over)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use fugator::kernel::Blocks;
    use fugator::{Outcome, Program, Recording, run_in_blocks};

    thread_local! {
        /// How many samples a kernel has computed on this thread.
        pub(super) static AT_ONCE: Cell<usize> = const { Cell::new(0) };
    }

    /// How many samples of this program kernels compute in so many ticks of `main`.
    fn at_once(text: &str, ticks: usize) -> usize {
        AT_ONCE.set(0);
        let recording = Recording::of_block(text, ticks);
        let outcome = run_in_blocks(&Program::new(text), &recording, Blocks::default());
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{text}: {outcome:?}"
        );
        AT_ONCE.get()
    }

    /// The walk computes only the few samples in which elements come, go or change places (EACH-12, EACH-13).
    #[test]
    fn elements_with_state_are_computed_at_once() {
        let ticks = 16;
        let count = "(let [c (+ (prev c 0.0) 0.1)] c)";
        for (list, key) in [
            ("[1 2 3]", ""),
            ("[1 2 3]", ":key k"),
            ("(range 64)", ""),
            ("(range (mod (/ n 3000) 3) :max 3)", ""),
            ("(if (= (mod (/ n 3000) 2) 0) [1 2 3] [3 4 1])", ":key k"),
            ("(filter [1 2 3] (fn [k] (> (mod n 3000) k)))", ""),
        ] {
            let text = |number: &str| {
                format!(
                    "(AudioOut boxen)\n(defisland klang :tick 48000 :block 256
                       (let [n (+ (prev n 0) 1)]
                         (output boxen (* 0.01 (sum (for-each [k {list} {key}] {count}))))))\n{number}"
                )
            };
            let steady = at_once(&text("1.0"), ticks);
            assert!(steady > ticks * 700, "{list}: {steady}");
            let swapped = format!("{}\n;; === swap 6\n{}", text("1.0"), text("2.0"));
            let with = at_once(&swapped, ticks);
            assert!(with + 3 * 256 > steady, "{list}: {with} of {steady}");
        }
    }

    /// A sample may need far more steps than one kernel on a device has.
    #[test]
    fn many_voices_are_computed_at_once() {
        let voices = (0..120).map(|k| format!(" (voice {}.0)", 100 + k));
        let voices: String = voices.collect();
        let text = format!(
            "(AudioOut boxen)
             (defop saw [(hz Float)] -> Float
               (let [phase (fract (+ (prev phase 0.0) (/ hz 48000.0)))] (- (* 2.0 phase) 1.0)))
             (defop low [(x Float) (k Float)] -> Float (let [y (+ (prev y 0.0) (* k (- x (prev y 0.0))))] y))
             (defop voice [(hz Float)] -> Float (low (low (+ (saw hz) (saw (* hz 1.01))) 0.1) 0.1))
             (defisland klang :tick 48000 :block 256 (output boxen (* 0.01 (+{voices}))))
             1.0"
        );
        let ticks = 4;
        let many = at_once(&text, ticks);
        assert!(many > ticks * 700, "{many}");
    }

    /// EVERY-07: what an `every-when` in the body of another one adds up keeps no sample from that, whoever asks for it later.
    #[test]
    fn every_whens_in_one_another_are_computed_at_once() {
        let ticks = 16;
        let two = |body: &str| {
            format!("(every-when (= (mod n 2) 0) (every-when (= (mod n 6) 0) {body}))")
        };
        for (defops, gives) in [
            (String::new(), two("(sin (* 0.1 (float n)))")),
            (
                format!(
                    "(defop blip [(n Int) (f Float)] -> Float {})",
                    two("(* f (float n))")
                ),
                "(sum (for-each [k (range 4)] (blip n (* 0.01 (float k)))))".to_string(),
            ),
        ] {
            let text = format!(
                "(AudioOut boxen)\n{defops}\n(defisland klang :tick 48000 :block 256
                   (let [n (+ (prev n 0) 1)] (output boxen {gives})))\n1.0"
            );
            let steady = at_once(&text, ticks);
            assert!(steady > ticks * 700, "{gives}: {steady}");
        }
    }

    /// LAG-15: nor does a gap while the outer one does not run, also where it hangs on a branch whether the inner one sees it.
    #[test]
    fn every_whens_behind_a_gap_are_computed_at_once() {
        let ticks = 16;
        for inner in [
            "(every-when (= (mod n 6) 0) n)",
            "(if (> (mod n 7) 2) (every-when (= (mod n 6) 0) n) 1)",
        ] {
            // Behind the gap it runs once more.
            for every in [9_000, 1_000_000] {
                let text = format!(
                    "(AudioOut boxen)\n(defisland klang :tick 48000 :block 256
                       (let [n (+ (prev n 0) 1)]
                         (output boxen (sin (float (every-when (= (mod n {every}) 1) {inner}))))))
                     1.0\n;; @ 5 klang :stands 0.01"
                );
                let steady = at_once(&text, ticks);
                assert!(steady > ticks * 700, "{inner}: {steady}");
            }
        }
    }

    /// TIME-02: a sample computes with times, and reads a file at one that it computes (FILE-07).
    #[test]
    fn times_are_computed_at_once() {
        let ticks = 16;
        let grain = "(let [t (+ (prev t (seconds (* 0.1 (float k)))) tick-dt)] (audio a t))";
        for gives in [
            "(cycle now (seconds 0.01))",
            "(let [t (+ (prev t (seconds 0.0)) tick-dt)] (seconds t))",
            "(let [s (every-when (pulse-every 700) now)] (seconds (- now s)))",
            "(audio a (seconds (* 0.001 n)))",
            "(let [t (reset-when (> n 9000.0) (- (prev t (seconds 1)) tick-dt))] (audio a t))",
            "(if (ended? a (seconds (* 0.001 n))) (silence) (audio a))",
            &format!("(fold (silence) (for-each [k (range 9)] {grain}) (fn [p q] (+ p q)))"),
        ] {
            let text = format!(
                "(Sound a :file \"a.wav\")\n(AudioOut boxen)\n(defisland klang :tick 48000 :block 256
                   (let [n (+ (prev n 0.0) 1.0)] (output boxen {gives})))\n1.0"
            );
            let steady = at_once(&text, ticks);
            assert!(steady > ticks * 700, "{gives}: {steady}");
        }
    }

    /// ISLAND-33: what was sent before a swap arrives by the times of the version before. Once it has, the samples are
    /// computed at once again, whatever still lies there of it.
    #[test]
    fn after_a_swap_the_samples_are_computed_at_once_again() {
        let slow = "(defisland slow :tick 30 :out [(w Float :init 0.5)]
                      (let [c (+ (prev c 0.0) 0.37)] (send (fract c) -> w)))";
        let (ticks, swap) = (16, 6);
        for (sender, reads, main) in [
            ("", "0.5", "K"),
            (
                "(Control g :default 0.5 :range [0 1])",
                "(port show g)",
                "K",
            ),
            (slow, "(port slow w)", "K"),
            // `main` has sent a value once, long before the swap.
            (
                "",
                "(port main tap :init 0.0)",
                "(let [q (+ (prev q 0) 1)] (do (when (= q 2) (send 1.0 -> tap)) K))",
            ),
            (
                "",
                "(float (count (port main tap :read :all)))",
                "(let [q (+ (prev q 0) 1)] (do (when (= (mod q 4) 1) (send 1.0 -> tap)) K))",
            ),
        ] {
            let version = |number: &str| {
                let main = main.replace('K', number);
                format!(
                    "(AudioOut boxen)\n{sender}\n(defisland klang :tick 48000 :block 256
                       (output boxen (let [y (+ (* 0.9 (prev y 0.0)) (* 0.1 {reads}))] y)))\n{main}"
                )
            };
            let (first, then) = (version("1.0"), version("2.0"));
            let without = at_once(&first, ticks);
            assert!(without > ticks * 700, "{first}: {without}");
            let with = at_once(&format!("{first}\n;; === swap {swap}\n{then}"), ticks);
            // Up to the end of its block the walk computes what a message from before the swap comes into.
            assert!(with + 3 * 256 > without, "{then}: {with} of {without}");
        }
    }
}
