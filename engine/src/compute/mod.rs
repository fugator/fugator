//! Computing one tick of a program the checker has passed: a column for each expression, under
//! a mask of the lanes that compute it. This file holds what the parts of the language share and
//! the walk; each part has a file of its own:
//!
//! - [`literal`]: leaves that are values;
//! - [`operators`]: calls of the eight operators (`20-expressions`);
//! - [`library`]: calls of the names of the library over single numbers and `Bool`, and [`components`]
//!   of those that go over all the components of a vector (`73-library`);
//! - [`composed`]: those that are made of others (`78-math`), and [`spatial`] of them those over poses (`79-poses`);
//! - [`generic`]: `Some`, `None` and `or-else` (`73-library`);
//! - [`lists`]: the functions over lists that the library gives (`73-library`);
//! - [`text`]: the functions over text and `format` (`82-text`);
//! - [`names`]: names, `let` and `do` (`30-names`);
//! - [`branch`]: `if` (`35-if`);
//! - [`state`]: `prev` (`40-state`);
//! - [`renew`]: `reset-when`, `every-when`, `pulse-every` and `(entered?)` (`42-reset-when`,
//!   `44-every-when`, `46-entered`);
//! - [`function`]: `fn` and calls of its value (`50-fn`);
//! - [`defop`]: calls of a `defop` (`52-defop`) or a method (`59-interfaces`);
//! - [`record`]: the values of records and enums, and `with` (`56-records`);
//! - [`matching`]: `match` (`58-match`);
//! - [`effect`]: `send` and `(nothing)` (`62-effects`);
//! - [`port`]: readers of ports, `count` over events (`61-ports`) and `fired?` (`72-sources`);
//! - [`time`]: `now`, `tick-dt`, `tick-rate`, `seconds` and `cycle` (`74-time`);
//! - [`identity`]: `random`, `random2`, `random3`, `new-id`, `id-of`, `hash` and `hash-float` (`75-identity`);
//! - [`collections`]: lists and the operations over them (`64-collections`);
//! - [`each`]: `for-each` (`48-for-each`);
//! - [`sequence`]: `sequence` and its steps (`91-sequences`);
//! - [`raster`]: sizes and rasters (`67-rasters`);
//! - [`reading`]: what `texel`, `sample` and the aggregates read of a raster, and the vectors that
//!   are places in one (`67-rasters`);
//! - [`readback`]: `readback` (`66-gpu`);
//! - [`draw`]: `draw` and `draw-strokes` (`77-draw`), with [`triangles`], [`strokes`] and their [`target`], and
//!   [`vertex`]: cameras (`76-camera`), curves and meshes;
//! - [`lifted`]: operators and `select` over rasters (`67-rasters`);
//! - [`kernel`]: the delegate of a `generate`, for a device that computes in the place of the CPU;
//! - [`held`]: what a node gives while a kernel is built, [`outside`] what comes into one from
//!   outside, and [`same`] what is the same for all its texels;
//! - [`loops`]: the loops and lists of a kernel;
//! - [`long`]: long loops outside a GPU body, as kernels;
//! - [`trace`]: a kernel computed on the CPU, to compare a device with;
//! - [`lacking`]: expressions without a value (`88-failure`);
//! - [`instances`]: the instances that calls make;
//! - [`cells`]: the state between two ticks;
//! - [`swap`]: which of it another version of the program takes over (`69-swap`).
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

mod animation;
mod blocks;
mod branch;
mod cells;
mod civil;
mod collections;
mod components;
mod composed;
mod defop;
mod draw;
mod each;
mod effect;
mod elements;
mod fade;
mod fading;
mod failing;
mod function;
mod generic;
mod grain;
mod held;
mod identity;
mod instances;
mod kernel;
mod lacking;
mod library;
mod lifted;
mod lists;
mod literal;
mod long;
mod loops;
mod maps;
mod matching;
mod medium;
mod mixing;
mod names;
mod operators;
mod ordered;
mod outside;
mod pooled;
mod port;
mod raster;
mod readback;
mod reading;
mod record;
mod renew;
mod retain;
mod same;
mod sequence;
mod spatial;
mod state;
mod stateful;
mod stored;
mod strokes;
mod swap;
mod target;
mod text;
mod time;
mod trace;
mod triangles;
mod vertex;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use crate::check::{LARGE_TYPES, NON_FINITE, Typed};
use crate::column::{Column, Data, Pools};
use crate::effect::Goal;
use crate::half::in_format;
use crate::library::{Generic, Head};
use crate::op::Op;
use crate::part::FAULT;
use crate::port::{Owner, Post, Turn};
use crate::read::{Item, Tree};
use crate::reading::Reading;
use crate::scope::{Declared, Dimensions, RASTER_SIGNATURES, Role, Scoped};
use crate::stateful::Stateful;
use crate::{Effect, Lack, Value};
use cells::{ElementKey, Key};
use collections::{EXPRESSION, Loop, empty_lists};
use draw::Drawings;
use effect::{Act, Place};
use fade::Share;
use function::Applied;
use instances::{Frame, Frames, Lanes, TOP};
use lacking::Lacks;
use mixing::mixes;
use raster::Generated;
use reading::{Aggregates, on_the_gpu};
use sequence::Lasting;

pub(crate) use cells::Cells;
pub(crate) use swap::{Roots, Side, carried, ended, same_type};
pub use trace::Traced;

/// Of how many plain values a value may be made before the engine stops: records that hold a value
/// twice, in one another, can be exponentially large.
const MOST_IN_A_VALUE: usize = 1 << 16;

/// How deep values may lie in one another before the engine stops. Records in a list of a record of
/// the same type can lie deeper with every tick, and a walk over a value is as deep as it is.
const DEEPEST_VALUE: usize = 1 << 9;

/// Of how many parts a tick may make values, and how many it may compare, before the engine stops.
/// Every record and every `with` holds all its fields, and `=` goes over all that lies in two
/// values, so that a short program can make very many.
const MOST_IN_A_TICK: usize = 1 << 22;

/// The reason to stop at more.
const LARGE_VALUES: &str = "larger values than the engine counts";

/// What one tick computes a column for, and under which lanes.
#[derive(Clone)]
struct Task {
    at: Key,
    active: Rc<[bool]>,
}

impl Task {
    /// These nodes of one instance, all under the same lanes.
    fn each(instance: usize, nodes: impl IntoIterator<Item = usize>, active: &[bool]) -> Vec<Task> {
        let nodes = nodes.into_iter();
        let active: Rc<[bool]> = active.into();
        nodes
            .map(|node| Task {
                at: (instance, node),
                active: Rc::clone(&active),
            })
            .collect()
    }
}

/// The walk over one tick, and what it has found out so far.
struct Walk<'t, 'a, 'r> {
    tree: &'t Tree<'a>,
    scoped: &'t Scoped,
    typed: &'t Typed,
    cells: &'t mut Cells,
    /// The tick of the island that computes: what goes in and out there.
    turn: &'t mut Turn<'r>,
    /// The instances it computes, by their numbers.
    frames: Frames,
    /// How many places the expressions of these instances have together.
    places: usize,
    /// How many parts of values it has made and compared.
    parts: usize,
    /// What the cells hold once the tick has ended.
    written: Vec<(Key, Column)>,
    /// What each `readback` holds then.
    read_back: Vec<readback::Written>,
    /// How many instances without state it has made.
    stateless: usize,
    /// The lanes in which a node has done what it does once its condition or arguments are
    /// computed.
    begun: BTreeMap<Key, Vec<bool>>,
    /// For an `every-when`, the lanes in which its body runs.
    runs: BTreeMap<Key, Vec<bool>>,
    /// For a `match`, each branch that lanes take, and these lanes.
    taken: BTreeMap<Key, Vec<(usize, Vec<bool>)>>,
    /// For an `xfade`, each branch that runs, in the order of the text.
    shares: BTreeMap<Key, Vec<Share>>,
    /// For the `if` of a later case of a `cond`, the lanes that took a case before it and have not been told to it yet.
    served: BTreeMap<Key, Vec<bool>>,
    /// For a branch, the lanes that enter it in this tick (ENTER-01).
    entering: BTreeMap<Key, Vec<bool>>,
    /// For an `every-when` that runs, the lanes whose context was entered since its last run
    /// (ENTER-08).
    since: BTreeMap<Key, Vec<bool>>,
    /// For an `every-when` that is active, the show time since its last run in each lane, which is
    /// `tick-dt` in its body (EVERY-07).
    lengths: BTreeMap<Key, Vec<i128>>,
    /// For a call of an operator by its name, or a `for-each`, its instance.
    called: BTreeMap<Key, usize>,
    /// For a call of function values, or an operation that calls them, its instances.
    applied: BTreeMap<Key, Vec<Applied>>,
    /// The instances of the steps that are over, in which a function stands that they gave.
    outlived: BTreeMap<Key, Vec<usize>>,
    /// The operations that call a function for each element or for each step, and how far they are.
    loops: BTreeMap<Key, Loop>,
    /// For a `generate`, and a call that lifts a `defop`, the rasters it gives, as far as they are
    /// computed.
    generated: BTreeMap<Key, Generated>,
    /// The sequences with which a step of another one ends (STEP-27).
    lasting: BTreeMap<Key, Lasting>,
    /// For a `draw` or a `draw-strokes`, what it has drawn so far.
    drawn: BTreeMap<Key, Drawings>,
    /// For a reader what it reads; none where that is its start value.
    read: BTreeMap<Key, Option<Column>>,
    acts: Vec<Act>,
    /// How much is in the values of the effects, written out.
    sent: usize,
    /// How many steps it has made, and how many elements of lists.
    steps: u64,
    elements: usize,
    /// How many steps the texels that a device computes make at most.
    on_the_device: u64,
    /// How many more the CPU may make for those that it computes in blocks.
    in_blocks: u64,
    /// How many parts of the program the making of the next kernel may look at.
    to_look_at: Cell<usize>,
    /// The calls and the `generate` whose texels had no kernel in this tick, or none that was worth it, each
    /// with how many texels it had.
    without_a_kernel: BTreeMap<usize, u128>,
    /// How many texels its rasters have together, with those that are gone by now.
    texels: Cell<usize>,
    /// What the aggregates gave over the rasters of this tick, by where their texels lie, with the
    /// texels: a delegate asks it for each of its texels.
    aggregates: RefCell<Aggregates>,
    /// The strangers: keywords that kernels take from outside, as from a message or a cell, and that do
    /// not stand in the text.
    strangers: RefCell<Vec<Rc<str>>>,
    /// The elements in which a `new-id` has made an `Id`, each by the keys and the ranks of itself and of those
    /// around it, with its number.
    makers: RefCell<HashMap<Vec<(ElementKey, usize)>, usize>>,
    /// The lanes of each `xfade` in which an entry of its weights fits no branch (FADE-12).
    lost: BTreeMap<Key, Vec<bool>>,
    /// Whether something has no value in this tick (FAIL-01).
    lacks_any: bool,
    /// Whether some call lies too deep (PURE-59).
    reaches_the_limit: bool,
    /// Why what is computed just now has no value, in the lanes in which that comes out only then.
    failed: Option<Lacks>,
    /// Where a hole has left an expression without a value that stands before the last one of a body, in a program
    /// with a `sequence` (STEP-31).
    left_open: Vec<Place>,
}

/// What a tick gives: its value or why it has none, nothing where there is no expression (TICK-04), and its
/// effects in their order, each with where it goes.
pub(crate) type Given = (Option<Result<Value, Lack>>, Vec<(Goal, Effect)>);

/// The value of `main` in one tick, that of the last of these expressions, and the effects; or the
/// reason to stop. An island has effects only: no one reads its value, which may be a function. The program has
/// no finding that is an error, so the last expression gives the value (TICK-06, LET-12).
///
/// Only what this value and the cells need is computed (INCR-01, INCR-27): a binding when its
/// name is first read, or with its `let` where a cell runs with it, once in the tick (LET-05);
/// the expression at `_` only where a cell arises in it (LET-16). A call computes every argument,
/// and a call of an operator with state is computed where its value is not needed.
pub(crate) fn tick(
    tree: &Tree<'_>,
    scoped: &Scoped,
    typed: &Typed,
    roots: &[usize],
    cells: &mut Cells,
    turn: &mut Turn<'_>,
) -> Result<Given, &'static str> {
    let mut frames = Frames::default();
    frames.insert(TOP, Frame::top(tree.nodes().len()));
    let mut walk = Walk {
        tree,
        scoped,
        typed,
        cells,
        turn,
        frames,
        places: 0,
        parts: 0,
        written: Vec::new(),
        read_back: Vec::new(),
        stateless: 0,
        begun: BTreeMap::new(),
        runs: BTreeMap::new(),
        taken: BTreeMap::new(),
        shares: BTreeMap::new(),
        served: BTreeMap::new(),
        entering: BTreeMap::new(),
        since: BTreeMap::new(),
        lengths: BTreeMap::new(),
        called: BTreeMap::new(),
        applied: BTreeMap::new(),
        outlived: BTreeMap::new(),
        loops: BTreeMap::new(),
        generated: BTreeMap::new(),
        lasting: BTreeMap::new(),
        drawn: BTreeMap::new(),
        read: BTreeMap::new(),
        acts: Vec::new(),
        sent: 0,
        steps: 0,
        elements: 0,
        on_the_device: 0,
        in_blocks: blocks::MOST_STEPS,
        to_look_at: Cell::new(usize::MAX),
        without_a_kernel: BTreeMap::new(),
        texels: Cell::new(0),
        aggregates: RefCell::default(),
        strangers: RefCell::default(),
        makers: RefCell::default(),
        lost: BTreeMap::new(),
        lacks_any: false,
        reaches_the_limit: false,
        failed: None,
        left_open: Vec::new(),
    };
    walk.no_events_from_before()?;
    walk.walk(roots)?;
    let is_an_island = matches!(walk.turn.owner, Owner::Island(_));
    let last = roots.last().filter(|_| !is_an_island);
    let lack = last.and_then(|&last| walk.lack((TOP, last), 0));
    if let (Some(&last), None) = (last, &lack) {
        // Lists that share their elements are written out apart. The texels of a raster are counted
        // as such.
        let value = walk.computed((TOP, last));
        value.data.bring_in(&[true])?;
        let size = match value.data {
            Data::Raster(_) => 1,
            _ => value.size(0),
        };
        walk.more_elements(size)?;
    }
    let value = last.map(|&last| {
        if let Some(lack) = lack {
            return Ok(Err(lack));
        }
        let value = walk.computed((TOP, last)).value(0);
        Ok(Ok(match typed.on_the_gpu.get(&last) {
            Some(of) => on_the_gpu(value, of.as_ref().ok_or(LARGE_TYPES)?, &scoped.types),
            None => value,
        }))
    });
    let value = value.transpose()?;
    let effects = effect::in_order(std::mem::take(&mut walk.acts));
    walk.end();
    Ok((value, effects))
}

/// The value of an expression of the top level that reads nothing, has no state and does not act:
/// one of a declaration (NR-73) or of a script.
pub(crate) fn alone(
    tree: &Tree<'_>,
    scoped: &Scoped,
    typed: &Typed,
    node: usize,
    post: &mut Post,
) -> Result<Result<Value, Lack>, &'static str> {
    let (mut cells, mut turn) = (Cells::default(), Turn::of_show(post));
    let (value, _) = tick(tree, scoped, typed, &[node], &mut cells, &mut turn)?;
    Ok(value.expect("it has one expression"))
}

impl<'t> Walk<'t, '_, '_> {
    /// Computes these expressions of the top level, in their order, and all they need.
    fn walk(&mut self, roots: &[usize]) -> Result<(), &'static str> {
        // What is still to compute, the next on top; each needs what is put above it, with the place of the one that does.
        let roots = Task::each(TOP, roots.iter().rev().copied(), &[true]);
        let mut todo: Vec<(Task, usize)> = roots.into_iter().map(|task| (task, 0)).collect();
        while let Some((task, by)) = todo.last() {
            let at = task.at;
            let active: Rc<[bool]> = match self.column(at) {
                None if !self.lacks_any => Rc::clone(&task.active),
                _ => self.missing(at, &task.active).into(),
            };
            if !active.contains(&true) {
                match self.reaches_the_limit && self.is_given_up(at, &task.active) {
                    // What needs it may need nothing else.
                    true => todo.truncate(by + 1),
                    false => _ = todo.pop(),
                }
                continue;
            }
            if self.typed.unfinished.calls.contains(&at.1) {
                self.does_not_run(at, &active, &Lack::hole());
                continue;
            }
            if self.reaches_the_limit && self.frames[&at.0].is_too_deep() {
                self.does_not_run(at, &active, &Lack::too_deep());
                continue;
            }
            self.begin(at, &active)?;
            if let Some(why) = self.failed.take() {
                self.has_no_value(at, why);
                continue;
            }
            let needs = self.needs(at, &active).into_iter();
            let mut needs: Vec<Task> = needs.map(|task| self.of_the_owner(task)).collect();
            needs
                .retain(|task| task.active.contains(&true) && !self.is_done(task.at, &task.active));
            if !needs.is_empty() {
                if !self.reaches_the_limit || !self.gives_up(at, &active) {
                    let by = todo.len() - 1;
                    todo.extend(needs.into_iter().rev().map(|task| (task, by)));
                }
                continue;
            }
            if self.lacks_any && self.passes_on(at, &active)? {
                continue;
            }
            self.more_steps(EXPRESSION + active.len() + self.outward(at, active.len()))?;
            if let Some(column) = self.of_another(at, &active) {
                // It counts like one of its own: where lanes come to it later, it becomes one.
                self.weigh(at, &column)?;
                let (instance, id) = at;
                if let Role::Body { bound, .. } = &self.scoped.roles[id] {
                    self.write_bound(instance, bound);
                }
                let frame = self.frames.get_mut(&instance).expect("it computes");
                frame.share(id, column);
                continue;
            }
            let compared = self.compared(at);
            self.more_steps(compared.saturating_mul(active.len()))?;
            self.parts += compared;
            let column = self.compute(at, active.to_vec())?;
            let active = match self.failed.take() {
                None => active,
                Some(why) => {
                    self.has_no_value(at, why);
                    self.missing(at, &active).into()
                }
            };
            if !active.contains(&true) {
                continue;
            }
            let column = match column.active[..] == active[..] {
                true => column,
                false => Column {
                    active: active.to_vec(),
                    ..column
                },
            };
            let column = self.in_its_format(at, column)?;
            // What it has copied.
            self.more_steps(column.data.entries(false))?;
            if !column.is_finite() {
                return Err(NON_FINITE);
            }
            self.weigh(at, &column)?;
            let (instance, id) = at;
            let frame = self.frames.get_mut(&instance).expect("it computes");
            frame.set(id, column);
            // Where a call lies too deep, what needs this one may need no more.
            if !self.reaches_the_limit {
                todo.pop();
            }
        }
        Ok(())
    }

    /// The column of another node that is that of this one as it is: that of what a name stands for, or
    /// of the last expression of a body or of an operator that is called.
    fn of_another(&self, at: Key, active: &[bool]) -> Option<Rc<Column>> {
        let (instance, id) = at;
        if self.frames[&instance].column(id).is_some() || self.is_an_unfinished_kernel(id) {
            return None;
        }
        let (owner, node) = match &self.scoped.roles[id] {
            Role::Name(used) => {
                let Item::Leaf(text) = self.tree.nodes()[id].item else {
                    return None;
                };
                if crate::leaf::kind(text) == crate::leaf::Kind::FieldPath {
                    return None;
                }
                let expression = self.expression(*used);
                match self.owner(instance, expression) {
                    (owner, None) => (owner, expression),
                    _ => return None,
                }
            }
            Role::Body { body, .. } => (instance, *body.last()?),
            Role::Call { .. } if !self.generated.contains_key(&at) => {
                let result = self.result_of(*self.called.get(&at)?);
                // What a GPU body gives has the format of its colours only outside of that (RASTER-50).
                if self.is_on_the_gpu(result) && !self.is_on_the_gpu(at) {
                    return None;
                }
                result
            }
            _ => return None,
        };
        let column = self.frames[&owner].shared(node)?;
        (column.active == active).then(|| Rc::clone(column))
    }

    /// Counts the parts of the values that this node has made, or gives the reason to stop at too
    /// many.
    fn weigh(&mut self, (instance, id): Key, column: &Column) -> Result<(), &'static str> {
        let makes_one = match &self.scoped.roles[id] {
            Role::Record { .. } | Role::Case { .. } | Role::With { .. } => true,
            Role::Generic { of, .. } => of.gives_an_option() || *of == Generic::Pair,
            _ => false,
        };
        if makes_one {
            self.parts += column.data.parts();
        }
        let size = column.data.size();
        if size > MOST_IN_A_VALUE
            || self.parts > MOST_IN_A_TICK
            || column.data.depth() > DEEPEST_VALUE
        {
            return Err(LARGE_VALUES);
        }
        match column.active.len() {
            // Each part has a value for each lane.
            lanes if lanes > 1 && size > 1 => {
                let frame = self.frames.get_mut(&instance).expect("it computes");
                frame.elements += size * lanes;
                self.more_elements(size * lanes)
            }
            _ => Ok(()),
        }
    }

    /// How many steps it takes from this node to what it reads in the instances around its own: for
    /// each of them a look at it, and at each lane.
    fn outward(&self, (instance, id): Key, lanes: usize) -> usize {
        match self.scoped.roles[id] {
            Role::Name(_)
            | Role::Apply(_)
            | Role::Prev { .. }
            | Role::Entered { .. }
            | Role::Stateful { .. }
            | Role::Fn { .. }
            | Role::Bare { .. }
            | Role::Moment(_)
            | Role::Make(_)
            | Role::Send { .. }
            | Role::Save { .. }
            | Role::Read(_)
            | Role::Content { .. }
            | Role::Call { .. } => self.frames[&instance].outward() * 2 * (EXPRESSION / 8 + lanes),
            _ => 0,
        }
    }

    /// What a node does once its condition or its arguments are computed, before anything else in
    /// it: an `if` sets the bits of its branches, a `match` gives the names of its patterns their
    /// values, an `xfade` does both, a `reset-when` takes state away, an `every-when` decides whether its body runs, a call
    /// makes its instance. In each lane once in the tick.
    fn begin(&mut self, at: Key, active: &[bool]) -> Result<(), &'static str> {
        if self.is_an_unfinished_kernel(at.1) {
            return Ok(());
        }
        match self.loops.get(&at) {
            None | Some(Loop::Long(_)) => {}
            Some(Loop::Each(_)) => return self.advance_each(at, active),
            Some(Loop::Sequence(_)) => return self.advance_sequence(at),
            Some(Loop::Asking(_)) => return self.advance_asking(at),
            Some(Loop::Mixing(_)) => return self.advance_the_mixing(at),
            Some(_) => return self.advance(at),
        }
        let role = &self.scoped.roles[at.1];
        if matches!(role, Role::Fade { .. }) {
            self.begin_to_mix_the_branches(at, active)?;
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
        let begun = match role {
            Role::If {
                condition,
                then,
                otherwise,
            } => self.begin_if(at, *condition, [*then, *otherwise], active),
            Role::Match { value, branches } => self.begin_match(at, *value, branches, active),
            Role::Fade {
                value,
                time,
                resets,
                branches,
            } => self.begin_fade(at, (*value, *time), *resets, branches, active)?,
            Role::ResetWhen { condition, body } => {
                self.begin_reset_when(at, *condition, body, active)
            }
            Role::EveryWhen {
                condition, branch, ..
            } => self.begin_every_when(at, *condition, *branch, active)?,
            Role::Apply(used) => self.begin_apply(at, *used, active)?,
            Role::Call {
                defop,
                args,
                branch,
                reader,
                ..
            } => self.begin_call(at, *defop, args, (*branch, *reader), active)?,
            Role::Operation { of, args, options } if of.has_delegate() => {
                self.begin_loop(at, *of, args, options, active)?
            }
            Role::Generic {
                of: Generic::AndThen,
                args,
            } => self.begin_and_then(at, [args[0], args[1]], active)?,
            Role::Generic { of, args } if of.has_delegate() => {
                self.begin_asking(at, args, active)?
            }
            Role::Pool { capacity, init, .. } => self.begin_pool(at, *capacity, *init, active)?,
            Role::Stateful { of, args, .. } if of.compares_lists() => {
                self.begin_compared(at, args, active)?
            }
            Role::ForEach { .. } => self.begin_each(at, active)?,
            Role::Sequence(_) => self.begin_sequence(at, active)?,
            Role::Generate { size, delegate } => {
                self.begin_generate(at, *size, *delegate, active)?
            }
            Role::Draw(drawing) => self.begin_draw(at, drawing, active)?,
            Role::Read(read) | Role::Fired(read) => self.begin_read(at, *read, active)?,
            Role::Content { of, .. } => self.begin_content(at, *of, active)?,
            role if mixes(role) => self.begin_to_mix(at, active)?,
            Role::Stateful { of, args, .. } if *of == Stateful::Smooth => {
                self.begin_to_smooth(at, args, active)?
            }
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
    /// by now: the branches of an `if`, a `match` or an `xfade` and the body of a `reset-when` or `every-when`
    /// once its condition is computed, and the body of a call once its arguments are.
    fn needs(&self, at: Key, active: &[bool]) -> Vec<Task> {
        let (instance, id) = at;
        if self.is_an_unfinished_kernel(id) {
            return Task::each(instance, self.beside_the_kernel(id), active);
        }
        if let Some(needs) = self.needs_of_the_methods(at) {
            return needs;
        }
        match &self.scoped.roles[id] {
            Role::Operator(_)
            | Role::Timed(_)
            | Role::Dated(_)
            | Role::Make(_)
            | Role::Text(_)
            | Role::Format(_) => Task::each(instance, self.arguments(id).iter().copied(), active),
            Role::Named { args, .. } => Task::each(instance, args.iter().copied(), active),
            Role::FormatTime { args, .. } => Task::each(instance, [args[0]], active),
            Role::Name(used) => Task::each(instance, [self.expression(*used)], active),
            Role::Body { bound, body } => self.needs_of_a_body(instance, bound, body, active),
            Role::If {
                condition,
                then,
                otherwise,
            } => self.needs_of_if(at, *condition, [*then, *otherwise], active),
            Role::Match { value, .. } => self.needs_of_match(at, *value, active),
            Role::Fade { value, time, .. } => self.needs_of_fade(at, (*value, *time), active),
            Role::Prev {
                target,
                start,
                delay: None,
            } => self.needs_of_prev(at, *target, *start, active),
            Role::Prev { target, start, .. } => self.needs_of_readback(at, *target, *start, active),
            Role::ResetWhen { condition, body } => {
                self.needs_of_reset_when(at, *condition, body, active)
            }
            Role::EveryWhen {
                condition, body, ..
            } => self.needs_of_every_when(at, *condition, body, active),
            Role::Apply(used) => self.needs_of_apply(at, *used, active),
            Role::Call { args, .. } => self.needs_of_call(at, args, active),
            Role::List(items) | Role::Map(items) => {
                Task::each(instance, items.iter().copied(), active)
            }
            Role::Operation { args, options, .. } => {
                let options = options.iter().map(|&(_, value)| value);
                self.needs_of_operation(at, args.iter().copied().chain(options), active)
            }
            Role::Pool { capacity, init, .. } => {
                let parts = init.iter().chain([capacity]).copied();
                self.needs_of_operation(at, parts, active)
            }
            Role::Stateful { args, .. } => {
                self.needs_of_operation(at, args.iter().copied(), active)
            }
            Role::ForEach { .. } => self.needs_of_each(at, active),
            Role::Sequence(_) => self.needs_of_sequence(at),
            Role::Rel(k) => Task::each(instance, [*k], active),
            Role::Sides(sides) => Task::each(instance, sides.iter().copied(), active),
            Role::SizeOf(raster) => Task::each(instance, [*raster], active),
            Role::Is { value, .. } => Task::each(instance, [*value], active),
            Role::Fill { size, value } => Task::each(instance, [*size, *value], active),
            Role::Generate { size, delegate } => {
                let needs = self.needs_of_the_texels(at);
                needs.unwrap_or_else(|| Task::each(instance, [*size, *delegate], active))
            }
            Role::Draw(drawing) => self.needs_of_draw(at, drawing, active),
            Role::Camera(fields) => {
                Task::each(instance, fields.iter().map(|&(_, value)| value), active)
            }
            Role::Geometry { list, .. } => Task::each(instance, [*list], active),
            Role::Fit {
                list, tolerance, ..
            } => Task::each(instance, [*list, *tolerance], active),
            Role::AnimAt { anim, time } => Task::each(instance, [*anim, *time], active),
            Role::Select(args) => Task::each(instance, *args, active),
            Role::Grain {
                picture,
                strength,
                scale,
            } => {
                let args = [*picture, *strength].into_iter().chain(*scale);
                Task::each(instance, args, active)
            }
            Role::Texel { raster, place, .. } => Task::each(instance, [*raster, *place], active),
            Role::Vector { parts, .. } | Role::Merge(parts) => {
                Task::each(instance, parts.iter().copied(), active)
            }
            Role::Record { values, .. } => {
                Task::each(instance, values.iter().map(|&(_, value)| value), active)
            }
            Role::Case { parts, .. } => Task::each(instance, parts.iter().copied(), active),
            Role::Generic {
                of: Generic::AndThen,
                args,
            } => self.needs_of_and_then(at, [args[0], args[1]], active),
            Role::Generic { args, .. } => self.needs_of_operation(at, args.iter().copied(), active),
            Role::Catch(caught) => Task::each(instance, [*caught], active),
            Role::With { record, values, .. } => {
                let values = values.iter().map(|&(_, value)| value);
                Task::each(instance, [*record].into_iter().chain(values), active)
            }
            Role::Send { value, .. } | Role::Save { value, .. } => {
                Task::each(instance, [*value], active)
            }
            Role::Read(read) | Role::Fired(read) => self.needs_of_read(at, *read, active),
            Role::Content { of, .. } => self.needs_of_content(at, *of),
            Role::Look { .. } => self.needs_of_look(at, self.look(id), active),
            Role::ToWrite { args, .. } | Role::Osc(args) => {
                Task::each(instance, args.iter().copied(), active)
            }
            Role::Hole { args, .. } => Task::each(instance, args.iter().copied(), active),
            Role::Fn { .. } => Task::each(instance, self.scoped.captures(id), active),
            _ => Vec::new(),
        }
    }

    /// How many parts of values the node compares or mixes, once all it needs is computed.
    fn compared(&self, (instance, id): Key) -> usize {
        let size = |of: usize| self.computed((instance, of)).data.size();
        match self.scoped.roles[id] {
            Role::Operator(Op::Equal | Op::Library(Head::NotEqual)) => size(self.arguments(id)[0]),
            Role::Operator(Op::Less | Op::Library(_)) => {
                // A number and a vector have few parts, whatever the program says.
                let first = &self.computed((instance, self.arguments(id)[0])).data;
                match first.size() > 1 && first.vector().is_none() {
                    true => first.size(),
                    false => 0,
                }
            }
            Role::Make(_) => {
                let sizes = self.arguments(id).iter().map(|&of| size(of));
                sizes.fold(0, usize::saturating_add)
            }
            _ => 0,
        }
    }

    /// The column of a node, once all it needs is computed, or the reason to stop.
    fn compute(&mut self, at: Key, active: Vec<bool>) -> Result<Column, &'static str> {
        let (instance, id) = at;
        if self.typed.unfinished.kernels.contains(&id) {
            return Ok(self.fails(&active, &Lack::hole()));
        }
        if self.typed.unfinished.doubtful.contains(&id) {
            return Err(FAULT);
        }
        Ok(match &self.scoped.roles[id] {
            Role::Literal => {
                let Item::Leaf(text) = self.tree.nodes()[id].item else {
                    unreachable!("a literal is a leaf")
                };
                literal::literal(text, self.typed.floats[id], active)
            }
            Role::Operator(op) => self.compute_operator(at, self.arguments(id), *op, active)?,
            Role::Named { op, args, .. } => self.compute_operator(at, args, *op, active)?,
            Role::Constant(x) => Column::new(Data::Float(vec![*x; active.len()]), active),
            Role::Name(used) => self.compute_name(at, *used, active)?,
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
            Role::Match { .. } => {
                let column = self.compute_match(at, &active);
                self.more_elements(column.data.entries(false))?;
                column
            }
            Role::Fade { .. } => self.compute_fade(at, active)?,
            Role::Prev {
                target,
                start,
                delay,
            } => {
                let column = match *delay {
                    None => self.compute_prev(at, *target, *start, &active)?,
                    Some(delay) => self.compute_readback(at, *target, *start, delay, &active)?,
                };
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
            Role::Pulse { every, first } => self.compute_pulse(at, *every, *first, active),
            Role::Entered { branch, reader } => {
                self.compute_entered(at.0, *branch, *reader, active)
            }
            Role::Stateful {
                of,
                args,
                branch,
                reader,
            } => self.compute_stateful(at, *of, args, (*branch, *reader), active)?,
            Role::Bare { defop, .. } if self.lacks_its_instance(at, *defop) => {
                self.fails(&active, &Lack::hole())
            }
            Role::Fn { branch, reader, .. } | Role::Bare { branch, reader, .. } => {
                self.compute_function(at, *branch, *reader, active)
            }
            Role::Call { .. } if self.generated.contains_key(&at) => {
                self.compute_generate(at, active)
            }
            Role::Call { .. } => self.compute_call(at, active),
            Role::Apply(_) => self.applied(at, &active),
            Role::List(items) => self.compute_list(instance, items, active)?,
            Role::Map(items) => self.compute_map(instance, items, active)?,
            Role::Empty(_) => empty_lists(active),
            Role::Operation { of, args, options } => {
                let column = self.compute_operation(at, *of, args, options, active)?;
                let is_there = |pools: &Pools| pools.kinds.iter().any(|kind| kind.on_the_gpu);
                match &self.computed((instance, args[0])).data {
                    // What is on the GPU gives a value there (GPU-61), also to a GPU body.
                    Data::Pool(pools) if of.is_aggregate() && is_there(pools) => {
                        let data = in_format(column.data, &column.active).ok_or(NON_FINITE)?;
                        Column::new(data, column.active)
                    }
                    _ => column,
                }
            }
            Role::Pool { kind, .. } => self.compute_pool(at, *kind, active),
            Role::ForEach { .. } => self.compute_each(at, active)?,
            Role::Sequence(_) => self.compute_sequence(at, &active)?,
            Role::Rel(k) => self.compute_size(instance, &[*k], active)?,
            Role::Sides(sides) => self.compute_size(instance, sides, active)?,
            Role::SizeOf(raster) => self.compute_size_of((instance, *raster), active),
            Role::Generate { .. } => self.compute_generate(at, active),
            Role::Fill { size, value } => self.compute_fill(instance, [*size, *value], active)?,
            Role::Draw(_) => self.compute_draw(at, active),
            Role::Camera(fields) => self.compute_camera(instance, fields, active),
            Role::Geometry { of, list } => self.compute_geometry(*of, (instance, *list), active),
            Role::Fit {
                of,
                list,
                tolerance,
            } => self.compute_fit(*of, (instance, *list), (instance, *tolerance), active)?,
            Role::AnimAt { anim, time } => {
                self.compute_key_at((instance, *anim), (instance, *time), active)?
            }
            Role::Record { of, values, .. } => self.compute_record(instance, *of, values, active),
            Role::Case { of, case, parts } => {
                self.compute_case(instance, (*of, *case), parts, active)
            }
            Role::Generic { of, args } => self.compute_generic(at, *of, args, active)?,
            Role::Catch(caught) => self.compute_catch((instance, *caught), active),
            Role::Is { value, case } => self.compute_is((instance, *value), *case, active),
            Role::With { record, values, .. } => self.compute_with(at, *record, values, active),
            Role::Nothing => self.compute_nothing(active),
            Role::Send { value, goal } => self.compute_send(at, *value, *goal, active)?,
            Role::Read(read) => self.compute_read(at, *read, active)?,
            Role::Content { of, .. } => self.compute_content(at, *of, active),
            Role::Save { of, value, .. } => self.compute_save(at, *of, *value, active)?,
            Role::Fired(_) => self.compute_fired(at, active),
            Role::Merge(args) => self.compute_merge(instance, args, active)?,
            Role::Moment(moment) => self.compute_moment(at, *moment, active)?,
            Role::Status { of, status } => {
                Column::of(&self.status(*of, *status)?, &active, &self.scoped.types)
            }
            Role::Look { .. } => self.compute_look(at, self.look(id), active)?,
            Role::Silence => Column::new(Data::Audio(medium::silence(active.len())), active),
            Role::ToWrite { args, .. } => self.compute_to_write(instance, args, active)?,
            Role::Osc(args) => self.compute_osc(instance, args, active)?,
            Role::Timed(timed) => self.compute_timed(at, *timed, active),
            Role::Dated(dated) => self.compute_dated(at, *dated, active)?,
            Role::FormatTime {
                args,
                pattern,
                lang,
            } => {
                let pattern = pattern.as_ref().expect("the checker asks for one");
                self.compute_format_time((instance, args[0]), pattern, lang.flatten(), active)?
            }
            Role::Make(maker) => self.compute_made(at, *maker, active)?,
            Role::Text(of) => self.compute_text(instance, *of, self.arguments(id), active)?,
            Role::Format(parts) => {
                self.compute_format(instance, parts, self.arguments(id), active)?
            }
            Role::Select(args) => self.compute_select(instance, args, active)?,
            Role::Grain {
                picture,
                strength,
                scale,
            } => self.compute_grain(instance, (*picture, *strength, *scale), &active)?,
            Role::Texel {
                raster,
                place,
                edge,
                filter,
            } => {
                let how = Reading::of(*edge, *filter).ok_or(RASTER_SIGNATURES)?;
                self.compute_texel(instance, [*raster, *place], how, active)?
            }
            Role::Vector { of, parts } => self.compute_vector(instance, *of, parts, active)?,
            Role::Hole { .. } => self.fails(&active, &Lack::hole()),
            _ => unreachable!("the checker passes no other expression"),
        })
    }

    /// The column of a node as a value on the GPU holds it: colours in fewer digits (RASTER-50), which only what
    /// computes on the GPU has all.
    fn in_its_format(&self, at: Key, column: Column) -> Result<Column, &'static str> {
        let of = self.typed.gpu_values.get(&at.1);
        let Some(of) = of.filter(|_| !self.is_on_the_gpu(at)) else {
            return Ok(column);
        };
        match self.stands_for(at.0, of) {
            Declared::Raster(Dimensions::Zero, _) => {
                let data = in_format(column.data, &column.active).ok_or(NON_FINITE)?;
                Ok(Column::new(data, column.active))
            }
            _ => Ok(column),
        }
    }

    /// The tick has ended: the cells take over what it wrote (TICK-02).
    fn end(mut self) {
        self.keep_readbacks();
        for (place, column) in self.written {
            let mut cell = self.cells.values.remove(&place);
            Column::keep(&mut cell, column);
            self.cells.values.extend(cell.map(|cell| (place, cell)));
        }
        self.cells.ticks += 1;
    }

    /// The column of a node of the code of this instance, if it has been computed in any lane.
    fn column(&self, (instance, node): Key) -> Option<&Column> {
        self.frames[&instance].column(node)
    }

    fn computed(&self, at: Key) -> &Column {
        self.column(at).expect("computed before")
    }

    /// The lanes of `active` in which this node of the code of the instance is not computed.
    fn missing(&self, (instance, node): Key, active: &[bool]) -> Vec<bool> {
        let frame = &self.frames[&instance];
        let mut missing = match frame.column(node) {
            Some(column) => {
                let lanes = active.iter().zip(&column.active);
                lanes.map(|(&a, &computed)| a && !computed).collect()
            }
            None => active.to_vec(),
        };
        if let Some(lacks) = frame.lacks(node) {
            for (missing, lack) in missing.iter_mut().zip(lacks) {
                *missing &= lack.is_none();
            }
        }
        missing
    }

    /// Whether this node of the code of the instance has a value in all of these lanes.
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
                for (&lane, _) in lanes.iter().zip(&task.active[..]).filter(|&(_, &a)| a) {
                    there[lane] = true;
                }
                there.into()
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
    // Mostly they are the same, which is seen many lanes at a time.
    these == those || these.iter().zip(those).all(|(&a, &b)| b || !a)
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
