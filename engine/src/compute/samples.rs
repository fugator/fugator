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
use std::rc::Rc;
use std::sync::Arc;

use super::blocks::floor;
use super::cells::{Branch, Cells, ElementKey, Key, off};
use super::effect::Place;
use super::held::{Held, What};
use super::identity::before_the_salts;
use super::instances::TOP;
use super::kernel::{At, Body, Builder, MOST_IN_A_SAMPLE, NO_KERNEL, Ready};
use super::medium::{Reads, duration, time_of};
use super::outside::Type;
use super::pooled::{After, Elements, OUTSIDE_ALL, State, Wrote};
use super::renew::OUTERMOST;
use super::unrolled::{Keyed, MOST_ITEMS, list_of_these};
use super::{Task, Walk};
use crate::check::{Typed, Unfinished};
use crate::column::{Column, Data, Names, named_as};
use crate::effect::Goal;
use crate::exact;
use crate::half::half;
use crate::identity::{Hash, bits, word_of};
use crate::island::SECOND;
use crate::kernel::{Kind, Need, Scalar, Step};
use crate::library::{Generic, Head, Vector};
use crate::medium::{Look, Medium};
use crate::noise::noise;
use crate::op::Op;
use crate::port::Turn;
use crate::read::Tree;
use crate::scope::{Role, Scoped};
use crate::time::Moment;
use crate::{Effect, Value, arithmetic};

/// For fewer samples no kernel is made or taken up.
const FEWEST: u64 = 16;

/// How often the making of a kernel begins again at most, since it needs what is not computed yet.
const MOST_TIMES: usize = 8;

/// An island whose kernel could not be made waits for twice as many blocks each time, at most for two to the power of
/// this.
const MOST_BLOCKS: u32 = 6;

/// Why there is no kernel for the next sample, though there may be one for that after it.
pub(super) const NOT_NOW: &str = "no kernel for this sample";

/// Where kernels end after few samples again and again, the walk computes at most as many samples before the next one as
/// that takes to make, times two to the power of this.
const MOST_SHORT: u32 = 4;

/// To make a kernel takes as long as the walk needs for about one sample for so many small steps.
const STEPS_FOR_A_SAMPLE: u64 = 16;

/// What a sample reads anew.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Feed {
    /// Whether the cell at this place holds a value.
    Holds(At),
    /// The part of this number of what it holds.
    Part(At, usize),
    /// The part of this number of what this reader of a port gets, which is the same for all samples up to the next message.
    Port(usize, usize),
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
}

/// The source of an `audio`, by its number, and the `audio` itself where the time counts from an event on (FILE-17), else
/// from the start of the show.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Plays {
    of: usize,
    on: Option<At>,
}

/// What the builder notes while it makes the kernel of a sample.
#[derive(Default)]
pub(super) struct Fed {
    /// Of the rasters from outside, each of one texel, those that stand for something of the sample.
    feeds: BTreeMap<usize, Feed>,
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
                    row.push(number_of(value));
                    kind_of(value)
                }
                (None, Step::With(value, _)) => {
                    row.push(row[*value]);
                    kinds[*value]
                }
                (None, step) => {
                    let ([a, b, c], code, kind, seed) = small(step, &of)?;
                    row.push(seed.map_or(0, |seed| row[seed as usize]));
                    let to = k as u32;
                    go(&[Small { code, a, b, c, to }], &mut row);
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

    /// The kernel can compute a sample that needs this mark where these steps give this.
    pub(super) fn expects(&mut self, mark: usize, steps: Vec<usize>, now: Vec<Scalar>) {
        let fed = self.fed.as_mut().expect("it is one of a sample");
        fed.expects.push((mark, steps, now));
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

    fn has_a_list(&mut self, at: At, length: usize) -> Result<(), &'static str> {
        if length > MOST_ITEMS {
            return Err(NO_KERNEL);
        }
        let fed = self.fed.as_mut().expect("it is one of a sample");
        fed.lengths.entry(at).or_default().push(length);
        Ok(())
    }

    /// What the sample reads of this, which it gives a value of now.
    fn fed_by(&mut self, feed: Feed, now: Data) -> Result<usize, &'static str> {
        let fed = self.fed.as_ref().expect("it is one of a sample");
        let there = fed.feeds.iter().find(|(_, of)| **of == feed);
        let raster = match there {
            Some((&raster, _)) => raster,
            None => self.row(now)?,
        };
        let fed = self.fed.as_mut().expect("it is one of a sample");
        fed.feeds.insert(raster, feed);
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
        let cells = &self.walk.cells;
        let cell = state
            .instance
            .and_then(|of| cells.values.get(&(of, node)))
            .filter(|cell| cell.active.get(state.lane) == Some(&true));
        let instance = state.instance.unwrap_or_default();
        if cell.is_some_and(|cell| self.walk.waits_for_parts((instance, node), &cell.data)) {
            return Err(NO_KERNEL);
        }
        let holds = Data::Bool(vec![cell.is_some()].into());
        let now = cell.map(|cell| cell.data.pick(&[state.lane]));
        let round = std::mem::take(&mut self.round);
        let held = self.fed_by(Feed::Holds(at), holds)?;
        let held = self.unless_reset(at, held, false)?;
        let value = self.in_a_cell(at, (now.as_ref(), like), &mut 0)?;
        self.round = round;
        Ok((held, value))
    }

    /// Whether a swap does not know yet that this read of events runs.
    pub(super) fn is_the_first_run(&self, read: usize) -> bool {
        let read = &self.walk.scoped.outside.reads[read];
        !self.walk.turn.is_known_to_run(self.walk.scoped, read)
    }

    /// Whether a sample that reads this source asks someone to open its file ([`Walk::content_of`]).
    pub(super) fn asks_for(&self, of: usize) -> bool {
        self.walk.turn.content(self.walk.scoped, of).is_none()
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
        let shape = self.shape_of(there, Type::Unknown)?;
        let of = &self.walk.scoped.outside.reads[read];
        let is_heard = self.walk.turn.is_heard(self.walk.scoped, of);
        let mut part = 0;
        let held = self.read_by(&shape, &mut |builder, raster| {
            let fed = builder.fed.as_mut().expect("it is one of a sample");
            let feed = match is_heard {
                true => Feed::Hears(read, part),
                false => Feed::Port(read, part),
            };
            fed.feeds.insert(raster, feed);
            part += 1;
            builder.push(Step::Texel(raster))
        });
        self.round = round;
        let fed = self.fed.as_mut().expect("it is one of a sample");
        fed.numbers.insert(read);
        held.map(Some)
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
    /// since the last event; one that the program computes has no kernel.
    pub(super) fn looked_at_in_a_sample(
        &mut self,
        at: At,
        reads: Reads<'_>,
    ) -> Result<Held, &'static str> {
        let (body, _) = at;
        let of = reads.of.expect("the checker saw the source");
        let content = self.walk.turn.content(self.walk.scoped, of);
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
                            matches!(&**data, Data::Events(of) if of[0].values.is_empty())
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
            Look::Ended => {
                let loops = self.walk.loops(of);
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
        let is_one = |body: &[usize]| body.len() == 1;
        let can = match &scoped.roles[node] {
            Role::Read(read) | Role::Fired(read) => {
                let of = &scoped.outside.reads[*read];
                let output = of.output.ok_or(NO_KERNEL)?;
                let of = &scoped.outside.outputs[output];
                let fed = self.fed.as_mut().expect("it is one of a sample");
                fed.reads.insert(*read);
                of.owner != self.walk.turn.owner
            }
            Role::Moment(of) => !matches!(of, Moment::Now | Moment::WallClock),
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
        self.walk.turn.carries(goal)?;
        let held = self.given((body, value));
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
struct OfASample {
    ready: Ready,
    after: Vec<After>,
    calls: Vec<Option<At>>,
    lies: Vec<Lies>,
    fed: Fed,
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
            let calls = builder.bodies.iter();
            let calls = calls.map(|body| body.state.and_then(|state| state.call));
            let calls: Vec<Option<At>> = calls.collect();
            for (mark, steps, now) in std::mem::take(&mut fed.expects) {
                notes.add(mark, OUTSIDE_ALL, None, steps, Wrote::Expects(now));
            }
            let lies = (0..calls.len()).map(|body| fed.lies.remove(&body));
            let lies = lies.map(|lies| lies.unwrap_or(Lies::WithItsCall)).collect();
            let ready = builder.ready(gives, notes.notes)?;
            if !ready.missing.is_empty() {
                let missing = ready.missing.iter().map(|of| of.task.clone());
                return Ok(Built::Needs(missing.collect()));
            }
            if !ready.readers.is_empty() {
                return Err(NO_KERNEL);
            }
            Ok(Built::Kernel(Box::new(OfASample {
                ready,
                after: notes.after,
                calls,
                lies,
                fed,
            })))
        })
    }
}

impl Builder<'_, '_, '_, '_> {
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

/// What a small step computes with the numbers of the row at `a`, `b` and `c`.
#[derive(Clone, Copy, Debug)]
enum Code {
    Copy,
    AddFloat,
    SubtractFloat,
    MultiplyFloat,
    DivideFloat,
    NegateFloat,
    Smaller,
    Larger,
    Clamp,
    AbsFloat,
    Sqrt,
    Floor,
    Ceil,
    Round,
    Fract,
    Sin,
    Cos,
    Tan,
    Exp,
    Log,
    /// The other functions that are rounded exactly.
    Exact(Head),
    LessFloat,
    EqualFloat,
    GreaterFloat,
    AtMostFloat,
    AtLeastFloat,
    SameFloat,
    AddInt,
    SubtractInt,
    MultiplyInt,
    DivideInt,
    ModuloInt,
    NegateInt,
    MinInt,
    MaxInt,
    ClampInt,
    AbsInt,
    LessInt,
    /// Of `Int` and of `Bool`.
    EqualBits,
    GreaterInt,
    AtMostInt,
    AtLeastInt,
    Whole,
    FloorInt,
    CeilInt,
    RoundInt,
    FloatOfInt,
    Not,
    And,
    Or,
    /// `a` and not `b`.
    AndNot,
    If,
    Half,
    HashInt,
    HashFloats,
    HashedFloat,
    Noise2,
    /// The place at `a`, `b` and `c`, and the seed where it writes.
    Noise3,
}

/// A small step.
#[derive(Clone, Copy, Debug)]
struct Small {
    code: Code,
    a: u32,
    b: u32,
    c: u32,
    to: u32,
}

/// The numbers of a sample, each in 32 bits.
type Row = Vec<u32>;

/// Computes these steps.
fn go(steps: &[Small], row: &mut [u32]) {
    for &Small { code, a, b, c, to } in steps {
        let bit = |k: u32| row[k as usize];
        let float = |k: u32| f32::from_bits(row[k as usize]);
        let int = |k: u32| row[k as usize].cast_signed();
        let of = |x: f32| x.to_bits();
        let whole = |x: i32| x.cast_unsigned();
        row[to as usize] = match code {
            Code::Copy => bit(a),
            Code::AddFloat => of(float(a) + float(b)),
            Code::SubtractFloat => of(float(a) - float(b)),
            Code::MultiplyFloat => of(float(a) * float(b)),
            Code::DivideFloat => of(float(a) / float(b)),
            Code::NegateFloat => of(-float(a)),
            Code::Smaller => of(arithmetic::smaller(float(a), float(b))),
            Code::Larger => of(arithmetic::larger(float(a), float(b))),
            Code::Clamp => {
                let above = arithmetic::larger(float(a), float(b));
                of(arithmetic::smaller(above, float(c)))
            }
            Code::AbsFloat => of(float(a).abs()),
            Code::Sqrt => of(float(a).sqrt()),
            Code::Floor => of(floor(float(a))),
            Code::Ceil => of(-floor(-float(a))),
            Code::Round => of(float(a).round_ties_even()),
            Code::Fract => of(float(a) - floor(float(a))),
            Code::Sin => of(exact::sin(float(a))),
            Code::Cos => of(exact::cos(float(a))),
            Code::Tan => of(exact::tan(float(a))),
            Code::Exp => of(exact::exp(float(a))),
            Code::Log => of(exact::log(float(a))),
            Code::Exact(head) => of(match head {
                Head::Asin => exact::asin(float(a)),
                Head::Acos => exact::acos(float(a)),
                Head::Atan => exact::atan(float(a)),
                Head::Atan2 => exact::atan2(float(a), float(b)),
                Head::Pow => exact::pow(float(a), float(b)),
                _ => unreachable!("no other one is rounded so"),
            }),
            Code::LessFloat => (float(a) < float(b)).into(),
            Code::EqualFloat => (float(a) == float(b)).into(),
            Code::GreaterFloat => (float(a) > float(b)).into(),
            Code::AtMostFloat => (float(a) <= float(b)).into(),
            Code::AtLeastFloat => (float(a) >= float(b)).into(),
            Code::SameFloat => (bits(float(a)) == bits(float(b))).into(),
            Code::AddInt => whole(arithmetic::add(int(a), int(b))),
            Code::SubtractInt => whole(arithmetic::subtract(int(a), int(b))),
            Code::MultiplyInt => whole(arithmetic::multiply(int(a), int(b))),
            Code::DivideInt => whole(arithmetic::quotient(int(a), int(b))),
            Code::ModuloInt => whole(arithmetic::remainder(int(a), int(b))),
            Code::NegateInt => whole(arithmetic::negate(int(a))),
            Code::MinInt => whole(int(a).min(int(b))),
            Code::MaxInt => whole(int(a).max(int(b))),
            Code::ClampInt => whole(int(a).max(int(b)).min(int(c))),
            Code::AbsInt => whole(arithmetic::magnitude(int(a))),
            Code::LessInt => (int(a) < int(b)).into(),
            Code::EqualBits => (bit(a) == bit(b)).into(),
            Code::GreaterInt => (int(a) > int(b)).into(),
            Code::AtMostInt => (int(a) <= int(b)).into(),
            Code::AtLeastInt => (int(a) >= int(b)).into(),
            Code::Whole => whole(arithmetic::whole(float(a))),
            Code::FloorInt => whole(arithmetic::whole(floor(float(a)))),
            Code::CeilInt => whole(arithmetic::whole(-floor(-float(a)))),
            Code::RoundInt => whole(arithmetic::whole(float(a).round_ties_even())),
            Code::FloatOfInt => of(int(a) as f32),
            Code::Not => bit(a) ^ 1,
            Code::And => bit(a) & bit(b),
            Code::Or => bit(a) | bit(b),
            Code::AndNot => bit(a) & (bit(b) ^ 1),
            Code::If => match bit(a) {
                0 => bit(c),
                _ => bit(b),
            },
            Code::Half => of(half(float(a))),
            Code::HashInt => {
                let mut hash = Hash::after(int(a));
                hash.word(bit(b));
                whole(hash.int())
            }
            Code::HashFloats => {
                let mut hash = Hash::after(int(a));
                hash.word(word_of(float(b)));
                whole(hash.int())
            }
            Code::HashedFloat => of(Hash::after(int(a)).float()),
            Code::Noise2 => of(noise([float(a), float(b)], int(c))),
            Code::Noise3 => of(noise([float(a), float(b), float(c)], int(to))),
        };
    }
}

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
    /// Whether a sample has written it.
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
    /// How many samples have counted.
    counted: u32,
}

/// An `audio` whose time counts from an event on.
struct OfASince {
    at: At,
    goes_on: u32,
    /// How many samples have computed it, and whether one has, since its state began.
    counted: u32,
    written: u32,
}

struct OfAnEvery {
    at: At,
    context: At,
    /// Whether it was active since its state began, how many samples since its last run, and whether it ran.
    known: u32,
    since: u32,
    fell: u32,
    /// The number of the last sample that ran it, counted from 1.
    ran: u32,
}

struct OfASend {
    goal: Goal,
    when: When,
    value: Made,
}

/// Of which numbers of the row a value is made.
enum Made {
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

    fn data(&self, row: &[u32]) -> Data {
        match self {
            Made::Number(place, kind) => match scalar(row[*place as usize], *kind) {
                Scalar::Int(x) => Data::Int(vec![x].into()),
                Scalar::Float(x) => Data::Float(vec![x].into()),
                Scalar::Bool(x) => Data::Bool(vec![x].into()),
            },
            Made::Record(names, fields) => {
                Data::record(names, fields.iter().map(|of| of.data(row)).collect(), 1)
            }
            Made::List(elements) => {
                let elements = elements.iter().map(|of| of.data(row));
                list_of_these(&elements.collect::<Vec<_>>())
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
            Made::Record(names, fields) => {
                named_as(names, fields.iter().map(|of| of.value(row)).collect())
            }
            Made::List(elements) => Value::List(elements.iter().map(|of| of.value(row)).collect()),
        }
    }
}

fn scalar(bits: u32, kind: Kind) -> Scalar {
    match kind {
        Kind::Int => Scalar::Int(bits.cast_signed()),
        Kind::Float => Scalar::Float(f32::from_bits(bits)),
        Kind::Bool => Scalar::Bool(bits != 0),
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
    /// The length of a sample.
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
    /// What it leaves for the next one, once no number in it is seen that the walk has to look at.
    behind: Vec<Small>,
    /// What each sample reads anew, and where that lies.
    feeds: Vec<(Feed, u32, Kind)>,
    /// The numbers that must be finite, each with when that counts.
    finite: Vec<(When, u32)>,
    /// The numbers that must be what they were when it was made, each with when that counts.
    expects: Vec<(When, u32, u32)>,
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
}

/// What a node leaves for the next sample: where it lies, when, what it is, and where its parts stand.
type Leaves = (At, When, Wrote, Vec<(u32, Kind)>);

/// A step that writes down what is there from the next sample on.
type Update = Box<dyn Fn(&mut Writer)>;

/// Writes the small steps down.
struct Writer {
    row: Row,
    once: Vec<Small>,
    each: Vec<Small>,
    behind: Vec<Small>,
    /// Which places of the row a sample leaves something in for the next one, and where it is copied to before.
    kept: BTreeMap<u32, Option<u32>>,
}

impl Writer {
    fn place(&mut self, value: u32) -> u32 {
        self.row.push(value);
        (self.row.len() - 1) as u32
    }

    /// A place that lasts from sample to sample.
    fn lasting(&mut self, value: u32) -> u32 {
        let place = self.place(value);
        self.kept.insert(place, None);
        place
    }

    fn each(&mut self, code: Code, [a, b, c]: [u32; 3]) -> u32 {
        let to = self.place(0);
        self.each.push(Small { code, a, b, c, to });
        to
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
        self.behind.push(Small { code, a, b, c, to });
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

fn number_of(value: Scalar) -> u32 {
    match value {
        Scalar::Int(x) => x.cast_unsigned(),
        Scalar::Float(x) => x.to_bits(),
        Scalar::Bool(x) => x.into(),
    }
}

fn kind_of(value: Scalar) -> Kind {
    match value {
        Scalar::Int(_) => Kind::Int,
        Scalar::Float(_) => Kind::Float,
        Scalar::Bool(_) => Kind::Bool,
    }
}

/// The small step of an operator over numbers of this kind, and the kind of what it gives.
fn code_of(op: Op, count: usize, of: Kind) -> Option<(Code, Kind)> {
    use Kind::{Bool, Float, Int};
    let code = match (of, op) {
        (Float, Op::Subtract) if count == 1 => Code::NegateFloat,
        (Float, Op::Add) => Code::AddFloat,
        (Float, Op::Subtract) => Code::SubtractFloat,
        (Float, Op::Multiply) => Code::MultiplyFloat,
        (Float, Op::Divide) => Code::DivideFloat,
        (Float, Op::Less) => return Some((Code::LessFloat, Bool)),
        (Float, Op::Equal) => return Some((Code::EqualFloat, Bool)),
        (Int, Op::Subtract) if count == 1 => Code::NegateInt,
        (Int, Op::Add) => Code::AddInt,
        (Int, Op::Subtract) => Code::SubtractInt,
        (Int, Op::Multiply) => Code::MultiplyInt,
        (Int, Op::Divide) => Code::DivideInt,
        (Int, Op::Modulo) => Code::ModuloInt,
        (Int, Op::Less) => return Some((Code::LessInt, Bool)),
        (Int | Bool, Op::Equal) => return Some((Code::EqualBits, Bool)),
        (Bool, Op::Not) => Code::Not,
        (_, Op::Library(head)) => {
            return Some(match (of, head) {
                (Float, Head::Min) => (Code::Smaller, Float),
                (Float, Head::Max) => (Code::Larger, Float),
                (Float, Head::Clamp) => (Code::Clamp, Float),
                (Float, Head::Abs) => (Code::AbsFloat, Float),
                (Float, Head::Sqrt) => (Code::Sqrt, Float),
                (Float, Head::Floor) => (Code::Floor, Float),
                (Float, Head::Ceil) => (Code::Ceil, Float),
                (Float, Head::Round) => (Code::Round, Float),
                (Float, Head::Fract) => (Code::Fract, Float),
                (Float, Head::Sin) => (Code::Sin, Float),
                (Float, Head::Cos) => (Code::Cos, Float),
                (Float, Head::Tan) => (Code::Tan, Float),
                (Float, Head::Exp) => (Code::Exp, Float),
                (Float, Head::Log) => (Code::Log, Float),
                (Float, Head::Asin | Head::Acos | Head::Atan | Head::Atan2 | Head::Pow) => {
                    (Code::Exact(head), Float)
                }
                (Float, Head::FloorInt) => (Code::FloorInt, Int),
                (Float, Head::CeilInt) => (Code::CeilInt, Int),
                (Float, Head::RoundInt) => (Code::RoundInt, Int),
                (Float, Head::Int) => (Code::Whole, Int),
                (Float, Head::Greater) => (Code::GreaterFloat, Bool),
                (Float, Head::AtMost) => (Code::AtMostFloat, Bool),
                (Float, Head::AtLeast) => (Code::AtLeastFloat, Bool),
                (Int, Head::Float) => (Code::FloatOfInt, Float),
                (Int, Head::Min) => (Code::MinInt, Int),
                (Int, Head::Max) => (Code::MaxInt, Int),
                (Int, Head::Clamp) => (Code::ClampInt, Int),
                (Int, Head::Abs) => (Code::AbsInt, Int),
                (Int, Head::Greater) => (Code::GreaterInt, Bool),
                (Int, Head::AtMost) => (Code::AtMostInt, Bool),
                (Int, Head::AtLeast) => (Code::AtLeastInt, Bool),
                (Bool, Head::And) => (Code::And, Bool),
                (Bool, Head::Or) => (Code::Or, Bool),
                _ => return None,
            });
        }
        _ => return None,
    };
    Some((code, of))
}

/// What a small step takes, what it does, of which kind its number is, and where the seed lies that it needs beforehand in
/// the place that it goes to.
type OfAStep = ([u32; 3], Code, Kind, Option<u32>);

/// The small step of a step that computes something of what others give, whose numbers lie there and are of these
/// kinds: what it takes, and the place of a seed that lies beforehand where it goes to.
fn small(step: &Step, of: &dyn Fn(usize) -> (u32, Kind)) -> Result<OfAStep, &'static str> {
    let (takes, code, kind) = match step {
        Step::Call(op, args) => {
            let (_, kind) = of(args[0]);
            let (code, kind) = code_of(*op, args.len(), kind).ok_or(NO_KERNEL)?;
            let arg = |k: usize| args.get(k).map_or(0, |&arg| of(arg).0);
            ([arg(0), arg(1), arg(2)], code, kind)
        }
        Step::If(condition, then, otherwise) => {
            let three = [condition, then, otherwise].map(|&step| of(step).0);
            (three, Code::If, of(*then).1)
        }
        Step::Same(a, b) => {
            let code = match of(*a).1 {
                Kind::Float => Code::SameFloat,
                _ => Code::EqualBits,
            };
            ([of(*a).0, of(*b).0, 0], code, Kind::Bool)
        }
        Step::Hash(before, value) => {
            let code = match of(*value).1 {
                Kind::Float => Code::HashFloats,
                _ => Code::HashInt,
            };
            ([of(*before).0, of(*value).0, 0], code, Kind::Int)
        }
        Step::HashFloat(hash) => ([of(*hash).0, 0, 0], Code::HashedFloat, Kind::Float),
        Step::Half(value) => ([of(*value).0, 0, 0], Code::Half, Kind::Float),
        Step::Noise(place, seed) => match place[..] {
            [x, y] => ([of(x).0, of(y).0, of(*seed).0], Code::Noise2, Kind::Float),
            [x, y, z] => ([of(x).0, of(y).0, of(z).0], Code::Noise3, Kind::Float),
            _ => unreachable!("a place has two components or three"),
        },
        _ => return Err(NO_KERNEL),
    };
    let seed = match step {
        Step::Noise(place, seed) if place.len() == 3 => Some(of(*seed).0),
        _ => None,
    };
    Ok((takes, code, kind, seed))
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
        let steps = ready.kernel.steps();
        let used = ready.kernel.used();
        let mut writer = Writer {
            row: Vec::new(),
            once: Vec::new(),
            each: Vec::new(),
            behind: Vec::new(),
            kept: BTreeMap::new(),
        };
        let mut feeds: Vec<(Feed, u32, Kind)> = Vec::new();
        // Of each step where its number lies, of which kind it is, and whether it is the same in all samples.
        let mut places: Vec<(u32, Kind, bool)> = Vec::with_capacity(steps.len());
        for (k, step) in steps.iter().enumerate() {
            let nowhere = (0, Kind::Bool, false);
            if !used[k] {
                places.push(nowhere);
                continue;
            }
            let of = |step: usize| places[step];
            let given = match step {
                Step::Literal(value) => (writer.place(number_of(*value)), kind_of(*value), true),
                Step::Outside(outside) => {
                    let value = ready.values[*outside];
                    (writer.place(number_of(value)), kind_of(value), true)
                }
                Step::Mark => (writer.place(1), Kind::Bool, true),
                Step::Texel(raster) => {
                    let value = texel(ready.rasters[*raster].texels()).ok_or(NO_KERNEL)?;
                    match fed.feeds.get(raster) {
                        None => (writer.place(number_of(value)), kind_of(value), true),
                        Some(feed) => {
                            let there = feeds.iter().find(|(of, ..)| of == feed);
                            let place = match there {
                                Some(&(_, place, _)) => place,
                                None => {
                                    let place = writer.lasting(0);
                                    feeds.push((*feed, place, kind_of(value)));
                                    place
                                }
                            };
                            (place, kind_of(value), false)
                        }
                    }
                }
                Step::With(value, _) => of(*value),
                Step::Give(..) => nowhere,
                step => {
                    let ([a, b, c], code, kind, seed) = small(step, &|step| {
                        let (place, kind, _) = of(step);
                        (place, kind)
                    })?;
                    let is_the_same = step.takes().iter().all(|&(step, _)| of(step).2);
                    let to = writer.place(0);
                    let into = match is_the_same {
                        true => &mut writer.once,
                        false => &mut writer.each,
                    };
                    if let Some(a) = seed {
                        let (code, b, c) = (Code::Copy, 0, 0);
                        into.push(Small { code, a, b, c, to });
                    }
                    into.push(Small { code, a, b, c, to });
                    (to, kind, is_the_same)
                }
            };
            places.push(given);
        }
        let marks = after.iter().map(|of| ready.kernel.gives().1[of.note].mark);
        let needed = needed(&ready, marks, &places, &mut writer);

        let number = writer.lasting(0);
        let mut way = Way {
            first: Vec::new(),
            steps: Vec::new(),
            behind: Vec::new(),
            feeds,
            finite: Vec::new(),
            expects: Vec::new(),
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
                        continue;
                    }
                    parts
                }
                Wrote::Sent(.., parts) => next(*parts),
                Wrote::Branch | Wrote::Every(..) => next(1),
                Wrote::Reset
                | Wrote::Pulse
                | Wrote::Called
                | Wrote::Heard(_)
                | Wrote::Asked(_)
                | Wrote::Since => Vec::new(),
                Wrote::Expects(now) => {
                    let parts = next(now.len()).into_iter().zip(now);
                    let parts = parts.map(|((place, _), now)| (when, place, number_of(*now)));
                    way.expects.extend(parts);
                    continue;
                }
                Wrote::Cases(_) | Wrote::Elements(_) => return Err(NO_KERNEL),
            };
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
        go(&writer.once, &mut writer.row);
        way.first = writer.row;
        way.steps = writer.each;
        way.behind = writer.behind;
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
    fn fed(&mut self, feed: Feed, kind: Kind, writer: &mut Writer) -> u32 {
        match self.feeds.iter().find(|(of, ..)| *of == feed) {
            Some(&(_, place, _)) => place,
            None => {
                let place = writer.lasting(0);
                self.feeds.push((feed, place, kind));
                place
            }
        }
    }

    /// What each sample leaves: first where state is taken away, then the rest.
    fn lay_out(
        &mut self,
        what: Vec<Leaves>,
        writer: &mut Writer,
        walk: &Walk<'_, '_, '_>,
    ) -> Result<(), &'static str> {
        let mut resets = Vec::new();
        let mut updates: Vec<Update> = Vec::new();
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
                    if self.cells.iter().any(|of| of.at == at) {
                        return Err(NO_KERNEL);
                    }
                    let holds = self.fed(Feed::Holds(at), Kind::Bool, writer);
                    let read = self.feeds.iter();
                    let read = read.filter(|(of, ..)| matches!(of, Feed::Part(of, _) if *of == at));
                    let read = read.count();
                    if read > parts.len() {
                        return Err(NO_KERNEL);
                    }
                    let mut lies = Vec::new();
                    for (k, &(from, kind)) in parts.iter().enumerate() {
                        let to = self.fed(Feed::Part(at, k), kind, writer);
                        lies.push((to, kind));
                        updates.push(Box::new(move |writer| writer.leaves(when, from, to)));
                    }
                    let written = writer.lasting(0);
                    updates.push(Box::new(move |writer| {
                        writer.sets(when, holds);
                        writer.sets(when, written);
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
                    let read = self.feeds.iter().find_map(|&(feed, place, _)| match feed {
                        Feed::Beats(of, every, first) if of == at => Some((every, first, place)),
                        _ => None,
                    });
                    let (every, first, beats) = read.ok_or(NO_KERNEL)?;
                    let [phase, counted] = [0; 2].map(|of| writer.lasting(of));
                    let one = writer.place(1);
                    let all = u32::try_from(every).map_err(|_| NO_KERNEL)?;
                    let [all, first] = [all, first as u32].map(|of| writer.place(of));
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
                        counted,
                    });
                }
                Wrote::Every(context, slower) => {
                    // What lies in the body of another one adds up its lengths.
                    if slower.is_some() {
                        return Err(NO_KERNEL);
                    }
                    let [known, since, fell, ran] = [0; 4].map(|of| writer.lasting(of));
                    let [zero, one] = [0, 1].map(|of| writer.place(of));
                    let (due, number) = (parts[0].0, self.number);
                    updates.push(Box::new(move |writer| {
                        let next = writer.place(0);
                        writer.behind(Code::AddInt, [since, one, 0], next);
                        writer.behind(Code::If, [due, zero, next], next);
                        writer.leaves(when, next, since);
                        writer.sets(when, known);
                        let runs = writer.place(0);
                        writer.behind(Code::Copy, [due, 0, 0], runs);
                        if let When::If(of) = when {
                            writer.behind(Code::And, [due, of, 0], runs);
                        }
                        writer.behind(Code::Or, [fell, runs, 0], fell);
                        writer.behind(Code::If, [runs, number, ran], ran);
                    }));
                    self.everies.push(OfAnEvery {
                        at,
                        context,
                        known,
                        since,
                        fell,
                        ran,
                    });
                }
                Wrote::Since => {
                    let goes_on = self.fed(Feed::GoesOn(at), Kind::Bool, writer);
                    let [counted, written] = [0; 2].map(|of| writer.lasting(of));
                    let one = writer.place(1);
                    updates.push(Box::new(move |writer| {
                        let next = writer.place(0);
                        writer.behind(Code::AddInt, [counted, one, 0], next);
                        writer.leaves(when, next, counted);
                        writer.sets(when, written);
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
                Wrote::Cases(_) | Wrote::Elements(_) | Wrote::Expects(_) => {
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
                    all.extend([(zero, of.known), (zero, of.since), (one, of.fell)]);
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
        Ok(())
    }
}

/// When a sample needs these marks.
fn needed(
    ready: &Ready,
    marks: impl Iterator<Item = usize>,
    places: &[(u32, Kind, bool)],
    writer: &mut Writer,
) -> BTreeMap<usize, When> {
    let always = ready.kernel.always_needed(&ready.values);
    let needs = ready.kernel.needs();
    let mut all: BTreeSet<usize> = BTreeSet::new();
    let mut todo: Vec<usize> = marks.collect();
    let asked = todo.clone();
    while let Some(step) = todo.pop() {
        if all.insert(step) && !always[step] {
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
    asked.collect()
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
    let mut walk = Walk::new(tree, scoped, typed, cells, turn);
    let sent = walk.block(node, roots, ways, most);
    walk.cells.frames = std::mem::take(&mut walk.frames).at_the_end();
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
        let sounds = way.sounds(self);
        let heard = way.feeds.iter().filter_map(|&(feed, to, _)| match feed {
            Feed::Hears(read, side) => {
                let read = &self.scoped.outside.reads[read];
                let samples = self.turn.hears_from_now_on(self.scoped, read);
                (!samples.is_empty()).then_some((samples, side, to))
            }
            _ => None,
        });
        let heard: Vec<_> = heard.collect();
        let (sent, row, is_over) =
            way.go(row, (&heard, &sounds), self.turn.since, (end - k) as usize);
        let many = sent.ends.len() as u64;
        if many > 0 {
            self.bring_back(way, &row, many)?;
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
                Built::Kernel(of) => {
                    let reads: Vec<usize> = of.fed.reads.iter().copied().collect();
                    let others = of.fed.reads.difference(&of.fed.numbers);
                    let others = others.map(|&read| Ok((read, self.reads_now(read)?)));
                    let others = others.collect::<Result<_, &'static str>>()?;
                    let sources = of.fed.sources.iter();
                    let sources = sources.map(|&of| (of, self.turn.content(self.scoped, of)));
                    let sources = sources.collect();
                    let mut way = Way::of(*of, self)?;
                    (way.reads, way.others, way.sources) = (reads, others, sources);
                    return Ok(way);
                }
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
    fn reads_now(&self, read: usize) -> Result<Option<Value>, &'static str> {
        let read = &self.scoped.outside.reads[read];
        let there = self.turn.read(self.tree, self.scoped, read, &[true])?;
        Ok(there.map(|there| there.value(0)))
    }

    /// Whether the ports give the same as when it was made, but for the numbers, and the sources, too.
    fn is_the_same_way(&self, way: &Way) -> bool {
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

    /// What an `audio` has counted in this lane since its last event, if there was one.
    fn since_an_event(&self, (at, lane): (Key, usize)) -> Option<i128> {
        let cell = self.cells.values.get(&at)?;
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
                    let instance = instance.and_then(|of| self.cells.called_at((of, *call)));
                    let (lane, many) = match lies {
                        Lies::WithItsCall => (around.lane, around.many),
                        Lies::Element(key, rank) => {
                            let key = (key.clone(), *rank);
                            self.cells.lane_of(instance?, around.lane, &key)?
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

    /// The numbers before the next sample; none where the cells hold something of another kind than when it was
    /// made, or other elements.
    fn row_of(&self, way: &Way) -> Option<Row> {
        let places = self.bodies_now(way);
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
        for (&at, was) in &way.lengths {
            if let Some((cell, lane)) = held(at) {
                let (parts, lengths) = taken_apart(cell, lane)?;
                if lengths != *was {
                    return None;
                }
                numbers.insert(at, parts);
            }
        }
        for &(feed, to, kind) in &way.feeds {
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
                            Entry::Vacant(place) => place.insert(taken_apart(cell, lane)?.0),
                        };
                        let value = *parts.get(part)?;
                        if kind_of(value) != kind {
                            return None;
                        }
                        number_of(value)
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
                    number_of(value)
                }
                Feed::GoesOn(at) => {
                    let since = place(at).and_then(|at| self.since_an_event(at));
                    since.is_some().into()
                }
                // These the pulses say, the sources and the number of the sample.
                Feed::Beats(..) | Feed::Salts(_) | Feed::Plays(..) => 0,
                // One that is not there is over (FILE-16).
                Feed::IsOver(_) => 1,
            };
        }
        for of in &way.pulses {
            let count = place(of.at).and_then(|(at, lane)| {
                let counts = self.cells.counts.get(&at)?;
                counts.get(lane)
            });
            let phase = count.unwrap_or(&0) % of.every;
            row[of.phase as usize] = phase as u32;
            let beats = way.feeds.iter().find_map(|&(feed, to, _)| match feed {
                Feed::Beats(at, _, first) if at == of.at => Some((to, first)),
                _ => None,
            });
            let (to, first) = beats?;
            row[to as usize] = (phase == first).into();
        }
        Some(row)
    }

    /// Brings to the cells what so many samples have left.
    fn bring_back(&mut self, way: &Way, row: &[u32], many: u64) -> Result<(), &'static str> {
        let before = self.cells.ticks;
        let holds = |place: u32| row[place as usize] != 0;
        let number = |place: u32| u64::from(row[place as usize]);
        let mut known = BTreeMap::from([(0, TOP)]);
        let top = (TOP, 0);
        // The elements stay where they are.
        let places = self.bodies_now(way);
        let is_there = |(body, _): At| places[body].is_some();
        let mut place = |walk: &mut Self, (body, node): At| {
            let of = places[body].expect("only what the cells hold leaves something");
            let instance = walk.instance_of_a_body(top, body, &way.calls, &mut known);
            let mut lanes = vec![false; of.many];
            lanes[of.lane] = true;
            ((instance, node), lanes, of.lane)
        };
        for (body, nodes, fired) in &way.resets {
            if holds(*fired) && is_there((*body, 0)) {
                let ((instance, _), lanes, _) = place(self, (*body, 0));
                self.cells.begin_anew(instance, nodes.clone(), &lanes);
            }
        }
        for &(body, called) in &way.called {
            if holds(called) {
                place(self, (body, 0));
            }
        }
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
        for of in way
            .cells
            .iter()
            .filter(|of| holds(of.written) && holds(of.holds))
        {
            let (at, lanes, _) = place(self, of.at);
            self.leaves_in_a_cell(at, &of.held.data(row), &lanes, true);
        }
        for of in way.branches.iter().filter(|of| holds(of.known)) {
            let (at, lanes, lane) = place(self, of.at);
            let bits = self.cells.branches.entry(at).or_default();
            bits.resize(bits.len().max(lanes.len()), Branch::default());
            let bit = &mut bits[lane];
            (bit.was, bit.known) = (!holds(of.enters), true);
            if holds(of.entered) {
                bit.entered = before + number(of.entered);
            }
        }
        for of in way.pulses.iter().filter(|of| holds(of.counted)) {
            let (at, lanes, lane) = place(self, of.at);
            let counts = self.cells.counts.entry(at).or_default();
            counts.resize(counts.len().max(lanes.len()), 0);
            counts[lane] += number(of.counted);
        }
        let length = self.turn.tick_dt();
        for of in way.sinces.iter().filter(|of| holds(of.written)) {
            let (at, lanes, lane) = place(self, of.at);
            let goes_on = holds(of.goes_on);
            let sum = match self.since_an_event((at, lane)) {
                Some(before) if goes_on => before + i128::from(number(of.counted)) * length,
                _ => 0,
            };
            self.leaves_in_a_cell(at, &Data::ShowTime(vec![sum]), &lanes, goes_on);
        }
        let adds_up = !self.scoped.slower.is_empty() || self.cells.keeps;
        for of in way.everies.iter().filter(|of| holds(of.known)) {
            let (at, lanes, lane) = place(self, of.at);
            let context: Key = match of.context {
                OUTSIDE_ALL => OUTERMOST,
                context => place(self, context).0,
            };
            let seen = self.cells.seen.entry((context, at)).or_default();
            seen.resize(seen.len().max(lanes.len()), None);
            if holds(of.ran) {
                seen[lane] = Some(before + number(of.ran));
            }
            if adds_up {
                let sums = self.cells.sums.entry(at).or_default();
                sums.resize(sums.len().max(lanes.len()), None);
                let since = i128::from(number(of.since)) * length;
                let so_far = if holds(of.fell) {
                    0
                } else {
                    sums[lane].unwrap_or(0)
                };
                sums[lane] = Some(so_far + since);
            }
        }
        self.cells.ticks += many;
        // What stands was computed from what the cells held before.
        self.cells.stood.clear();
        self.cells.restless.clear();
        Ok(())
    }

    /// Leaves this value of one lane in the cell at this place in the one of these lanes that is on, where it holds
    /// something from then on or not; the others hold on to what they have.
    fn leaves_in_a_cell(&mut self, at: Key, value: &Data, lanes: &[bool], holds: bool) {
        if self.cells.keeps {
            self.cells.computes(at, lanes);
        }
        let value = Column::new(value.pick(&vec![0; lanes.len()]), lanes.to_vec());
        let cell = match self.cells.values.entry(at) {
            Entry::Vacant(entry) => entry.insert(Rc::new(value)),
            Entry::Occupied(entry) => {
                let cell = entry.into_mut();
                Column::keep_in(cell, Rc::new(value));
                cell
            }
        };
        if !holds {
            off(Rc::make_mut(cell).lanes_mut(), lanes);
        }
    }
}

impl Way {
    /// What the next samples read of the sources that are there; of one that is not, what is in the row by now stays.
    fn sounds(&self, walk: &Walk<'_, '_, '_>) -> Vec<Sound<'_>> {
        let clock = walk.turn.clock;
        let places = walk.bodies_now(self);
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
                        walk.since_an_event((at, of.lane))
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
                length: walk.turn.tick_dt(),
                to,
            });
        }
        sounds
    }

    /// Computes at most so many samples from this row on, up to one that brings a number which the walk has to look
    /// at, or in which a list is another one than when this was made; what they have sent, the row behind them, and
    /// whether no kernel but a new one can go on. The first one is of this number since the start of the island. Of
    /// what microphones hear come the samples from the first one on, each with the side and with where that goes,
    /// and beside them what it reads of sources.
    fn go(
        &self,
        mut row: Row,
        (heard, sounds): (&[Hearing<'_>], &[Sound<'_>]),
        since: u64,
        many: usize,
    ) -> (Sent, Row, bool) {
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
            for &(samples, side, to) in heard {
                row[to as usize] = samples[t][side].to_bits();
            }
            for of in sounds {
                of.feeds(t, &mut row);
            }
            go(&self.steps, &mut row);
            let is_so = |when: When| match when {
                When::Always => true,
                When::If(place) => row[place as usize] != 0,
            };
            let is_finite = |&(when, place): &(When, u32)| {
                f32::from_bits(row[place as usize]).is_finite() || !is_so(when)
            };
            let is_other =
                |&(when, place, was): &(When, u32, u32)| row[place as usize] != was && is_so(when);
            is_over = self.expects.iter().any(is_other);
            if is_over || !self.finite.iter().all(is_finite) {
                break;
            }
            for of in self.sends.iter().filter(|of| is_so(of.when)) {
                let effect = Effect {
                    target: String::new(),
                    value: of.value.value(&row),
                    is_shown: false,
                };
                sent.all.push((of.goal, effect));
            }
            sent.ends.push(sent.all.len());
            go(&self.behind, &mut row);
        }
        (sent, row, is_over)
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
