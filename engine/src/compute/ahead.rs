//! What a tick computes ahead of the walk, outside the clock of samples: the expressions of the body and of the names in it
//! that are made of numbers, with their state and with the operators that they call. Of all of them together a kernel is
//! made, as of a sample ([`super::samples`]), and of that a list of small steps, which a tick goes through once. What they
//! give the walk finds there as if it had computed it, and it computes the rest: what is no number, what acts, and what
//! has no kernel.
//!
//! What the cells hold changes only at the end of the tick, as with the walk. The first tick computes the walk alone, and
//! so it does one that brings a number to a cell that is not finite, one that reads something else than numbers from a port
//! that is not as it was, and one behind a swap where a body has still to run. Both ways give the same bits.

use std::collections::BTreeSet;
use std::ops::Range;
use std::rc::Rc;

use super::held::{Held, What};
use super::instances::TOP;
use super::kernel::{At, Body, Builder, NO_KERNEL};
use super::pooled::{Elements, State, Wrote};
use super::samples::{Fed, Feed, OfASample, Row, Way, Ways};
use super::{Task, Walk};
use crate::check::Unfinished;
use crate::column::{Column, Data};
use crate::kernel::{By, Scalar, Step};
use crate::port::Owner;
use crate::scope::{Role, Stay};
use crate::time::Moment;

/// How many ticks go by without another try at most after there was no way, as a power of two; and the same after one that
/// did not fit any more.
const LONGEST: u32 = 10;

/// What a tick leaves to the walk.
#[derive(Default)]
pub(super) struct Beside {
    /// These expressions of the body and of its names.
    left: BTreeSet<usize>,
    /// Those that read nothing but the time.
    of_the_time: Rc<BTreeSet<usize>>,
}

/// The way of an island, and when it is made.
#[derive(Default)]
pub(super) struct Ahead {
    way: Option<Rc<OfATick>>,
    /// Before this tick it is not taken, and none is made.
    from: u64,
    /// How often in a row there was none, or it had to be left alone.
    failed: u32,
    /// How often there was another one before it, and for how many ticks it has not fitted by now.
    before: u32,
    misses: u64,
}

/// What a tick computes ahead.
struct OfATick {
    way: Way,
    /// For each node one more than its number among what the way gives, 0 for all others.
    numbers: Vec<u32>,
    /// `tick-dt` as it was made.
    length: i128,
}

/// The same in the tick that is computed.
pub(super) struct Computed {
    of: Rc<OfATick>,
    row: Row,
}

impl Computed {
    fn number(&self, node: usize) -> Option<usize> {
        (self.of.numbers.get(node).copied().unwrap_or(0) as usize).checked_sub(1)
    }
}

/// The kernel of a tick, or what more the walk has to compute.
enum Built {
    Left(BTreeSet<usize>),
    Kernel(Box<OfASample>),
}

/// Whether it is a number, or a record or a vector of such.
fn is_of_numbers(held: &Held) -> bool {
    let mut todo = vec![held];
    while let Some(held) = todo.pop() {
        match &held.what {
            What::Value => {}
            What::Record(of) => todo.extend(&of.fields),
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
    fn beside(&self) -> Option<&Beside> {
        self.fed.as_ref()?.beside.as_ref()
    }

    /// Whether the walk computes this node ahead, since it reads nothing but the time.
    pub(super) fn is_of_the_time_alone(&self, node: usize) -> bool {
        self.beside()
            .is_some_and(|of| of.of_the_time.contains(&node))
    }

    pub(super) fn of_the_time(&mut self, node: usize) -> Result<Held, &'static str> {
        let now = self.walk.computed((TOP, node)).data.clone();
        self.fed_by(Feed::OfTheTime(node), now).map(Held::of_step)
    }

    /// Whether a tick can compute this node ahead, if it is the kernel of one.
    pub(super) fn can_be_in_a_tick(&self, (body, node): At) -> Result<(), &'static str> {
        let Some(beside) = self.beside() else {
            return Ok(());
        };
        let typed = self.walk.typed;
        let is_left = body == 0 && beside.left.contains(&node)
            // The walk computes it only where something has changed.
            || typed.stays.of[node] == Stay::Stands
            || typed.gpu_values.contains_key(&node)
            || typed.on_the_gpu.contains_key(&node)
            || matches!(
                self.walk.scoped.roles[node],
                Role::Send { .. } | Role::Look { .. } | Role::Silence | Role::Nothing
            );
        if is_left { Err(NO_KERNEL) } else { Ok(()) }
    }
}

impl Walk<'_, '_, '_> {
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
            && self.cells.forced.is_empty()
            && self.cells.unread.is_empty()
            && self.typed.unfinished == Unfinished::default();
        if !can_be {
            return Ok(());
        }
        let way = match &ahead.way {
            Some(way) => Rc::clone(way),
            None => match self.way_of_a_tick(code, roots) {
                Ok(way) => Rc::clone(ahead.way.insert(Rc::new(way))),
                Err(_) => {
                    ahead.waits(now);
                    return Ok(());
                }
            },
        };
        let fits = way.length == self.turn.tick_dt() && self.is_the_same_way(&way.way);
        let row = match fits {
            true => {
                let nodes = || way.way.of_the_time();
                self.compute_these(nodes().map(of_the_top).collect())?;
                let row = self.row_of(&way.way);
                nodes().for_each(|node| self.forget(node));
                row
            }
            false => None,
        };
        let Some(mut row) = row else {
            ahead.misses += 1;
            if ahead.misses >= 1 << ahead.before {
                ahead.before = (ahead.before + 1).min(LONGEST);
                (ahead.way, ahead.misses) = (None, 0);
            }
            return Ok(());
        };
        ahead.misses = 0;
        if !way.way.begins(&mut row) {
            ahead.waits(now);
            return Ok(());
        }
        ahead.failed = 0;
        self.ahead = Some(Computed { of: way, row });
        Ok(())
    }

    /// Whether this expression of the top level is computed ahead.
    pub(super) fn is_ahead(&self, node: usize) -> bool {
        let ahead = self.ahead.as_ref();
        ahead.is_some_and(|of| of.number(node).is_some())
    }

    /// What it gives, if it is: now the walk needs it.
    pub(super) fn from_ahead(&mut self, (instance, node): super::cells::Key) -> Option<Rc<Column>> {
        let ahead = self.ahead.as_mut().filter(|_| instance == TOP)?;
        let number = ahead.number(node)?;
        let way = &ahead.of.way;
        if let Some((_, place)) = way.asks().find(|(of, _)| *of == node) {
            ahead.row[place as usize] = 1;
        }
        let data = way.given()[number].1.data(&ahead.row);
        Some(Rc::new(Column::new(data, vec![true])))
    }

    /// Brings to the cells what the tick has computed ahead.
    pub(super) fn leave_what_is_ahead(&mut self) {
        if let Some(Computed { of, mut row }) = self.ahead.take() {
            of.way.ends(&mut row);
            self.bring(&of.way, &row);
        }
    }

    /// Makes the way of a tick.
    fn way_of_a_tick(
        &mut self,
        code: Range<usize>,
        roots: &[usize],
    ) -> Result<OfATick, &'static str> {
        let of_the_time = self.what_reads_the_time_alone(&code)?;
        let way = self.way_beside(&code, roots, &Rc::new(of_the_time.clone()));
        of_the_time.into_iter().for_each(|node| self.forget(node));
        way
    }

    /// As if nothing had computed this node yet: what stands looks at what is computed in it.
    fn forget(&mut self, node: usize) {
        let frame = self.frames.get_mut(&TOP).expect("it computes");
        frame.forget(node..self.scoped.ends[node]);
    }

    fn way_beside(
        &self,
        code: &Range<usize>,
        roots: &[usize],
        of_the_time: &Rc<BTreeSet<usize>>,
    ) -> Result<OfATick, &'static str> {
        let mut all = Vec::new();
        let mut todo: Vec<(usize, bool)> = roots.iter().rev().map(|&root| (root, true)).collect();
        while let Some((node, is_needed)) = todo.pop() {
            match &self.scoped.roles[node] {
                Role::Body { bound, body } if is_needed => {
                    todo.extend(body.iter().rev().map(|&k| (k, true)));
                    todo.extend(bound.iter().rev().map(|&k| (k, false)));
                }
                _ => all.push((node, is_needed || self.scoped.eager[node])),
            }
        }
        let mut left = BTreeSet::new();
        loop {
            let beside = || Beside {
                left: left.clone(),
                of_the_time: Rc::clone(of_the_time),
            };
            let built = self.built(|builder| builder.kernel_of_a_tick(code, &all, beside()))?;
            match built {
                Built::Left(more) => left.extend(more),
                Built::Kernel(of) => {
                    let way = self.way_of(*of)?;
                    if way.is_empty() {
                        return Err(NO_KERNEL);
                    }
                    let mut numbers = vec![0; self.tree.nodes().len()];
                    for (k, (node, _)) in (1..).zip(way.given()) {
                        numbers[*node] = k;
                    }
                    let length = self.turn.tick_dt();
                    return Ok(OfATick {
                        way,
                        numbers,
                        length,
                    });
                }
            }
        }
    }

    /// The largest expressions that read nothing but the time and give a number: the walk computes them ahead of the
    /// steps, for a time is none.
    fn what_reads_the_time_alone(
        &mut self,
        code: &Range<usize>,
    ) -> Result<BTreeSet<usize>, &'static str> {
        // Of each node whether it reads nothing else, and whether it reads the time.
        let mut reads = vec![(false, false); self.tree.nodes().len()];
        for node in (0..reads.len()).rev() {
            let args = match &self.scoped.roles[node] {
                Role::Literal | Role::Constant(_) => {
                    reads[node] = (true, false);
                    continue;
                }
                Role::Moment(Moment::Now | Moment::WallClock) => {
                    reads[node] = (true, true);
                    continue;
                }
                Role::Operator(_) | Role::Timed(_) => self.arguments(node),
                Role::Named { args, .. } => &args[..],
                _ => continue,
            };
            let all = args.iter().all(|&k| reads[k].0);
            reads[node] = (all, all && args.iter().any(|&k| reads[k].1));
        }
        let islands = &self.scoped.outside.islands;
        let islands = islands.iter().map(|of| of.node..self.scoped.ends[of.node]);
        let others: Vec<_> = islands.filter(|of| of.start != code.start).collect();
        let mut found = BTreeSet::new();
        let mut node = 0;
        while node < reads.len() {
            if let Some(island) = others.iter().find(|of| of.start == node) {
                node = island.end;
                continue;
            }
            if reads[node] == (true, true) {
                self.compute_these(vec![of_the_top(node)])?;
                let of = self.column((TOP, node));
                let is_a_number = of.is_some_and(|of| {
                    let data = matches!(of.data, Data::Int(_) | Data::Float(_) | Data::Bool(_));
                    data && of.active[..] == [true]
                });
                if is_a_number {
                    found.insert(node);
                    node = self.scoped.ends[node];
                    continue;
                }
                self.forget(node);
            }
            node += 1;
        }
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
    /// There is no way now, or none that this tick could take: the next try is some ticks later, and each time more.
    fn waits(&mut self, now: u64) {
        self.failed = (self.failed + 1).min(LONGEST);
        self.from = now + (1 << self.failed);
    }
}

impl Builder<'_, '_, '_, '_> {
    /// The kernel of these expressions in this code, each with whether every tick needs it.
    fn kernel_of_a_tick(
        mut self,
        code: &Range<usize>,
        all: &[(usize, bool)],
        beside: Beside,
    ) -> Result<Built, &'static str> {
        self.for_a_device = false;
        self.is_on_the_gpu = false;
        let is_left: Vec<bool> = all.iter().map(|(k, _)| beside.left.contains(k)).collect();
        let all = all.iter().zip(is_left).filter(|(_, is_left)| !is_left);
        let all: Vec<(usize, bool)> = all.map(|(&of, _)| of).collect();
        if all.is_empty() {
            return Err(NO_KERNEL);
        }
        self.fed = Some(Fed::of_a_tick(beside));
        self.elements = Some(Elements::one());
        let state = State {
            instance: Some(TOP),
            call: None,
        };
        let mut body = Body::of_an_island(code.clone(), state);
        body.is_main = !matches!(self.walk.turn.owner, Owner::Island(_));
        self.bodies.push(body);
        let mut more = BTreeSet::new();
        for &(node, is_needed) in &all {
            let walked = self.walk_through((0, node));
            let is_there = walked.is_ok() && self.needs.is_empty() && self.readers.is_empty();
            // What is no number the walk can compute beside it, as long as it leaves nothing.
            if !is_there || is_needed && !is_of_numbers(&self.given((0, node))) {
                self.needs.clear();
                self.readers.clear();
                self.leave_to_the_walk(node);
                more.insert(node);
            }
        }
        if !more.is_empty() {
            return Ok(Built::Left(more));
        }
        let (mut gives, mut given) = (Vec::new(), Vec::new());
        for (node, is_needed) in all {
            let held = self.given((0, node));
            if !is_of_numbers(&held) {
                continue;
            }
            let (leaves, also) = self.leaves_that_count(&held)?.ok_or(NO_KERNEL)?;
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
        let calls = self.bodies.iter();
        let calls = calls.map(|body| body.state.and_then(|state| state.call));
        let calls = calls.collect();
        let fed = self.fed.take().expect("it is one of a tick");
        let ready = self.ready(gives, notes.notes)?;
        if !ready.missing.is_empty() || !ready.readers.is_empty() {
            return Err(NO_KERNEL);
        }
        Ok(Built::Kernel(Box::new(OfASample {
            ready,
            after: notes.after,
            calls,
            fed,
        })))
    }

    /// What needs this expression has no kernel either.
    fn leave_to_the_walk(&mut self, node: usize) {
        let beside = self.fed.as_mut().and_then(|fed| fed.beside.as_mut());
        beside.expect("it is one of a tick").left.insert(node);
    }
}
