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
//! - [`defop`]: calls of a `defop` (`52-defop`);
//! - [`collections`]: lists and the operations over them (`64-collections`);
//! - [`each`]: `for-each` (`48-for-each`);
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
//!
//! A node is computed in the lanes that need it and in no others (IF-02, INCR-01). Where more lanes
//! need it later, such as a name read in both branches of an `if`, it goes through the three steps
//! again for those alone, and its column takes them over.

mod branch;
mod cells;
mod collections;
mod defop;
mod each;
mod function;
mod instances;
mod literal;
mod names;
mod operators;
mod renew;
mod state;

use std::collections::BTreeMap;

use crate::Value;
use crate::check::NON_FINITE;
use crate::column::{Code, Column, Data};
use crate::read::{Item, Tree};
use crate::scope::{Role, Scoped};
use cells::Key;
use collections::{EXPRESSION, Loop, empty_lists};
use function::Applied;
use instances::{Frame, Lanes, TOP};

pub(crate) use cells::Cells;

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
    /// For each node, whether it is a number literal of type `Float`.
    floats: &'t [bool],
    cells: &'t mut Cells,
    /// The instances it computes, by their numbers.
    frames: BTreeMap<usize, Frame>,
    /// How many places the expressions of these instances have together.
    places: usize,
    /// What the cells hold once the tick has ended.
    written: Vec<(Key, Column)>,
    /// How many instances without state it has made.
    stateless: usize,
    /// The lanes in which a node has done what it does once its condition or arguments are
    /// computed.
    begun: BTreeMap<Key, Vec<bool>>,
    /// For an `every-when`, the lanes in which its body runs.
    runs: BTreeMap<Key, Vec<bool>>,
    /// For a branch, the lanes that enter it in this tick (ENTER-01).
    entering: BTreeMap<Key, Vec<bool>>,
    /// For an `every-when` that runs, the lanes whose context was entered since its last run
    /// (ENTER-08).
    since: BTreeMap<Key, Vec<bool>>,
    /// For a call of an operator by its name, or a `for-each`, its instance.
    called: BTreeMap<Key, usize>,
    /// For a call of function values, or an operation that calls them, its instances.
    applied: BTreeMap<Key, Vec<Applied>>,
    /// The instances of the steps that are over, in which a function stands that they gave.
    outlived: BTreeMap<Key, Vec<usize>>,
    /// The operations that call a function for each element or for each step, and how far they are.
    loops: BTreeMap<Key, Loop>,
    /// Whether it has computed an `(entered?)` or a function value.
    asked: bool,
    /// How many steps it has made, and how many elements of lists.
    steps: u64,
    elements: usize,
}

/// The value of `main` in one tick, none where `main` is empty (TICK-04), or the reason to stop.
/// The program has no finding that is an error, so the last expression of `main` gives its value
/// (TICK-06, LET-12).
///
/// Only what this value and the cells need is computed (INCR-01, INCR-27): a binding when its
/// name is first read, or with its `let` where a cell runs with it, once in the tick (LET-05);
/// the expression at `_` only where a cell arises in it (LET-16). A call computes every argument,
/// and a call of an operator with state is computed where its value is not needed.
pub(crate) fn tick(
    tree: &Tree<'_>,
    scoped: &Scoped,
    floats: &[bool],
    cells: &mut Cells,
) -> Result<Option<Value>, &'static str> {
    let Some(&last) = scoped.main(tree).last() else {
        return Ok(None);
    };
    let mut walk = Walk {
        tree,
        scoped,
        floats,
        cells,
        frames: BTreeMap::from([(TOP, Frame::top(tree.nodes().len()))]),
        places: 0,
        written: Vec::new(),
        stateless: 0,
        begun: BTreeMap::new(),
        runs: BTreeMap::new(),
        entering: BTreeMap::new(),
        since: BTreeMap::new(),
        called: BTreeMap::new(),
        applied: BTreeMap::new(),
        outlived: BTreeMap::new(),
        loops: BTreeMap::new(),
        asked: false,
        steps: 0,
        elements: 0,
    };
    walk.walk(last)?;
    // Lists that share their elements are written out apart.
    let size = walk.computed((TOP, last)).size(0);
    walk.more_elements(size)?;
    let value = walk.computed((TOP, last)).value(0);
    walk.end();
    Ok(Some(value))
}

impl<'t> Walk<'t, '_> {
    /// Computes this expression of the top level and all it needs.
    fn walk(&mut self, last: usize) -> Result<(), &'static str> {
        // What is still to compute, the next on top; each needs what is put above it.
        let mut todo = Task::each(TOP, [last], &[true]);
        while let Some(task) = todo.last() {
            let at = task.at;
            let active = self.missing(at, &task.active);
            if !active.contains(&true) {
                todo.pop();
                continue;
            }
            self.begin(at, &active)?;
            let needs = self.needs(at, &active).into_iter();
            let mut needs: Vec<Task> = needs.map(|task| self.of_the_owner(task)).collect();
            needs.retain(|task| self.missing(task.at, &task.active).contains(&true));
            if !needs.is_empty() {
                todo.extend(needs.into_iter().rev());
                continue;
            }
            self.more_steps(EXPRESSION + active.len() + self.outward(at, active.len()))?;
            let column = Column {
                active: active.clone(),
                ..self.compute(at, active)?
            };
            // What it has copied.
            self.more_steps(column.data.entries(false))?;
            if !column.is_finite() {
                return Err(NON_FINITE);
            }
            let (instance, id) = at;
            let frame = self.frames.get_mut(&instance).expect("it computes");
            frame.set(id, column);
            todo.pop();
        }
        Ok(())
    }

    /// How many steps it takes from this node to what it reads in the instances around its own: for
    /// each of them a look at it, and at each lane.
    fn outward(&self, (instance, id): Key, lanes: usize) -> usize {
        match self.scoped.roles[id] {
            Role::Name(_)
            | Role::Apply(_)
            | Role::Prev { .. }
            | Role::Entered { .. }
            | Role::Fn { .. }
            | Role::Bare { .. }
            | Role::Call { .. } => self.frames[&instance].outward() * 2 * (EXPRESSION / 8 + lanes),
            _ => 0,
        }
    }

    /// What a node does once its condition or its arguments are computed, before anything else in
    /// it: an `if` sets the bits of its branches, a `reset-when` takes state away, an `every-when`
    /// decides whether its body runs, a call makes its instance. In each lane once in the tick.
    fn begin(&mut self, at: Key, active: &[bool]) -> Result<(), &'static str> {
        match self.loops.get(&at) {
            None => {}
            Some(Loop::Each(_)) => return self.advance_each(at, active),
            Some(_) => return self.advance(at),
        }
        let begun = self.begun.get(&at);
        let active: Vec<bool> = match begun {
            Some(begun) => active.iter().zip(begun).map(|(&a, &b)| a && !b).collect(),
            None => active.to_vec(),
        };
        if !active.contains(&true) {
            return Ok(());
        }
        let active = &active[..];
        let begun = match &self.scoped.roles[at.1] {
            Role::If {
                condition,
                then,
                otherwise,
            } => self.begin_if(at, *condition, [*then, *otherwise], active),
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
            Role::Operation { of, args, options } if of.has_delegate() => {
                self.begin_loop(at, *of, args, options, active)?
            }
            Role::Pool { capacity, init, .. } => {
                let capacity = capacity.expect("the reading saw one");
                self.begin_pool(at, capacity, *init, active)?
            }
            Role::ForEach { .. } => self.begin_each(at, active)?,
            _ => false,
        };
        if begun {
            add(self.begun.entry(at).or_default(), active);
        }
        Ok(())
    }

    /// Whether the node has begun in all of these lanes.
    fn has_begun(&self, at: Key, active: &[bool]) -> bool {
        self.begun
            .get(&at)
            .is_some_and(|begun| within(active, begun))
    }

    /// What the node needs before it can be computed under these lanes, as far as that can be said
    /// by now: the branches of an `if` and the body of a `reset-when` or `every-when` once its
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
            Role::Prev { target, start } => self.needs_of_prev(at, *target, *start, active),
            Role::ResetWhen { condition, body } => {
                self.needs_of_reset_when(at, *condition, body, active)
            }
            Role::EveryWhen {
                condition, body, ..
            } => self.needs_of_every_when(at, *condition, body, active),
            Role::Apply(used) => self.needs_of_apply(at, *used, active),
            Role::Call { args, .. } => self.needs_of_call(at, args, active),
            Role::List(items) => Task::each(instance, items.iter().copied(), active),
            Role::Operation { args, options, .. } => {
                let options = options.iter().map(|&(_, value)| value);
                self.needs_of_operation(at, args.iter().copied().chain(options), active)
            }
            Role::Pool { capacity, init, .. } => {
                self.needs_of_operation(at, init.iter().chain(capacity).copied(), active)
            }
            Role::ForEach { .. } => self.needs_of_each(at, active),
            _ => Vec::new(),
        }
    }

    /// The column of a node, once all it needs is computed.
    fn compute(&mut self, at: Key, active: Vec<bool>) -> Result<Column, &'static str> {
        let (instance, id) = at;
        Ok(match &self.scoped.roles[id] {
            Role::Literal => {
                let Item::Leaf(text) = self.tree.nodes()[id].item else {
                    unreachable!("a literal is a leaf")
                };
                literal::literal(text, self.floats[id], active)
            }
            Role::Operator(op) => self.compute_operator(at, *op, active)?,
            Role::Name(used) => self.compute_name(instance, *used, active),
            Role::Body { bound, body } => self.compute_body(instance, bound, body),
            Role::If {
                condition,
                then,
                otherwise,
            } => {
                let column = self.compute_if(at, *condition, [*then, *otherwise], &active);
                self.more_elements(column.data.entries(false))?;
                column
            }
            Role::Prev { target, start } => {
                let column = self.compute_prev(at, *target, *start, &active);
                // Also what its cell has gathered in the ticks before.
                self.more_elements(column.data.entries(true))?;
                column
            }
            Role::ResetWhen { body, .. } => self.value_of_body(instance, body).clone(),
            Role::EveryWhen { body, .. } => {
                let column = self.compute_every_when(at, body, &active);
                self.more_elements(column.data.entries(true))?;
                column
            }
            Role::Pulse(n) => self.compute_pulse(at, *n, active),
            Role::Entered { branch, reader } => {
                self.compute_entered(instance, *branch, *reader, active)?
            }
            Role::Fn { branch, reader, .. } => {
                self.compute_function(instance, Code::Fn(id), *branch, *reader, active)
            }
            Role::Bare {
                defop,
                branch,
                reader,
            } => self.compute_function(instance, Code::Defop(*defop), *branch, *reader, active),
            Role::Call { .. } => self.compute_called(at, active),
            Role::Apply(_) => self.applied(at, &active),
            Role::List(items) => self.compute_list(instance, items, active)?,
            Role::Empty(_) => empty_lists(active),
            Role::Operation { of, args, options } => {
                self.compute_operation(at, *of, args, options, active)?
            }
            Role::Pool { ring, .. } => self.compute_pool(at, *ring, active),
            Role::ForEach { .. } => self.compute_each(at, active),
            _ => unreachable!("the checker passes no other expression"),
        })
    }

    /// The tick has ended: the cells take over what it wrote (TICK-02).
    fn end(self) {
        for (place, column) in self.written {
            let mut cell = self.cells.values.remove(&place);
            Column::keep(&mut cell, column);
            self.cells.values.extend(cell.map(|cell| (place, cell)));
        }
        self.cells.ran = true;
        self.cells.asked |= self.asked;
    }

    /// The column of a node of the code of this instance, if it has been computed in any lane.
    fn column(&self, (instance, node): Key) -> Option<&Column> {
        self.frames[&instance].column(node)
    }

    fn computed(&self, at: Key) -> &Column {
        self.column(at).expect("computed before")
    }

    /// The lanes of `active` in which this node of the code of the instance is not computed.
    fn missing(&self, at: Key, active: &[bool]) -> Vec<bool> {
        match self.column(at) {
            Some(column) => {
                let lanes = active.iter().zip(&column.active);
                lanes.map(|(&a, &computed)| a && !computed).collect()
            }
            None => active.to_vec(),
        }
    }

    /// Whether this node of the code of the instance is computed in all of these lanes.
    fn has(&self, at: Key, active: &[bool]) -> bool {
        self.column(at)
            .is_some_and(|column| within(active, &column.active))
    }

    /// The task for the instance whose code holds the node, in the lanes there that these need.
    fn of_the_owner(&self, task: Task) -> Task {
        let (instance, node) = task.at;
        let (owner, lanes) = self.owner(instance, node);
        let active = match lanes {
            None => task.active,
            Some(lanes) => {
                let mut there = vec![false; self.frames[&owner].lanes()];
                for (&lane, _) in lanes.iter().zip(&task.active).filter(|&(_, &a)| a) {
                    there[lane] = true;
                }
                there
            }
        };
        Task {
            at: (owner, node),
            active,
        }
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
    /// while it is not computed in all of them.
    fn taken(&self, condition: Key, active: &[bool]) -> Option<[Vec<bool>; 2]> {
        if !self.has(condition, active) {
            return None;
        }
        let Data::Bool(holds) = &self.computed(condition).data else {
            unreachable!("the checker gives a condition the type Bool")
        };
        Some([true, false].map(|taken| {
            let lanes = active.iter().zip(holds);
            lanes.map(|(&a, &h)| a && h == taken).collect()
        }))
    }
}

/// Whether every lane that is on here is on there, too.
fn within(these: &[bool], those: &[bool]) -> bool {
    these.iter().zip(those).all(|(&a, &b)| b || !a)
}

/// The lanes that are on in both.
fn both(these: &[bool], those: &[bool]) -> Vec<bool> {
    these.iter().zip(those).map(|(&a, &b)| a && b).collect()
}

/// Turns on the lanes that are on in `more`; no lanes stand for as many that are off.
fn add(lanes: &mut Vec<bool>, more: &[bool]) {
    lanes.resize(more.len(), false);
    for (lane, &more) in lanes.iter_mut().zip(more) {
        *lane |= more;
    }
}

/// Takes over the values of these lanes; no values stand for as many of no meaning.
fn put<T: Clone + Default>(held: &mut Vec<T>, values: &[T], lanes: &[bool]) {
    held.resize(values.len(), T::default());
    for ((held, value), _) in held
        .iter_mut()
        .zip(values)
        .zip(lanes)
        .filter(|&(_, &on)| on)
    {
        *held = value.clone();
    }
}

/// The values that these lanes have in another instance.
fn over<T: Copy>(values: &[T], lanes: &Lanes) -> Vec<T> {
    lanes.iter().map(|&lane| values[lane]).collect()
}
