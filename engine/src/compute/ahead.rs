//! What a tick computes ahead of the walk, outside the clock of samples: the expressions of the body and of the names in it
//! that are made of numbers, with their state and with the operators that they call. Of all of them together a kernel is
//! made, as of a sample ([`super::samples`]), and of that a list of small steps, which a tick goes through once. What they
//! give the walk finds there as if it had computed it, and it computes the rest: what is no number, what acts, and what
//! has no kernel.
//!
//! What the cells hold changes only at the end of the tick, as with the walk. The first tick computes the walk alone, and
//! so it does one that brings a number to a cell that is not finite, one that reads something else than numbers from a port
//! that is not as it was, and one behind a swap where a body has still to run. Both ways give the same bits.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Range;
use std::sync::Arc;

use super::cells::Cells;
use super::costs::of_small;
use super::held::{Held, What};
use super::instances::TOP;
use super::kernel::{At, Body, Builder, MOST_OF_A_TICK, NO_KERNEL, STEPS};
use super::pooled::{Elements, Notes, State, Wrote};
use super::samples::{Fed, Feed, LOOPS, Lasted, OfASample, Row, Way, Ways};
use super::small::{kind_of, small_of};
use super::{Task, Walk};
use crate::check::Unfinished;
use crate::column::{Column, Data};
use crate::kernel::{By, Scalar, Step};
use crate::port::Owner;
use crate::scope::{Role, Stay, Target};
use crate::time::Moment;

/// How many ticks go by without another try at most after there was no way, as a power of two; and the same after one that
/// did not fit any more.
const LONGEST: u32 = 10;
/// One has fitted for long if it did for so many times the ticks that go by before there is another.
const FOR_LONG: u64 = 8;

/// How many steps a tick computes anew at most for an expression that stands as long as nothing in it changes: to look
/// whether something has takes the walk about as long. And how many for all of them together.
const MOST_ANEW: u64 = 1 << 11;
const MOST_ANEW_IN_ALL: u64 = 1 << 14;
/// After how many more steps it looks whether there are too many already.
const STEPS_BETWEEN_LOOKS: u64 = 1 << 8;

/// How many nodes a tick writes out at most in the bodies of elements, and how many more for each node of the program. The
/// walk goes through such a body once for all elements, but to write it out takes about a microsecond for each node of
/// each element, all in one tick. As many go into expressions that have no kernel in the end, over all tries at one: after
/// that it leaves every expression to the walk that would write out more, but for those that had one.
const MOST_WRITTEN_OUT: usize = 1 << 13;
const WRITTEN_FOR_A_NODE: usize = 8;

/// How many steps are made in the time that a tick can give for that on average, and at how many parts the builder looks.
const STEPS_FOR_A_TICK: u64 = 64;
const PARTS_FOR_A_TICK: u64 = 1 << 8;

/// How many steps come behind those of an expression for what it gives, and at how many parts the builder looks for a node:
/// about so many.
const BEHIND_ONE: usize = 5;
const PARTS_OF_A_NODE: usize = 4;
/// Where a program is larger than one kernel, an expression of more nodes is taken apart: the walk computes what stands
/// around its parts, and the kernel as many of these as it has room for.
const PIECE: usize = MOST_OF_A_TICK / 64;
/// How often an expression that has made the kernel too large is taken apart, and into how many parts at least.
const TAKEN_APART: usize = 4;
const INTO: usize = 16;
/// At how many parts all tries at one kernel look, beside twice as many as the largest one of them: a tick waits for all
/// of them, and to look at so many takes some fifty milliseconds. After that nothing is taken apart any more; after twice
/// as many a last one takes only what had a kernel before, and after four times as many there is none.
const MOST_LOOKED: usize = 1 << 18;

/// After how many parts nothing is taken apart any more, where a try looked at so many at most.
fn enough(most: usize) -> usize {
    #[cfg(test)]
    if tests::ONE_TRY_IS_ENOUGH.get() {
        return most / 3;
    }
    MOST_LOOKED + 2 * most
}

/// After how many ticks what they have left comes to the cells at the latest, so that no count is too large for 32 bits.
pub(super) const MOST_OPEN: u32 = 1 << 20;

/// Of an expression of the time that has more nodes than these nobody looks whether another one says the same.
const MOST_WORDS: usize = 64;

/// What a tick leaves to the walk.
#[derive(Default)]
pub(super) struct Beside {
    /// These expressions of the body and of its names.
    left: BTreeSet<usize>,
    /// How many steps there is room for.
    room: usize,
    /// Those that read nothing but the time.
    of_the_time: Arc<OfTheTime>,
    /// Whether it leaves all loops to it.
    without_loops: bool,
    /// Of what may stand, or moves, and has begun how many steps a tick made before it, and how many of them in what moves;
    /// and at which step it has looked at them last.
    begun: BTreeMap<At, (u64, u64)>,
    looked_at: u64,
    /// How many of the steps so far lie in what moves, and how many in what may stand.
    moves: u64,
    anew: u64,
    /// How many nodes are written out by now in the bodies of elements, and how many can be.
    written: usize,
    most_written: usize,
    /// How many nodes the code up to each node takes with those of the operators that it calls ([`Walk::sizes`]).
    sizes: Arc<Vec<usize>>,
    /// The expression that the name of each binding gives in the end ([`Walk::behind_names`]).
    behind: Arc<Vec<usize>>,
    tried: Tried,
    /// Whether the expression that it goes through had a kernel in the try before.
    had_one: bool,
    /// The node at which it has found out last that there is no kernel.
    fails_at: Option<At>,
}

/// What the steps of a tick need to know of the whole program: for each island the same.
#[derive(Debug)]
pub(crate) struct OfAll {
    /// See [`Walk::sizes`] and [`Walk::behind_names`].
    sizes: Arc<Vec<usize>>,
    behind: Arc<Vec<usize>>,
    /// What lies in no island, and of that what lies in no expression of `main` either, such as the operators.
    in_no_island: Vec<Range<usize>>,
    shared: Vec<Range<usize>>,
}

/// The expressions that read nothing but the time.
#[derive(Default)]
struct OfTheTime {
    /// All of them: a number that hangs on the time is another one in the next tick.
    all: BTreeSet<usize>,
    /// Of the smallest ones that give a number one that says the same, and what they hang on.
    numbers: BTreeMap<usize, (usize, HangsOn)>,
}

/// What an expression of the time hangs on.
#[derive(Clone, Copy, Default)]
struct HangsOn {
    /// When the tick is.
    now: bool,
    /// How long it is.
    length: bool,
}

impl OfTheTime {
    /// Those that the walk computes ahead of the steps.
    fn computed(&self) -> BTreeSet<usize> {
        self.numbers.values().map(|of| of.0).collect()
    }
}

/// What the tries at one kernel leave to the next one: how many nodes they have written out for nothing, and which
/// expressions had a kernel.
#[derive(Clone, Default)]
struct Tried {
    in_vain: usize,
    had_one: BTreeSet<usize>,
}

/// The way of an island, and when it is made.
#[derive(Default)]
pub(super) struct Ahead {
    way: Option<Arc<OfATick>>,
    /// Before this tick it is not taken, and none is made.
    from: u64,
    /// How often in a row there was none, or it had to be left alone.
    failed: u32,
    /// How often there was another one shortly before it, for how many ticks it has fitted, and for how many in a row it
    /// has not by now.
    before: u32,
    hits: u64,
    misses: u64,
}

/// What a tick computes ahead.
struct OfATick {
    way: Way,
    /// For each node one more than its number among what the way gives, 0 for all others.
    numbers: Vec<u32>,
    /// Whether something may ask for what a slower part adds up.
    adds_up: bool,
    /// Those of its cells that the walk reads.
    shown: Vec<usize>,
}

/// What some ticks have computed ahead one after the other and not brought to the cells, where nothing else reads it: the
/// row behind the last one, how many ticks there were before the first, and how long they were.
#[derive(Clone)]
pub(super) struct Open {
    of: Arc<OfATick>,
    row: Row,
    before: u64,
    lasted: Lasted,
}

impl Cells {
    /// Brings to the cells what the ticks before have computed ahead, for someone who reads them.
    pub(super) fn settle(&mut self) {
        if let Some(open) = self.open.take() {
            let (of, begins) = (open.of, (open.before, &open.lasted));
            self.take_over(&of.way, &open.row, begins, of.adds_up);
        }
    }

    /// The same for someone who only looks at them.
    pub(crate) fn settled(&self) -> Cow<'_, Cells> {
        let mut cells = Cow::Borrowed(self);
        if self.open.is_some() {
            cells.to_mut().settle();
        }
        cells
    }
}

/// The same in the tick that is computed.
pub(super) struct Computed {
    of: Arc<OfATick>,
    row: Row,
    before: u64,
    lasted: Lasted,
    /// Which of the values that it gives the walk has asked for.
    asked: Vec<bool>,
    /// Whether the frame has all that every tick needs ([`Walk::brings_what_is_needed`]).
    is_brought: bool,
}

impl Computed {
    fn number(&self, node: usize) -> Option<usize> {
        (self.of.numbers.get(node).copied().unwrap_or(0) as usize).checked_sub(1)
    }
}

/// What a try gives, with the expressions for which there was no room.
struct Tries {
    built: Built,
    without_room: Vec<usize>,
    tried: Tried,
}

/// The kernel of a tick, or what more the walk has to compute.
enum Built {
    /// These have no kernel, but what stands in them may have one.
    Left(Vec<usize>),
    /// This one has made it too large, or what comes behind all of them.
    TooLarge(Option<usize>),
    Kernel(Box<OfASample>),
}

/// What of a program the walk computes and not the kernel: these expressions, and of those of them that are whole all that
/// stands in them, too.
#[derive(Default)]
struct Left {
    all: BTreeSet<usize>,
    whole: BTreeSet<usize>,
}

impl Left {
    fn whole(&mut self, nodes: impl IntoIterator<Item = usize>) {
        for node in nodes {
            self.all.insert(node);
            self.whole.insert(node);
        }
    }
}

/// Whether it is a number, or a record, a vector or a list of such.
fn is_of_numbers(held: &Held) -> bool {
    let mut todo = vec![held];
    while let Some(held) = todo.pop() {
        match &held.what {
            What::Value => {}
            What::Record(of) => todo.extend(&of.fields),
            // One without any may be that of events.
            What::Items(of) if !of.elements.is_empty() => todo.extend(&of.elements),
            _ => return false,
        }
    }
    true
}

impl Fed {
    /// Whether it is that of a tick, and not of a sample.
    pub(super) fn is_of_a_tick(&self) -> bool {
        self.beside.is_some()
    }
}

impl Builder<'_, '_, '_, '_> {
    fn what_is_beside(&self) -> Option<&Beside> {
        self.fed.as_ref()?.beside.as_ref()
    }

    /// Whether it makes the kernel of a tick, and not of a sample.
    pub(super) fn is_of_a_tick(&self) -> bool {
        self.what_is_beside().is_some()
    }

    /// The node that the walk computes ahead for this one, since it reads nothing but the time: in the body of an
    /// `every-when` the length of the tick is another one.
    pub(super) fn is_of_the_time_alone(&self, at: At) -> Option<usize> {
        let of = &self.what_is_beside()?.of_the_time;
        let &(node, on) = of.numbers.get(&at.1)?;
        (!on.length || self.slower(at).is_none()).then_some(node)
    }

    pub(super) fn of_the_time(&mut self, node: usize) -> Result<Held, &'static str> {
        let value = self.walk.now().computed((TOP, node)).data.clone();
        let numbers = self.what_is_beside().map(|of| &of.of_the_time.numbers);
        let feed = match numbers.is_some_and(|of| of[&node].1.now) {
            true => Feed::OfTheTime(node),
            false => Feed::OfTheLength(node),
        };
        self.fed_by(feed, value).map(Held::of_step)
    }

    /// Whether a tick can compute this node ahead, if it is the kernel of one.
    pub(super) fn can_be_in_a_tick(&self, (body, node): At) -> Result<(), &'static str> {
        let Some(beside) = self.what_is_beside() else {
            return Ok(());
        };
        let typed = self.walk.typed;
        let is_left = body == 0 && beside.left.contains(&node)
            || typed.gpu_values.contains_key(&node)
            || typed.on_the_gpu.contains_key(&node)
            || matches!(
                self.walk.scoped.roles[node],
                Role::Send { .. } | Role::Look { .. } | Role::Silence | Role::Nothing
            );
        if is_left {
            return Err(NO_KERNEL);
        }
        let scoped = self.walk.scoped;
        match &scoped.roles[node] {
            // It would be written out without an end.
            Role::Call { defop, .. } if self.walk.is_recursive(scoped.defops[*defop].node) => {
                Err(NO_KERNEL)
            }
            // What it writes down in the end asks for this, too.
            Role::EveryWhen { .. } => self.clock_of((body, node)).map(|_| ()),
            _ => Ok(()),
        }
    }

    /// Notes that the steps of this node begin, in the kernel of a tick.
    pub(super) fn begins_in_a_tick(&mut self, at: At) {
        let stay = self.stay_in_a_tick(at);
        let steps = self.made;
        let beside = self.fed.as_mut().and_then(|fed| fed.beside.as_mut());
        if let Some(beside) = beside
            && matches!(stay, Some(Stay::Stands | Stay::Moves))
        {
            beside.begun.entry(at).or_insert((steps, beside.moves));
        }
    }

    /// Whether this node may stand. What reads the length of the tick does so for the walk, but no two ticks need to have
    /// the same.
    fn stay_in_a_tick(&self, (_, node): At) -> Option<Stay> {
        let beside = self.what_is_beside();
        match beside.is_some_and(|of| of.of_the_time.all.contains(&node)) {
            true => Some(Stay::Moves),
            false => self.walk.typed.stays.of.get(node).copied(),
        }
    }

    /// Whether the tick computes all of it anew, though the walk would do so only where something has changed: if that
    /// takes few steps, but for those that every tick computes.
    pub(super) fn ends_in_a_tick(&mut self, at: At) -> Result<(), &'static str> {
        let stay = self.stay_in_a_tick(at);
        let steps = self.made;
        let beside = self.fed.as_mut().and_then(|fed| fed.beside.as_mut());
        let Some(beside) = beside else {
            return Ok(());
        };
        let Some((from, moved)) = beside.begun.remove(&at) else {
            return Ok(());
        };
        if stay == Some(Stay::Moves) {
            beside.moves = moved.saturating_add(steps.saturating_sub(from));
            return Ok(());
        }
        let moves = beside.moves.saturating_sub(moved);
        let anew = steps.saturating_sub(from.saturating_add(moves));
        beside.anew = beside.anew.saturating_add(anew);
        match anew > MOST_ANEW || beside.anew > MOST_ANEW_IN_ALL {
            true => Err(NO_KERNEL),
            false => Ok(()),
        }
    }

    /// Whether one of these, which wait for one another, may stand and has made too many steps already: its end would say so,
    /// but only once all of it was written out, and that takes room and time from others. It is the last one of them then.
    pub(super) fn has_too_many_anew(&mut self, todo: &mut Vec<At>) -> bool {
        let steps = self.made;
        let stays = &self.walk.typed.stays.of;
        let beside = self.fed.as_mut().and_then(|fed| fed.beside.as_mut());
        let Some(beside) = beside.filter(|of| of.looked_at.abs_diff(steps) >= STEPS_BETWEEN_LOOKS)
        else {
            return false;
        };
        beside.looked_at = steps;
        // The steps of what moves count as such only once that has ended.
        let of_the_time = &beside.of_the_time.all;
        let moves = |at: &At| stays.get(at.1) == Some(&Stay::Moves) || of_the_time.contains(&at.1);
        let moving = beside.begun.iter().filter(|(at, _)| moves(at));
        let last = moving.map(|(_, &(from, _))| from).max();
        let has_too_many = |at: &At| {
            let Some(&(from, moved)) = beside.begun.get(at).filter(|_| !moves(at)) else {
                return false;
            };
            let of_it = beside.moves.saturating_sub(moved);
            let anew = steps.saturating_sub(from.saturating_add(of_it));
            anew > MOST_ANEW && last.is_none_or(|last| last < from)
        };
        let which = todo.iter().rposition(has_too_many);
        todo.truncate(which.map_or(todo.len(), |k| k + 1));
        which.is_some()
    }

    /// So many bodies with this code come next, one for each element of a list that this node goes over.
    pub(super) fn writes_out(
        &mut self,
        (body, _): At,
        base: usize,
        many: usize,
    ) -> Result<(), &'static str> {
        self.times = self.bodies[body].times.saturating_mul(many);
        self.can_be_written_out(base, self.times)
    }

    /// Notes one with this code, if it is one of those or is called in them.
    pub(super) fn is_written_out(&mut self, base: usize) -> Result<(), &'static str> {
        if self.times == 1 {
            return Ok(());
        }
        self.can_be_written_out(base, 1)?;
        let nodes = self.walk.scoped.ends[base] - base;
        if let Some(beside) = self.fed.as_mut().and_then(|fed| fed.beside.as_mut()) {
            beside.written += nodes;
        }
        #[cfg(test)]
        tests::note_written(nodes);
        Ok(())
    }

    /// Whether a tick has room for so many of them, each with the operators that it calls.
    fn can_be_written_out(&self, base: usize, many: usize) -> Result<(), &'static str> {
        let Some(of) = self.what_is_beside() else {
            return Ok(());
        };
        let nodes = of.sizes[self.walk.scoped.ends[base]] - of.sizes[base];
        let all = of.written.saturating_add(nodes.saturating_mul(many));
        match all > of.most_written || of.tried.in_vain > of.most_written && !of.had_one {
            true => Err(NO_KERNEL),
            false => Ok(()),
        }
    }

    /// Notes that there is no kernel because of this node.
    pub(super) fn fails_in_a_tick(&mut self, (body, node): At) {
        // One that stands for all elements of a list says the node that gives the list.
        let nodes = self.walk.tree.nodes().len();
        let at = (body, node.checked_sub(nodes).unwrap_or(node));
        if let Some(beside) = self.fed.as_mut().and_then(|fed| fed.beside.as_mut()) {
            beside.fails_at = Some(at);
        }
    }

    /// What has no kernel where this expression has none: that, and in it all that stands around the node where this
    /// showed, or around a name that is left to the walk. Else a program that is nested deeply would be looked at once for
    /// each expression around that one.
    fn what_fails(&mut self, node: usize, why: Option<&'static str>) -> Vec<usize> {
        let beside = self.fed.as_mut().and_then(|fed| fed.beside.as_mut());
        let at = beside.and_then(|of| of.fails_at.take());
        let Some(at) = at.filter(|_| why.is_some()) else {
            return vec![node];
        };
        let inside = node + 1..self.walk.scoped.ends[node];
        let mut found = BTreeSet::from([node]);
        // One where only the whole became too large may have one by itself.
        if why == Some(NO_KERNEL) && at.0 == 0 && inside.contains(&at.1) {
            found.insert(at.1);
        }
        let names = self.names_left_in(node).map(|name| (0, name));
        for at in names.chain([at]) {
            for ((body, around), _) in self.around(at) {
                if body == 0 && inside.contains(&around) && !found.insert(around) {
                    break;
                }
            }
        }
        found.into_iter().collect()
    }

    /// The names in this expression that stand for one that is left to the walk.
    fn names_left_in(&self, node: usize) -> impl Iterator<Item = usize> {
        let (scoped, beside) = (self.walk.scoped, self.what_is_beside());
        (node..scoped.ends[node]).filter(move |&node| match scoped.roles[node] {
            Role::Name(used) => beside.is_some_and(|beside| {
                let binding = scoped.uses[used].binding;
                let of = [scoped.bindings[binding].expression, beside.behind[binding]];
                of.iter().any(|of| beside.left.contains(of))
            }),
            _ => false,
        })
    }

    /// Whether each step from this one on is a small one, or none, or one of a loop.
    fn are_small(&self, from: usize) -> bool {
        let has_loops = self.what_is_beside().is_some_and(|of| !of.without_loops);
        self.steps[from..].iter().all(|step| match step {
            Step::Literal(_)
            | Step::Outside(_)
            | Step::Texel(_)
            | Step::Mark
            | Step::With(..)
            | Step::Give(..) => true,
            Step::Loop(_)
            | Step::State(..)
            | Step::While(..)
            | Step::Next(..)
            | Step::After(..) => has_loops,
            step => small_of(step, |of| (0, kind_of(self.zero(of))), 0).is_some(),
        })
    }
}

impl<'t> Walk<'t, '_, '_> {
    /// Computes ahead what this tick can, for the walk over these expressions.
    pub(super) fn compute_ahead(
        &mut self,
        code: Range<usize>,
        roots: &[usize],
        ways: &mut Ways,
    ) -> Result<(), &'static str> {
        let ahead = &mut ways.ahead;
        let now = self.turn.since;
        let is_on = match &self.turn.by {
            By::Cpu(blocks) => blocks.ahead,
            By::Device(_) => true,
        };
        let can_be = is_on
            && self.cells.ran()
            && now >= ahead.from
            && !self.turn.samples
            // Whoever looks wants to see what each expression gives by itself.
            && !self.is_walked_for_a_look()
            // To make a way asks for all that the program reads, also in a branch that no tick has taken since.
            && !self.turn.post.book.is_read()
            && self.cells.forced.is_empty()
            && self.cells.unread.is_empty()
            && self.typed.unfinished == Unfinished::default();
        if !can_be || ahead.way.is_none() {
            self.cells.settle();
        }
        if !can_be {
            return Ok(());
        }
        let way = match &ahead.way {
            Some(way) => Arc::clone(way),
            None => {
                let mut looked = 0;
                match self.way_of_a_tick(code, roots, &mut looked) {
                    Ok(way) => Arc::clone(ahead.way.insert(Arc::new(way))),
                    Err(_) => {
                        ahead.waits(now, looked);
                        return Ok(());
                    }
                }
            }
        };
        let row = match self.is_the_same_way(&way.way) {
            true => {
                let length = self.turn.lapse();
                let is_as_long = self.cells.open.as_ref().is_some_and(|open| {
                    Arc::ptr_eq(&open.of, &way) && open.lasted.is_as_long(length)
                });
                let nodes = || way.way.of_the_time(is_as_long);
                self.compute_these(nodes().map(of_the_top).collect())?;
                let row = self.row_for(&way, is_as_long);
                nodes().for_each(|node| self.forget(node));
                row
            }
            false => None,
        };
        let Some((mut row, before, lasted)) = row else {
            self.cells.settle();
            ahead.misses += 1;
            let to_make_one = way.way.many_steps() / STEPS_FOR_A_TICK;
            if ahead.misses >= to_make_one.max(1 << ahead.before) {
                // One that was there for long says nothing about the next one.
                ahead.before = match ahead.hits > FOR_LONG * ahead.misses {
                    true => 0,
                    false => (ahead.before + 1).min(LONGEST),
                };
                (ahead.way, ahead.hits, ahead.misses) = (None, 0, 0);
            }
            return Ok(());
        };
        ahead.misses = 0;
        ahead.hits += 1;
        let (costs, by) = (self.turn.costs, &self.turn.by);
        let begins = |row: &mut Row| way.way.begins(row);
        let read = |_: &_, _: &_| unreachable!("a tick computes such a time by itself");
        if !of_small(costs, by, way.way.costs(), read, &mut row, begins) {
            // The steps have left nothing yet.
            self.cells.open = Some(Open {
                of: way,
                row,
                before,
                lasted,
            });
            self.cells.settle();
            ahead.waits(now, 0);
            return Ok(());
        }
        ahead.failed = 0;
        #[cfg(test)]
        tests::note(0);
        let asked = vec![false; way.way.given().len()];
        self.ahead = Some(Computed {
            of: way,
            row,
            before,
            lasted,
            asked,
            is_brought: false,
        });
        Ok(())
    }

    /// The row before this tick, how many ticks there were before those that it has seen, and how long these were: that
    /// behind the last tick, if it was this way, else one of what the cells hold. None where the way does not fit any more.
    fn row_for(&mut self, way: &Arc<OfATick>, is_as_long: bool) -> Option<(Row, u64, Lasted)> {
        let length = self.turn.lapse();
        match self.cells.open.take() {
            Some(mut open) if Arc::ptr_eq(&open.of, way) => {
                match self.goes_on_with(&mut open.row, &way.way, is_as_long) {
                    Some(()) => {
                        open.lasted.goes_on(&way.way, &mut open.row, length);
                        Some((open.row, open.before, open.lasted))
                    }
                    None => {
                        self.cells.open = Some(open);
                        None
                    }
                }
            }
            open => {
                self.cells.open = open;
                self.cells.settle();
                let row = self.row_of(&way.way)?;
                Some((row, self.cells.ticks, self.cells.lasted(&way.way, length)))
            }
        }
    }

    /// Whether this expression of the top level is computed ahead.
    pub(super) fn is_ahead(&self, node: usize) -> bool {
        let ahead = self.ahead.as_ref();
        ahead.is_some_and(|of| of.number(node).is_some())
    }

    /// What it gives, if it is: now the walk needs it.
    pub(super) fn what_is_ahead(
        &mut self,
        (instance, node): super::cells::Key,
    ) -> Option<Arc<Column>> {
        let ahead = self.ahead.as_mut().filter(|_| instance == TOP)?;
        let number = ahead.number(node)?;
        ahead.asked[number] = true;
        #[cfg(test)]
        tests::note(1);
        let data = ahead.of.way.given()[number].made.data(&ahead.row);
        self.is_computed_in_one_go((instance, node));
        Some(Arc::new(Column::new(data, vec![true])))
    }

    /// Takes over all that every tick needs before a kernel is made: what that reads from outside and is not there yet
    /// is computed first, and then it is made once more.
    pub(super) fn brings_what_is_needed(&mut self) {
        let Some(ahead) = self.ahead.as_mut().filter(|ahead| !ahead.is_brought) else {
            return;
        };
        ahead.is_brought = true;
        let of = Arc::clone(&ahead.of);
        for given in of.way.given().iter().filter(|given| given.is_needed()) {
            let at = (TOP, given.node);
            if self.column(at).is_none()
                && let Some(column) = self.what_is_ahead(at)
            {
                let frame = self.frames.get_mut(&TOP).expect("it computes");
                frame.share(given.node, column);
            }
        }
    }

    /// Brings to the cells what the tick has computed ahead.
    pub(super) fn leave_what_is_ahead(&mut self) {
        if let Some(ahead) = self.ahead.take() {
            let Computed {
                of,
                mut row,
                before,
                lasted,
                ..
            } = ahead;
            of.way.ends(&mut row, &ahead.asked);
            self.tells_others(&of.way, &row);
            self.cells
                .shows(&of.way, &row, &of.shown, self.cells.ticks + 1);
            let is_long = of.way.many(&row) >= MOST_OPEN;
            self.cells.open = Some(Open {
                of,
                row,
                before,
                lasted,
            });
            if is_long {
                self.cells.settle();
            }
        }
    }

    /// Makes the way of a tick.
    fn way_of_a_tick(
        &mut self,
        code: Range<usize>,
        roots: &[usize],
        looked: &mut usize,
    ) -> Result<OfATick, &'static str> {
        let of_the_time = Arc::new(self.what_reads_the_time_alone(&code)?);
        let way = self.way_beside(&code, roots, &of_the_time, looked);
        let nodes = of_the_time.computed().into_iter();
        nodes.for_each(|node| self.forget(node));
        way
    }

    /// As if nothing had computed this node yet: what stands looks at what is computed in it.
    fn forget(&mut self, node: usize) {
        let frame = self.frames.get_mut(&TOP).expect("it computes");
        frame.forget(node..self.scoped.ends[node]);
    }

    /// What the walk asks for in this expression, as far as it lies in it, before it has computed anything there.
    fn asks_in(&mut self, node: usize) -> Vec<usize> {
        // These begin before they ask for something.
        let begins = matches!(
            self.scoped.roles[node],
            Role::Read(_)
                | Role::Fired(_)
                | Role::Content { .. }
                | Role::Reads(_)
                | Role::Sequence(_)
                | Role::States { .. }
                | Role::StateTime(_)
        );
        if begins {
            return Vec::new();
        }
        let mut needs = Vec::new();
        self.needs((TOP, node), &[true].into(), &mut needs);
        let inside = node + 1..self.scoped.ends[node];
        let needs = needs.into_iter().map(|task| task.at);
        let needs = needs.filter(|&(of, k)| of == TOP && inside.contains(&k));
        needs.map(|(_, k)| k).collect()
    }

    /// The expressions that a tick may compute ahead, each with whether every tick needs it: those of these, and in place
    /// of one that is left to the walk those that it asks for.
    fn can_be_ahead(&mut self, roots: &[usize], left: &Left) -> Vec<(usize, bool)> {
        let mut all = Vec::new();
        let first = roots.iter().rev().map(|&root| (root, true, false));
        let mut todo: Vec<(usize, bool, bool)> = first.collect();
        while let Some((node, is_needed, in_what_stands)) = todo.pop() {
            if left.whole.contains(&node) {
                continue;
            }
            let stay = self.typed.stays.of[node];
            // Of what may stand the walk notes what it reads: only what moves can be there without that.
            let is_left = left.all.contains(&node) || in_what_stands && stay != Stay::Moves;
            match &self.scoped.roles[node] {
                Role::Body { bound, body } if is_needed || is_left => {
                    let body = body.iter().rev();
                    todo.extend(body.map(|&k| (k, is_needed, in_what_stands)));
                    let bound = bound.iter().rev();
                    todo.extend(bound.map(|&k| (k, false, in_what_stands)));
                }
                Role::Literal
                | Role::Constant(_)
                | Role::Name(_)
                | Role::Param
                | Role::Fn { .. }
                | Role::Bare { .. }
                | Role::Prev { .. } => {
                    if self.scoped.cell_of(node).is_some() && !in_what_stands {
                        all.push((node, is_needed || self.scoped.eager[node]));
                    }
                }
                _ if is_left => {
                    let in_what_stands = in_what_stands || stay == Stay::Stands;
                    let asked = self.asks_in(node).into_iter().rev();
                    todo.extend(asked.map(|k| (k, false, in_what_stands)));
                }
                _ => all.push((node, is_needed || self.scoped.eager[node])),
            }
        }
        all.retain(|(node, _)| !left.all.contains(node));
        all
    }

    /// Takes apart those of these expressions that have more nodes than a piece, down to such pieces, and leaves what stands
    /// around those to the walk: not where most of it is what a single node does, such as a call of a large operator.
    fn takes_apart(&mut self, nodes: Vec<usize>, piece: usize, sizes: &[usize], left: &mut Left) {
        let size = |of: usize, ends: &[usize]| sizes[ends[of]] - sizes[of];
        let mut todo = nodes;
        while let Some(node) = todo.pop() {
            let nodes = size(node, &self.scoped.ends);
            if nodes <= piece {
                continue;
            }
            let inside = match &self.scoped.roles[node] {
                Role::Body { bound, body } => bound.iter().chain(body.iter()).copied().collect(),
                _ => self.asks_in(node),
            };
            let of_them = inside.iter().map(|&k| size(k, &self.scoped.ends));
            if nodes.saturating_sub(of_them.sum()) <= (piece / 2).max(1) {
                left.all.insert(node);
                todo.extend(inside);
            }
        }
    }

    /// The names whose cells something reads in this code that is not computed ahead, as these numbers of the nodes say.
    fn names_read_beside(&self, code: &Range<usize>, numbers: &[u32]) -> BTreeSet<usize> {
        let mut names = BTreeSet::new();
        let mut node = code.start;
        while node < code.end {
            if numbers[node] != 0 {
                node = self.scoped.ends[node];
                continue;
            }
            if let Role::Prev {
                target: Target::Name(used),
                ..
            } = self.scoped.roles[node]
            {
                names.insert(self.scoped.bindings[self.scoped.uses[used].binding].name);
            }
            node += 1;
        }
        names
    }

    fn way_beside(
        &mut self,
        code: &Range<usize>,
        roots: &[usize],
        of_the_time: &Arc<OfTheTime>,
        looked: &mut usize,
    ) -> Result<OfATick, &'static str> {
        let mut left = Left::default();
        let mut without_loops = false;
        let of_all = self.of_all();
        let (sizes, behind) = (Arc::clone(&of_all.sizes), Arc::clone(&of_all.behind));
        let mut tried = Tried::default();
        let (mut room, mut too_large, mut most) = (MOST_OF_A_TICK / 16 * 15, 0, 0);
        let mut is_the_last = false;
        let all = self.can_be_ahead(roots, &left).into_iter().map(|of| of.0);
        let all: Vec<_> = all.collect();
        let nodes = all.iter().map(|&k| sizes[self.scoped.ends[k]] - sizes[k]);
        if nodes.fold(0, usize::saturating_add) > MOST_OF_A_TICK / 4 * 3 {
            self.takes_apart(all, PIECE, &sizes, &mut left);
        }
        loop {
            // The last one may need another without what only it has shown, but not one for each of many.
            if *looked / 4 > enough(most) {
                return Err(STEPS);
            }
            let all = self.can_be_ahead(roots, &left);
            let beside = || Beside {
                left: left.all.clone(),
                room,
                of_the_time: Arc::clone(of_the_time),
                without_loops,
                most_written: MOST_WRITTEN_OUT + WRITTEN_FOR_A_NODE * self.tree.nodes().len(),
                sizes: Arc::clone(&sizes),
                behind: Arc::clone(&behind),
                tried: tried.clone(),
                ..Beside::default()
            };
            let (tries, parts) =
                self.built(|builder| builder.tries_a_tick(code, &all, beside()))?;
            // Each try goes through all nodes of the program as well.
            let parts = parts + self.tree.nodes().len();
            *looked = looked.saturating_add(parts);
            #[cfg(test)]
            tests::note_tried(parts);
            most = parts.max(most);
            let is_enough = *looked > enough(most);
            let Tries {
                built,
                without_room,
                tried: so_far,
            } = tries?;
            tried = so_far;
            let is_a_kernel = matches!(built, Built::Kernel(_));
            if !is_a_kernel && is_the_last {
                return Err(STEPS);
            }
            if !is_a_kernel && *looked / 2 > enough(most) {
                // One of those for which there were steps.
                is_the_last = true;
                let all = all.iter().map(|of| of.0);
                left.whole(all.filter(|node| !tried.had_one.contains(node)));
                match built {
                    Built::Left(more) => left.whole(more),
                    Built::TooLarge(node) => {
                        left.whole(node);
                        room /= 2;
                    }
                    Built::Kernel(_) => {}
                }
                continue;
            }
            // There may be room for parts of what has none as a whole.
            let known = left.all.len();
            if !is_enough {
                self.takes_apart(without_room.clone(), PIECE, &sizes, &mut left);
            }
            let is_apart = left.all.len() > known;
            let whole = without_room.into_iter();
            let whole: Vec<_> = whole.filter(|node| !left.all.contains(node)).collect();
            left.whole(whole);
            if is_apart && is_a_kernel {
                continue;
            }
            match built {
                Built::Left(more) if is_enough => left.whole(more),
                Built::Left(more) => left.all.extend(more),
                Built::TooLarge(Some(node)) => {
                    too_large += 1;
                    let nodes = sizes[self.scoped.ends[node]] - sizes[node];
                    if too_large <= TAKEN_APART && !is_enough {
                        self.takes_apart(vec![node], (nodes / INTO).max(1), &sizes, &mut left);
                    }
                    if !left.all.contains(&node) {
                        left.whole([node]);
                    }
                }
                Built::TooLarge(None) => room /= 2,
                Built::Kernel(of) => {
                    let way = match self.way_of(*of) {
                        Err(LOOPS) if !without_loops => {
                            without_loops = true;
                            continue;
                        }
                        way => way?,
                    };
                    if way.is_empty() && way.given().is_empty() {
                        return Err(NO_KERNEL);
                    }
                    let others = way.others_in();
                    if !others.is_empty() {
                        let is_in = |&node: &usize| {
                            let nodes = node..self.scoped.ends[node];
                            let name = self.scoped.cell_of(node);
                            let is_in = |at: &usize| nodes.contains(at) || name == Some(*at);
                            others.iter().any(is_in)
                        };
                        let more: Vec<_> = all.iter().map(|of| of.0).filter(is_in).collect();
                        if more.is_empty() {
                            return Err(NO_KERNEL);
                        }
                        left.all.extend(more);
                        continue;
                    }
                    let mut numbers = vec![0; self.tree.nodes().len()];
                    for (k, given) in (1..).zip(way.given()) {
                        numbers[given.node] = k;
                    }
                    let shown = way.cells_of(&self.names_read_beside(code, &numbers));
                    return Ok(OfATick {
                        way,
                        numbers,
                        adds_up: !self.scoped.slower.is_empty(),
                        shown,
                    });
                }
            }
        }
    }

    fn of_all(&self) -> &'t OfAll {
        self.scoped.of_all.get_or_init(|| {
            let islands = self.scoped.outside.islands.iter().map(|of| of.node);
            let without = |mut nodes: Vec<usize>| {
                nodes.sort_unstable();
                let mut from = 0;
                let mut rest: Vec<_> = nodes
                    .into_iter()
                    .map(|of| std::mem::replace(&mut from, self.scoped.ends[of])..of)
                    .collect();
                rest.push(from..self.tree.nodes().len());
                rest
            };
            let main = self.scoped.main(self.tree);
            OfAll {
                sizes: Arc::new(self.sizes()),
                behind: Arc::new(self.behind_names()),
                in_no_island: without(islands.clone().collect()),
                shared: without(islands.chain(main).collect()),
            }
        })
    }

    /// How many nodes stand before each node, and behind the last one, where each call counts as the body of the operator
    /// that it takes, or of the `fn` with that name: at least so many are written out for the code between two nodes. An
    /// operator that calls itself, and a method, whose instance the types say, count once.
    fn sizes(&self) -> Vec<usize> {
        let nodes = self.tree.nodes().len();
        let calls =
            |of: Range<usize>| of.filter_map(|node| Some((node, self.body_called_at(node)?)));
        // Of each such body the size, once it is known, and before that whether it is being looked at.
        let mut known: BTreeMap<usize, usize> = BTreeMap::new();
        let mut is_begun = BTreeSet::new();
        for (_, first) in calls(0..nodes) {
            let mut todo = vec![first];
            while let Some(&base) = todo.last() {
                let code = base..self.scoped.ends[base];
                if is_begun.insert(base) {
                    todo.extend(
                        calls(code)
                            .map(|of| of.1)
                            .filter(|of| !is_begun.contains(of)),
                    );
                    continue;
                }
                todo.pop();
                if !known.contains_key(&base) {
                    let called = calls(code.clone()).filter_map(|of| known.get(&of.1));
                    let size = called.fold(code.len(), |size, more| size.saturating_add(*more));
                    known.insert(base, size);
                }
            }
        }
        let mut sizes = vec![0_usize; nodes + 1];
        for (node, base) in calls(0..nodes) {
            sizes[node + 1] = known[&base];
        }
        let mut before = 0_usize;
        for (k, size) in sizes.iter_mut().enumerate() {
            before = before
                .saturating_add(usize::from(k > 0))
                .saturating_add(*size);
            *size = before;
        }
        sizes
    }

    /// Of each binding the expression that its name gives, also where that is a name for another one bound before it.
    fn behind_names(&self) -> Vec<usize> {
        let mut behind: Vec<usize> = Vec::with_capacity(self.scoped.bindings.len());
        for of in &self.scoped.bindings {
            let another = match self.scoped.roles[of.expression] {
                Role::Name(used) => behind.get(self.scoped.uses[used].binding).copied(),
                _ => None,
            };
            behind.push(another.unwrap_or(of.expression));
        }
        behind
    }

    /// The operator that this node calls, or the function for which the name that it calls stands.
    fn body_called_at(&self, node: usize) -> Option<usize> {
        match self.scoped.roles[node] {
            Role::Call { defop, .. } => Some(self.scoped.defops[defop].node),
            Role::Apply(used) => {
                let place = self.scoped.function_behind(self.tree, used)?;
                match self.scoped.roles[place] {
                    Role::Bare { defop, .. } => Some(self.scoped.defops[defop].node),
                    _ => Some(place),
                }
            }
            _ => None,
        }
    }

    /// The expressions that read nothing but the time. For a time is none, the walk computes the smallest ones that give a
    /// number ahead of the steps, each once that stands there several times, and the steps the rest.
    fn what_reads_the_time_alone(
        &mut self,
        code: &Range<usize>,
    ) -> Result<OfTheTime, &'static str> {
        /// What a node reads that reads nothing else, and whether steps can compute it of numbers.
        type Reads = Option<(HangsOn, bool)>;
        // Without what the others compute: they may be many, and each of them comes here.
        let of_all = self.of_all();
        let here = match self.turn.owner {
            Owner::Island(_) => {
                let (before, behind) = of_all
                    .shared
                    .split_at(of_all.shared.partition_point(|of| of.start < code.start));
                [before, std::slice::from_ref(code), behind].concat()
            }
            _ => of_all.in_no_island.clone(),
        };
        #[cfg(test)]
        tests::note_walked(here.iter().map(|of| of.len()).sum());
        let mut found = OfTheTime::default();
        let mut reads: Vec<Reads> = vec![None; self.tree.nodes().len()];
        let mut said: HashMap<Vec<_>, usize> = HashMap::new();
        let mut computed = BTreeSet::new();
        for node in here.into_iter().rev().flat_map(Iterator::rev) {
            let args = match &self.scoped.roles[node] {
                Role::Literal | Role::Constant(_) => {
                    reads[node] = Some((HangsOn::default(), true));
                    continue;
                }
                Role::Moment(of) => {
                    let length = matches!(of, Moment::TickDt | Moment::TickRate);
                    let slower = self.scoped.slower.get(node).copied().flatten();
                    let on = HangsOn {
                        now: !length,
                        length,
                    };
                    reads[node] = (!length || slower.is_none()).then_some((on, false));
                    &[][..]
                }
                Role::Operator(_) | Role::Timed(_) => self.arguments(node),
                Role::Named { args, .. } => &args[..],
                _ => continue,
            };
            if !args.is_empty() {
                let first = Some((HangsOn::default(), true));
                reads[node] = args.iter().fold(first, |all, &k| {
                    let ((all, all_have), (of, has)) = (all?, reads[k]?);
                    let on = HangsOn {
                        now: all.now || of.now,
                        length: all.length || of.length,
                    };
                    Some((on, all_have && has))
                });
            }
            let Some((on, has_steps)) = reads[node].filter(|(on, _)| on.now || on.length) else {
                continue;
            };
            found.all.insert(node);
            if has_steps {
                continue;
            }
            // What it asks for is there already.
            self.compute_these(vec![of_the_top(node)])?;
            computed.insert(node);
            let is_a_number = self.column((TOP, node)).is_some_and(|of| {
                let data = matches!(of.data, Data::Int(_) | Data::Float(_) | Data::Bool(_));
                data && of.active[..] == [true]
            });
            if is_a_number {
                let ends = &self.scoped.ends;
                let words = node..ends[node].min(node + MOST_WORDS);
                let words = words.map(|k| (self.tree.leaf(k), ends[k] - k, self.typed.floats[k]));
                let same = match ends[node] - node <= MOST_WORDS {
                    true => *said.entry(words.collect()).or_insert(node),
                    false => node,
                };
                found.numbers.insert(node, (same, on));
                reads[node] = Some((on, true));
            }
        }
        // Without those that lie in one of them.
        let mut end = 0;
        for node in computed {
            if node >= end {
                self.forget(node);
                end = self.scoped.ends[node];
            }
        }
        let nodes = found.computed().into_iter();
        self.compute_these(nodes.map(of_the_top).collect())?;
        Ok(found)
    }
}

fn of_the_top(node: usize) -> Task {
    Task {
        at: (TOP, node),
        active: [true].into(),
    }
}

impl Ahead {
    /// There is no way now, or none that this tick could take: the next try is some ticks later, and each time twice as
    /// many; and the more, at the more parts this one has looked.
    fn waits(&mut self, now: u64, looked: usize) {
        let looked = (looked as u64 / PARTS_FOR_A_TICK) << self.failed;
        self.failed = (self.failed + 1).min(LONGEST);
        self.from = now + looked.max(1 << self.failed);
    }
}

impl Builder<'_, '_, '_, '_> {
    /// The kernel of these expressions in this code, each with whether every tick needs it; and at how many parts it has
    /// looked for that.
    fn tries_a_tick(
        mut self,
        code: &Range<usize>,
        all: &[(usize, bool)],
        beside: Beside,
    ) -> Result<(Result<Tries, &'static str>, usize), &'static str> {
        self.for_a_device = false;
        self.is_on_the_gpu = false;
        self.fed = Some(Fed::of_a_tick(beside));
        self.most = MOST_OF_A_TICK;
        self.elements = Some(Elements::one());
        let mut body = Body::of_an_island(code.clone(), State::of(Some(TOP)));
        body.is_main = !matches!(self.walk.now().turn.owner, Owner::Island(_));
        self.bodies.push(body);
        let mut without_room = Vec::new();
        let ends = self.finds_what_ends_it(all, &mut without_room);
        let tried = std::mem::take(&mut self.of_the_tick().tried);
        let (parts, is_large) = (self.parts(), self.steps.len() > self.most / 4);
        let built = match ends {
            Some(built) => Ok(built),
            None => {
                let without: BTreeSet<_> = without_room.iter().copied().collect();
                let all = all.iter().filter(|of| !without.contains(&of.0));
                let all: Vec<_> = all.copied().collect();
                match self.what_a_tick_writes(&all) {
                    Ok((gives, notes)) => self
                        .kernel_of_a_tick(gives, notes)
                        .map(|of| Built::Kernel(Box::new(of))),
                    Err(STEPS) if is_large => Ok(Built::TooLarge(None)),
                    Err(why) => match self.whose_fault(&all, why) {
                        more if more.is_empty() => Err(why),
                        more => Ok(Built::Left(more)),
                    },
                }
            }
        };
        let tries = built.map(|built| Tries {
            built,
            without_room,
            tried,
        });
        Ok((tries, parts))
    }

    /// Goes through these expressions, and says why no kernel comes of it, if none does. Those for which it has no room any
    /// more are left to the walk.
    fn finds_what_ends_it(
        &mut self,
        all: &[(usize, bool)],
        without_room: &mut Vec<usize>,
    ) -> Option<Built> {
        let (mut more, mut begun, mut has_all) = (Vec::new(), 0, true);
        for &(node, is_needed) in all {
            // There is no room for the parts of one that needs such a one.
            let needs_one = !has_all && self.names_left_in(node).next().is_some();
            if needs_one || !self.has_room_for(node, begun) {
                self.leave_to_the_walk(node);
                has_all = false;
                // Behind one that fails there may be room in the next try, which has none of it.
                if more.is_empty() {
                    without_room.push(node);
                }
                continue;
            }
            begun += 1;
            let (from, made) = (self.steps.len(), self.made);
            let beside = self.of_the_tick();
            beside.had_one = beside.tried.had_one.contains(&node);
            // What has failed before has begun more than it has ended.
            beside.begun.clear();
            let before = (beside.written, beside.moves, beside.anew);
            let written = beside.written;
            let walked = self.walk_through((0, node));
            if walked.is_err() && self.is_full() {
                let beside = self.of_the_tick();
                beside.tried.in_vain += beside.written - written;
                return Some(match more.is_empty() {
                    true => Built::TooLarge(Some(node)),
                    // Those took room for nothing: the next try has it.
                    false => Built::Left(more),
                });
            }
            let is_there = walked.is_ok()
                && self.needs.is_empty()
                && self.readers.is_empty()
                && self.are_small(from);
            // What is no number the walk computes once more beside it, if it leaves nothing.
            let scoped = self.walk.scoped;
            let leaves = scoped.state_inside[node] || scoped.cell_of(node).is_some();
            if !is_there || (is_needed || leaves) && !is_of_numbers(&self.given((0, node))) {
                self.needs.clear();
                self.readers.clear();
                self.made = made;
                let beside = self.of_the_tick();
                beside.tried.in_vain += beside.written - written;
                (beside.written, beside.moves, beside.anew) = before;
                for node in self.what_fails(node, walked.err()) {
                    self.leave_to_the_walk(node);
                    more.push(node);
                }
            } else {
                self.of_the_tick().tried.had_one.insert(node);
            }
        }
        (!more.is_empty()).then_some(Built::Left(more))
    }

    /// Whether there is room for this expression behind so many others. How many steps it has shows only when it is there:
    /// about as many as nodes. So where there is much room it is tried, unless it is far too large.
    fn has_room_for(&self, node: usize, others: usize) -> bool {
        if self.held((0, node)).is_some() {
            return true;
        }
        let beside = self.what_is_beside().expect("it is one of a tick");
        let nodes = beside.sizes[self.walk.scoped.ends[node]] - beside.sizes[node];
        let steps = self.steps.len().max(self.bodies.len()) + BEHIND_ONE * (others + 1);
        let (parts, most) = (self.parts(), self.most_parts());
        let more = nodes.saturating_mul(PARTS_OF_A_NODE);
        steps <= beside.room / 2 && parts <= most / 2 && more / 2 <= most
            || steps.saturating_add(nodes) <= beside.room && parts.saturating_add(more) <= most
    }

    /// What has no kernel, where it shows only behind all these expressions that they have none together.
    fn whose_fault(&mut self, all: &[(usize, bool)], why: &'static str) -> Vec<usize> {
        let beside = self.fed.as_ref().and_then(|fed| fed.beside.as_ref());
        let Some(at) = beside.and_then(|of| of.fails_at) else {
            return Vec::new();
        };
        let around = self.around(at).filter(|((body, _), _)| *body == 0);
        let at_the_top: Vec<usize> = around.map(|(_, inside)| inside).collect();
        let ends = &self.walk.scoped.ends;
        let holds = |node: usize| at_the_top.iter().any(|at| (node..ends[node]).contains(at));
        match all.iter().map(|of| of.0).find(|&node| holds(node)) {
            Some(node) => self.what_fails(node, Some(why)),
            None => Vec::new(),
        }
    }

    /// What the kernel of these expressions, which it has gone through, gives and writes down.
    fn what_a_tick_writes(
        &mut self,
        all: &[(usize, bool)],
    ) -> Result<(Vec<usize>, Notes), &'static str> {
        if all.is_empty() {
            return Err(NO_KERNEL);
        }
        let (mut gives, mut given) = (Vec::new(), Vec::new());
        for &(node, is_needed) in all {
            let held = self.given((0, node));
            if !is_of_numbers(&held) {
                continue;
            }
            let Some((leaves, also)) = self.leaves_that_count(&held)? else {
                self.fails_in_a_tick((0, node));
                return Err(NO_KERNEL);
            };
            let parts = leaves.len();
            let leaves = self.with_the_first(leaves, also)?;
            let mark = self.mark()?;
            let all = self.with(Held::of_step(mark), leaves.iter().copied())?;
            let step = all.step.expect("it is one of a step");
            gives.push(match is_needed {
                true => step,
                false => {
                    let is_asked = Data::Bool(vec![false].into());
                    let is_asked = self.fed_by(Feed::IsAsked(node), is_asked)?;
                    let yes = self.push(Step::Literal(Scalar::Bool(true)))?;
                    self.push(Step::If(is_asked, step, yes))?
                }
            });
            given.push((node, held, mark, leaves, parts));
        }
        let gives = self.with_the_first(Vec::new(), gives)?;
        let mut notes = self.what_it_writes()?;
        for (node, held, mark, leaves, parts) in given {
            if let Some(name) = self.walk.scoped.cell_of(node) {
                let cell = Wrote::Cell(held.clone(), parts);
                notes.add(mark, (0, name), None, leaves[..parts].to_vec(), cell);
            }
            let what = Wrote::Given(held, parts);
            notes.add(mark, (0, node), None, leaves[..parts].to_vec(), what);
        }
        Ok((gives, notes))
    }

    /// The kernel that gives this and writes it down.
    fn kernel_of_a_tick(
        mut self,
        gives: Vec<usize>,
        notes: Notes,
    ) -> Result<OfASample, &'static str> {
        let fed = self.fed.take().expect("it is one of a tick");
        let of = self.of_a_sample(gives, notes, fed)?;
        if !of.ready.missing.is_empty() || !of.ready.readers.is_empty() {
            return Err(NO_KERNEL);
        }
        Ok(of)
    }

    /// What needs this expression has no kernel either.
    fn leave_to_the_walk(&mut self, node: usize) {
        self.of_the_tick().left.insert(node);
    }

    fn of_the_tick(&mut self) -> &mut Beside {
        let beside = self.fed.as_mut().and_then(|fed| fed.beside.as_mut());
        beside.expect("it is one of a tick")
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::time::Duration;

    use fugator::kernel::Blocks;
    use fugator::{Outcome, Program, Recording, run_in_blocks};

    thread_local! {
        /// How many ticks have computed something ahead on this thread, and how many times the walk has asked for it.
        static AHEAD: Cell<[usize; 2]> = const { Cell::new([0; 2]) };
        /// How many nodes it has written out in the bodies of elements, over all tries.
        static WRITTEN: Cell<usize> = const { Cell::new(0) };
        /// How often it has tried to make a kernel, and at how many parts it has looked for that.
        static TRIED: Cell<[usize; 2]> = const { Cell::new([0; 2]) };
        /// Over how many nodes the islands have gone for what reads the time alone.
        static WALKED: Cell<usize> = const { Cell::new(0) };
        /// Whether the first try looks at so many parts that the next one is the last.
        pub(super) static ONE_TRY_IS_ENOUGH: Cell<bool> = const { Cell::new(false) };
    }

    pub(super) fn note(which: usize) {
        let mut many = AHEAD.get();
        many[which] += 1;
        AHEAD.set(many);
    }

    pub(super) fn note_written(nodes: usize) {
        WRITTEN.set(WRITTEN.get() + nodes);
    }

    pub(super) fn note_walked(nodes: usize) {
        WALKED.set(WALKED.get() + nodes);
    }

    pub(super) fn note_tried(parts: usize) {
        let [times, before] = TRIED.get();
        TRIED.set([times + 1, before + parts]);
    }

    /// The same for this program in so many ticks.
    fn ahead(text: &str, ticks: usize) -> [usize; 2] {
        AHEAD.set([0; 2]);
        let recording = Recording::of_block(text, ticks);
        // Of another thread the counts would be its own, and a slow computer gives an island one.
        let on_this_thread = Blocks {
            beside: Duration::MAX,
            ..Blocks::default()
        };
        let outcome = run_in_blocks(&Program::new(text), &recording, on_this_thread);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{text}: {outcome:?}"
        );
        AHEAD.get()
    }

    const COUNT: &str =
        "(defop count-by [(by Int)] -> Int (let [n (mod (+ (prev n 0) by) 1000)] n))\n";

    /// The walk computes the first tick alone, and one more after each swap.
    #[test]
    fn a_tick_computes_ahead_what_is_made_of_numbers() {
        for body in [
            "n",
            "(count-by n)",
            "[(count-by 1) (count-by n)]",
            "(str (count-by n))",
            "(if (> n 7) (count-by 1) 0)",
            "(reset-when (= n 9) (count-by 1))",
            "(every-when (= (mod n 3) 0) (count-by 1))",
            "(every-when (= (mod n 2) 0) (every-when (= (mod n 3) 0) (count-by 1)))",
            "(sum (for-each [k [1 2 n]] (count-by k)))",
            "(random n)",
            "(iterate n 100 (fn [a i] (mod (+ (* a 5) i) 1001)))",
            "(sum (for-each [k (range 100)] (* k n)))",
        ] {
            let text =
                |more: &str| format!("{COUNT}(let [n (+ (prev n 0) 1) more (* n {more})] {body})");
            let [ticks, asked] = ahead(&text("2"), 40);
            assert!(ticks == 39 && asked >= ticks, "{body}: {ticks}, {asked}");
            let swapped = format!("{}\n;; === swap 20\n{}", text("2"), text("3"));
            let [ticks, _] = ahead(&swapped, 40);
            assert!(ticks >= 37, "{body}: {ticks}");
        }
    }

    /// One list of steps is enough for ticks of any length: on a screen whose rate divides no second into equal parts, after a
    /// late tick and behind a gap.
    #[test]
    fn a_tick_of_any_length_is_computed_ahead() {
        let late: String = (3..30)
            .map(|k| format!("\n;; @ {k} main :takes 0.0{}", 2 + k % 4))
            .collect();
        for body in [
            "(let [s (+ (prev s 0.0) (seconds tick-dt))] s)",
            "(let [d (+ (prev d (seconds 0.0)) tick-dt)] (seconds d))",
            "[(* 0.5 tick-rate) (float (count-by n))]",
            "(smooth (float n) 0.3)",
            "(smooth (float n) (/ 1.0 (float n)))",
            "[(smooth (float n) 0.3) (float (every-when (= (mod n 3) 0) (count-by 1)))]",
        ] {
            for comes in [
                "\n;; @ 0 wall :shows 59",
                "\n;; @ 0 wall :shows 143.981",
                "\n;; @ 9 :stands 0.5",
                &late,
            ] {
                let text = format!(
                    "(Venue Foyer (Output wall :display 1))
                     (output wall (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
                     {COUNT}(let [n (+ (prev n 0) 1)] {body}){comes}"
                );
                let tries = |text: &str| {
                    TRIED.set([0; 2]);
                    let [ticks, asked] = ahead(text, 40);
                    assert!(ticks == 39 && asked >= ticks, "{text}: {ticks}, {asked}");
                    TRIED.get()[0]
                };
                let with_even_ticks = text.replace(comes, "");
                assert_eq!(tries(&text), tries(&with_even_ticks), "{text}");
            }
        }
    }

    /// What `main` and the other islands compute is nothing to an island: with four times as many of them in the program it
    /// goes over no more of its nodes.
    #[test]
    fn an_island_does_not_go_over_the_others() {
        let walked = |many: usize| {
            let of_each = |of: fn(usize) -> String| (0..many).map(of).collect::<String>();
            let islands = of_each(|k| {
                format!(
                    "(defisland i{k} :tick 60 :out [(o Float :init 0.0)]
                       (send (sin (seconds now)) -> o))\n"
                )
            });
            let reads = of_each(|k| format!(" (port i{k} o)"));
            WALKED.set(0);
            let [ticks, _] = ahead(&format!("{islands}(+ (sin (seconds now)){reads})"), 4);
            assert!(ticks > 2 * many, "{ticks} with {many}");
            WALKED.get()
        };
        let [few, more, many] = [10, 20, 40].map(walked);
        assert_eq!(more - few, (many - more) / 2, "{few}, {more}, {many}");
    }

    /// Of a list that becomes longer the walk computes what hangs on it, and the ticks the rest ahead.
    #[test]
    fn what_no_tick_can_compute_ahead_does_not_hold_up_the_rest() {
        for body in [
            "(let [xs (append (prev xs (list Int)) [n])] (+ (sum xs) (count-by n)))",
            "[(str n) (str (count-by n))]",
            "(do (when (> (count-by 1) 3) (send n -> tap)) (count (port main tap :read :all)))",
            // One clock in another one, in a program that asks for the time.
            "[(seconds tick-dt) (float (every-when (> n 2) (every-when (> n 3) n))) (float (count-by n))]",
        ] {
            let text = format!("{COUNT}(let [n (+ (prev n 0) 1)] {body})");
            let [ticks, asked] = ahead(&text, 40);
            assert!(ticks >= 38 && asked >= ticks, "{body}: {ticks}, {asked}");
        }
    }

    /// A program may have far more expressions than one kernel on a device: its ticks are computed ahead all the same.
    #[test]
    fn a_long_program_is_computed_ahead() {
        let names = (1..1500).map(|k| format!(" a{k} (+ a{} 1)", k - 1));
        let names: String = names.collect();
        let calls = (0..700).map(|k| format!(" (count-by {k})"));
        let calls: String = calls.collect();
        for text in [
            format!("(let [a0 (mod (+ (prev a0 0) 1) 1000){names}] a1499)"),
            format!("{COUNT}(+ 0{calls})"),
        ] {
            let [ticks, _] = ahead(&text, 8);
            assert_eq!(ticks, 7, "{text}");
        }
    }

    /// The show stands still while a kernel is made: a program that is larger than one gets one for a part of it all the same,
    /// and a few tries are enough for that, however deeply it is nested.
    #[test]
    fn a_program_that_is_too_large_has_a_kernel_soon() {
        let leaf: String = (0..40).map(|k| format!(" (* 0.{k}1 x)")).collect();
        let calls =
            |of: &str| -> String { (0..8).map(|k| format!(" ({of} (+ x {k}.5))")).collect() };
        let defops = format!(
            "(defop leaf [(x Float)] -> Float (+{leaf}))
             (defop some [(x Float)] -> Float (+{}))
             (defop more [(x Float)] -> Float (+{}))",
            calls("leaf"),
            calls("some")
        );
        let nested = |names: usize| {
            let first = "0.0".to_string();
            (0..names).fold(first, |deep, k| format!("(+ v{k} (* 0.5 {deep}))"))
        };
        let named = |names: usize, of: &str| -> String {
            (0..names)
                .map(|k| format!(" v{k} {}", of.replace('K', &k.to_string())))
                .collect()
        };
        let list =
            |many: usize| -> String { (0..many).map(|k| format!(" (more (+ x {k}.0))")).collect() };
        for body in [
            // Many names, and an expression that reads them all.
            format!("(let [{}] {})", named(50, "(more (+ x K.0))"), nested(50)),
            // One large expression.
            format!("(+{})", list(50)),
            // The walk computes what each part of the last expression reads.
            format!(
                "(let [{}] {})",
                named(200, "(if (= (str n) \"K\") 1.0 x)"),
                nested(200)
            ),
        ] {
            let text = format!("{defops}(let [n (+ (prev n 0) 1) x (* 0.1 (float n))] {body})");
            TRIED.set([0; 2]);
            let [ticks, _] = ahead(&text, 4);
            assert_eq!(ticks, 3, "{body}");
            let [times, parts] = TRIED.get();
            assert!(times <= 4 && parts <= 1 << 21, "{times}, {parts}: {body}");
        }
    }

    /// A name for a name that is left to the walk is no way around it, however many of them an expression reads one in the
    /// other.
    #[test]
    fn a_name_for_a_name_needs_no_try_of_its_own() {
        let names: String = (0..300)
            .map(|k| format!(" v{k} (if (= (str n) \"{k}\") 1.0 x) a{k} v{k} b{k} a{k}"))
            .collect();
        let deep = (0..300).fold("0.0".to_string(), |deep, k| {
            format!("(+ b{k} (* 0.5 {deep}))")
        });
        let text =
            format!("(let [n (+ (prev n 0) 1) x (* 0.1 (float n)){names} z {deep}] (+ z x))");
        TRIED.set([0; 2]);
        let [ticks, _] = ahead(&text, 4);
        let [times, _] = TRIED.get();
        assert!(ticks == 3 && times <= 3, "{ticks}, {times}");
    }

    /// Where the tries have taken long enough, a last one takes what had a kernel before, and leaves the others alone.
    #[test]
    fn the_last_try_has_a_kernel() {
        let names: String = (0..4)
            .map(|k| {
                format!(
                    " v{k} (if (= (str n) \"{k}\") 1.0 x) w{k} (+ (prev w{k} 0.0) (* x 0.{k}5))"
                )
            })
            .collect();
        let text = format!(
            "(let [n (+ (prev n 0) 1) x (* 0.1 (float n)){names}] (+ (* 2.0 v0 v1) v2 v3 w0 w1 w2 w3))"
        );
        for (is_enough, most) in [(false, 3), (true, 2)] {
            ONE_TRY_IS_ENOUGH.set(is_enough);
            TRIED.set([0; 2]);
            let [ticks, _] = ahead(&text, 6);
            let [times, _] = TRIED.get();
            ONE_TRY_IS_ENOUGH.set(false);
            assert!(ticks == 5 && times <= most, "{ticks}, {times}: {is_enough}");
        }
    }

    /// The builder looks at several parts for each step: a program has as many steps as there is room for, and not half.
    #[test]
    fn all_steps_of_a_tick_have_room() {
        let sum: String = (0..40).map(|k| format!(" (* 0.{k}1 x)")).collect();
        let asked = |names: usize| {
            let names: String = (0..names)
                .map(|k| format!(" v{k} (+ {k}.0{sum})"))
                .collect();
            let text =
                format!("(let [n (+ (prev n 0) 1) x (* 0.1 (float n)){names}] [(float n) v0 v1])");
            TRIED.set([0; 2]);
            let [ticks, asked] = ahead(&text, 6);
            assert_eq!(ticks, 5);
            (asked, TRIED.get()[1])
        };
        let ((few, _), (many, parts)) = (asked(4), asked(1000));
        assert!(parts > 1 << 18, "{parts}");
        assert_eq!(few, many);
    }

    /// One that has no kernel takes it from no other, wherever that shows, and neither do many of them.
    #[test]
    fn one_expression_takes_the_kernel_from_no_other() {
        let many = |times: usize, of: &str| -> String {
            (0..times)
                .map(|k| of.replace('K', &k.to_string()))
                .collect()
        };
        let products = |times: usize| many(times, " (* 0.K1 x)");
        for (defops, body) in [
            // One clock in another one, by way of an operator.
            (
                "(defop beat [(k Int)] -> Int (every-when (> k 3) k))".to_string(),
                "[(every-when (> n 2) (beat n)) (count-by n)]".to_string(),
            ),
            // More of them in one another than a tick can count for.
            (
                String::new(),
                format!(
                    "[{} n{} (count-by n)]",
                    many(9, " (every-when (> n K)"),
                    ")".repeat(9)
                ),
            ),
            // They call themselves.
            (
                "(defop fib [(k Int)] -> Int (if (< k 2) k (+ (fib (- k 1)) (fib (- k 2)))))"
                    .to_string(),
                format!("(+ (count-by n){})", many(9, " (fib (mod (+ n K) 5))")),
            ),
            // Between large ones, for all of which there is no room.
            (
                format!("(defop large [(x Float)] -> Float (+{}))", products(700)),
                format!("[{}]", many(300, " (str (large (+ x K.5))) (str (+ n K))")),
            ),
            // What may stand and has far more steps than a tick computes anew for that, for each element of a list.
            (
                String::new(),
                format!(
                    "(let [l [{}]{}{}] (+ 0.0{}{}))",
                    many(50, " (* x K.0)"),
                    many(
                        12,
                        &format!(
                            " vK (sum (for-each [e l] (+ e{})))",
                            products(200).replace('x', "e")
                        )
                    ),
                    many(100, &format!(" gK (+ K.0{})", products(40))),
                    many(12, " vK"),
                    many(100, " gK")
                ),
            ),
            // The bodies of functions count where these are called.
            (
                String::new(),
                format!(
                    "(let [large (fn [x] (+{}))] (+ (float (count-by n)){}))",
                    products(4000),
                    many(50, " (large (+ x K.5))")
                ),
            ),
        ] {
            let text =
                format!("{COUNT}{defops}\n(let [n (+ (prev n 0) 1) x (* 0.1 (float n))] {body})");
            TRIED.set([0; 2]);
            let [ticks, asked] = ahead(&text, 6);
            let [times, parts] = TRIED.get();
            assert!(ticks == 5 && asked >= ticks, "{ticks}, {asked}: {text}");
            assert!(times <= 4 && parts <= 1 << 21, "{times}, {parts}: {text}");
        }
    }

    /// One that is made in a tick behind a gap fits all the others.
    #[test]
    fn a_gap_takes_the_kernel_from_no_later_tick() {
        for body in ["(every-when (> n 2) (count-by n))", "(count-by n)"] {
            let text = format!("{COUNT}(let [n (+ (prev n 0) 1)] {body})\n;; @ 1 :stands 0.3");
            let [ticks, _] = ahead(&text, 40);
            assert!(ticks == 39, "{body}: {ticks}");
        }
    }

    /// Many lists over operators, of which only some have room, or none has: over all tries it writes out no more than
    /// twice what a tick has room for.
    #[test]
    fn what_has_no_room_is_not_written_out_again_and_again() {
        let terms = |many: usize| -> String {
            let term = |k| format!(" (* 0.{k} (+ x (float k)))");
            (10..10 + many).map(term).collect()
        };
        // Beside the last ones stands what has no kernel, which shows only once the list is written out.
        for (lists, many, beside) in [
            (100, 1, ""),
            (5, 20, ""),
            (30, 60, ""),
            (100, 5, " (float (count [(str x)]))"),
        ] {
            let step = format!("(+ x{})", terms(many));
            let names = (0..lists).map(|k| {
                format!(
                    " v{k} (+ 0.0 (sum (for-each [j (range 60)] (one-of (+ j {k}) x))){beside})"
                )
            });
            let names: String = names.collect();
            let sum: String = (0..lists).map(|k| format!(" v{k}")).collect();
            let text = format!(
                "(defop one-of [(k Int) (x Float)] -> Float (let [s (+ (* 0.9 (prev s 0.0)) {step})] s))\n\
                 (let [n (+ (prev n 0) 1) x (float n){names}] (+ 0.0{sum}))"
            );
            WRITTEN.set(0);
            ahead(&text, 2);
            let nodes = text.split([' ', '(', ')']).count();
            let room = super::MOST_WRITTEN_OUT + super::WRITTEN_FOR_A_NODE * nodes;
            let written = WRITTEN.get();
            assert!(written <= 2 * room, "{lists} lists: {written} of {room}");
        }
    }
}
