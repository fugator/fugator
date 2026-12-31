//! What the state of a program holds between two ticks (`40-state`, `42-reset-when`,
//! `44-every-when`, `46-entered`), and how a `reset-when` takes it away.
//!
//! State is found by the number of its instance and then by its written place, never by a place in
//! memory. A cell is that of the leaf of the name it belongs to, or of the `prev` itself where it
//! looks back at no name (PREV-02, PREV-04). The nodes are numbered in reading order, so what lies
//! in a part of the program is a range of numbers, and the state of each kind is kept in that
//! order.

use std::collections::btree_map::Entry as At;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::sync::Arc;

use super::again::Pictures;
use super::ahead::Open;
use super::each::Arranged;
use super::habit::Habit;
use super::instances::{Frames, Lanes, TOP};
use super::kept::Kernels;
use super::keyed::Alone;
use super::meshes::Meshes;
use super::readback::Held;
use super::renew::OUTERMOST;
use super::resized::Unread;
use super::settling::Settling;
use super::stands::{Coming, Restless, Stood};
use super::ways;
use crate::Value;
use crate::column::{Column, Data, Names};
use crate::identity::Id;
use crate::island::Lapse;
use crate::moved::Key as Named;
use crate::scope::{Reader, Role, Scoped};

/// The number of an instance and a written place in the program.
pub(super) type Key = (usize, usize);

/// The way to an instance: the instance the call stands in and the place of the call. A `for-each`
/// has one instance for all its elements, each in a lane of its own ([`Element`]).
type Way = (usize, usize);

/// The case of an enum by its name: in another version of the program the enum can have it at
/// another place.
#[derive(Clone, Debug)]
pub(super) struct CaseName {
    pub(super) of: Arc<Names>,
    pub(super) case: usize,
}

impl CaseName {
    fn name(&self) -> &str {
        &self.of.parts[self.case]
    }
}

impl PartialEq for CaseName {
    fn eq(&self, other: &CaseName) -> bool {
        match Arc::ptr_eq(&self.of, &other.of) {
            true => self.case == other.case,
            false => self.name() == other.name(),
        }
    }
}

impl Eq for CaseName {}

impl Hash for CaseName {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name().hash(state);
    }
}

/// How many lanes after the one of the element before it an element is looked for without a map.
const NEAR: usize = 4;

/// A quick hash for the keys of elements: they come from the program and its input, and no order of a
/// map reaches a value.
#[derive(Default)]
pub(super) struct Mix(u64);

pub(super) type Quick = std::hash::BuildHasherDefault<Mix>;

impl Hasher for Mix {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..part.len()].copy_from_slice(part);
            self.write_u64(u64::from_le_bytes(word));
        }
    }

    fn write_u8(&mut self, x: u8) {
        self.write_u64(u64::from(x));
    }

    fn write_u32(&mut self, x: u32) {
        self.write_u64(u64::from(x));
    }

    fn write_i32(&mut self, x: i32) {
        self.write_u64(u64::from(x.cast_unsigned()));
    }

    fn write_u64(&mut self, x: u64) {
        let mixed = (self.0.rotate_left(5) ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.0 = mixed ^ (mixed >> 32);
    }

    fn write_usize(&mut self, x: usize) {
        self.write_u64(x as u64);
    }
}

/// What makes an element of a `for-each` the same as in the run before (EACH-21, EACH-26,
/// EACH-14 over a pool).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum ElementKey {
    Int(i32),
    String(Arc<str>),
    Id(Id),
    /// A case and the keys in its payload (EACH-24).
    Case(CaseName, Vec<ElementKey>),
    /// Over a pool, the place and its generation.
    Place(usize, u32),
    /// Of all elements together of a `for-each` in the body of another one that a kernel computes: it
    /// says no more than that there are some.
    Some,
}

impl ElementKey {
    /// The key that a hint names; none where no element has such a one (SWAP-42).
    pub(super) fn named(key: &Named) -> Option<ElementKey> {
        match key {
            Named::Text(text) => Some(ElementKey::String(text.as_str().into())),
            Named::Number(number) => {
                let whole = *number as i32;
                (f64::from(whole) == *number).then_some(ElementKey::Int(whole))
            }
        }
    }

    /// The key for someone outside of the engine; that of a place is its number and its generation.
    pub(super) fn value(&self) -> Value {
        let number = |n: usize| Value::Int(n as i32);
        match self {
            ElementKey::Int(n) => Value::Int(*n),
            ElementKey::String(text) => Value::String(text.to_string()),
            ElementKey::Id(id) => Value::Id(id.clone()),
            ElementKey::Case(case, parts) => Value::Case {
                name: case.name().to_string(),
                payload: parts.iter().map(ElementKey::value).collect(),
            },
            ElementKey::Place(place, generation) => {
                Value::List(vec![number(*place), number(*generation as usize)])
            }
            ElementKey::Some => Value::Unit,
        }
    }
}

/// An element of a `for-each` that has state, or in which a `new-id` can stand.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Element {
    /// The lane of the instance around the `for-each` whose element it is.
    pub(super) around: usize,
    pub(super) key: ElementKey,
    /// How many elements with the same key come before it (EACH-28).
    pub(super) rank: usize,
}

/// What the bit of a branch holds in one lane.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Branch {
    /// It was active at the last activation of the context around it (ENTER-04).
    pub(super) was: bool,
    /// The tick in which it was entered last, counted as [`Cells::ticks`] does; 0 before that (ENTER-08).
    pub(super) entered: u64,
    /// The context around it was active since its state began.
    pub(super) known: bool,
}

/// What the operator behind the `:time` of an `xfade` keeps of one case: its last value and its
/// weight (FADE-33, FADE-35). The lanes of the value that are active are those that have the case.
#[derive(Clone, Debug)]
pub(super) struct Fading {
    pub(super) case: usize,
    pub(super) value: Column,
    pub(super) weight: Vec<f32>,
    /// The lanes in which the value was of this case in the last tick.
    pub(super) last: Vec<bool>,
}

impl Fading {
    /// Whether any lane has the case.
    pub(super) fn is_any(&self) -> bool {
        self.value.active.contains(&true)
    }

    /// Whether this lane has it, which there may not be yet.
    pub(super) fn has(&self, lane: usize) -> bool {
        self.value.active.get(lane) == Some(&true)
    }
}

/// What a `retain` keeps of the elements that it gave (FADE-43, FADE-44), and an `added` or a `removed` of those of
/// its list (STATE-14): their values in each lane, and beside each its entry. The lanes that are active are those that have any.
#[derive(Clone, Debug)]
pub(super) struct Retained {
    pub(super) values: Column,
    pub(super) entries: Vec<Vec<Entry>>,
}

/// An element that a `retain` keeps.
#[derive(Clone, Debug)]
pub(super) struct Entry {
    pub(super) key: ElementKey,
    /// How many elements with the same key come before it (FADE-47).
    pub(super) rank: usize,
    /// How much show time has gone by since it was there for the last time.
    pub(super) missing: i128,
    pub(super) weight: f32,
}

/// How a `sequence` stands in one of its steps, in one lane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Standing {
    #[default]
    Not,
    /// It has waited in this one for so long (STEP-08), and so much is left of the gap in which that began, for the next
    /// tick (LAG-16).
    Since { ago: i128, owed: i128 },
    /// This one lasts as long as a sequence of its own (STEP-28).
    Lasting,
    /// This one is over since so long: the last step of all (STEP-19), or a part of a `together` (STEP-26).
    Over(i128),
    /// It is in a `repeat` that has so many rounds behind this one (STEP-24).
    Rounds(i32),
    /// It stands before this one, or before what a form asks there, for lack of a value (STEP-30, STEP-31).
    Before,
}

impl Standing {
    /// How long it has waited, or been over.
    pub(super) fn ago(self) -> Option<i128> {
        match self {
            Standing::Since { ago, .. } | Standing::Over(ago) => Some(ago),
            Standing::Not | Standing::Lasting | Standing::Rounds(_) | Standing::Before => None,
        }
    }
}

/// What a `states` holds (STATES-13, STATES-19).
#[derive(Clone, Debug)]
pub(super) struct Automaton {
    /// The state that holds; the lanes that are active are those that have begun.
    pub(super) state: Column,
    /// For how long it does, in units of show time.
    pub(super) time: Vec<i128>,
    /// The events that wait in each lane.
    pub(super) waiting: Vec<Vec<Value>>,
    /// The states that held before it in each lane, the last one first, and for how long: of those that every
    /// pattern fits alike only the last. Each is a value of one lane.
    pub(super) past: Vec<Vec<(Data, i128)>>,
    /// What is left of a gap for the lines of a state to which the last tick has led (LAG-16).
    pub(super) owed: Vec<i128>,
}

impl Automaton {
    /// Whether it has begun in any lane.
    pub(super) fn has_begun(&self) -> bool {
        self.state.active.contains(&true)
    }
}

/// What a `states` holds in one of its lanes, for one who looks at it.
pub(crate) struct Holding {
    pub(crate) node: usize,
    pub(crate) state: Value,
    /// For how long, in units of show time.
    pub(crate) time: i128,
    /// The line that it took last, and how many ticks ago.
    pub(crate) taken: Option<(usize, u64)>,
}

/// What the state of a program holds between two ticks, each at its place.
#[derive(Clone, Default)]
pub(crate) struct Cells {
    /// The number of the instance at the end of each way; 0 is the top level and at no end.
    pub(super) ways: BTreeMap<Way, usize>,
    /// For the instance of a `for-each`, the element in each of its lanes; none in a free one. Of many ticks they are the same, also
    /// for the state with which one begins ([`Cells::as_a_tick_begins`]).
    pub(super) elements: BTreeMap<usize, Arc<Vec<Option<Element>>>>,
    /// Of the elements that a swap gave to a `for-each` with a value that it found by its content the lanes: to the new
    /// version they were not there, so each is new to it when it runs next (SWAP-60, EACH-14).
    pub(super) came: BTreeMap<usize, Vec<bool>>,
    /// How these stood when the `for-each` ran last, as long as no lane of it has lost one since.
    pub(super) arranged: BTreeMap<usize, Arranged>,
    /// The cells of names, of `prev` and of the operators with state (STATE-02), and the value each `every-when`
    /// holds (EVERY-03).
    pub(super) values: BTreeMap<Key, Arc<Column>>,
    /// What each `readback` holds beside the cell of what it reads (GPU-53).
    pub(super) readbacks: BTreeMap<Key, Held>,
    /// How many activations each `pulse-every` has counted (EVERY-14).
    pub(super) counts: BTreeMap<Key, Vec<u64>>,
    /// For each `every-when` the show time since its last run (EVERY-07).
    pub(super) sums: BTreeMap<Key, Vec<Option<Lapse>>>,
    /// The bit of each branch of an `if` or an `xfade` (ENTER-04).
    pub(super) branches: BTreeMap<Key, Vec<Branch>>,
    /// For each `xfade` with a `:time` the cases that have a weight, in the order of the enum.
    pub(super) fades: BTreeMap<Key, Vec<Fading>>,
    /// What each `retain`, `added` and `removed` keeps.
    pub(super) retained: BTreeMap<Key, Retained>,
    /// Where each `sequence` stands: how in each of its steps. One that has begun stands in one of them.
    pub(super) steps: BTreeMap<Key, Vec<Standing>>,
    /// What each `states` holds.
    pub(super) automata: BTreeMap<Key, Automaton>,
    /// The line that each `states` has taken last in each lane, and in which tick. Nothing in the program reads it, and
    /// no other version takes it over: it is for [`Cells::states`].
    pub(super) taken: BTreeMap<Key, Vec<Option<(usize, u64)>>>,
    /// For a context and an `every-when` in it, the tick in which the body ran last (ENTER-08): it has seen the context
    /// if that was not entered since; at the place of the context, so a reset around it takes it away (ENTER-06) and one
    /// inside it does not (ENTER-07).
    pub(super) seen: BTreeMap<(Key, Key), Vec<Option<u64>>>,
    /// How many ticks have been computed; none before `(entered?)` is true on the top level (ENTER-03).
    pub(super) ticks: u64,
    /// Whether another version of the program may take the state over: then also what no part of
    /// this one reads is kept.
    pub(super) keeps: bool,
    /// The lanes in which the body of an `every-when` runs once more although its condition may not hold:
    /// a swap has changed it, and there it has not run since (EVERY-16).
    pub(super) forced: BTreeMap<Key, Vec<bool>>,
    /// The cells in which a part may lie that was never finite there ([`super::taken`]).
    pub(super) partly: BTreeSet<Key>,
    /// Which tick computed each cell last (SWAP-67); only where another version may ask.
    pub(super) computed: BTreeMap<Key, Computed>,
    /// The rasters in the cells whose size the last swap changed, as long as they are anywhere (SWAP-64).
    pub(super) unread: BTreeMap<Key, Vec<Unread>>,
    /// All cells in which it changed the size of one.
    pub(super) resized: BTreeSet<Key>,
    /// What the last ticks have computed ahead, and not brought to these cells yet ([`Cells::settle`]).
    pub(super) open: Option<Open>,
    /// What stands (`71-incremental`). It is no state: without it the next tick computes the same anew.
    pub(super) stood: BTreeMap<Key, Stood>,
    /// What stands as soon as the tick has ended.
    pub(super) coming: BTreeMap<Key, Coming>,
    /// What was found changed each time.
    pub(super) restless: BTreeMap<Key, Restless>,
    /// The last picture of each drawing of strokes. It is no state either.
    pub(super) pictures: Pictures,
    /// The standing meshes that a device has. They are no state either.
    pub(super) meshes: Meshes,
    /// What the ticks have found out of the body of each `for-each`. It is no state either.
    pub(super) habits: BTreeMap<Key, Habit>,
    /// The way that each `fold` goes whose steps the walk can make at once. It is no state either.
    pub(super) folds: BTreeMap<usize, ways::Way>,
    /// The value in one lane of each literal of the program that the ticks have read. It is no state either.
    pub(super) literals: Vec<Option<Arc<Column>>>,
    /// The memory of the instances of the tick before.
    pub(super) frames: Frames,
    /// The kernels that stay. They are no state either.
    pub(super) kernels: Kernels,
    pub(super) settling: Settling,
    /// Which elements have an instance of their own: only while a swap looks at them.
    pub(super) alone: Option<Alone>,
}

/// Which tick computed the lanes of a cell last, counted as [`Cells::ticks`] does.
#[derive(Clone, Debug)]
pub(super) enum Computed {
    /// One tick all that hold something.
    All(u64),
    /// Each lane its own; none where nothing is known of it.
    Each(Vec<Option<u64>>),
}

impl Computed {
    pub(super) fn of(&self, lane: usize) -> Option<u64> {
        match self {
            Computed::All(tick) => Some(*tick),
            Computed::Each(ticks) => *ticks.get(lane)?,
        }
    }

    /// The same as a list of so many lanes at least.
    pub(super) fn each(&mut self, lanes: usize) -> &mut Vec<Option<u64>> {
        if let &mut Computed::All(tick) = self {
            *self = Computed::Each(vec![Some(tick); lanes]);
        }
        let Computed::Each(ticks) = self else {
            unreachable!("it was made one")
        };
        ticks.resize(ticks.len().max(lanes), None);
        ticks
    }
}

/// Whether a context was entered since the body of an `every-when` ran in it, if it did (ENTER-08).
pub(super) fn is_new(ran: Option<u64>, entered: u64) -> bool {
    ran.is_none_or(|ran| ran < entered)
}

/// Takes away what is held in these lanes.
pub(super) fn off<T: Default>(held: &mut [T], lanes: &[bool]) {
    for (value, &gone) in held.iter_mut().zip(lanes) {
        if gone {
            *value = T::default();
        }
    }
}

impl Cells {
    /// What a tick begins with, to begin it once more: the state, and nothing that the ticks have only found out. Each part is named,
    /// so that nobody forgets one that comes later.
    pub(super) fn as_a_tick_begins(&self) -> Cells {
        Cells {
            ways: self.ways.clone(),
            elements: self.elements.clone(),
            came: self.came.clone(),
            arranged: self.arranged.clone(),
            values: self.values.clone(),
            readbacks: self.readbacks.clone(),
            counts: self.counts.clone(),
            sums: self.sums.clone(),
            branches: self.branches.clone(),
            fades: self.fades.clone(),
            retained: self.retained.clone(),
            steps: self.steps.clone(),
            automata: self.automata.clone(),
            taken: self.taken.clone(),
            seen: self.seen.clone(),
            ticks: self.ticks,
            keeps: self.keeps,
            forced: self.forced.clone(),
            partly: self.partly.clone(),
            computed: self.computed.clone(),
            unread: self.unread.clone(),
            resized: self.resized.clone(),
            open: self.open.clone(),
            alone: self.alone.clone(),
            stood: BTreeMap::default(),
            coming: BTreeMap::default(),
            restless: BTreeMap::default(),
            pictures: Pictures::default(),
            meshes: Meshes::default(),
            habits: BTreeMap::default(),
            folds: BTreeMap::default(),
            literals: Vec::default(),
            frames: Frames::default(),
            kernels: Kernels::default(),
            settling: Settling::default(),
        }
    }

    /// The tick begins again with this. What was found out of the program alone stays.
    pub(super) fn begin_again(&mut self, with: Cells) {
        let gone = std::mem::replace(self, with);
        self.kernels = gone.kernels;
        self.settling = gone.settling;
        self.folds = gone.folds;
        self.literals = gone.literals;
    }

    /// No state yet; whether another version of the program may take over what comes.
    pub(crate) fn new(keeps: bool) -> Cells {
        Cells {
            keeps,
            ..Cells::default()
        }
    }

    /// Whether a tick has been computed with them.
    pub(crate) fn ran(&self) -> bool {
        self.ticks > 0
    }

    /// What each `states` holds in each context in which it has begun, in an order that stays.
    pub(crate) fn states(&self) -> impl Iterator<Item = Holding> {
        self.automata.iter().flat_map(move |(at, held)| {
            let taken = self.taken.get(at);
            let lanes = held.state.active.iter().enumerate();
            let lanes = lanes.filter(|&(_, &has_begun)| has_begun);
            lanes.map(move |(lane, _)| {
                let taken = taken.and_then(|of| *of.get(lane)?);
                Holding {
                    node: at.1,
                    state: held.state.data.outline(lane),
                    time: held.time[lane],
                    taken: taken.map(|(line, tick)| (line, (self.ticks - tick).saturating_sub(1))),
                }
            })
        })
    }

    /// Where each `playhead` stands in each context in which it has begun, with the number of its `Timeline`, in an order
    /// that stays.
    pub(crate) fn heads(&self, scoped: &Scoped) -> impl Iterator<Item = (usize, i128)> {
        self.values.iter().flat_map(|((_, node), held)| {
            let of = match &scoped.roles[*node] {
                Role::Reads(of) if of.by == Reader::Playhead => of.of,
                _ => None,
            };
            // Its place is the first of what it holds.
            let lanes = of.map_or(0, |_| held.active.len());
            let lanes = (0..lanes).filter(|&lane| held.active[lane]);
            lanes.filter_map(move |lane| {
                let place = match held.data.fields().first()?.value(lane) {
                    Value::ShowTime(place) => place,
                    _ => return None,
                };
                Some((of?.0, place))
            })
        })
    }

    /// The calls and the `for-each` that have an instance in this one, each with its number.
    pub(super) fn calls(&self, instance: usize) -> impl Iterator<Item = (usize, usize)> {
        let calls = self.ways.range((instance, 0)..=(instance, usize::MAX));
        calls.map(|(&(_, call), &callee)| (self.node_of(call), callee))
    }

    /// Of each instance the one around it, and the call or the `for-each` there that leads to it.
    pub(super) fn around(&self) -> HashMap<usize, Way> {
        self.ways
            .iter()
            .map(|(&(instance, call), &callee)| (callee, (instance, self.node_of(call))))
            .collect()
    }

    /// The rasters in this lane of a cell that have waited since a swap for a `prev` that reads them behind this field path.
    pub(super) fn waiting<'c>(
        &'c self,
        (at, lane): (Key, usize),
        path: &'c str,
    ) -> impl Iterator<Item = &'c Unread> {
        let all = self.unread.get(&at).map_or(&[][..], |all| all);
        let all = all.iter().filter(move |of| of.lane == lane);
        all.filter(move |of| *of.fields == *path)
    }

    /// The lanes in which a form or a name holds something at this place.
    pub(super) fn lanes_at(&self, at: Key) -> Vec<bool> {
        let mut out = Vec::new();
        let mut holds = |lanes: &mut dyn Iterator<Item = bool>| {
            for (lane, holds) in lanes.enumerate() {
                if lane == out.len() {
                    out.push(false);
                }
                out[lane] |= holds;
            }
        };
        let columns = self.values.get(&at).map(|cell| &**cell).into_iter();
        let columns = columns.chain(self.retained.get(&at).map(|of| &of.values));
        let columns = columns.chain(self.automata.get(&at).map(|of| &of.state));
        let fades = self.fades.get(&at).into_iter().flatten();
        for column in columns.chain(fades.map(|of| &of.value)) {
            holds(&mut column.active.iter().copied());
        }
        if let Some(counts) = self.counts.get(&at) {
            holds(&mut counts.iter().map(|&count| count > 0));
        }
        out
    }

    /// The tick of this number, counted from 1, computes this cell in these lanes; the others hold on to what they have.
    pub(super) fn computes(&mut self, at: Key, active: &[bool], now: u64) {
        let held = self.values.get(&at).map(|cell| &*cell.active);
        let held = held.unwrap_or_default();
        let is_one = active.len() >= held.len() && !active.contains(&false);
        let mut lanes = held.iter().enumerate();
        if is_one || lanes.all(|(lane, &held)| !held || active.get(lane) == Some(&true)) {
            self.computed.insert(at, Computed::All(now));
            return;
        }
        let last = self.computed.entry(at);
        let last = last.or_insert_with(|| Computed::Each(Vec::new()));
        let last = last.each(active.len().max(held.len()));
        for (last, _) in last.iter_mut().zip(active).filter(|(_, active)| **active) {
            *last = Some(now);
        }
    }

    /// The lanes of this instance in which something is held, in it or in what is called from there, but for the names that
    /// are none that a tick keeps.
    pub(super) fn in_use(&self, instance: usize, is_no_cell: &dyn Fn(usize) -> bool) -> Vec<bool> {
        let mut out = Vec::new();
        let mut holds = |lanes: &mut dyn Iterator<Item = bool>| {
            for (lane, holds) in lanes.enumerate() {
                if lane == out.len() {
                    out.push(false);
                }
                out[lane] |= holds;
            }
        };
        let range = (instance, 0)..=(instance, usize::MAX);
        let values = self.values.range(range.clone());
        let values = values.filter(|((_, node), _)| !is_no_cell(*node));
        let columns = values.map(|(_, cell)| &**cell);
        let columns = columns.chain(self.retained.range(range.clone()).map(|(_, of)| &of.values));
        let columns = columns.chain(self.automata.range(range.clone()).map(|(_, of)| &of.state));
        let fades = self.fades.range(range.clone()).flat_map(|(_, of)| of);
        for column in columns.chain(fades.map(|of| &of.value)) {
            holds(&mut column.active.iter().copied());
        }
        for (_, counts) in self.counts.range(range.clone()) {
            holds(&mut counts.iter().map(|&count| count > 0));
        }
        for (_, sums) in self.sums.range(range.clone()) {
            holds(&mut sums.iter().map(Option::is_some));
        }
        for (_, bits) in self.branches.range(range.clone()) {
            holds(&mut bits.iter().map(|bit| bit.known));
        }
        for (_, steps) in self.steps.range(range) {
            holds(&mut steps.iter().map(|&step| step != Standing::Not));
        }
        let contexts = ((instance, 0), (0, 0))..((instance + 1, 0), (0, 0));
        for (_, seen) in self.seen.range(contexts) {
            holds(&mut seen.iter().map(Option::is_some));
        }
        for (_, callee) in self.calls(instance) {
            match self.elements.get(&callee) {
                Some(elements) => {
                    let mut around = Vec::new();
                    for element in elements.iter().flatten() {
                        around.resize(around.len().max(element.around + 1), false);
                        around[element.around] = true;
                    }
                    holds(&mut around.into_iter());
                }
                None => holds(&mut self.in_use(callee, is_no_cell).into_iter()),
            }
        }
        out
    }

    /// What a form or a name holds at this place, each lane with what the one of this number holds here; nothing where
    /// there is none.
    pub(super) fn only_in_lanes(&self, at: Key, from: &[Option<usize>]) -> Cells {
        let mut out = self.only_at(at);
        let free = self.lanes_at(at).len();
        out.grow(at.0, free + 1);
        let from: Vec<usize> = from.iter().map(|lane| lane.unwrap_or(free)).collect();
        out.take_lanes(at.0, &from);
        out
    }

    /// What a form or a name holds at this place, and nothing else.
    pub(super) fn only_at(&self, at: Key) -> Cells {
        let mut out = Cells::default();
        out.join_at(at, self);
        out
    }

    /// The value of a form or a name at this place, where it holds one in any lane.
    pub(super) fn held_at(&self, at: Key) -> Option<&Column> {
        let column = &**self.values.get(&at)?;
        column.active.contains(&true).then_some(column)
    }

    /// What a form or a name holds at this place in these lanes is there no more.
    pub(super) fn leave_at(&mut self, (instance, node): Key, lanes: &[bool]) {
        if lanes.contains(&true) {
            self.take_away((instance, node)..(instance, node + 1), lanes);
        }
    }

    /// What a form or a name holds at this place in the other cells comes to what is here, in other lanes; not what a
    /// `states` holds, which never lies on the GPU (STATES-24).
    pub(super) fn join_at(&mut self, at: Key, other: &Cells) {
        fn join<T: Clone + Default>([mine, theirs]: [&mut Vec<T>; 2], lanes: &[bool]) {
            mine.resize(mine.len().max(theirs.len()), T::default());
            for (lane, value) in theirs.iter_mut().enumerate() {
                if lanes.get(lane) == Some(&true) {
                    mine[lane] = std::mem::take(value);
                }
            }
        }
        fn keep(mine: &mut Column, theirs: Column) {
            let mut cell = Some(mine.clone());
            Column::keep(&mut cell, theirs);
            *mine = cell.expect("it held one");
        }
        let lanes = other.lanes_at(at);
        self.joins_the_ticks(at, other, &lanes);
        if let Some(column) = other.values.get(&at) {
            match self.values.entry(at) {
                At::Vacant(entry) => _ = entry.insert(column.clone()),
                At::Occupied(mut entry) => {
                    keep(Arc::make_mut(entry.get_mut()), Column::clone(column))
                }
            }
        }
        if let Some(counts) = other.counts.get(&at) {
            join(
                [self.counts.entry(at).or_default(), &mut counts.clone()],
                &lanes,
            );
        }
        if let Some(sums) = other.sums.get(&at) {
            join(
                [self.sums.entry(at).or_default(), &mut sums.clone()],
                &lanes,
            );
        }
        if let Some(forced) = other.forced.get(&at) {
            join(
                [self.forced.entry(at).or_default(), &mut forced.clone()],
                &lanes,
            );
        }
        for of in other.fades.get(&at).into_iter().flatten() {
            let mine = self.fades.entry(at).or_default();
            match mine.iter_mut().find(|mine| mine.case == of.case) {
                Some(mine) => {
                    let lanes = &of.value.active;
                    join([&mut mine.weight, &mut of.weight.clone()], lanes);
                    join([&mut mine.last, &mut of.last.clone()], lanes);
                    keep(&mut mine.value, of.value.clone());
                }
                None => mine.push(of.clone()),
            }
            mine.sort_by_key(|of| of.case);
        }
        if let Some(of) = other.retained.get(&at) {
            match self.retained.entry(at) {
                At::Vacant(entry) => _ = entry.insert(of.clone()),
                At::Occupied(mut entry) => {
                    let mine = entry.get_mut();
                    join([&mut mine.entries, &mut of.entries.clone()], &lanes);
                    keep(&mut mine.values, of.values.clone());
                }
            }
        }
    }

    /// The same for the ticks that computed these lanes of the other cell and the others of this one last.
    fn joins_the_ticks(&mut self, at: Key, other: &Cells, lanes: &[bool]) {
        let theirs = other.computed.get(&at);
        if !self.values.contains_key(&at) {
            match theirs {
                Some(theirs) => _ = self.computed.insert(at, theirs.clone()),
                None => _ = self.computed.remove(&at),
            }
            return;
        }
        let mine = self.computed.get(&at);
        let many = lanes.len().max(self.values[&at].active.len());
        let joined = (0..many).map(|lane| match lanes.get(lane) {
            Some(true) => theirs?.of(lane),
            _ => mine?.of(lane),
        });
        let joined = Computed::Each(joined.collect());
        self.computed.insert(at, joined);
    }

    /// The node of this instance in which the place lies: that of the place, or the call that leads there.
    pub(super) fn node_in(&self, instance: usize, mut place: Key) -> Option<usize> {
        while place.0 != instance {
            place = self.way_to(place.0)?;
        }
        Some(place.1)
    }

    /// The number of the instance at the end of this way, a new one for a new way.
    pub(super) fn instance(&mut self, way: Way) -> usize {
        let next = self.ways.len() + 1;
        *self.ways.entry(way).or_insert(next)
    }

    /// The way that leads to this instance; none to the top level.
    pub(super) fn way_to(&self, instance: usize) -> Option<Way> {
        let mut ways = self.ways.iter();
        let way = ways.find_map(|(&way, &callee)| (callee == instance).then_some(way));
        way.map(|(around, call)| (around, self.node_of(call)))
    }

    /// The number of the instance at the end of this way, if it has one.
    pub(super) fn called_at(&self, way: Way) -> Option<usize> {
        self.ways.get(&way).copied()
    }

    /// An `every-when` runs in these lanes, and has seen each time by now that its context was
    /// entered: there, whether it was entered since the last run (ENTER-08). Its context is a branch, and
    /// the lanes in which that lies; none on the top level.
    pub(super) fn run(
        &mut self,
        at: Key,
        context: Option<(Key, Option<Lanes>)>,
        runs: &[bool],
    ) -> Vec<bool> {
        let entered: Vec<u64> = match &context {
            Some((branch, lanes)) => match (self.branches.get(branch), lanes) {
                (Some(bits), Some(lanes)) => lanes.iter().map(|&k| bits[k].entered).collect(),
                (Some(bits), None) => bits.iter().map(|bit| bit.entered).collect(),
                (None, _) => vec![0; runs.len()],
            },
            None => vec![0; runs.len()],
        };
        let context = context.map_or(OUTERMOST, |(branch, _)| branch);
        let seen = self.seen.entry((context, at));
        let seen = seen.or_insert_with(|| vec![None; runs.len()]);
        let now = self.ticks + 1;
        let seen = seen.iter_mut().zip(entered).zip(runs);
        seen.map(|((seen, entered), &runs)| {
            let since = runs && is_new(*seen, entered);
            if runs {
                *seen = Some(now);
            }
            since
        })
        .collect()
    }

    /// The body of this `every-when` runs in the lanes of `runs`, and in those of `active` in which it does
    /// so because a swap has changed it, which it does once (EVERY-16): these come to `runs`.
    pub(super) fn run_after_a_swap(&mut self, at: Key, runs: &mut [bool], active: &[bool]) {
        let Some(waiting) = self.forced.get_mut(&at) else {
            return;
        };
        for ((waits, runs), &active) in waiting.iter_mut().zip(runs).zip(active) {
            *runs |= active && *waits;
            *waits &= !*runs;
        }
        if !waiting.contains(&true) {
            self.forced.remove(&at);
        }
    }

    /// The lanes of `active` in which the cell at this place holds a value.
    pub(super) fn held(&self, place: Key, active: &[bool]) -> Vec<bool> {
        let cell = self.values.get(&place);
        active
            .iter()
            .enumerate()
            .map(|(lane, &a)| a && cell.is_some_and(|c| c.active[lane]))
            .collect()
    }

    /// Takes away, in the lanes where `lanes` holds, the state of this instance whose place lies
    /// in the range, and all state of the instances that are called from there, however deep
    /// (RESET-02, RESET-03).
    pub(super) fn begin_anew(&mut self, instance: usize, range: Range<usize>, lanes: &[bool]) {
        // Another version may ask which branches ran and which elements were there. That comes back only where all is
        // computed again, so then nothing stands over a reset.
        self.take_all_away(instance, range, lanes, self.keeps);
    }

    /// The same, and whether the lanes themselves end, with what stands in them (INCR-19).
    fn take_all_away(&mut self, instance: usize, range: Range<usize>, lanes: &[bool], end: bool) {
        if !lanes.contains(&true) {
            return;
        }
        let mut inside = vec![(instance, range, lanes.to_vec(), end)];
        while let Some((instance, range, lanes, end)) = inside.pop() {
            let places = self.places_in(range.clone()).into_iter();
            let calls =
                places.flat_map(|of| self.ways.range((instance, of.start)..(instance, of.end)));
            for (_, &callee) in calls {
                let alone = self.alone.as_mut();
                let alone = alone.and_then(|of| of.end_in(callee, &lanes));
                let (there, end) = match self.elements.get_mut(&callee) {
                    None => match alone {
                        Some(alone) => (alone, true),
                        None => (lanes.clone(), end),
                    },
                    // All the elements that these lanes have (EACH-15).
                    Some(elements) => {
                        self.arranged.remove(&callee);
                        let gone = |of: &mut Option<Element>| {
                            of.take_if(|element| lanes[element.around]).is_some()
                        };
                        (Arc::make_mut(elements).iter_mut().map(gone).collect(), true)
                    }
                };
                if there.contains(&true) {
                    inside.push((callee, 0..usize::MAX, there, end));
                }
            }
            let range = (instance, range.start)..(instance, range.end);
            self.take_away(range.clone(), &lanes);
            // What begins anew waits for no size any more (SWAP-69).
            for (_, unread) in self.unread.range_mut(range.clone()) {
                unread.retain(|of| lanes.get(of.lane) != Some(&true));
            }
            if end {
                self.stood
                    .extract_if(range.clone(), |_, stood| stood.ends_in(&lanes))
                    .for_each(drop);
                self.coming
                    .extract_if(range, |_, coming| coming.ends_in(&lanes))
                    .for_each(drop);
            }
        }
    }

    /// This instance and all that are called from there, however deep, with the lanes that lie in these lanes of it.
    pub(super) fn within(&self, instance: usize, lanes: &[bool]) -> BTreeMap<usize, Vec<bool>> {
        let mut out = BTreeMap::from([(instance, lanes.to_vec())]);
        let mut todo = vec![instance];
        while let Some(instance) = todo.pop() {
            for (_, callee) in self.calls(instance) {
                let lanes = &out[&instance];
                let there = match self.elements.get(&callee) {
                    None => lanes.clone(),
                    Some(elements) => {
                        let is_there = |of: &Element| lanes[of.around];
                        elements
                            .iter()
                            .map(|of| of.as_ref().is_some_and(is_there))
                            .collect()
                    }
                };
                out.insert(callee, there);
                todo.push(callee);
            }
        }
        out
    }

    /// Takes away what a name holds, or the rounds of a `repeat`, in these lanes.
    pub(super) fn forget(&mut self, at: Key, lanes: &[bool]) {
        if let Some(cell) = self.values.get_mut(&at) {
            off(Arc::make_mut(cell).lanes_mut(), lanes);
        }
        if let Some(rounds) = self.steps.get_mut(&at) {
            off(rounds, lanes);
        }
    }

    /// How the sequence stands in this step in this lane.
    pub(super) fn standing(&self, step: Key, lane: usize) -> Standing {
        self.steps.get(&step).map_or(Standing::Not, |of| of[lane])
    }

    /// Now it stands so there, in one of so many lanes.
    pub(super) fn stand(&mut self, step: Key, (lane, lanes): (usize, usize), standing: Standing) {
        let of = self.steps.entry(step);
        of.or_insert_with(|| vec![Standing::Not; lanes])[lane] = standing;
    }

    /// Whether a kernel had the elements of this `for-each`, and so has not told which ones they are.
    pub(super) fn are_untold(&self, instance: usize) -> bool {
        let elements = self.elements.get(&instance).into_iter();
        let mut elements = elements.flat_map(|of| of.iter()).flatten();
        elements.any(|element| element.key == ElementKey::Some)
    }

    /// The elements that a `for-each` has now in the lanes around it that are `active`: the lane
    /// of each, and which lanes have a new one. The state of those that are gone is taken away
    /// (EACH-16, EACH-18).
    pub(super) fn elements_of(
        &mut self,
        instance: usize,
        now: Vec<Element>,
        active: &[bool],
    ) -> (Vec<usize>, Vec<bool>) {
        let (lanes, mut new) = self.lanes_of(instance, now, |of| active[of.around], usize::MAX);
        if let Some(mut came) = self.came.remove(&instance) {
            came.resize(new.len(), false);
            for &lane in &lanes {
                new[lane] |= std::mem::take(&mut came[lane]);
            }
            if came.contains(&true) {
                self.came.insert(instance, came);
            }
        }
        (lanes, new)
    }

    /// The same where the elements have no state, so that only what stands in them would be lost: each lane has one of
    /// these, as if nothing stood, and none is free. One that had a lane behind those takes it along to another.
    pub(super) fn only_elements_of(
        &mut self,
        instance: usize,
        now: Vec<Element>,
    ) -> (Vec<usize>, Vec<bool>) {
        let lanes = now.len();
        self.lanes_of(instance, now, |_| true, lanes)
    }

    /// The elements of a `for-each`, in at most so many lanes. Those of before for which `ends` holds are gone if they
    /// are not among them.
    fn lanes_of(
        &mut self,
        instance: usize,
        now: Vec<Element>,
        ends: impl Fn(&Element) -> bool,
        most: usize,
    ) -> (Vec<usize>, Vec<bool>) {
        #[cfg(test)]
        tests::LOOKS.set(tests::LOOKS.get() + 1);
        self.arranged.remove(&instance);
        let held = self.elements.remove(&instance).unwrap_or_default();
        let mut held = Arc::unwrap_or_clone(held);
        // Most elements come in the order of their lanes, as in the run before: those need no map.
        let mut lanes: Vec<Option<usize>> = Vec::with_capacity(now.len());
        let mut stays = vec![false; held.len()];
        let mut next = 0;
        for element in &now {
            let near = next..held.len().min(next + NEAR);
            let lane = near
                .into_iter()
                .find(|&lane| held[lane].as_ref() == Some(element));
            if let Some(lane) = lane {
                (stays[lane], next) = (true, lane + 1);
            }
            lanes.push(lane);
        }
        let mut before: HashMap<Element, usize, Quick> = HashMap::default();
        for (lane, of) in held
            .iter_mut()
            .enumerate()
            .filter(|&(lane, _)| !stays[lane])
        {
            if let Some(element) = of.take_if(|element| ends(element)) {
                before.insert(element, lane);
            }
        }
        for (element, lane) in now.iter().zip(&mut lanes) {
            if lane.is_none()
                && let Some(there) = before.remove(element)
            {
                held[there] = Some(element.clone());
                *lane = Some(there);
            }
        }
        let mut gone = vec![false; held.len()];
        for &lane in before.values() {
            gone[lane] = true;
        }
        self.take_all_away(instance, 0..usize::MAX, &gone, true);
        if held.len() > most {
            let mut from: Vec<usize> = (0..most).collect();
            let mut free = (0..most).filter(|&lane| held[lane].is_none());
            let free: Vec<usize> = free.by_ref().collect();
            let behind = lanes.iter_mut().flatten().filter(|lane| **lane >= most);
            for (lane, free) in behind.zip(free) {
                held[free] = held[*lane].take();
                from[free] = std::mem::replace(lane, free);
            }
            self.move_lanes(instance, &from, held.len());
            held.truncate(most);
        }
        let mut free = (0..held.len()).filter(|&lane| held[lane].is_none());
        let free: Vec<usize> = free.by_ref().take(now.len()).collect();
        let mut free = free.into_iter();
        let mut new = vec![false; held.len()];
        let lanes = lanes
            .into_iter()
            .zip(now)
            .map(|(lane, element)| {
                lane.unwrap_or_else(|| {
                    let lane = free.next().unwrap_or(held.len());
                    if lane == held.len() {
                        held.push(None);
                        new.push(false);
                    }
                    (held[lane], new[lane]) = (Some(element), true);
                    lane
                })
            })
            .collect();
        self.elements.insert(instance, Arc::new(held));
        self.grow(instance, new.len());
        (lanes, new)
    }

    /// Of the lanes of this instance of a `for-each` without state, and of all that is called from there, these stay, in
    /// this order; there were so many.
    fn move_lanes(&mut self, instance: usize, from: &[usize], many: usize) {
        let mut to = vec![0; many];
        for (lane, &from) in from.iter().enumerate() {
            to[from] = lane;
        }
        let mut inside = vec![instance];
        while let Some(instance) = inside.pop() {
            let range = (instance, 0)..=(instance, usize::MAX);
            for (_, &callee) in self.ways.range(range.clone()) {
                let Some(elements) = self.elements.get_mut(&callee) else {
                    inside.push(callee);
                    continue;
                };
                self.arranged.remove(&callee);
                for element in Arc::make_mut(elements).iter_mut().flatten() {
                    element.around = to[element.around];
                }
            }
            for (_, stood) in self.stood.range_mut(range.clone()) {
                stood.move_lanes(from);
            }
            self.coming
                .extract_if(range.clone(), |_, _| true)
                .for_each(drop);
            for (_, bits) in self.branches.range_mut(range) {
                let bit = |&lane: &usize| bits.get(lane).copied().unwrap_or_default();
                *bits = from.iter().map(bit).collect();
            }
        }
    }

    /// The same cells with the elements of the loops in other lanes: those that two loops, as deep in others as each other,
    /// both have are in the same lane, and any others are not.
    pub(super) fn with_common_lanes(&self) -> Cells {
        let mut out = self.clone();
        let mut known: Vec<HashMap<Element, usize>> = Vec::new();
        let mut inside = vec![(TOP, 0)];
        while let Some((instance, deep)) = inside.pop() {
            for (_, callee) in self.calls(instance) {
                if !self.elements.contains_key(&callee) {
                    inside.push((callee, deep));
                    continue;
                }
                if known.len() == deep {
                    known.push(HashMap::new());
                }
                out.gives_lanes(callee, &mut known[deep]);
                inside.push((callee, deep + 1));
            }
        }
        out
    }

    /// Each element of this instance of a `for-each` goes to its lane there, a new one to the next.
    fn gives_lanes(&mut self, instance: usize, known: &mut HashMap<Element, usize>) {
        let elements = self.elements.remove(&instance).unwrap_or_default();
        let elements = Arc::unwrap_or_clone(elements);
        let free = elements.len();
        let mut from = Vec::new();
        let mut there = Vec::new();
        for (lane, element) in elements.into_iter().enumerate() {
            let Some(element) = element else {
                continue;
            };
            let next = known.len();
            let to = *known.entry(element.clone()).or_insert(next);
            if to >= from.len() {
                from.resize(to + 1, free);
                there.resize(to + 1, None);
            }
            (from[to], there[to]) = (lane, Some(element));
        }
        // One lane more, which is free, for all of which it has none.
        self.grow(instance, free + 1);
        self.take_lanes(instance, &from);
        self.elements.insert(instance, Arc::new(there));
    }

    /// Each lane of this instance of a `for-each`, and of all that is called from there, is now the one that had this
    /// number.
    fn take_lanes(&mut self, instance: usize, from: &[usize]) {
        fn take<T: Clone + Default>(of: &mut Vec<T>, from: &[usize]) {
            let there = |&lane: &usize| of.get(lane).cloned().unwrap_or_default();
            *of = from.iter().map(there).collect();
        }
        self.move_lanes(instance, from, from.iter().max().map_or(0, |lane| lane + 1));
        let mut inside = vec![instance];
        while let Some(instance) = inside.pop() {
            let range = (instance, 0)..=(instance, usize::MAX);
            let calls = self.ways.range(range.clone()).map(|(_, &callee)| callee);
            inside.extend(calls.filter(|callee| !self.elements.contains_key(callee)));
            if let Some(there) = self.lanes_alone(instance) {
                take(there, from);
                take(self.came.entry(instance).or_default(), from);
            }
            for (_, column) in self.values.range_mut(range.clone()) {
                *column = column.over(from).into();
            }
            for (_, computed) in self.computed.range_mut(range.clone()) {
                if let Computed::Each(computed) = computed {
                    take(computed, from);
                }
            }
            for (_, held) in self.readbacks.range_mut(range.clone()) {
                held.take_lanes(from);
            }
            for (_, counts) in self.counts.range_mut(range.clone()) {
                take(counts, from);
            }
            for (_, sums) in self.sums.range_mut(range.clone()) {
                take(sums, from);
            }
            for (_, forced) in self.forced.range_mut(range.clone()) {
                take(forced, from);
            }
            for fading in self.fades.range_mut(range.clone()).flat_map(|(_, of)| of) {
                fading.value = fading.value.over(from);
                take(&mut fading.weight, from);
                take(&mut fading.last, from);
            }
            for (_, retained) in self.retained.range_mut(range.clone()) {
                retained.values = retained.values.over(from);
                take(&mut retained.entries, from);
            }
            for (_, held) in self.automata.range_mut(range.clone()) {
                held.state = held.state.over(from);
                take(&mut held.time, from);
                take(&mut held.owed, from);
                take(&mut held.waiting, from);
                take(&mut held.past, from);
            }
            for (_, taken) in self.taken.range_mut(range.clone()) {
                take(taken, from);
            }
            for (_, standing) in self.steps.range_mut(range.clone()) {
                take(standing, from);
            }
            for (_, unread) in self.unread.range_mut(range) {
                unread.retain_mut(|of| {
                    let there = from.iter().position(|&lane| lane == of.lane);
                    of.lane = there.unwrap_or(of.lane);
                    there.is_some()
                });
            }
            let contexts = ((instance, 0), (0, 0))..((instance + 1, 0), (0, 0));
            for (_, seen) in self.seen.range_mut(contexts) {
                take(seen, from);
            }
        }
        if let Some(came) = self.came.get_mut(&instance) {
            take(came, from);
        }
    }

    /// Whether this instance of a `for-each` has elements.
    pub(super) fn has_any(&self, instance: usize) -> bool {
        let elements = self.elements.get(&instance);
        elements.is_some_and(|of| of.iter().any(Option::is_some))
    }

    /// Whether this instance of a `for-each` has all these elements, each in its lane.
    pub(super) fn has_elements(&self, instance: usize, elements: &[Option<Element>]) -> bool {
        let there = self.elements.get(&instance).map_or(&[][..], |of| &of[..]);
        let mut elements = elements.iter().enumerate();
        elements.all(|(lane, of)| of.is_none() || there.get(lane) == Some(of))
    }

    /// The elements of one instance come to those that another one has: whatever lies in one of their lanes there belongs to
    /// the same element. What comes was not there to the new version. False where two lie in the same lane, or one in
    /// two.
    pub(super) fn come_to(&mut self, instance: usize, elements: &[Option<Element>]) -> bool {
        let there = Arc::make_mut(self.elements.entry(instance).or_default());
        let lanes = there.len().max(elements.len());
        there.resize(lanes, None);
        let known: HashMap<&Element, usize> = (there.iter().enumerate())
            .filter_map(|(lane, of)| Some((of.as_ref()?, lane)))
            .collect();
        let mut comes = Vec::new();
        for (lane, element) in elements.iter().enumerate() {
            let Some(element) = element else {
                continue;
            };
            match (&there[lane], known.get(element)) {
                (_, Some(&other)) if other == lane => {}
                (None, None) => comes.push(lane),
                _ => return false,
            }
        }
        let came = self.came.entry(instance).or_default();
        came.resize(lanes, false);
        for lane in comes {
            (there[lane], came[lane]) = (elements[lane].clone(), true);
        }
        self.grow(instance, lanes);
        true
    }

    /// Gives this instance of a `for-each` and all that is called from there this many lanes; the
    /// new ones have no state.
    pub(super) fn grow(&mut self, instance: usize, lanes: usize) {
        let mut inside = vec![instance];
        while let Some(instance) = inside.pop() {
            let range = (instance, 0)..=(instance, usize::MAX);
            let calls = self.ways.range(range.clone()).map(|(_, &callee)| callee);
            // The lanes of a `for-each` in it are those of its own elements.
            inside.extend(calls.filter(|callee| !self.elements.contains_key(callee)));
            for (_, column) in self.values.range_mut(range.clone()) {
                Arc::make_mut(column).grow(lanes);
            }
            for (_, held) in self.readbacks.range_mut(range.clone()) {
                held.columns().for_each(|column| column.grow(lanes));
            }
            for (_, counts) in self.counts.range_mut(range.clone()) {
                counts.resize(lanes, 0);
            }
            for (_, sums) in self.sums.range_mut(range.clone()) {
                sums.resize(lanes, None);
            }
            for (_, bits) in self.branches.range_mut(range.clone()) {
                bits.resize(lanes, Branch::default());
            }
            for fading in self.fades.range_mut(range.clone()).flat_map(|(_, of)| of) {
                fading.value.grow(lanes);
                fading.weight.resize(lanes, 0.0);
                fading.last.resize(lanes, false);
            }
            for (_, retained) in self.retained.range_mut(range.clone()) {
                retained.values.grow(lanes);
                retained.entries.resize(lanes, Vec::new());
            }
            for (_, standing) in self.steps.range_mut(range.clone()) {
                standing.resize(lanes, Standing::Not);
            }
            for (_, automaton) in self.automata.range_mut(range) {
                automaton.state.grow(lanes);
                automaton.time.resize(lanes, 0);
                automaton.owed.resize(lanes, 0);
                automaton.waiting.resize(lanes, Vec::new());
                automaton.past.resize(lanes, Vec::new());
            }
            let contexts = ((instance, 0), (0, 0))..((instance + 1, 0), (0, 0));
            for (_, seen) in self.seen.range_mut(contexts) {
                seen.resize(lanes, None);
            }
        }
    }

    fn take_away(&mut self, range: Range<Key>, lanes: &[bool]) {
        // Each entry taken away was written before, so a reset costs no more than the writes.
        fn clear<K: Ord + Copy, V>(
            map: &mut BTreeMap<K, V>,
            range: Range<K>,
            mut keep: impl FnMut(&mut V) -> bool,
        ) {
            let inside: Vec<K> = map.range(range).map(|(&k, _)| k).collect();
            for key in inside {
                if !map.get_mut(&key).is_some_and(&mut keep) {
                    map.remove(&key);
                }
            }
        }
        let rest = |column: &mut Column| {
            for (active, &gone) in column.lanes_mut().iter_mut().zip(lanes) {
                *active &= !gone;
            }
            column.active.contains(&true)
        };
        clear(&mut self.values, range.clone(), |cell| {
            rest(Arc::make_mut(cell))
        });
        clear(&mut self.readbacks, range.clone(), |held| {
            let mut some = false;
            for column in held.columns() {
                some |= rest(column);
            }
            some
        });
        clear(&mut self.fades, range.clone(), |cases| {
            cases.retain_mut(|of| rest(&mut of.value));
            !cases.is_empty()
        });
        clear(&mut self.retained, range.clone(), |of| rest(&mut of.values));
        clear(&mut self.automata, range.clone(), |of| {
            off(&mut of.waiting, lanes);
            off(&mut of.past, lanes);
            rest(&mut of.state)
        });
        // Where one lane goes on, the others begin with what a place without state has.
        let some_go_on = lanes.contains(&false);
        clear(&mut self.counts, range.clone(), |held| {
            off(held, lanes);
            some_go_on
        });
        clear(&mut self.sums, range.clone(), |held| {
            off(held, lanes);
            held.iter().any(Option::is_some)
        });
        clear(&mut self.branches, range.clone(), |held| {
            off(held, lanes);
            some_go_on
        });
        clear(&mut self.steps, range.clone(), |held| {
            off(held, lanes);
            some_go_on
        });
        let contexts = (range.start, (0, 0))..(range.end, (0, 0));
        clear(&mut self.seen, contexts, |held| {
            off(held, lanes);
            some_go_on
        });
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use fugator::kernel::Blocks;
    use fugator::{Outcome, Program, Recording, run_in_blocks};

    use super::*;

    thread_local! {
        /// How often the lanes of elements were looked for on this thread.
        pub(super) static LOOKS: Cell<usize> = const { Cell::new(0) };
    }

    fn elements(keys: &[i32]) -> Vec<Element> {
        let of = |&key: &i32| Element {
            around: 0,
            key: ElementKey::Int(key),
            rank: 0,
        };
        keys.iter().map(of).collect()
    }

    /// EACH-21, EACH-26: as long as the keys are the same, the elements are, and nobody looks for their lanes. A
    /// `reset-when` ends them.
    #[test]
    fn elements_that_are_the_same_keep_their_lanes() {
        let ticks = 6;
        for (each, looks) in [
            ("(for-each [x same] (adds x))", 1),
            ("(for-each [x same :key x] (adds x))", 1),
            ("(for-each [x same :key (- late x)] (adds x))", 2),
            // Other values with the same keys.
            ("(for-each [x moved] (adds x))", 1),
            ("(for-each [x same y moved :key x] (adds y))", 1),
            ("(for-each [x moved :key x] (adds x))", ticks),
            ("(for-each [x (append same moved) :key x] (adds x))", ticks),
            ("(for-each [x (take same late)] (adds x))", 2),
            ("(reset-when (= n 3) (for-each [x same] (adds x)))", 2),
            ("(if (= n 3) [0] (for-each [x same] (adds x)))", 1),
            // One look for all elements around it.
            ("(for-each [x same] (sum (for-each [y same] (adds y))))", 2),
        ] {
            let text = format!(
                "(defop adds [(x Int)] -> Int (let [h (+ (prev h 0) x)] h))
                 (let [n (+ (prev n 0) 1) late (if (< n 4) 2 3) same [1 2 3]
                       moved (for-each [x same] (+ x (* 10 n)))] {each})"
            );
            LOOKS.set(0);
            let blocks = Blocks::default();
            let outcome = run_in_blocks(&Program::new(&text), &Recording::ticks(ticks), blocks);
            assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
            assert_eq!(LOOKS.get(), looks, "{text}");
        }
    }

    /// EACH-16, EACH-18: the state of an element ends with it, and its lane is free for another;
    /// one that stays keeps its lane, wherever it stands. So a `for-each` needs no more lanes than
    /// it ever had elements at once.
    #[test]
    fn a_lane_that_is_free_is_used_again() {
        let mut cells = Cells::default();
        let (first, new) = cells.elements_of(1, elements(&[5, 6, 7]), &[true]);
        assert_eq!(new, [true; 3]);
        let state = Column::new(Data::Int(vec![1, 2, 3].into()), vec![true; 3]);
        cells.values.insert((1, 0), state.into());

        let (then, new) = cells.elements_of(1, elements(&[8, 7, 5]), &[true]);
        assert_eq!((then[1], then[2]), (first[2], first[0]));
        assert_eq!(then[0], first[1]);
        let is_new = |lane: usize| lane == first[1];
        assert_eq!(new, [is_new(0), is_new(1), is_new(2)]);
        let kept: Vec<bool> = new.iter().map(|&new| !new).collect();
        assert_eq!(cells.values[&(1, 0)].active[..], kept);

        for tick in 9..99 {
            let (lanes, _) = cells.elements_of(1, elements(&[tick, tick + 1]), &[true]);
            assert!(lanes.iter().all(|&lane| lane < 3));
        }
    }

    /// INCR-19: an element without state keeps what stands in it, and there are never more lanes than elements, so no
    /// limit of the engine comes earlier.
    #[test]
    fn elements_without_state_have_as_many_lanes_as_there_are() {
        let mut cells = Cells::default();
        cells.only_elements_of(1, elements(&[1, 2, 3, 4, 5]));
        for keys in [&[5, 1, 4][..], &[4, 6, 7, 5], &[4], &[], &[4, 5]] {
            let before = cells.elements[&1].clone();
            let (lanes, new) = cells.only_elements_of(1, elements(keys));
            assert_eq!(cells.elements[&1].len(), keys.len());
            for (element, lane) in elements(keys).into_iter().zip(lanes) {
                assert_eq!(new[lane], !before.contains(&Some(element.clone())));
                assert_eq!(cells.elements[&1][lane], Some(element));
            }
        }
    }
}
