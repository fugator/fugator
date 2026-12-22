//! Computing one tick of a program the checker has passed: a column for each expression, under
//! a mask of the lanes that compute it.
//!
//! An `if` computes its condition and then each branch under the lanes that take it (IF-02); a
//! branch that no lane takes is not computed. A `prev` reads what its cell held when the tick
//! began, and what a tick writes comes to the cells at its end (TICK-02). A cell is found by its
//! place in the program: the leaf of the name it belongs to, or the `prev` itself where it looks
//! back at no name (PREV-02, PREV-04).
//!
//! Every place that calls a `defop` has an instance of its own, with cells of its own (DEFOP-03,
//! `20-expressions`, "Der Tick"). An instance is named by the way of calls that leads to it: the
//! instance its call stands in, and the place of the call. That pair gets a number when the call
//! is first computed, and keeps it while the program runs; the top level is number 0. State is
//! found by the number of its instance and then by its written place, never by a place in memory.
//! What makes several instances of one call, as `for-each` will (#322), adds its key to the way:
//! [`Way`] is what would hold it.
//!
//! What one tick computes is kept for each instance apart, and the walk keeps its own stack: no
//! program makes it recurse, however deep its calls go (ADR-0053 sentence 5).
//!
//! An `every-when` runs its body in the lanes where its condition holds or where it has no value
//! to hold (EVERY-02, EVERY-05), and else gives the value of its last run. Where the condition of
//! a `reset-when` holds, the state whose place lies in its body is gone before the body is
//! computed (RESET-02, RESET-04, EVERY-06, ENTER-06, ENTER-07), as the body reads it in the same
//! tick.
//!
//! The nodes are numbered in reading order, so what lies in a part of the program is a range of
//! numbers, and the state of each kind is kept in that order.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use crate::arithmetic;
use crate::check::NON_FINITE;
use crate::column::{Code, Column, Data, Function};
use crate::effect::{self, Goal};
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::port::{CARRIED, Turn};
use crate::read::{Item, Tree};
use crate::scope::{Role, Scoped, Target};
use crate::{Effect, Value};

/// The number of instances of a program without `for-each` (ADR-0053 sentence 5).
const LANES: usize = 1;

/// The number of the instance of the top level.
const TOP: usize = 0;

/// The number of an instance and a written place in the program.
type Key = (usize, usize);

/// The context of `(entered?)` on the top level, among the contexts: it lies in no body.
const OUTERMOST: Key = (usize::MAX, usize::MAX);

/// The way to an instance: the instance the call stands in and the place of the call.
type Way = (usize, usize);

/// How many instances the engine computes in one tick before it stops, and how many places their
/// expressions have together. Calls of calls multiply, so a short program can ask for more than
/// any memory holds.
const MOST_INSTANCES: usize = 4096;

/// How many calls of recursive operators may lie in one another before the engine stops. No rule
/// says where the limit is (PURE-30 says it is generous); this many the example of PURE-26 needs.
const MOST_DEEP: usize = 4;

/// The reason to stop at more.
const DEPTH: &str = "depth";
const MOST_PLACES: usize = 1 << 22;

/// The reason to stop where a tick reads more events than an `Int` counts.
const MANY_EVENTS: &str = "more events than an Int counts";

/// The reason to stop at more instances than that.
const INSTANCES: &str = "more instances than the engine counts";

/// What the bit of a branch holds in one lane.
#[derive(Clone, Copy, Debug, Default)]
struct Branch {
    /// It was active at the last activation of the context around it (ENTER-04).
    was: bool,
    /// How often it was entered since its state began (ENTER-08).
    entries: u64,
}

/// What the state of a program holds between two ticks, each at its place.
#[derive(Default)]
pub(crate) struct Cells {
    /// The number of the instance at the end of each way; 0 is the top level and at no end.
    ways: BTreeMap<Way, usize>,
    /// The cells of names and of `prev`, and the value each `every-when` holds (EVERY-03).
    values: BTreeMap<Key, Column>,
    /// How many activations each `pulse-every` has counted (EVERY-14).
    counts: BTreeMap<Key, Vec<u64>>,
    /// The bit of each branch of an `if` (ENTER-04).
    branches: BTreeMap<Key, Vec<Branch>>,
    /// For a context and an `every-when` in it, how often the context was entered up to the last
    /// run of the body (ENTER-08); at the place of the context, so a reset around it takes it
    /// away (ENTER-06) and one inside it does not (ENTER-07).
    seen: BTreeMap<(Key, Key), Vec<Option<u64>>>,
    /// Whether a tick has been computed: `(entered?)` on the top level (ENTER-03).
    ran: bool,
}

impl Cells {
    /// The number of the instance at the end of this way, a new one for a new way.
    fn instance(&mut self, way: Way) -> usize {
        let next = self.ways.len() + 1;
        *self.ways.entry(way).or_insert(next)
    }

    /// Takes away, in the lanes where `lanes` holds, the state of this instance whose place lies
    /// in the range, and all state of the instances that are called from there, however deep
    /// (RESET-02, RESET-03).
    fn begin_anew(&mut self, instance: usize, range: Range<usize>, lanes: &[bool]) {
        if !lanes.contains(&true) {
            return;
        }
        let mut inside = vec![(instance, range)];
        while let Some((instance, range)) = inside.pop() {
            let calls = self
                .ways
                .range((instance, range.start)..(instance, range.end));
            inside.extend(calls.map(|(_, &callee)| (callee, 0..usize::MAX)));
            self.take_away((instance, range.start)..(instance, range.end), lanes);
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
        fn off<T: Default>(held: &mut [T], lanes: &[bool]) {
            for (value, &gone) in held.iter_mut().zip(lanes) {
                if gone {
                    *value = T::default();
                }
            }
        }
        clear(&mut self.values, range.clone(), |column| {
            for (active, &gone) in column.active.iter_mut().zip(lanes) {
                *active &= !gone;
            }
            column.active.contains(&true)
        });
        // Where one lane goes on, the others begin with what a place without state has.
        let some_go_on = lanes.contains(&false);
        clear(&mut self.counts, range.clone(), |held| {
            off(held, lanes);
            some_go_on
        });
        clear(&mut self.branches, range.clone(), |held| {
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

/// What one tick computes a column for, and under which lanes.
struct Task {
    at: Key,
    active: Vec<bool>,
}

/// One instance in one tick.
struct Frame {
    /// How many calls of recursive operators lead to it (PURE-31).
    deep: usize,
    /// The first node of its code: the `defop`, the `fn`, or 0 for the top level.
    base: usize,
    /// For the call of a `fn`, the instance the `fn` stands in: what its code does not hold is
    /// found there (FN-03).
    around: Option<usize>,
    /// A column for each node of its code that has been computed.
    columns: Vec<Option<Column>>,
    /// The branch of an `if` that is the context of `(entered?)` around the call, none on the top
    /// level (ENTER-02).
    branch: Option<Key>,
    /// The innermost `every-when` inside that context in whose body the call stands (ENTER-08).
    reader: Option<Key>,
}

impl Frame {
    fn column(&self, node: usize) -> Option<&Column> {
        self.columns[node - self.base].as_ref()
    }

    fn set(&mut self, node: usize, column: Column) {
        self.columns[node - self.base] = Some(column);
    }
}

/// What one tick has found out so far.
#[derive(Default)]
struct Found {
    /// The instances it computes, by their numbers.
    frames: BTreeMap<usize, Frame>,
    /// How many places the expressions of these instances have together.
    places: usize,
    /// What the cells hold once the tick has ended.
    fresh: Vec<(Key, Column)>,
    /// The nodes that have done what they do once their condition or arguments are computed.
    begun: BTreeSet<Key>,
    /// For an `every-when`, the lanes in which its body runs.
    runs: BTreeMap<Key, Vec<bool>>,
    /// For a branch, the lanes that enter it in this tick (ENTER-01).
    entering: BTreeMap<Key, Vec<bool>>,
    /// For an `every-when` that runs, the lanes whose context was entered since its last run
    /// (ENTER-08).
    since: BTreeMap<Key, Vec<bool>>,
    /// For a call, the instance it calls.
    called: BTreeMap<Key, usize>,
    /// For a reader what it reads; none where that is its start value.
    read: BTreeMap<Key, Option<Column>>,
}

impl Found {
    /// The instance whose code holds the node, as seen from `instance`: itself, or one around
    /// the `fn` it computes.
    fn owner(&self, mut instance: usize, node: usize) -> usize {
        loop {
            let frame = &self.frames[&instance];
            let inside = node >= frame.base && node - frame.base < frame.columns.len();
            match frame.around {
                Some(around) if !inside => instance = around,
                _ => return instance,
            }
        }
    }

    fn column(&self, (instance, node): Key) -> Option<&Column> {
        self.frames[&self.owner(instance, node)].column(node)
    }

    /// The context of what stands in `branch` and in the body of `reader` in this instance, as
    /// far as they are its own; else that of its call.
    fn context(
        &self,
        instance: usize,
        branch: Option<usize>,
        reader: Option<usize>,
    ) -> (Option<Key>, Option<Key>) {
        let frame = &self.frames[&instance];
        let outer = match branch {
            Some(_) => None,
            None => frame.reader,
        };
        (
            branch.map(|b| (instance, b)).or(frame.branch),
            reader.map(|r| (instance, r)).or(outer),
        )
    }
}

/// The value of `main` or an island in one tick, that of the last of these expressions, none where
/// there is none (TICK-04), and its effects in their order; or the reason to stop. The program has
/// no finding that is an error, so the last expression gives the value (TICK-06, LET-12).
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
    floats: &[bool],
    roots: &[usize],
    cells: &mut Cells,
    turn: &mut Turn<'_>,
) -> Result<(Option<Value>, Vec<(Goal, Effect)>), &'static str> {
    let nodes = tree.nodes();
    let mut found = Found::default();
    found.frames.insert(
        TOP,
        Frame {
            deep: 0,
            base: 0,
            around: None,
            columns: vec![None; nodes.len()],
            branch: None,
            reader: None,
        },
    );
    // What is still to compute, the next on top; each needs what is put above it.
    let mut todo: Vec<Task> = roots
        .iter()
        .rev()
        .map(|&expression| Task {
            at: (TOP, expression),
            active: vec![true; LANES],
        })
        .collect();
    // The effects of the tick, each with the end of the `send` it comes from: what stands in an
    // argument comes before the call (EFFECT-15), and else the text gives the order (EFFECT-14).
    let mut effects = Vec::new();
    while let Some(task) = todo.last() {
        let at = task.at;
        let (instance, id) = at;
        if found.column(at).is_some() {
            todo.pop();
            continue;
        }
        let active = task.active.clone();
        begin(tree, scoped, floats, cells, &mut found, at, &active)?;
        if let Role::Read(read) = scoped.roles[id]
            && !found.read.contains_key(&at)
        {
            let read = turn.read(tree, scoped, &scoped.outside.reads[read], &active)?;
            found.read.insert(at, read);
        }
        let needs: Vec<Task> = needed(tree, scoped, cells, &found, at, &active)
            .into_iter()
            .map(|mut task| {
                task.at.0 = found.owner(task.at.0, task.at.1);
                task
            })
            .filter(|task| found.column(task.at).is_none() && task.active.contains(&true))
            .collect();
        if !needs.is_empty() {
            todo.extend(needs.into_iter().rev());
            continue;
        }
        let computed = |k: usize| found.column((instance, k)).expect("computed before");
        let function = |code, branch, reader| {
            let (branch, reader) = found.context(instance, branch, reader);
            let of = Function {
                code,
                instance,
                branch,
                reader,
            };
            Column::new(Data::Function(vec![of; LANES]), active.clone())
        };
        let mut written = Vec::new();
        let column = match (&scoped.roles[id], &nodes[id].item) {
            (Role::Literal, Item::Leaf(text)) => literal(text, floats[id], active),
            (Role::Operator(op), Item::Seq { children, .. }) => {
                let args: Vec<&Column> = children[1..].iter().map(|&k| computed(k)).collect();
                apply(*op, &args)
            }
            (Role::Name(used), _) => {
                let binding = &scoped.bindings[scoped.uses[*used].binding];
                Column {
                    active,
                    ..computed(binding.expression).clone()
                }
            }
            (Role::Body { bound, body }, _) => {
                // The cell of a name runs with its `let` (PREV-03, PREV-04).
                for &expression in bound {
                    if let Some(name) = scoped.cell_of(expression) {
                        written.push(((instance, name), computed(expression).clone()));
                    }
                }
                computed(*body.last().expect("a body has an expression")).clone()
            }
            (
                Role::If {
                    condition,
                    then,
                    otherwise,
                },
                _,
            ) => {
                let Data::Bool(condition) = &computed(*condition).data else {
                    unreachable!("the checker gives a condition the type Bool")
                };
                Column::select(
                    condition,
                    found.column((instance, *then)),
                    found.column((instance, *otherwise)),
                    &active,
                )
            }
            (Role::Prev { target, start }, _) => {
                let (place, expression) = match *target {
                    Target::Name(used) => {
                        let binding = &scoped.bindings[scoped.uses[used].binding];
                        ((found.owner(instance, binding.name), binding.name), None)
                    }
                    Target::Expression(k) => (at, Some(computed(k).clone())),
                };
                if let Some(expression) = expression {
                    written.push((place, expression));
                }
                let start = start.expect("the checker passes no prev without a start value");
                let held = held(cells, place, &active);
                if let Some(Data::Events(_)) = cells.values.get(&place).map(|cell| &cell.data) {
                    return Err(CARRIED);
                }
                Column::select(
                    &held,
                    cells.values.get(&place),
                    found.column((instance, start)),
                    &active,
                )
            }
            (Role::ResetWhen { body, .. }, _) => {
                computed(*body.last().expect("a body has an expression")).clone()
            }
            (Role::EveryWhen { body, .. }, _) => {
                let runs = &found.runs[&at];
                let last = *body.last().expect("a body has an expression");
                let value = Column::select(
                    runs,
                    found.column((instance, last)),
                    cells.values.get(&at),
                    &active,
                );
                if runs.contains(&true) {
                    let held = Column {
                        active: runs.clone(),
                        ..value.clone()
                    };
                    written.push((at, held));
                }
                value
            }
            (Role::Pulse(n), _) => {
                let counts = cells.counts.entry(at).or_insert_with(|| vec![0; LANES]);
                let beats = counts
                    .iter_mut()
                    .zip(&active)
                    .map(|(count, &a)| {
                        if a {
                            *count += 1;
                        }
                        // The number of the activation less 1 is divisible by n (EVERY-14).
                        a && (*count - 1) % u64::from(*n) == 0
                    })
                    .collect();
                Column::new(Data::Bool(beats), active)
            }
            (Role::Entered { branch, reader }, _) => {
                let entered = match found.context(instance, *branch, *reader) {
                    (_, Some(reader)) => found.since[&reader].clone(),
                    (Some(branch), None) => found.entering[&branch].clone(),
                    // True in the first tick (ENTER-03).
                    (None, None) => vec![!cells.ran; LANES],
                };
                Column::new(Data::Bool(entered), active)
            }
            (Role::Fn { branch, reader, .. }, _) => function(Code::Fn(id), *branch, *reader),
            (
                Role::Bare {
                    defop,
                    branch,
                    reader,
                },
                _,
            ) => function(Code::Defop(*defop), *branch, *reader),
            // The value of the body in the instance of the call.
            (Role::Call { .. } | Role::Apply(_), _) => {
                let callee = found.called[&at];
                let body = body_of(scoped, found.frames[&callee].base, at);
                let last = *body.last().expect("a body has an expression");
                Column {
                    active,
                    ..found
                        .column((callee, last))
                        .expect("computed before")
                        .clone()
                }
            }
            (Role::Nothing, _) => Column::new(Data::Unit(vec![(); LANES]), active),
            (Role::Send { value, goal }, _) => {
                turn.fits(*goal, computed(*value))?;
                let effect = effect::of_send(tree, id, computed(*value));
                effects.push((scoped.ends[id], (*goal, effect)));
                Column::new(Data::Unit(vec![(); LANES]), active)
            }
            (Role::Read(read), _) => {
                let read = &scoped.outside.reads[*read];
                let value = match &found.read[&at] {
                    Some(value) => value.clone(),
                    None => {
                        let start = found.column(read.start(scoped, instance));
                        let start = start.expect("computed before");
                        turn.begin(scoped, read, start)?;
                        Column {
                            active,
                            ..start.clone()
                        }
                    }
                };
                // The cell of an input runs in every tick (PREV-03).
                if let Some(name) = scoped.cell_of(id).filter(|_| read.input.is_some()) {
                    written.push(((instance, name), value.clone()));
                }
                value
            }
            (Role::Count(of), _) => {
                let Data::Events(events) = &computed(*of).data else {
                    unreachable!("the checker lets it count events")
                };
                let count = |events: &Vec<Value>| i32::try_from(events.len()).ok();
                let counts = events.iter().map(count).collect::<Option<Vec<i32>>>();
                Column::new(Data::Int(counts.ok_or(MANY_EVENTS)?), active)
            }
            _ => unreachable!("the checker passes no other expression"),
        };
        if !column.is_finite() {
            return Err(NON_FINITE);
        }
        found.fresh.append(&mut written);
        let frame = found.frames.get_mut(&instance).expect("it computes");
        frame.set(id, column);
        todo.pop();
    }
    for (place, column) in found.fresh {
        let mut cell = cells.values.remove(&place);
        Column::keep(&mut cell, column);
        cells.values.extend(cell.map(|cell| (place, cell)));
    }
    cells.ran = true;
    effects.sort_by_key(|&(end, _)| end);
    let last = roots.last();
    let value = last.and_then(|&last| found.frames[&TOP].column(last));
    Ok((
        value.map(|column| column.value(0)),
        effects.into_iter().map(|(_, effect)| effect).collect(),
    ))
}

/// The body that the call at `at` computes in an instance whose code begins at `base`: that of a
/// `fn` or of a `defop`.
fn body_of(scoped: &Scoped, base: usize, at: Key) -> &[usize] {
    match (&scoped.roles[at.1], &scoped.roles[base]) {
        (Role::Call { defop, .. }, _) => &scoped.defops[*defop].body,
        (_, Role::Fn { body, .. }) => body,
        (_, Role::Defop(defop)) => &scoped.defops[*defop].body,
        _ => unreachable!("a call computes a body"),
    }
}

/// The function that the call of the value of a name at `at` calls.
fn called_function(scoped: &Scoped, found: &Found, at: Key, used: usize) -> Option<Function> {
    let expression = scoped.bindings[scoped.uses[used].binding].expression;
    let column = found.column((at.0, expression))?;
    let Data::Function(of) = &column.data else {
        unreachable!("the checker calls only functions")
    };
    Some(of[0])
}

/// The lanes of `active` in which the cell at this place holds a value.
fn held(cells: &Cells, place: Key, active: &[bool]) -> Vec<bool> {
    let cell = cells.values.get(&place);
    active
        .iter()
        .enumerate()
        .map(|(lane, &a)| a && cell.is_some_and(|c| c.active[lane]))
        .collect()
}

/// The lanes of `active` in which the condition is `taken`.
fn lanes(column: &Column, active: &[bool], taken: bool) -> Vec<bool> {
    let Data::Bool(holds) = &column.data else {
        unreachable!("the checker gives a condition the type Bool")
    };
    active
        .iter()
        .zip(holds)
        .map(|(&a, &h)| a && h == taken)
        .collect()
}

/// What a node does once its condition or its arguments are computed, before anything else in
/// it: an `if` sets the bits of its branches, a `reset-when` takes state away, an `every-when`
/// decides whether its body runs, a call makes its instance. Once in the tick.
fn begin(
    tree: &Tree<'_>,
    scoped: &Scoped,
    floats: &[bool],
    cells: &mut Cells,
    found: &mut Found,
    at: Key,
    active: &[bool],
) -> Result<(), &'static str> {
    let (instance, id) = at;
    if found.begun.contains(&at) {
        return Ok(());
    }
    // A call of a `defop`, or of the value of a name: its instance, with the arguments as the
    // values of the parameters.
    let call = match &scoped.roles[id] {
        Role::Call {
            defop,
            args,
            branch,
            reader,
        } => {
            let defaults = &scoped.defops[*defop].defaults;
            let missing =
                |k: usize| !defaults.contains(&Some(k)) && found.column((instance, k)).is_none();
            if args.iter().any(|&k| missing(k)) {
                return Ok(());
            }
            let (branch, reader) = found.context(instance, *branch, *reader);
            Some((Code::Defop(*defop), None, branch, reader, args.clone()))
        }
        Role::Apply(used) => {
            let Some(of) = called_function(scoped, found, at, *used) else {
                return Ok(());
            };
            let Item::Seq { children, .. } = &tree.nodes()[id].item else {
                unreachable!("a call is a bracket")
            };
            let args = children[1..].to_vec();
            if args.iter().any(|&k| found.column((instance, k)).is_none()) {
                return Ok(());
            }
            Some((of.code, Some(of.instance), of.branch, of.reader, args))
        }
        _ => None,
    };
    if let Some((code, around, branch, reader, args)) = call {
        found.begun.insert(at);
        let callee = cells.instance((instance, id));
        let (base, params, around) = match code {
            Code::Defop(defop) => {
                let defop = &scoped.defops[defop];
                (defop.node, &defop.params, None)
            }
            Code::Fn(node) => {
                let Role::Fn { params, .. } = &scoped.roles[node] else {
                    unreachable!("the code of a fn")
                };
                (node, params, around)
            }
        };
        let places = scoped.ends[base] - base;
        found.places += places;
        if found.frames.len() >= MOST_INSTANCES || found.places > MOST_PLACES {
            return Err(INSTANCES);
        }
        let recursive = matches!(code, Code::Defop(d) if scoped.defops[d].circle.is_some());
        let deep = found.frames[&instance].deep + usize::from(recursive);
        if deep > MOST_DEEP {
            return Err(DEPTH);
        }
        let mut frame = Frame {
            deep,
            base,
            around,
            columns: vec![None; places],
            branch,
            reader,
        };
        for (&arg, &param) in args.iter().zip(params) {
            // A default stands in the definition and is a literal (DEFOP-30).
            let column = match (found.column((instance, arg)), &tree.nodes()[arg].item) {
                (Some(column), _) => column.clone(),
                (None, Item::Leaf(text)) => literal(text, floats[arg], active.to_vec()),
                (None, Item::Seq { .. }) => unreachable!("computed"),
            };
            // The cell of a parameter belongs to the instance and runs with it (DEFOP-03).
            if let Some(name) = scoped.cell_of(param) {
                found.fresh.push(((callee, name), column.clone()));
            }
            frame.set(param, column);
        }
        found.frames.insert(callee, frame);
        found.called.insert(at, callee);
        return Ok(());
    }
    let condition = match scoped.roles[id] {
        Role::If { condition, .. }
        | Role::ResetWhen { condition, .. }
        | Role::EveryWhen { condition, .. } => condition,
        _ => return Ok(()),
    };
    let Some(column) = found.column((instance, condition)).cloned() else {
        return Ok(());
    };
    let column = &column;
    found.begun.insert(at);
    match &scoped.roles[id] {
        Role::If {
            then, otherwise, ..
        } => {
            let taken = [
                (*then, lanes(column, active, true)),
                (*otherwise, lanes(column, active, false)),
            ];
            for (branch, taking) in taken {
                let bits = cells
                    .branches
                    .entry((instance, branch))
                    .or_insert_with(|| vec![Branch::default(); active.len()]);
                let entering = bits
                    .iter_mut()
                    .enumerate()
                    .map(|(lane, bit)| {
                        let entering = taking[lane] && !bit.was;
                        if active[lane] {
                            bit.was = taking[lane];
                        }
                        bit.entries += u64::from(entering);
                        entering
                    })
                    .collect();
                found.entering.insert((instance, branch), entering);
            }
        }
        Role::ResetWhen { body, .. } => {
            let holds = lanes(column, active, true);
            cells.begin_anew(instance, body[0]..scoped.ends[id], &holds);
        }
        Role::EveryWhen { branch, .. } => {
            let holds = lanes(column, active, true);
            let held = held(cells, at, active);
            let runs: Vec<bool> = (0..active.len())
                .map(|lane| active[lane] && (holds[lane] || !held[lane]))
                .collect();
            if runs.contains(&true) {
                let (branch, _) = found.context(instance, *branch, None);
                let context = branch.unwrap_or(OUTERMOST);
                let entries: Vec<u64> = match branch.and_then(|b| cells.branches.get(&b)) {
                    Some(bits) => bits.iter().map(|bit| bit.entries).collect(),
                    None => vec![0; active.len()],
                };
                let seen = cells
                    .seen
                    .entry((context, at))
                    .or_insert_with(|| vec![None; active.len()]);
                let since = seen
                    .iter_mut()
                    .enumerate()
                    .map(|(lane, seen)| {
                        let since = runs[lane] && *seen != Some(entries[lane]);
                        if runs[lane] {
                            *seen = Some(entries[lane]);
                        }
                        since
                    })
                    .collect();
                found.since.insert(at, since);
            }
            found.runs.insert(at, runs);
        }
        _ => {}
    }
    Ok(())
}

/// What the node needs before it can be computed under these lanes, as far as that can be said
/// by now: the branches of an `if` and the body of a `reset-when` or `every-when` once its
/// condition is computed, and the body of a `defop` once the arguments of its call are.
fn needed(
    tree: &Tree<'_>,
    scoped: &Scoped,
    cells: &Cells,
    found: &Found,
    at: Key,
    active: &[bool],
) -> Vec<Task> {
    let (instance, id) = at;
    let task = |node: usize, active: Vec<bool>| Task {
        at: (instance, node),
        active,
    };
    let under = |node: usize| task(node, active.to_vec());
    let column = |node: usize| found.column((instance, node));
    match &scoped.roles[id] {
        Role::Name(used) => vec![under(
            scoped.bindings[scoped.uses[*used].binding].expression,
        )],
        Role::Send { value, .. } | Role::Count(value) => vec![under(*value)],
        Role::Read(read) => match found.read.get(&at) {
            Some(None) => {
                let start = scoped.outside.reads[*read].start(scoped, instance);
                vec![Task {
                    at: start,
                    active: active.to_vec(),
                }]
            }
            _ => Vec::new(),
        },
        Role::Operator(_) => match &tree.nodes()[id].item {
            Item::Seq { children, .. } => children[1..].iter().map(|&k| under(k)).collect(),
            Item::Leaf(_) => unreachable!("a call is a bracket"),
        },
        Role::Body { bound, body } => bound
            .iter()
            .filter(|&&k| scoped.eager[k])
            .chain(body)
            .map(|&k| under(k))
            .collect(),
        Role::If {
            condition,
            then,
            otherwise,
        } => {
            let Some(column) = column(*condition) else {
                return vec![under(*condition)];
            };
            vec![
                task(*then, lanes(column, active, true)),
                task(*otherwise, lanes(column, active, false)),
            ]
        }
        Role::ResetWhen { condition, body } => match column(*condition) {
            None => vec![under(*condition)],
            Some(_) => body.iter().map(|&k| under(k)).collect(),
        },
        Role::EveryWhen {
            condition, body, ..
        } => match found.runs.get(&at) {
            None => vec![under(*condition)],
            Some(runs) => body.iter().map(|&k| task(k, runs.clone())).collect(),
        },
        Role::Prev { target, start } => {
            let (place, mut needs) = match *target {
                Target::Name(used) => {
                    let binding = &scoped.bindings[scoped.uses[used].binding];
                    ((instance, binding.name), Vec::new())
                }
                Target::Expression(k) => (at, vec![under(k)]),
            };
            // The start value only where no value is held (PREV-06).
            let held = held(cells, place, active);
            let without = active.iter().zip(held).map(|(&a, h)| a && !h).collect();
            needs.extend(start.map(|start| task(start, without)));
            needs
        }
        Role::Call { defop, args, .. } => match found.called.get(&at) {
            None => {
                let defaults = &scoped.defops[*defop].defaults;
                let written = args.iter().filter(|&&k| !defaults.contains(&Some(k)));
                written.map(|&k| under(k)).collect()
            }
            Some(&callee) => body_of(scoped, found.frames[&callee].base, at)
                .iter()
                .map(|&k| Task {
                    at: (callee, k),
                    active: active.to_vec(),
                })
                .collect(),
        },
        Role::Apply(used) => match found.called.get(&at) {
            None => {
                let expression = scoped.bindings[scoped.uses[*used].binding].expression;
                let Item::Seq { children, .. } = &tree.nodes()[id].item else {
                    unreachable!("a call is a bracket")
                };
                let mut needs = vec![under(expression)];
                needs.extend(children[1..].iter().map(|&k| under(k)));
                needs
            }
            Some(&callee) => body_of(scoped, found.frames[&callee].base, at)
                .iter()
                .map(|&k| Task {
                    at: (callee, k),
                    active: active.to_vec(),
                })
                .collect(),
        },
        _ => Vec::new(),
    }
}

/// The column of a leaf that is a value.
fn literal(text: &str, float: bool, active: Vec<bool>) -> Column {
    let data = match leaf::kind(text) {
        // binary32, rounded to nearest, ties to even (NUM-10).
        Kind::Number if float => Data::Float(vec![text.parse().expect("digits"); LANES]),
        Kind::Number => Data::Int(vec![
            text.parse().expect("the checker saw the range");
            LANES
        ]),
        Kind::Bool => Data::Bool(vec![text == "true"; LANES]),
        Kind::String => Data::String(vec![string_of(text); LANES]),
        Kind::Keyword => Data::Keyword(vec![text.to_string(); LANES]),
        _ => unreachable!("the checker passes only leaves that are values"),
    };
    Column::new(data, active)
}

/// The characters of a string as it is written: what stands between its quotes, each escape as
/// its character (READ-05, READ-10).
fn string_of(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text[1..text.len() - 1].chars();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => match chars.next().expect("the reader saw the escape") {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                other => other,
            },
            c => c,
        });
    }
    out
}

/// An operator over its arguments, lane by lane; a lane that does not compute keeps a value of no
/// meaning.
fn apply(op: Op, args: &[&Column]) -> Column {
    let lanes = args[0].active.len();
    let active: Vec<bool> = (0..lanes)
        .map(|k| args.iter().all(|a| a.active[k]))
        .collect();
    let data = match (op, &args[0].data) {
        (Op::Not, Data::Bool(a)) => Data::Bool(a.iter().map(|&x| !x).collect()),
        // IFACE-01: numbers, `Bool`, `String` and `Keyword` compare by themselves.
        (Op::Equal, a) => Data::Bool(match (a, &args[1].data) {
            (Data::Int(a), Data::Int(b)) => zip(a, b, |a, b| a == b),
            // NUM-17: equal by IEEE 754.
            (Data::Float(a), Data::Float(b)) => zip(a, b, |a, b| a == b),
            (Data::Bool(a), Data::Bool(b)) => zip(a, b, |a, b| a == b),
            (Data::String(a), Data::String(b)) | (Data::Keyword(a), Data::Keyword(b)) => {
                a.iter().zip(b).map(|(a, b)| a == b).collect()
            }
            _ => unreachable!("the checker gives both sides one type"),
        }),
        (Op::Less, a) => Data::Bool(match (a, &args[1].data) {
            (Data::Int(a), Data::Int(b)) => zip(a, b, |a, b| a < b),
            // NUM-18: less by IEEE 754.
            (Data::Float(a), Data::Float(b)) => zip(a, b, |a, b| a < b),
            _ => unreachable!("the checker passes < only for numbers"),
        }),
        (Op::Subtract, Data::Int(a)) if args.len() == 1 => {
            Data::Int(a.iter().map(|&x| arithmetic::negate(x)).collect())
        }
        // LIB-08: the same Float with the other sign.
        (Op::Subtract, Data::Float(a)) if args.len() == 1 => {
            Data::Float(a.iter().map(|&x| -x).collect())
        }
        // More than two arguments are computed from the left (LIB-04).
        (_, Data::Int(first)) => {
            let operation = match op {
                Op::Add => arithmetic::add,
                Op::Subtract => arithmetic::subtract,
                Op::Multiply => arithmetic::multiply,
                Op::Divide => arithmetic::quotient,
                Op::Modulo => arithmetic::remainder,
                _ => unreachable!("an operator on two numbers"),
            };
            Data::Int(args[1..].iter().fold(first.clone(), |so_far, next| {
                let Data::Int(next) = &next.data else {
                    unreachable!("the checker gives the arguments one type")
                };
                zip(&so_far, next, operation)
            }))
        }
        // NUM-11: IEEE 754 in binary32, rounded to nearest, ties to even.
        (_, Data::Float(first)) => {
            let operation: fn(f32, f32) -> f32 = match op {
                Op::Add => |a, b| a + b,
                Op::Subtract => |a, b| a - b,
                Op::Multiply => |a, b| a * b,
                Op::Divide => |a, b| a / b,
                _ => unreachable!("an operator on two Float"),
            };
            Data::Float(args[1..].iter().fold(first.clone(), |so_far, next| {
                let Data::Float(next) = &next.data else {
                    unreachable!("the checker gives the arguments one type")
                };
                zip(&so_far, next, operation)
            }))
        }
        _ => unreachable!("the checker gives the arguments their types"),
    };
    // A step from the left that leaves the finite numbers does not come back into them: the
    // arguments are finite, and infinity or NaN beside a finite number stays one or the other.
    Column::new(data, active)
}

fn zip<T: Copy, R>(a: &[T], b: &[T], operation: impl Fn(T, T) -> R) -> Vec<R> {
    a.iter().zip(b).map(|(&a, &b)| operation(a, b)).collect()
}
