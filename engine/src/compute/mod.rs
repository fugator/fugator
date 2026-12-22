//! Computing one tick of a program the checker has passed: a column for each expression, under
//! a mask of the lanes that compute it. This file holds what the parts of the language share and
//! the walk; each part has a file of its own:
//!
//! - [`literal`]: leaves that are values;
//! - [`operators`]: calls of the eight operators (`20-expressions`);
//! - [`names`]: names, `let` and `do` (`30-names`);
//! - [`branch`]: `if` (`35-if`);
//! - [`state`]: `prev` (`40-state`);
//! - [`renew`]: `reset-when`, `every-when`, `pulse-every` and `(entered?)` (`42-reset-when`,
//!   `44-every-when`, `46-entered`);
//! - [`function`]: `fn` and calls of its value (`50-fn`);
//! - [`defop`]: calls of a `defop` (`52-defop`) or a method (`59-interfaces`);
//! - [`record`]: the values of records and enums, and `with` (`56-records`);
//! - [`matching`]: `match` (`58-match`);
//! - [`instances`]: the instances that calls make;
//! - [`cells`]: the state between two ticks.
//!
//! A node goes through up to three steps, each a method in the file of its part: once its
//! condition or its arguments are computed it begins (`begin_…`); it names what must be computed
//! before it, as far as that can be said by then (`needs_of_…`); and once all of that is there it
//! is computed (`compute_…`).
//!
//! What one tick computes is kept for each instance apart, and the walk keeps its own stack: no
//! program makes it recurse, however deep its calls go (ADR-0053 sentence 5).

mod branch;
mod cells;
mod defop;
mod function;
mod instances;
mod literal;
mod matching;
mod names;
mod operators;
mod record;
mod renew;
mod state;

use std::collections::{BTreeMap, BTreeSet};

use crate::Value;
use crate::check::{NON_FINITE, Typed};
use crate::column::{Column, Data};
use crate::op::Op;
use crate::read::{Item, Tree};
use crate::scope::{Role, Scoped};
use cells::Key;
use instances::{Frame, TOP};

pub(crate) use cells::Cells;

/// The number of instances of a program without `for-each` (ADR-0053 sentence 5).
const LANES: usize = 1;

/// Of how many plain values a value may be made before the engine stops: records that hold a value
/// twice, in one another, can be exponentially large.
const MOST_IN_A_VALUE: usize = 1 << 16;

/// Of how many parts a tick may make values, and how many it may compare, before the engine stops.
/// Every record and every `with` holds all its fields, and `=` goes over all that lies in two
/// values, so that a short program can make very many.
const MOST_IN_A_TICK: usize = 1 << 22;

/// The reason to stop at more.
const LARGE_VALUES: &str = "larger values than the engine counts";

/// What one tick computes a column for, and under which lanes.
struct Task {
    at: Key,
    active: Vec<bool>,
}

impl Task {
    /// These nodes of one instance, all under the same lanes.
    fn each(instance: usize, nodes: impl IntoIterator<Item = usize>, active: &[bool]) -> Vec<Task> {
        let nodes = nodes.into_iter();
        nodes
            .map(|node| Task {
                at: (instance, node),
                active: active.to_vec(),
            })
            .collect()
    }
}

/// The walk over one tick, and what it has found out so far.
struct Walk<'t, 'a> {
    tree: &'t Tree<'a>,
    scoped: &'t Scoped,
    typed: &'t Typed,
    cells: &'t mut Cells,
    /// The instances it computes, by their numbers.
    frames: BTreeMap<usize, Frame>,
    /// How many places the expressions of these instances have together.
    places: usize,
    /// How many parts of values it has made and compared.
    parts: usize,
    /// What the cells hold once the tick has ended.
    written: Vec<(Key, Column)>,
    /// The nodes that have done what they do once their condition or arguments are computed.
    begun: BTreeSet<Key>,
    /// For an `every-when`, the lanes in which its body runs.
    runs: BTreeMap<Key, Vec<bool>>,
    /// For a `match`, each branch that lanes take, and these lanes.
    taken: BTreeMap<Key, Vec<(usize, Vec<bool>)>>,
    /// For a branch of an `if`, the lanes that enter it in this tick (ENTER-01).
    entering: BTreeMap<Key, Vec<bool>>,
    /// For an `every-when` that runs, the lanes whose context was entered since its last run
    /// (ENTER-08).
    since: BTreeMap<Key, Vec<bool>>,
    /// For a call, the instance it calls.
    called: BTreeMap<Key, usize>,
}

/// The value of `main` in one tick, none where `main` is empty (TICK-04), or the reason to stop.
/// The program has no finding that is an error, so the last expression of `main` gives its value
/// (TICK-06, LET-12).
///
/// Only what this value and the cells need is computed (INCR-01, INCR-27): a binding when its
/// name is first read, or with its `let` where a cell runs with it, once in the tick (LET-05);
/// the expression at `_` only where a cell arises in it (LET-16). A call computes every argument,
/// and a call of an operator with state is computed where its value is not needed.
///
/// With one lane, what a node needs is computed under the lanes of the first that needs it; more
/// lanes come with `for-each` (#322).
pub(crate) fn tick(
    tree: &Tree<'_>,
    scoped: &Scoped,
    typed: &Typed,
    cells: &mut Cells,
) -> Result<Option<Value>, &'static str> {
    let Some(&last) = scoped.main(tree).last() else {
        return Ok(None);
    };
    let mut walk = Walk {
        tree,
        scoped,
        typed,
        cells,
        frames: BTreeMap::from([(TOP, Frame::top(tree.nodes().len()))]),
        places: 0,
        parts: 0,
        written: Vec::new(),
        begun: BTreeSet::new(),
        runs: BTreeMap::new(),
        taken: BTreeMap::new(),
        entering: BTreeMap::new(),
        since: BTreeMap::new(),
        called: BTreeMap::new(),
    };
    walk.walk(last)?;
    let value = walk.computed((TOP, last)).value(0);
    walk.end();
    Ok(Some(value))
}

impl<'t> Walk<'t, '_> {
    /// Computes this expression of the top level and all it needs.
    fn walk(&mut self, last: usize) -> Result<(), &'static str> {
        // What is still to compute, the next on top; each needs what is put above it.
        let mut todo = Task::each(TOP, [last], &[true; LANES]);
        while let Some(task) = todo.last() {
            let at = task.at;
            if self.column(at).is_some() {
                todo.pop();
                continue;
            }
            let active = task.active.clone();
            self.begin(at, &active)?;
            let mut needs = self.needs(at, &active);
            for task in &mut needs {
                task.at.0 = self.owner(task.at.0, task.at.1);
            }
            needs.retain(|task| self.column(task.at).is_none() && task.active.contains(&true));
            if !needs.is_empty() {
                todo.extend(needs.into_iter().rev());
                continue;
            }
            self.parts += self.compared(at);
            let column = self.compute(at, active);
            if !column.is_finite() {
                return Err(NON_FINITE);
            }
            if matches!(
                self.scoped.roles[at.1],
                Role::Record { .. } | Role::Case { .. } | Role::With { .. }
            ) {
                self.parts += column.data.parts();
            }
            if column.data.size() > MOST_IN_A_VALUE || self.parts > MOST_IN_A_TICK {
                return Err(LARGE_VALUES);
            }
            let (instance, id) = at;
            let frame = self.frames.get_mut(&instance).expect("it computes");
            frame.set(id, column);
            todo.pop();
        }
        Ok(())
    }

    /// What a node does once its condition or its arguments are computed, before anything else in
    /// it: an `if` sets the bits of its branches, a `match` gives the names of its patterns their
    /// values, a `reset-when` takes state away, an `every-when`
    /// decides whether its body runs, a call makes its instance. Once in the tick.
    fn begin(&mut self, at: Key, active: &[bool]) -> Result<(), &'static str> {
        if self.begun.contains(&at) {
            return Ok(());
        }
        let begun = match &self.scoped.roles[at.1] {
            Role::If {
                condition,
                then,
                otherwise,
            } => self.begin_if(at, *condition, [*then, *otherwise], active),
            Role::Match { value, branches } => self.begin_match(at, *value, branches, active),
            Role::ResetWhen { condition, body } => {
                self.begin_reset_when(at, *condition, body, active)
            }
            Role::EveryWhen {
                condition, branch, ..
            } => self.begin_every_when(at, *condition, *branch, active),
            Role::Apply(used) => self.begin_apply(at, *used, active)?,
            Role::Call {
                defop,
                args,
                branch,
                reader,
            } => self.begin_call(at, *defop, args, (*branch, *reader), active)?,
            _ => false,
        };
        if begun {
            self.begun.insert(at);
        }
        Ok(())
    }

    /// What the node needs before it can be computed under these lanes, as far as that can be said
    /// by now: the branches of an `if` or a `match` and the body of a `reset-when` or `every-when` once its
    /// condition is computed, and the body of a call once its arguments are.
    fn needs(&self, at: Key, active: &[bool]) -> Vec<Task> {
        let (instance, id) = at;
        match &self.scoped.roles[id] {
            Role::Operator(_) => Task::each(instance, self.arguments(id).iter().copied(), active),
            Role::Name(used) => Task::each(instance, [self.expression(*used)], active),
            Role::Body { bound, body } => self.needs_of_a_body(instance, bound, body, active),
            Role::If {
                condition,
                then,
                otherwise,
            } => self.needs_of_if(at, *condition, [*then, *otherwise], active),
            Role::Match { value, .. } => self.needs_of_match(at, *value, active),
            Role::Prev { target, start } => self.needs_of_prev(at, *target, *start, active),
            Role::ResetWhen { condition, body } => {
                self.needs_of_reset_when(at, *condition, body, active)
            }
            Role::EveryWhen {
                condition, body, ..
            } => self.needs_of_every_when(at, *condition, body, active),
            Role::Apply(used) => self.needs_of_apply(at, *used, active),
            Role::Call { args, .. } => self.needs_of_call(at, args, active),
            Role::Record { values, .. } => {
                Task::each(instance, values.iter().map(|&(_, value)| value), active)
            }
            Role::Case { parts, .. } => Task::each(instance, parts.iter().copied(), active),
            Role::With { record, values, .. } => {
                let values = values.iter().map(|&(_, value)| value);
                Task::each(instance, [*record].into_iter().chain(values), active)
            }
            _ => Vec::new(),
        }
    }

    /// How many parts of values the node compares, once all it needs is computed.
    fn compared(&self, (instance, id): Key) -> usize {
        match self.scoped.roles[id] {
            Role::Operator(Op::Equal) => {
                let first = self.arguments(id)[0];
                self.computed((instance, first)).data.size()
            }
            _ => 0,
        }
    }

    /// The column of a node, once all it needs is computed.
    fn compute(&mut self, at: Key, active: Vec<bool>) -> Column {
        let (instance, id) = at;
        match &self.scoped.roles[id] {
            Role::Literal => {
                let Item::Leaf(text) = self.tree.nodes()[id].item else {
                    unreachable!("a literal is a leaf")
                };
                literal::literal(text, self.typed.floats[id], active)
            }
            Role::Operator(op) => self.compute_operator(at, *op),
            Role::Name(used) => self.compute_name(at, *used, active),
            Role::Body { bound, body } => self.compute_body(instance, bound, body),
            Role::If {
                condition,
                then,
                otherwise,
            } => self.compute_if(at, *condition, [*then, *otherwise], &active),
            Role::Match { .. } => self.compute_match(at, &active),
            Role::Prev { target, start } => self.compute_prev(at, *target, *start, &active),
            Role::ResetWhen { body, .. } => self.value_of_body(instance, body).clone(),
            Role::EveryWhen { body, .. } => self.compute_every_when(at, body, &active),
            Role::Pulse(n) => self.compute_pulse(at, *n, active),
            Role::Entered { branch, reader } => {
                self.compute_entered(instance, *branch, *reader, active)
            }
            Role::Fn { branch, reader, .. } | Role::Bare { branch, reader, .. } => {
                self.compute_function(at, *branch, *reader, active)
            }
            Role::Call { .. } | Role::Apply(_) => self.compute_called(at, active),
            Role::Record { of, values, .. } => self.compute_record(instance, *of, values, active),
            Role::Case { of, case, parts } => {
                self.compute_case(instance, (*of, *case), parts, active)
            }
            Role::With { record, values, .. } => self.compute_with(at, *record, values, active),
            _ => unreachable!("the checker passes no other expression"),
        }
    }

    /// The tick has ended: the cells take over what it wrote (TICK-02).
    fn end(self) {
        for (place, column) in self.written {
            let mut cell = self.cells.values.remove(&place);
            Column::keep(&mut cell, column);
            self.cells.values.extend(cell.map(|cell| (place, cell)));
        }
        self.cells.ran = true;
    }

    /// The column of a node, seen from this instance, if it has been computed.
    fn column(&self, (instance, node): Key) -> Option<&Column> {
        self.frames[&self.owner(instance, node)].column(node)
    }

    fn computed(&self, at: Key) -> &Column {
        self.column(at).expect("computed before")
    }

    /// The value of a body.
    fn value_of_body(&self, instance: usize, body: &[usize]) -> &Column {
        self.computed((instance, *body.last().expect("a body has an expression")))
    }

    /// What a call gives to its head.
    fn arguments(&self, id: usize) -> &'t [usize] {
        let Item::Seq { children, .. } = &self.tree.nodes()[id].item else {
            unreachable!("a call is a bracket")
        };
        &children[1..]
    }

    /// The lanes of `active` in which the condition holds, and those in which it does not; none
    /// while it is not computed.
    fn taken(&self, condition: Key, active: &[bool]) -> Option<[Vec<bool>; 2]> {
        let Data::Bool(holds) = &self.column(condition)?.data else {
            unreachable!("the checker gives a condition the type Bool")
        };
        Some([true, false].map(|taken| {
            let lanes = active.iter().zip(holds);
            lanes.map(|(&a, &h)| a && h == taken).collect()
        }))
    }
}
