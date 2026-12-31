//! What stands from tick to tick (`71-incremental`): an expression that is not small is not computed again as
//! long as nothing has changed that it read when it was computed last (INCR-06, INCR-07).
//!
//! What an expression hangs on is not looked up in the text: the walk writes down what it reads outside of it
//! while it is computed, in this order, also in the bodies of the functions that it calls (INCR-09, INCR-12). In the
//! next tick that needs it, these are computed one after another and compared bit for bit with what they gave
//! then (INCR-10). As long as they are the same, the expression would come to the next of them again: so nothing
//! is computed that it does not need (INCR-01). If all of them are, it gives what it gave then. If one is
//! not, it is computed anew, in those lanes in which that is so.
//!
//! An expression looks at the value of what stands in it by itself, not at what that hangs on. So where that is
//! computed anew and gives the same, everything around it stands.
//!
//! To write down and to compare costs time, too. So an expression that has changed again and again is computed for
//! some ticks without a look at what it reads, and then watched again ([`Restless`]).
//!
//! What stands belongs to its instance and its lane, as a cell does, and ends with them (INCR-19). It is no state, so a
//! `reset-when` leaves it, but not where another version of the program may come: that asks for what only computing
//! leaves behind, as which branches ran. Nothing stands by itself in an instance that is gone with the tick, as that
//! of a `fn` is, nor in the calls that an operator makes of itself (INCR-21).

#[cfg(test)]
mod tests;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use super::cells::Key;
use super::collections::EXPRESSION;
use super::instances::{Lanes, TOP, lasts};
use super::late::Late;
use super::limits::ForALook;
use super::{Task, Walk, both, within};
use crate::column::{Column, Counts, Data, Mask, Raster};
use crate::scope::{Role, Stay};
use crate::time::Moment;

/// How much of two values is compared at most, as [`Data::same`] counts. A larger one counts as changed.
const COMPARED: usize = 1 << 22;

/// How deep a value may lie that is compared: the comparison calls itself for each part. A deeper one counts as
/// changed.
const DEEPEST_COMPARED: usize = 64;

/// How many places something may have read beside those that it reads when its other lanes are computed anew:
/// with more of them all lanes are.
const MOST_READ: usize = 64;

/// How often in a row an expression is found changed before nobody watches it for a while.
const PATIENCE: u32 = 4;

/// For how many ticks nobody watches an expression at first, and at most: a quarter to half a second.
const REST: u64 = 4;
const LONGEST_REST: u64 = 32;

/// An expression that was found changed each time.
#[derive(Clone, Copy, Default)]
pub(super) struct Restless {
    times: u32,
    /// Nobody watches it from the tick after this one up to that one, as [`Cells::ticks`](super::cells::Cells::ticks)
    /// counts them.
    since: u64,
    until: u64,
}

impl Restless {
    /// Whether nobody watches in this tick.
    pub(super) fn rests(&self, tick: u64) -> bool {
        self.since < tick && tick <= self.until
    }

    /// It is found changed once more. Whether nobody watches it for a while from the next tick on.
    pub(super) fn has_changed(&mut self, tick: u64) -> bool {
        self.times = self.times.saturating_add(1);
        let Some(more) = self.times.checked_sub(PATIENCE) else {
            return false;
        };
        // The first rest, then twice as long each time.
        let rest = (REST << more.min(u64::BITS / 2)).min(LONGEST_REST);
        (self.since, self.until) = (tick, tick + rest);
        true
    }
}

/// The value of an expression, and what it read when it was computed.
#[derive(Clone)]
pub(super) struct Stood {
    /// The lanes in which it stands.
    lanes: Vec<bool>,
    /// What it gives there. In other lanes that says nothing.
    value: Arc<Column>,
    /// In the order in which each lane comes to them.
    read: Vec<Read>,
    /// What it has read of the tick.
    of_the_tick: Vec<OfTheTick>,
    /// How many steps it took to compute it in all lanes that needed it.
    steps: u64,
    /// How many of them it made itself, without what may stand in it; none if some of its work is no step, as that of a
    /// kernel and that at texels.
    own: Option<u64>,
    /// How many ticks had been computed when it was, and not only in a few of its lanes.
    computed: u64,
    /// Whether it hangs also on what the cell of its name held ([`super::settling`]), and so stands only as long as that holds
    /// what it gives.
    is_settled: bool,
}

/// What stands once the tick has ended: some of its values come late, and till then nothing is in their place.
#[derive(Clone)]
pub(super) struct Coming {
    stood: Stood,
    /// What it gives, where that is one of them.
    value: Option<Arc<Late>>,
    /// Those that it has read, by their place in the list of all.
    read: Vec<(usize, Arc<Late>)>,
}

impl Coming {
    fn has_come(self) -> Stood {
        let mut stood = self.stood;
        if let Some(late) = self.value {
            stood.value = Arc::clone(late.column());
        }
        for (k, late) in self.read {
            stood.read[k].value = Arc::clone(late.column());
        }
        stood
    }

    /// The same as [`Stood::ends_in`].
    pub(super) fn ends_in(&mut self, lanes: &[bool]) -> bool {
        self.stood.ends_in(lanes)
    }
}

/// What an element or a function has read that no place of the program holds.
#[derive(Clone, Debug)]
enum OfTheTick {
    /// How long the tick is: `tick-dt` and `tick-rate`.
    Length(i128),
    /// This one of [`Outside::reads`](crate::port::Outside::reads).
    Port(usize, Found),
}

/// What an expression has read.
#[derive(Clone)]
struct Read {
    at: Key,
    /// In which of its own lanes it did.
    lanes: Vec<bool>,
    /// The lanes there in which it did.
    there: Mask,
    /// For each of its lanes the one there that it sees; none in its own instance.
    sees: Option<Lanes>,
    value: Arc<Column>,
    /// Whether it needed the value, once it comes to it in all of these lanes: a kernel looks at some that no texel
    /// needs.
    needed: bool,
}

/// What a reader of a port has found, in one lane.
#[derive(Clone, Debug)]
enum Found {
    Message(Column),
    /// Its start value, and that of the port, where that is the one.
    Start(Option<Arc<Column>>),
}

/// What the walk reads at a place for an expression that may stand.
#[derive(Clone)]
struct Noted {
    at: Key,
    there: Mask,
    needed: bool,
}

/// An expression that may stand, from the first look at it up to its value.
#[derive(Clone)]
struct Open {
    at: Key,
    number: usize,
    /// The number of the one in whose function or element it lies, 0 for none.
    around: usize,
    stage: Stage,
    /// The lanes in which it is computed.
    lanes: Vec<bool>,
    noted: Vec<Noted>,
    /// By place, the lanes there that are noted as needed.
    needed: BTreeMap<Key, Vec<bool>>,
    of_the_tick: Vec<OfTheTick>,
    /// Whether one of the noted was only looked at.
    looks: bool,
    /// Whether something in it hangs on more than what it reads.
    moves: bool,
    /// Whether nobody watches it from the next tick on, so that what it reads says nothing.
    rests: bool,
    /// How many steps the tick had made when it began, with those to compare.
    before: u64,
    /// Whether it stands in some of the lanes that need it.
    stands: bool,
    /// How many of the steps since then were for others that may stand in it, and whether it has done work that is no step.
    of_others: u64,
    does_more: bool,
    /// What counted before, where it is computed only for whoever looks into it, and what stands: that stays.
    for_a_look: Option<(ForALook, Option<Stood>)>,
}

#[derive(Clone)]
enum Stage {
    /// So many of what it read are compared; it may stand in these lanes. Whether the next one was asked for.
    Compares(usize, Vec<bool>, bool),
    /// Whether it has begun.
    IsComputed(bool),
}

/// What is done next at an expression that may stand.
pub(super) enum Next {
    /// This is computed first, as a part of the one with this number.
    Reads(Task, usize),
    /// It has its value.
    Stood,
    /// It is computed in these lanes, and has this number. Whether that begins now.
    IsComputed(Mask, usize, bool),
}

/// The expressions that may stand and are begun.
#[derive(Default)]
pub(super) struct Opens {
    of: RefCell<Vec<Open>>,
    /// For each number of one that has begun in this tick that of the one around it; 0 stands for none.
    around: RefCell<Vec<usize>>,
    /// The number of the one of which the walk computes a part.
    now: Cell<usize>,
    /// What was compared in this tick, the value before and that of now, by where the two lie, and whether they are the
    /// same in all lanes: many can read one value.
    compared: RefCell<HashMap<[*const Column; 2], (Compared, bool)>>,
}

/// What is noted for the expressions that are begun, to compare it.
pub(super) struct Notes(Vec<Open>);

impl Notes {
    /// Whether these hold whatever those of the same expressions hold.
    pub(super) fn cover(&self, others: &Notes) -> bool {
        let covers = |(of, other): (&Open, &Open)| {
            let is_there = |(at, lanes): (&Key, &Vec<bool>)| {
                let lanes_here = of.needed.get(at);
                lanes_here.is_some_and(|here| within(lanes, here))
            };
            let hangs_on = |it: &OfTheTick| of.of_the_tick.iter().any(|of| of.is_of_the_same(it));
            // One that moves notes nothing more.
            of.moves
                || !other.moves
                    && other.needed.iter().all(is_there)
                    && other.of_the_tick.iter().all(hangs_on)
        };
        self.0.iter().zip(&others.0).all(covers)
    }
}

/// Two values that were compared. As long as they are held here, no other one can lie where they do.
type Compared = [Arc<Column>; 2];

impl Opens {
    /// From here on the walk computes a part of the one with this number.
    pub(super) fn goes_on_in(&self, number: usize) {
        self.now.set(number);
    }

    pub(super) fn now(&self) -> usize {
        self.now.get()
    }

    pub(super) fn notes(&self) -> Notes {
        Notes(self.of.borrow().clone())
    }

    /// Puts these in the place of those of now, which it gives.
    pub(super) fn exchange(&self, notes: Notes) -> Notes {
        Notes(self.of.replace(notes.0))
    }

    /// Whether the first one is the second or lies in it.
    fn lies_in(&self, mut number: usize, other: usize) -> bool {
        let around = self.around.borrow();
        while number > other {
            number = around[number];
        }
        number == other
    }

    /// Whether these two are the same in all lanes, if someone has found out in this tick.
    fn are_the_same(&self, then: &Arc<Column>, now: &Arc<Column>) -> Option<bool> {
        let compared = self.compared.borrow();
        let found = compared.get(&[Arc::as_ptr(then), Arc::as_ptr(now)]);
        found.map(|&(_, is_same)| is_same)
    }

    fn were_compared(&self, then: &Arc<Column>, now: &Arc<Column>, is_same: bool) {
        let at = [Arc::as_ptr(then), Arc::as_ptr(now)];
        let held = [Arc::clone(then), Arc::clone(now)];
        self.compared.borrow_mut().insert(at, (held, is_same));
    }

    /// Whether the last one that has begun is the one at this place.
    fn is_last(&self, at: Key) -> bool {
        self.of.borrow().last().is_some_and(|open| open.at == at)
    }
}

/// The place in the list of the one with this number.
fn place(opens: &[Open], number: usize) -> usize {
    let place = opens.binary_search_by_key(&number, |open| open.number);
    place.expect("what is computed for it ends before it")
}

/// These lanes without those; what a list does not have is off.
fn without(these: &[bool], those: &[bool]) -> Vec<bool> {
    let of = these.iter().enumerate();
    of.map(|(lane, &on)| on && those.get(lane) != Some(&true))
        .collect()
}

/// The lanes of the one that are on in the other, too; what that does not have is off.
fn of_both(these: &[bool], those: &[bool]) -> Vec<bool> {
    let of = these.iter().enumerate();
    of.map(|(lane, &on)| on && those.get(lane) == Some(&true))
        .collect()
}

/// The lanes that are on in one of them.
fn either(these: &[bool], those: &[bool]) -> Vec<bool> {
    let lanes = 0..these.len().max(those.len());
    let is_on = |of: &[bool], lane: usize| of.get(lane) == Some(&true);
    lanes
        .map(|lane| is_on(these, lane) || is_on(those, lane))
        .collect()
}

impl Walk<'_, '_, '_> {
    /// Whether the value of this node may stand by itself.
    pub(super) fn may_stand(&self, (instance, id): Key) -> bool {
        self.lets_stand
            && self.typed.stays.of[id] == Stay::Stands
            && self.frames[&instance].lets_stand()
            && self.is_watched((instance, id))
    }

    /// Whether what this expression reads is written down in this tick.
    fn is_watched(&self, at: Key) -> bool {
        let restless = self.cells.restless.get(&at);
        !restless.is_some_and(|of| of.rests(self.cells.ticks))
    }

    /// The expression does not stand in any lane, though it was watched. Whether nobody watches it for a while from
    /// the next tick on.
    fn does_not_stand(&mut self, at: Key) -> bool {
        let of = self.cells.restless.entry(at).or_default();
        let rests = of.has_changed(self.cells.ticks);
        if rests {
            self.cells.stood.remove(&at);
        }
        rests
    }

    /// What was begun at this place ends, if it is an expression that may stand: in no lane that needs it has it a value.
    pub(super) fn ends_without_a_value(&mut self, at: Key) {
        if self.lacks_any && self.opens.is_last(at) {
            let open = self.opens.of.borrow_mut().pop().expect("it has begun");
            self.ends_in_time(&open);
            if let Some((before, _)) = open.for_a_look {
                self.ends_for_a_look(before);
            }
            self.cells.stood.remove(&at);
            self.cells.coming.remove(&at);
            self.does_not_stand(at);
        }
    }

    /// What was begun is over: how many steps of the one around it were not its own.
    fn ends_in_time(&self, open: &Open) {
        if let Some(around) = self.opens.of.borrow_mut().last_mut() {
            around.of_others += self.steps + self.looks - open.before;
        }
    }

    /// What the walk computes now is work that no step counts: that of a kernel, or at texels.
    pub(super) fn does_more_than_steps(&self) {
        if let Some(open) = self.opens.of.borrow_mut().last_mut() {
            open.does_more = true;
        }
    }

    /// The expressions that may stand and in which the walk computes now.
    pub(super) fn computed_around(&self) -> Vec<Key> {
        let opens = self.opens.of.borrow();
        let computed = opens
            .iter()
            .filter(|open| matches!(open.stage, Stage::IsComputed(_)));
        computed.map(|open| open.at).collect()
    }

    /// Notes that what the walk computes now hangs on something that has no value, or that moves and was computed ahead:
    /// that does not stand.
    pub(super) fn hangs_on_what_lacks(&self) {
        self.hangs_on(self.opens.now(), None);
    }

    /// What is next at an expression that may stand and that is needed in these lanes, where it has no value yet; it
    /// is a part of the one with this number.
    pub(super) fn stands(
        &mut self,
        at: Key,
        around: usize,
        active: &Mask,
    ) -> Result<Next, &'static str> {
        if !self.opens.is_last(at) {
            self.open(at, around, active);
        }
        loop {
            let (next, stands, asked) = {
                let mut opens = self.opens.of.borrow_mut();
                let open = opens.last_mut().expect("it has begun");
                match &mut open.stage {
                    Stage::IsComputed(has_begun) => {
                        let begins = !std::mem::replace(has_begun, true);
                        let lanes = active.clone();
                        #[cfg(test)]
                        if begins {
                            tests::is_computed(self.tree, at, &lanes);
                        }
                        return Ok(Next::IsComputed(lanes, open.number, begins));
                    }
                    Stage::Compares(next, stands, asked) => (*next, stands.clone(), *asked),
                }
            };
            let read = self.cells.stood[&at].read.get(next).cloned();
            let Some(read) = read.filter(|_| stands.contains(&true)) else {
                return self.gives_what_stands(at, &stands, active);
            };
            // It takes no more than what it saves or what was done to compute this, so no limit counts it.
            self.looks += (EXPRESSION + active.len()) as u64;
            let (stands, task) = self.look_again(at, around, &read, stands, asked);
            let next = next + usize::from(task.is_none());
            let mut opens = self.opens.of.borrow_mut();
            let open = opens.last_mut().expect("it has begun");
            open.stage = Stage::Compares(next, stands, task.is_some());
            if let Some((task, part_of)) = task {
                return Ok(Next::Reads(task, part_of));
            }
        }
    }

    fn open(&mut self, at: Key, around: usize, active: &[bool]) {
        let mut numbers = self.opens.around.borrow_mut();
        if numbers.is_empty() {
            numbers.push(0);
        }
        let number = numbers.len();
        numbers.push(around);
        drop(numbers);
        let stood = self.cells.stood.get(&at).map(|stood| {
            let stands = of_both(active, &stood.lanes);
            let is_as_then = stood.of_the_tick.iter().all(|of| self.is_as_then(of))
                && (!stood.is_settled || self.is_still_held(at, &stood.value, &stands));
            (stands, is_as_then)
        });
        let (stage, rests) = match stood.filter(|(stands, _)| stands.contains(&true)) {
            Some((stands, true)) => (Stage::Compares(0, stands, false), false),
            Some((_, false)) => (Stage::IsComputed(false), self.does_not_stand(at)),
            None => (Stage::IsComputed(false), false),
        };
        if let Stage::Compares(..) = stage {
            // As long as it stands nothing in it says so to those around it.
            for of in &self.cells.stood[&at].of_the_tick {
                self.hangs_on(around, Some(of));
            }
        }
        self.opens.of.borrow_mut().push(Open {
            at,
            number,
            around,
            stage,
            lanes: active.to_vec(),
            noted: Vec::new(),
            needed: BTreeMap::new(),
            of_the_tick: Vec::new(),
            looks: false,
            moves: false,
            rests,
            before: self.steps + self.looks,
            stands: false,
            of_others: 0,
            does_more: false,
            for_a_look: None,
        });
    }

    /// For each lane of this instance the one that it sees at a place in another; none for its own. An error where
    /// that cannot be told.
    fn sees(&self, instance: usize, (owner, node): Key) -> Result<Option<Lanes>, ()> {
        if owner == instance {
            return Ok(None);
        }
        match self.owner(instance, node) {
            (found, Some(lanes)) if found == owner => Ok(Some(lanes)),
            // It was read by a function that came from somewhere else.
            _ if self.frames[&owner].lanes() == 1 => {
                let lanes = self.frames[&instance].lanes();
                Ok(Some(vec![0; lanes].into()))
            }
            _ => Err(()),
        }
    }

    /// Compares what the expression has read with what stands there now: in which of these lanes it may still
    /// stand, or what is to be computed before, as a part of which one.
    fn look_again(
        &self,
        at: Key,
        around: usize,
        read: &Read,
        mut stands: Vec<bool>,
        was_asked: bool,
    ) -> (Vec<bool>, Option<(Task, usize)>) {
        let (owner, node) = read.at;
        stands.resize(self.frames[&at.0].lanes(), false);
        let concerned = of_both(&stands, &read.lanes);
        let sees = match self.frames.has(owner) {
            true => self.sees(at.0, read.at),
            false => Err(()),
        };
        let Ok(sees) = sees else {
            return (without(&stands, &concerned), None);
        };
        // The lane there that it read then, and the one that it would read now.
        let mut lanes = Vec::new();
        let mut pairs = Vec::new();
        for (lane, _) in concerned.iter().enumerate().filter(|&(_, &on)| on) {
            let then = read.sees.as_ref().map_or(lane, |sees| sees[lane]);
            if read.there.get(then) == Some(&true) {
                lanes.push(lane);
                pairs.push([then, sees.as_ref().map_or(lane, |sees| sees[lane])]);
            }
        }
        if lanes.is_empty() {
            return (stands, None);
        }
        let mut there = vec![false; self.frames[&owner].lanes()];
        for &[_, now] in &pairs {
            there[now] = true;
        }
        let task = Task {
            at: read.at,
            active: there.into(),
        };
        let is_there = self.has(read.at, &task.active);
        // Another lane may have been the one that read it.
        let is_sure = read.sees.is_none() || !without(&read.lanes, &concerned).contains(&true);
        let has_its_value_from_a_call = matches!(
            self.scoped.roles[node],
            Role::Param | Role::Arg | Role::Element | Role::Caught
        );
        if !is_there && read.needed && is_sure && !was_asked && !has_its_value_from_a_call {
            let part_of = self.note_for(around, Some(at.0), &task, true);
            return (stands, Some((task, part_of)));
        }
        // Lanes in which it is not there are computed anew, and then say themselves what they read.
        let Some(value) = self.frames[&owner].shared(node) else {
            return (without(&stands, &concerned), None);
        };
        if around != 0 {
            self.note_for(around, Some(at.0), &task, read.needed && is_sure);
        }
        let stay_there = is_there && pairs.iter().all(|&[then, now]| then == now);
        if stay_there && Arc::ptr_eq(value, &read.value) {
            return (stands, None);
        }
        for (&lane, &[then, now]) in lanes.iter().zip(&pairs) {
            let has_it = value.active.get(now) == Some(&true);
            let holds_another =
                || self.holds_another(at, lane, [(&read.value, then), (value, now)]);
            stands[lane] &= !(has_it && holds_another());
        }
        let is_one = value.active.len() == 1 && read.value.active.len() == 1;
        match self.opens.are_the_same(&read.value, value) {
            Some(true) if stay_there => return (stands, None),
            Some(false) if is_one => return (without(&stands, &concerned), None),
            _ => {}
        }
        let has = |lane: usize| value.active.get(lane) == Some(&true);
        let known: Vec<[usize; 2]> = pairs.iter().copied().filter(|&[_, now]| has(now)).collect();
        let same = unchanged(&read.value.data, &value.data, &known);
        let is_same = !same.contains(&false);
        // Two lanes that see the same one compare only that.
        let in_all = value.active == read.value.active && *value.active == *task.active;
        if stay_there && in_all && (is_one || is_same) {
            self.opens.were_compared(&read.value, value, is_same);
        }
        let mut same = same.into_iter();
        for (&lane, &[_, now]) in lanes.iter().zip(&pairs) {
            if !has(now) || !same.next().expect("one for each lane that has a value") {
                stands[lane] = false;
            }
        }
        (stands, None)
    }

    /// Whether the value that the expression had in this lane holds a raster of the first of these, of which the second
    /// one has another in its place, with the same texels: only a new value holds that one. Which one it is matters after
    /// a swap that changes its size (SWAP-64).
    fn holds_another(&self, at: Key, lane: usize, read: [(&Column, usize); 2]) -> bool {
        let given = &self.cells.stood[&at].value.data;
        if !given.has_rasters() || !read[0].0.data.has_rasters() {
            return false;
        }
        let [then, now] = read.map(|(of, lane)| of.data.rasters(lane));
        let others = then.iter().map(Raster::identity).zip(&now);
        let mut others = others.filter(|(then, now)| !then.is(now)).peekable();
        if others.peek().is_none() {
            return false;
        }
        let given = given.rasters(lane);
        others.any(|(then, _)| given.iter().any(|raster| then.is(raster)))
    }

    /// The expression has its value in the lanes in which it stands, and is computed in the others.
    fn gives_what_stands(
        &mut self,
        at: Key,
        stands: &[bool],
        active: &Mask,
    ) -> Result<Next, &'static str> {
        let (instance, id) = at;
        let stood = &self.cells.stood[&at];
        let (value, own) = (Arc::clone(&stood.value), stood.own);
        let all_stand = stands == &active[..] && value.active == *active;
        if stands.contains(&true) {
            self.weigh(at, &value)?;
        }
        let is_for_a_look = self.is_computed_for_a_look(at, (&value, own), [stands, active]);
        if is_for_a_look {
            // It has a value, and that is computed anew in all lanes.
            let is_known = without(&self.cells.stood[&at].lanes, active).contains(&true);
            let stood = match all_stand || !is_known {
                true => self.cells.stood.remove(&at),
                false => None,
            };
            self.cells.restless.remove(&at);
            let before = (self.begins_for_a_look(), stood.filter(|_| all_stand));
            return Ok(self.begins_in(at, active, |open| {
                open.for_a_look = Some(before);
            }));
        }
        let stood = &self.cells.stood[&at];
        let rest = without(active, stands);
        let is_known = without(&stood.lanes, &rest).contains(&true);
        if stands.contains(&true) {
            self.is_seen_to_stand(at, stands);
            let frame = self.frames.get_mut(&instance).expect("it computes");
            if frame.computed(id).is_none() && value.active[..] == *stands {
                frame.share(id, value);
            } else {
                let mut value = Column::clone(&value);
                value.grow(stands.len());
                value.active = stands.into();
                frame.set(id, value);
            }
        }
        if !is_known {
            // It makes room for the next value before that arises.
            self.cells.stood.remove(&at);
        }
        if !rest.contains(&true) {
            self.cells.restless.remove(&at);
            let open = self.opens.of.borrow_mut().pop().expect("it has begun");
            self.ends_in_time(&open);
            return Ok(Next::Stood);
        }
        let rests = !stands.contains(&true) && self.does_not_stand(at);
        Ok(self.begins_in(at, &rest, |open| {
            open.rests = rests;
            open.stands = stands.contains(&true);
        }))
    }

    /// The last one that was begun is computed in these lanes.
    fn begins_in(&mut self, at: Key, lanes: &[bool], more: impl FnOnce(&mut Open)) -> Next {
        #[cfg(test)]
        tests::is_computed(self.tree, at, lanes);
        debug_assert!(
            self.opens.is_last(at),
            "what is computed for it ends before it"
        );
        let mut opens = self.opens.of.borrow_mut();
        let open = opens.last_mut().expect("it has begun");
        open.lanes = lanes.to_vec();
        open.stage = Stage::IsComputed(true);
        more(open);
        Next::IsComputed(lanes.into(), open.number, true)
    }

    /// The value of the expression at this place is computed: it stands from now on.
    pub(super) fn stands_from_now_on(&mut self, at: Key) {
        let mut open = self.opens.of.borrow_mut().pop().expect("it has begun");
        debug_assert_eq!(open.at, at, "what is computed for it ends before it");
        self.ends_in_time(&open);
        let of_a_look = open.for_a_look.take();
        if let Some((before, stood)) = of_a_look {
            self.ends_for_a_look(before);
            if let Some(stood) = stood {
                // The same value once more: the one before stays, as those that have read it know that one.
                let frame = self.frames.get_mut(&at.0).expect("it computes");
                frame.share(at.1, Arc::clone(&stood.value));
                self.cells.stood.insert(at, stood);
                return;
            }
        }
        if open.rests {
            return;
        }
        let steps = self.steps + self.looks - open.before;
        self.cells.coming.remove(&at);
        let mut own = (!open.does_more).then(|| steps.saturating_sub(open.of_others));
        let stood = self.cells.stood.remove(&at);
        if let Some(stood) = stood.as_ref().filter(|_| open.stands) {
            own = own.zip(stood.own).map(|(now, before)| now.max(before));
        }
        // To compute it in some lanes can take as long as in all of them, as each step goes over all.
        let in_all = stood.as_ref().map_or(0, |stood| stood.steps);
        let is_in_vain = open.stands && steps > in_all / 4 * 3;
        if open.stands && !is_in_vain {
            self.cells.restless.remove(&at);
        }
        let steps = if open.stands { in_all } else { steps };
        let computed = match &stood {
            Some(stood) if open.stands && !is_in_vain => stood.computed,
            _ => self.cells.ticks,
        };
        let stands = self.all_that_stands(at, (open, steps, own, computed), stood);
        if (is_in_vain || stands.is_none()) && self.does_not_stand(at) {
            return;
        }
        match stands {
            Some(coming) if coming.value.is_some() || !coming.read.is_empty() => {
                self.cells.coming.insert(at, coming);
            }
            of_now => self.cells.stood.extend(of_now.map(|of| (at, of.stood))),
        }
    }

    /// What comes late has come: so all of this stands from now on.
    pub(super) fn stand_with_what_came(&mut self) {
        let coming = std::mem::take(&mut self.cells.coming).into_iter();
        let come = coming.map(|(at, coming)| (at, coming.has_come()));
        self.cells.stood.extend(come);
    }

    /// The column of this node, or one that says nothing where its value comes late, and that value.
    fn shared_or_late(&self, (instance, id): Key) -> Option<(Arc<Column>, Option<Arc<Late>>)> {
        let frame = &self.frames[&instance];
        match frame.late(id) {
            Some(late) => {
                let nothing = Column::new(Data::Unit(vec![()]), [true]);
                Some((nothing.into(), Some(Arc::clone(late))))
            }
            None => Some((Arc::clone(frame.shared(id)?), None)),
        }
    }

    /// What was computed now, with what stood before in other lanes; none where it does not stand.
    fn all_that_stands(
        &self,
        at: Key,
        (mut open, steps, own, computed): (Open, u64, Option<u64>, u64),
        before: Option<Stood>,
    ) -> Option<Coming> {
        let instance = at.0;
        let (value, late) = self.shared_or_late(at)?;
        if open.moves || !can_stand(&value.data) || self.strays.contains(&at) {
            return None;
        }
        for of in &mut open.of_the_tick {
            if let OfTheTick::Port(read, Found::Start(start)) = of {
                let read = &self.scoped.outside.reads[*read];
                let at_the_port = read.init.is_none().then(|| read.start(self.scoped, TOP).1);
                let now = at_the_port.and_then(|node| self.frames[&TOP].shared(node));
                *start = now.cloned().or(start.take());
            }
        }
        let mut read = Vec::with_capacity(open.noted.len());
        let mut late_ones = Vec::new();
        for noted in open.noted {
            let sees = self.sees(instance, noted.at).ok()?;
            let (value, late) = self.shared_or_late(noted.at)?;
            late_ones.extend(late.map(|late| (read.len(), late)));
            read.push(Read {
                at: noted.at,
                lanes: match sees {
                    None => noted.there.to_vec(),
                    Some(_) => open.lanes.clone(),
                },
                there: noted.there,
                sees,
                value,
                needed: noted.needed,
            });
        }
        let stood = Stood {
            lanes: open.lanes,
            value,
            read,
            of_the_tick: open.of_the_tick,
            steps,
            own,
            computed,
            is_settled: self.settles.contains(&at),
        };
        let mut now = Coming {
            stood,
            value: late,
            read: late_ones,
        };
        // What comes late has one lane.
        let is_of_now = now.value.is_none() && now.read.is_empty();
        let Some(mut before) = before.filter(|_| is_of_now) else {
            return Some(now);
        };
        before.lanes = without(&before.lanes, &now.stood.lanes);
        // Lanes that this tick has not come to have not looked at it.
        let is_as_then = before.of_the_tick.iter().all(|of| self.is_as_then(of));
        if before.lanes.contains(&true) && is_as_then {
            now.stood = now.stood.beside(before);
        }
        Some(now)
    }

    /// Notes that what the walk computes now needs this, which a node of this instance asks for: it is then a part of
    /// the expression with this number.
    pub(super) fn note(&self, instance: usize, task: &Task) -> usize {
        match self.opens.now() {
            0 => 0,
            now => self.note_for(now, Some(instance), task, true),
        }
    }

    /// Notes what a node needs before it does anything, while the walk computes a part of what may stand: where that
    /// is there already, no one asks for it any more.
    pub(super) fn note_what_it_begins_with(&self, at: Key, active: &Mask) {
        let (instance, id) = at;
        if self.opens.now() == 0 {
            return;
        }
        if self.typed.stays.of[id] == Stay::Moves {
            self.note_what_moves(id, self.slower(instance, id).is_some());
            return;
        }
        let mut needs = Vec::new();
        self.needs(at, active, &mut needs);
        if let Role::If { condition, .. } = self.scoped.roles[id] {
            needs.splice(..0, Task::each(instance, [condition], active));
        }
        for task in needs {
            self.note_for(
                self.opens.now(),
                Some(instance),
                &self.of_the_owner(task),
                true,
            );
        }
    }

    /// Notes that a kernel looks at a value outside of its delegate.
    pub(super) fn note_for_a_kernel(&self, task: &Task, needed: bool) {
        self.note_for(self.opens.now(), None, task, needed);
    }

    /// Notes that what the walk computes now hangs on more than what it reads: on this node, which moves. Whether
    /// that stands in the body of an `every-when`.
    pub(super) fn note_what_moves(&self, node: usize, is_slower: bool) {
        let of = match self.scoped.roles[node] {
            Role::Moment(Moment::TickDt | Moment::TickRate) if !is_slower => {
                Some(OfTheTick::Length(self.turn.lapse().dt))
            }
            Role::Read(read) | Role::Fired(read) => {
                let found = self.found_at(read).map(|found| match found {
                    Some(message) => Found::Message(message),
                    None => Found::Start(None),
                });
                found.ok().map(|found| OfTheTick::Port(read, found))
            }
            _ => None,
        };
        self.hangs_on(self.opens.now(), of.as_ref());
    }

    /// The expression with this number and those around it hang on this, or on more than can be written down.
    fn hangs_on(&self, mut number: usize, of: Option<&OfTheTick>) {
        let mut opens = self.opens.of.borrow_mut();
        while number != 0 {
            let k = place(&opens, number);
            let open = &mut opens[k];
            match of {
                None => open.moves = true,
                Some(of) if open.of_the_tick.iter().any(|it| it.is_of_the_same(of)) => {}
                Some(of) => open.of_the_tick.push(of.clone()),
            }
            number = open.around;
        }
    }

    /// What this reader finds in one lane.
    fn found_at(&self, read: usize) -> Result<Option<Column>, &'static str> {
        let read = &self.scoped.outside.reads[read];
        self.read_from(read, &[true])
    }

    /// The same where that decides whether the tick reads it once more: what stands counts as read, too.
    fn found_again(&self, read: usize) -> Result<Option<Column>, &'static str> {
        self.turn
            .has_run(self.scoped, &self.scoped.outside.reads[read]);
        self.found_at(read)
    }

    fn is_as_then(&self, of: &OfTheTick) -> bool {
        match of {
            OfTheTick::Length(length) => *length == self.turn.lapse().dt,
            OfTheTick::Port(read, then) => match (then, self.found_again(*read)) {
                (Found::Start(_), Ok(None)) => true,
                (Found::Message(then), Ok(Some(now))) => {
                    unchanged(&then.data, &now.data, &[[0, 0]])[0]
                }
                (Found::Start(Some(then)), Ok(Some(now))) => {
                    unchanged(&then.data, &now.data, &[[0, 0]])[0]
                }
                _ => false,
            },
        }
    }

    /// Notes for the expression with this number and those around it that a value is read, which a node of this
    /// instance asks for, or a function. The number of the one of which that value is a part.
    fn note_for(&self, mut number: usize, from: Option<usize>, task: &Task, needed: bool) -> usize {
        while number != 0 {
            if self.is_a_part(from, task.at, number) {
                return number;
            }
            let mut opens = self.opens.of.borrow_mut();
            let k = place(&opens, number);
            opens[k].note(task, needed);
            number = opens[k].around;
        }
        0
    }

    /// Whether a value is a part of the expression with this number: whatever a call or an element in it computes
    /// is, and what is small in its text.
    fn is_a_part(&self, from: Option<usize>, (instance, node): Key, number: usize) -> bool {
        if self
            .opens
            .lies_in(self.frames[&instance].made_for(), number)
        {
            return true;
        }
        let opens = self.opens.of.borrow();
        let (own, root) = opens[place(&opens, number)].at;
        from == Some(own)
            && instance == own
            && root < node
            && node < self.scoped.ends[root]
            && self.typed.stays.of[node] == Stay::Part
    }
}

impl OfTheTick {
    fn is_of_the_same(&self, other: &OfTheTick) -> bool {
        match (self, other) {
            (OfTheTick::Length(_), OfTheTick::Length(_)) => true,
            (OfTheTick::Port(read, _), OfTheTick::Port(other, _)) => read == other,
            _ => false,
        }
    }
}

impl Open {
    fn note(&mut self, task: &Task, needed: bool) {
        if self.moves || self.rests || !task.active.contains(&true) {
            return;
        }
        let known = self.needed.get_mut(&task.at);
        let is_known =
            |known: &Vec<bool>| known.len() == task.active.len() && within(&task.active, known);
        if known.as_deref().is_some_and(is_known) {
            return;
        }
        // Each lane comes to it once.
        let there: Mask = match known.as_deref() {
            Some(known) => without(&task.active, known).into(),
            None => task.active.clone(),
        };
        let is_there = |noted: &Noted| noted.at == task.at && within(&there, &noted.there);
        match needed {
            true => {
                if self.looks {
                    // One that was looked at in more lanes says something of the others.
                    let is_all = |noted: &Noted| within(&noted.there, &there);
                    let says_more = |noted: &Noted| noted.at != task.at || !is_all(noted);
                    self.noted.retain(|noted| noted.needed || says_more(noted));
                }
                match known {
                    Some(known) => super::add(known, &task.active),
                    None => {
                        self.needed.insert(task.at, task.active.to_vec());
                    }
                }
            }
            false if self.noted.iter().any(is_there) => return,
            false => self.looks = true,
        }
        self.noted.push(Noted {
            at: task.at,
            there,
            needed,
        });
    }
}

impl Stood {
    /// How many steps it saved in the last of so many ticks: those that it took before, or none if it was computed.
    pub(super) fn saved(&self, ticks: u64) -> u64 {
        match self.computed + 1 < ticks {
            true => self.steps,
            false => 0,
        }
    }

    /// These lanes end. Whether it stands nowhere else.
    pub(super) fn ends_in(&mut self, lanes: &[bool]) -> bool {
        self.lanes = without(&self.lanes, lanes);
        !self.lanes.contains(&true)
    }

    /// Each lane is from now on the one that had this number.
    pub(super) fn move_lanes(&mut self, from: &[usize]) {
        let stands = |&lane: &usize| self.lanes.get(lane) == Some(&true);
        let lanes: Vec<bool> = from.iter().map(stands).collect();
        let mut value = Column::clone(&self.value);
        let most = from.iter().max().map_or(0, |&lane| lane + 1);
        value.grow(most.max(value.active.len()));
        self.value = Arc::new(value.over(from));
        self.lanes = lanes;
        let stay = from.iter().enumerate().all(|(lane, &from)| lane == from);
        for read in &mut self.read {
            // What it has read has the numbers of then.
            read.sees = match &read.sees {
                None => (!stay).then(|| from.into()),
                Some(sees) => {
                    let saw = |&lane: &usize| sees.get(lane).copied().unwrap_or_default();
                    Some(from.iter().map(saw).collect())
                }
            };
            let has_read = |&lane: &usize| read.lanes.get(lane) == Some(&true);
            read.lanes = from.iter().map(has_read).collect();
        }
    }

    /// The same with what stood before in other lanes.
    fn beside(mut self, mut before: Stood) -> Stood {
        let stands = either(&self.lanes, &before.lanes);
        let is_settled = self.is_settled || before.is_settled;
        // Both have found the same: what is there now.
        let mut of_the_tick = std::mem::take(&mut self.of_the_tick);
        before
            .of_the_tick
            .retain(|of| !of_the_tick.iter().any(|other| other.is_of_the_same(of)));
        of_the_tick.append(&mut before.of_the_tick);
        before.read.retain_mut(|read| {
            let lanes = of_both(&read.lanes, &before.lanes);
            // Of what lies in another instance no one knows which lane has read it: maybe none of those that are left.
            read.needed &= read.sees.is_none() || within(&read.lanes, &lanes);
            read.lanes = lanes;
            read.lanes.contains(&true)
        });
        // Mostly the other lanes were looked at in this tick, and so they have their values in the same columns.
        let is_in_the_column = within(&before.lanes, &self.value.active);
        let is_the_same = |(now, then): (&Read, &Read)| {
            now.at == then.at && now.sees == then.sees && within(&then.there, &now.value.active)
        };
        if is_in_the_column
            && self.read.len() == before.read.len()
            && self.read.iter().zip(&before.read).all(is_the_same)
        {
            let read = self.read.into_iter().zip(before.read).map(|(now, then)| {
                let mut needed = now.needed && then.needed;
                needed |= now.needed && within(&then.there, &now.there);
                needed |= then.needed && within(&now.there, &then.there);
                Read {
                    lanes: either(&now.lanes, &then.lanes),
                    there: either(&now.there, &then.there).into(),
                    needed,
                    ..now
                }
            });
            return Stood {
                read: read.collect(),
                lanes: stands,
                value: self.value,
                of_the_tick,
                steps: self.steps,
                own: self.own,
                computed: self.computed,
                is_settled,
            };
        }
        if before.read.len() > MOST_READ + self.read.len() {
            return Stood {
                of_the_tick,
                is_settled,
                ..self
            };
        }
        let value = match is_in_the_column {
            true => self.value,
            false => {
                let mut value = Some(Column::clone(&before.value));
                let mut now = Column::clone(&self.value);
                // Where it stood before and has no value now, that is what stood.
                now.active = of_both(&now.active, &stands).into();
                Column::keep(&mut value, now);
                Arc::new(value.expect("it holds what was put there"))
            }
        };
        before.read.extend(self.read);
        Stood {
            read: before.read,
            lanes: stands,
            value,
            of_the_tick,
            steps: self.steps,
            own: self.own,
            computed: self.computed,
            is_settled,
        }
    }
}

/// Whether a value may stand: no function, which reads where it stands, and nothing that is there for a tick only.
fn can_stand(data: &Data) -> bool {
    each_part(data, |part, _| {
        matches!(part, Data::Raster(_)) || is_compared(part)
    })
}

/// Whether two values of this kind are compared bit for bit.
fn is_told_by_its_bits(data: &Data) -> bool {
    each_part(data, |part, deep| {
        deep < DEEPEST_COMPARED && is_compared(part)
    })
}

/// Whether this holds of the value and of all that is in it, each with how deep it lies.
fn each_part(data: &Data, holds: impl Fn(&Data, usize) -> bool) -> bool {
    let mut todo = vec![(data, 0)];
    while let Some((part, deep)) = todo.pop() {
        if !holds(part, deep) {
            return false;
        }
        todo.extend(parts_of(part).into_iter().map(|part| (part, deep + 1)));
    }
    true
}

/// Whether the bits say all of a value but for its parts: not on the GPU (INCR-11), and of no function. A kind of value
/// that comes to the engine later is to have its line here.
fn is_compared(data: &Data) -> bool {
    match data {
        Data::Int(_)
        | Data::Float(_)
        | Data::Bool(_)
        | Data::String(_)
        | Data::Keyword(_)
        | Data::Unit(_)
        | Data::ShowTime(_)
        | Data::Duration(_)
        | Data::Civil(..)
        | Data::Id(_)
        | Data::Size(_)
        | Data::Record(_)
        | Data::Case(_)
        | Data::List(_)
        | Data::Pool(_)
        | Data::Score(_) => true,
        Data::Function(_)
        | Data::Events(_)
        | Data::TexelPlace(_)
        | Data::Raster(_)
        | Data::Audio(_)
        | Data::Layout(_)
        | Data::ToWrite(_)
        | Data::OscMessage(_)
        | Data::Away(_) => false,
    }
}

/// The parts of a value that is made of others.
fn parts_of(data: &Data) -> Vec<&Data> {
    match data {
        Data::Record(_) => data.fields().iter().collect(),
        Data::Case(_) => {
            let cases = data.names_of_cases().map_or(0, |names| names.parts.len());
            let payloads = (0..cases).flat_map(|case| data.payload(case).1);
            payloads.collect()
        }
        Data::List(lists) => vec![&*lists.of],
        Data::Pool(pools) => vec![&*pools.values.of],
        Data::Score(scores) => scores.iter().flat_map(|score| score.pieces()).collect(),
        _ => Vec::new(),
    }
}

/// For each entry whether the value in this lane is the one in the lane beside it (INCR-10). A raster is only where
/// it was not computed anew, and so is all else that lies on the GPU (INCR-11).
pub(super) fn unchanged(then: &Data, now: &Data, lanes: &[[usize; 2]]) -> Vec<bool> {
    match (then, now) {
        // What it reads where it is called the expression has read, too (INCR-12).
        (Data::Function(a), Data::Function(b)) => {
            let same = |&[i, j]: &[usize; 2]| a[i] == b[j] && lasts(b[j].origin.instance);
            lanes.iter().map(same).collect()
        }
        (Data::Raster(a), Data::Raster(b)) => {
            let same = |&[i, j]: &[usize; 2]| {
                a[i].size == b[j].size && std::ptr::eq(a[i].texels(), b[j].texels())
            };
            lanes.iter().map(same).collect()
        }
        // Mostly a tick has none.
        (Data::Events(a), Data::Events(b)) => {
            let none = |&[i, j]: &[usize; 2]| a[i].values.is_empty() && b[j].values.is_empty();
            lanes.iter().map(none).collect()
        }
        (Data::Score(a), Data::Score(b))
            if lanes.iter().all(|&[i, j]| Arc::ptr_eq(&a[i], &b[j])) =>
        {
            vec![true; lanes.len()]
        }
        (Data::Record(_), Data::Record(_)) => {
            let mut same = vec![true; lanes.len()];
            for (a, b) in then.fields().iter().zip(now.fields()) {
                same = both(&same, &unchanged(a, b, lanes));
            }
            same
        }
        (Data::List(a), Data::List(b)) if Arc::ptr_eq(&a.of, &b.of) => {
            let same = |&[i, j]: &[usize; 2]| a.spans[i] == b.spans[j];
            lanes.iter().map(same).collect()
        }
        (Data::List(a), Data::List(b)) if is_told_by_its_bits(then) && lanes.len() == 1 => {
            // Mostly a long list that differs does so at its ends.
            let [(first, length), (other, others)] = [a.spans[lanes[0][0]], b.spans[lanes[0][1]]];
            if length != others {
                return vec![false];
            }
            let ends = [0, length / 2, length.saturating_sub(1)];
            let ends = ends.map(|k| [first + k, other + k]);
            let is_same = length == 0
                || !unchanged(&a.of, &b.of, &ends).contains(&false) && {
                    let mut left = COMPARED;
                    then.same(now, lanes, Counts::BitsAndPast, &mut left)[0] && left > 0
                };
            vec![is_same]
        }
        _ if is_told_by_its_bits(then) && is_told_by_its_bits(now) => {
            let mut left = COMPARED;
            let same = then.same(now, lanes, Counts::BitsAndPast, &mut left);
            match left {
                0 => vec![false; lanes.len()],
                _ => same,
            }
        }
        _ => vec![false; lanes.len()],
    }
}
