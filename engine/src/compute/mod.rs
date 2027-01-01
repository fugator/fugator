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
//! - [`stands`]: what stands from tick to tick (`71-incremental`);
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
//! - [`gathered`]: what of that a device computes, so that not all texels come to the CPU;
//! - [`readback`]: `readback` (`66-gpu`);
//! - [`resized`]: the rasters whose size a swap changes (`69-swap`);
//! - [`draw`]: `draw` and `draw-strokes` (`77-draw`), with [`triangles`], [`strokes`] and their [`target`],
//!   [`again`]: strokes that come out as in the last tick, and [`vertex`]: cameras (`76-camera`), curves and meshes;
//! - [`lifted`]: operators and `select` over rasters (`67-rasters`);
//! - [`kernel`]: the delegate of a `generate`, for a device that computes in the place of the CPU;
//! - [`held`]: what a node gives while a kernel is built, [`outside`] what comes into one from
//!   outside, and [`same`] what is the same for all its texels;
//! - [`loops`]: the loops and lists of a kernel;
//! - [`long`]: long loops outside a GPU body, as kernels;
//! - [`small`]: the small steps of which the plans of the CPU are made, and what each of them computes;
//! - [`trace`]: a kernel computed on the CPU, to compare a device with;
//! - [`costs`]: what each expression costs, for whoever wants to make the program faster;
//! - [`glances`]: what each expression gives, for whoever looks into the program;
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

mod again;
mod ahead;
mod alone;
mod animation;
mod blocks;
mod branch;
mod bytes;
mod cells;
mod civil;
mod clips;
mod collections;
mod components;
mod composed;
mod corners;
mod costs;
mod defop;
mod draw;
mod each;
mod effect;
mod elements;
mod fade;
mod fading;
mod failing;
mod figure;
mod filled;
mod fragment;
mod function;
mod gathered;
mod generic;
mod glances;
mod grain;
mod habit;
mod held;
mod identity;
mod in_words;
mod instances;
mod kept;
mod kernel;
mod keyed;
mod lacking;
mod late;
mod lettering;
mod library;
mod lifted;
mod limits;
mod lists;
mod literal;
mod long;
mod loops;
mod maps;
mod matching;
mod medium;
mod meshes;
mod mixing;
mod names;
mod operators;
mod ordered;
mod outside;
mod painting;
mod picked;
mod pooled;
mod port;
mod raster;
mod readback;
mod reading;
mod record;
mod renew;
mod resized;
mod retain;
mod same;
mod samples;
mod score;
mod sequence;
mod settling;
mod sides;
mod slots;
mod small;
mod spatial;
mod stands;
mod state;
mod stateful;
mod states;
mod stored;
mod strokes;
mod swap;
mod taken;
mod target;
mod text;
mod texts;
mod time;
mod timeline;
mod trace;
mod triangles;
mod unrolled;
mod vertex;
mod ways;

use crate::column::LOST;
use std::cell::{Cell, RefCell};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use crate::check::{LARGE_TYPES, Typed};
use crate::column::{Column, Data, Mask, Pools};
use crate::drawing::A_SECOND;
use crate::effect::{Goal, SIGNATURES};
use crate::half::in_format;
use crate::island::Lapse;
use crate::kernel::By;
use crate::library::{Generic, Head, OverScores};
use crate::op::Op;
use crate::port::{Owner, Post, Turn};
use crate::read::{Item, Tree};
use crate::reading::Reading;
use crate::row::Row;
use crate::scope::{
    Declared, Dimensions, OUTPUT_SIZE, RASTER_SIGNATURES, Role, Scoped, Stay, Target,
};
use crate::stateful::Stateful;
use crate::{Effect, Lack, Value};
use cells::{ElementKey, Key};
use collections::{EXPRESSION, Loop, empty_lists};
use draw::Drawings;
use effect::{Act, Place};
use fade::Share;
use function::Applied;
use instances::{Frames, Lanes, TOP};
use lacking::Lacks;
use late::{Late, Waiting};
use limits::Limits;
use mixing::mixes;
use raster::Generated;
use reading::{Aggregates, on_the_gpu};
use sequence::Lasting;
use stands::{Next, Opens};
use taken::{has_never, lies_never, taken};
use ways::Trial;

pub(crate) use ahead::OfAll;
pub(crate) use cells::Cells;
pub(crate) use costs::Costs;
pub(crate) use glances::Glances;
pub(crate) use mixing::{ToMix, mixed_alone};
pub(crate) use raster::{LARGE, MOST_TEXELS};
pub(crate) use samples::{Sent, Ways, block};
pub(crate) use swap::{
    Ahead, Firm, Roots, Side, SideOf, called, carried, define_the_same, ended, is_one_open, said,
    same_type,
};
pub(crate) use taken::{a_start_of, sent_by_show};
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
    active: Mask,
}

impl Task {
    /// These nodes of one instance, all under the same lanes.
    fn each(instance: usize, nodes: impl IntoIterator<Item = usize>, active: &Mask) -> Vec<Task> {
        Task::of_each(instance, nodes, active).collect()
    }

    fn of_each(
        instance: usize,
        nodes: impl IntoIterator<Item = usize>,
        active: &Mask,
    ) -> impl Iterator<Item = Task> {
        nodes.into_iter().map(move |node| Task {
            at: (instance, node),
            active: active.clone(),
        })
    }
}

/// A node that the walk has still to compute, and what it knows of it.
struct Todo {
    task: Task,
    /// The place of the one that needs it, or its own where none does.
    by: usize,
    /// The number of the expression that may stand and of which it is a part.
    part_of: usize,
    /// Whether the walk comes to it for the first time.
    is_new: bool,
    /// The lanes in which all that it needs is computed once the walk comes back to it; none where the node says only
    /// then what else it needs.
    waits_in: Option<Mask>,
}

impl Todo {
    fn new(task: Task, part_of: usize, by: usize) -> Todo {
        Todo {
            task,
            by,
            part_of,
            is_new: true,
            waits_in: None,
        }
    }
}

/// What a tick writes to a cell.
struct Written {
    place: Key,
    column: Arc<Column>,
    /// The cell holds just this: whoever wrote it down has looked which numbers are finite.
    is_taken: bool,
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
    /// Whether its cells keep what they hold where a number is not finite: without `:nan-guard false` (ISLAND-43).
    is_guarded: bool,
    /// What the cells hold once the tick has ended.
    written: Vec<Written>,
    /// The same for values that come late.
    written_late: Vec<(Key, Arc<Late>)>,
    /// The values of this tick that come late, and the one that the expression which computes now gives.
    late: Arc<Waiting>,
    is_late: Option<Arc<Late>>,
    /// The expressions whose names have not shown what these gave alone, but also what their cells hold (FINITE-16):
    /// they do not stand.
    strays: BTreeSet<Key>,
    /// Those whose kernels took something from these cells, if it was needed.
    settles: BTreeSet<Key>,
    /// The `prev`s that gave a start value with a pool in it.
    begun: Vec<sides::Begun>,
    /// What each `readback` holds then.
    read_back: Vec<readback::Written>,
    /// How many instances without state it has made.
    stateless: usize,
    /// For an `every-when`, the lanes in which its body runs.
    runs: BTreeMap<Key, Vec<bool>>,
    /// For a `match`, each branch that lanes take, and these lanes.
    taken: BTreeMap<Key, Vec<(usize, Vec<bool>)>>,
    /// For an `xfade`, each branch that runs, in the order of the text.
    shares: BTreeMap<Key, Vec<Share>>,
    /// For a branch, the lanes that enter it in this tick (ENTER-01).
    entering: BTreeMap<Key, Vec<bool>>,
    /// For an `every-when` that runs, the lanes whose context was entered since its last run
    /// (ENTER-08).
    since: BTreeMap<Key, Vec<bool>>,
    /// For an `every-when` that is active, the show time since its last run in each lane, which is
    /// `tick-dt` in its body (EVERY-07).
    lapses: BTreeMap<Key, Vec<Lapse>>,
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
    /// Where each `send` goes whose value is missing.
    unsent: Vec<Goal>,
    /// How much is in the values of the effects, written out.
    sent: usize,
    /// How many steps it has made, and how many elements of lists.
    steps: u64,
    elements: usize,
    /// How much of all that it may have.
    most: Limits,
    /// The place of what it computes among all that is begun.
    place: usize,
    /// The `fold`s that go one of two ways, the outermost first, how many steps the tick has made when the walk goes back to one of
    /// them, and the nodes of those that go only one way from then on.
    trials: Vec<Trial>,
    a_way_ends: u64,
    one_by_one: HashSet<usize>,
    /// How many steps the texels that a device computes make at most.
    on_the_device: Cell<u64>,
    /// How many the CPU has made to say what the texts cover that a device draws ([`Drawing::sheet`]). They have a limit of
    /// their own, as many as the tick may make: beyond that the CPU draws the texts, and stops where it does without a device.
    for_the_sheets: u64,
    /// How long the CPU may still draw in the place of a device that is not ready ([`Drawing::is_light`]).
    ///
    /// [`Drawing::is_light`]: crate::drawing::Drawing::is_light
    /// [`Drawing::sheet`]: crate::drawing::Drawing::sheet
    in_its_place: f64,
    /// How many more the CPU may make for those that it computes in blocks, and how many for the elements of a
    /// `for-each`: what those take, the walk still has for the rasters and loops in them if it computes them after all.
    in_blocks: u64,
    of_elements: u64,
    /// How many parts of the program the making of the next kernel may look at.
    to_look_at: Cell<usize>,
    /// The calls and the `generate` whose texels had no kernel in this tick, or none that was worth it, each
    /// with how many texels it had.
    without_a_kernel: BTreeMap<usize, u128>,
    /// How many texels its rasters have together, with those that are gone by now.
    texels: Cell<usize>,
    /// The folders of which a kernel has every picture there, with how many texels those have together
    /// ([`medium`]).
    folders: RefCell<BTreeMap<usize, u128>>,
    /// What the aggregates gave over the rasters of this tick, by where their texels lie, with the
    /// texels: a delegate asks it for each of its texels.
    aggregates: RefCell<Aggregates>,
    /// The strangers: keywords that kernels take from outside, as from a message or a cell, and that do
    /// not stand in the text.
    strangers: RefCell<Vec<Arc<str>>>,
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
    /// What a kernel needs before it can say whether a function with a hole comes to it as a value.
    comes_first: BTreeMap<Key, Vec<Task>>,
    /// Whether what has not changed since it was computed stands.
    lets_stand: bool,
    /// Whether a `catch` has no value either whose expression needs a hole ([`as_the_checker`]).
    catches_no_hole: bool,
    /// The expressions that may stand and are begun.
    opens: Opens,
    /// How many steps it took beside the others to compare what these have read.
    looks: u64,
    /// What it has computed ahead, all at once.
    ahead: Option<ahead::Computed>,
}

/// What a tick gives: its value or why it has none, nothing where there is no expression (TICK-04), and its
/// effects in their order, each with where it goes, and where each `send` would go that has no value to send.
pub(crate) type Given = (Option<Result<Value, Lack>>, Vec<(Goal, Effect)>, Vec<Goal>);

/// The value of `main` in one tick, that of the last of these expressions, and the effects; or the
/// reason to stop. An island has effects only: no one reads its value, which may be a function. The program has
/// no finding that is an error, so the last expression gives the value (TICK-06, LET-12).
///
/// Only what this value and the cells need is computed (INCR-01, INCR-27): a binding when its
/// name is first read, or with its `let` where a cell runs with it, once in the tick (LET-05);
/// the expression at `_` only where a cell arises in it (LET-16). A call computes every argument,
/// and a call of an operator with state is computed where its value is not needed.
///
/// A device may take for granted that it can draw what it is given. Where it could not after all, the tick begins again from
/// the same state, and nothing is left of the first go.
pub(crate) fn tick(
    tree: &Tree<'_>,
    scoped: &Scoped,
    typed: &Typed,
    roots: &[usize],
    (cells, mut ways): (&mut Cells, Option<&mut Ways>),
    turn: &mut Turn<'_>,
) -> Result<Given, &'static str> {
    // Whoever looks at the tick takes note of one go.
    let is_looked_at = turn.glances.as_ref().is_some_and(|of| of.looks());
    let begins = (!is_looked_at && turn.by.draws()).then(|| cells.as_a_tick_begins());
    let mut go = |cells: &mut Cells, turn: &mut Turn<'_>, can_begin_again: bool| {
        if turn.by.is_a_device() {
            turn.by.device().begins_a_tick(can_begin_again);
        }
        let given = one_go(
            tree,
            scoped,
            typed,
            roots,
            (cells, ways.as_deref_mut()),
            turn,
        );
        let was_wrong = can_begin_again && turn.by.device().was_wrong();
        // Where the device gave nothing back, zeros stand for that in the state, too, and nothing begins with these.
        let is_lost = matches!(given, Err(why) if why == LOST);
        (!was_wrong || is_lost).then_some(given)
    };
    match (go(cells, turn, begins.is_some()), begins) {
        (Some(given), _) => given,
        (None, begins) => {
            cells.begin_again(begins.expect("only then it can"));
            if let Some(glances) = &mut turn.glances {
                glances.begins_again();
            }
            go(cells, turn, false).expect("it says of each drawing at once whether it can")
        }
    }
}

/// The same, as the device has it at first.
fn one_go(
    tree: &Tree<'_>,
    scoped: &Scoped,
    typed: &Typed,
    roots: &[usize],
    (cells, ways): (&mut Cells, Option<&mut Ways>),
    turn: &mut Turn<'_>,
) -> Result<Given, &'static str> {
    if let Some(costs) = turn.costs {
        costs.begins(&mut turn.by);
    }
    let mut walk = Walk::new(tree, scoped, typed, cells, turn);
    walk.begins_a_look();
    walk.no_events_from_before()?;
    if let Some(ways) = ways {
        let code = match walk.turn.owner {
            Owner::Island(island) => {
                let node = scoped.outside.islands[island].node;
                node..scoped.ends[node]
            }
            _ => 0..tree.nodes().len(),
        };
        walk.compute_ahead(code, roots, ways)?;
    }
    walk.walk(roots)?;
    let is_an_island = matches!(walk.turn.owner, Owner::Island(_));
    let last = roots.last().filter(|_| !is_an_island);
    let lack = last.and_then(|&last| walk.lack((TOP, last), 0));
    if let (Some(&last), None) = (last, &lack) {
        // Lists that share their elements are written out apart. The texels of a raster are counted
        // as such.
        let value = walk.computed((TOP, last));
        walk.late.come(Some(&value.data))?;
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
    let effects = walk.leaving()?;
    walk.pools_stay_on_their_side()?;
    walk.ends_the_look();
    let unsent = std::mem::take(&mut walk.unsent);
    walk.end()?;
    if turn.by.is_a_device() {
        turn.by.device().end_a_tick().map_err(|_| LOST)?;
    }
    if let Some(costs) = turn.costs {
        costs.ends(&turn.by, turn.clock.lasts(turn.k));
    }
    Ok((value, effects, unsent))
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
    let (value, ..) = tick(tree, scoped, typed, &[node], (&mut cells, None), &mut turn)?;
    Ok(value.expect("it has one expression"))
}

/// The same as the checker computes it, which does not know what a `catch` gives whose expression needs a hole: what comes
/// there may heal what fails (FIND-17).
pub(crate) fn as_the_checker(
    tree: &Tree<'_>,
    scoped: &Scoped,
    typed: &Typed,
    node: usize,
) -> Alone {
    let post = &mut Post::new(tree, scoped, 0)?;
    let (mut cells, mut turn) = (Cells::default(), Turn::of_show(post));
    let mut walk = Walk::new(tree, scoped, typed, &mut cells, &mut turn);
    walk.catches_no_hole = true;
    walk.walk(&[node])?;
    Ok(match walk.lack((TOP, node), 0) {
        Some(lack) => Err(lack),
        None => Ok(walk.computed((TOP, node)).value(0)),
    })
}

/// The value of an expression or what it lacks, or the reason to stop at it.
pub(crate) type Alone = Result<Result<Value, Lack>, &'static str>;

/// The values of expressions of the top level that read nothing, have no state and do not act, as those are that
/// the host computes for the desk (CUE-12).
pub(crate) fn each_alone(
    tree: &Tree<'_>,
    scoped: &Scoped,
    typed: &Typed,
    nodes: &[usize],
) -> Result<Vec<Alone>, &'static str> {
    let post = &mut Post::new(tree, scoped, 0)?;
    let (mut cells, mut turn) = (Cells::default(), Turn::of_show(post));
    let mut walk = Walk::new(tree, scoped, typed, &mut cells, &mut turn);
    // One tick has a place for each expression of the program, so all of them share one.
    let mut values = Vec::new();
    for &node in nodes {
        match walk.walk(&[node]) {
            Ok(()) => values.push(Some(match walk.lack((TOP, node), 0) {
                Some(lack) => Err(lack),
                None => Ok(walk.computed((TOP, node)).value(0)),
            })),
            Err(_) => break,
        }
    }
    values.resize(nodes.len(), None);
    let values = values.into_iter().zip(nodes);
    let values = values.map(|(value, &node)| match value {
        Some(value) => Ok(value),
        // What stops the engine there may be only that all of them together are too much for a tick.
        None => alone(tree, scoped, typed, node, post),
    });
    Ok(values.collect())
}

impl<'t, 'a, 'r> Walk<'t, 'a, 'r> {
    /// The walk over a tick in which nothing is computed yet.
    fn new(
        tree: &'t Tree<'a>,
        scoped: &'t Scoped,
        typed: &'t Typed,
        cells: &'t mut Cells,
        turn: &'t mut Turn<'r>,
    ) -> Walk<'t, 'a, 'r> {
        let lets_stand = match &turn.by {
            By::Cpu(blocks) => blocks.stands,
            By::Device(_) => true,
        };
        let is_guarded = match turn.owner {
            Owner::Island(island) => !scoped.outside.islands[island].takes_everything(tree),
            _ => true,
        };
        cells.literals.resize(tree.nodes().len(), None);
        let mut frames = std::mem::take(&mut cells.frames);
        frames.begin(tree.nodes().len());
        Walk {
            tree,
            scoped,
            typed,
            cells,
            turn,
            frames,
            places: 0,
            parts: 0,
            is_guarded,
            written: Vec::new(),
            strays: BTreeSet::new(),
            settles: BTreeSet::new(),
            begun: Vec::new(),
            read_back: Vec::new(),
            stateless: 0,
            runs: BTreeMap::new(),
            taken: BTreeMap::new(),
            shares: BTreeMap::new(),
            entering: BTreeMap::new(),
            since: BTreeMap::new(),
            lapses: BTreeMap::new(),
            applied: BTreeMap::new(),
            outlived: BTreeMap::new(),
            loops: BTreeMap::new(),
            generated: BTreeMap::new(),
            lasting: BTreeMap::new(),
            drawn: BTreeMap::new(),
            read: BTreeMap::new(),
            acts: Vec::new(),
            unsent: Vec::new(),
            sent: 0,
            steps: 0,
            elements: 0,
            most: Limits::OF_A_TICK,
            place: 0,
            trials: Vec::new(),
            a_way_ends: u64::MAX,
            one_by_one: HashSet::new(),
            on_the_device: Cell::new(0),
            for_the_sheets: 0,
            in_its_place: A_SECOND,
            in_blocks: blocks::MOST_STEPS,
            of_elements: blocks::MOST_STEPS,
            to_look_at: Cell::new(usize::MAX),
            without_a_kernel: BTreeMap::new(),
            texels: Cell::new(0),
            folders: RefCell::default(),
            aggregates: RefCell::default(),
            written_late: Vec::new(),
            late: Arc::default(),
            is_late: None,
            strangers: RefCell::default(),
            makers: RefCell::default(),
            lost: BTreeMap::new(),
            lacks_any: false,
            reaches_the_limit: false,
            failed: None,
            left_open: Vec::new(),
            comes_first: BTreeMap::new(),
            lets_stand,
            catches_no_hole: false,
            opens: Opens::default(),
            looks: 0,
            ahead: None,
        }
    }
}

impl<'t> Walk<'t, '_, '_> {
    /// Computes these expressions of the top level, in their order, and all they need.
    fn walk(&mut self, roots: &[usize]) -> Result<(), &'static str> {
        self.compute_these(Task::each(TOP, roots.iter().rev().copied(), &[true].into()))
    }

    /// Computes what is still to compute, the next on top; each needs what is put above it.
    fn compute_these(&mut self, first: Vec<Task>) -> Result<(), &'static str> {
        let around = self.turns_to(None);
        let place = self.place;
        let begin = place + 1;
        let mut todo: Vec<Todo> = Vec::new();
        let first = first.into_iter().enumerate();
        todo.extend(first.map(|(own, task)| Todo::new(task, 0, own)));
        let mut needs = Vec::new();
        while let Err(why) = self.compute_all(&mut todo, begin, &mut needs) {
            if !self.goes_back(why, &mut todo, begin) {
                return Err(why);
            }
        }
        self.place = place;
        self.turns_to(around);
        Ok(())
    }

    /// Computes until nothing is left to do or the tick comes to an end. What is to do begins at this place.
    fn compute_all(
        &mut self,
        todo: &mut Vec<Todo>,
        begin: usize,
        needs: &mut Vec<Task>,
    ) -> Result<(), &'static str> {
        while let Some(last) = todo.len().checked_sub(1) {
            self.now_at(begin + last, todo[last].task.at);
            let next = &mut todo[last];
            let (at, by, mut part_of) = (next.task.at, next.by, next.part_of);
            self.turns_to(Some(at));
            let mut is_new = std::mem::take(&mut next.is_new);
            let waits_in = next.waits_in.take();
            let mut active: Mask = match self.frames[&at.0].computed(at.1) {
                None if !self.lacks_any => next.task.active.clone(),
                _ => self.missing(at, &next.task.active).into(),
            };
            if is_new
                && at.0 == TOP
                && let Some(column) = self.what_is_ahead(at)
            {
                if self.typed.stays.of[at.1] == Stay::Moves {
                    // Of which it is a part, that does not stand.
                    self.opens.goes_on_in(part_of);
                    self.hangs_on_what_lacks();
                }
                let frame = self.frames.get_mut(&TOP).expect("it computes");
                frame.share(at.1, column);
                todo.pop();
                continue;
            }
            if !active.contains(&true) {
                let task = next.task.active.clone();
                self.ends_without_a_value(at);
                let is_needed = by + 1 < todo.len();
                match is_needed && self.reaches_the_limit && self.is_given_up(at, &task) {
                    // What needs it may need nothing else.
                    true => {
                        todo.truncate(by + 1);
                        todo[by].waits_in = None;
                    }
                    false => _ = todo.pop(),
                }
                continue;
            }
            self.opens.goes_on_in(part_of);
            if self.typed.unfinished.calls.contains(&at.1) {
                self.does_not_run(at, &active, &Lack::hole());
                continue;
            }
            if self.reaches_the_limit && self.frames[&at.0].is_too_deep() {
                self.does_not_run(at, &active, &Lack::too_deep());
                continue;
            }
            let may_stand = self.may_stand(at);
            if may_stand {
                match self.stands(at, part_of, &active)? {
                    Next::Reads(task, part_of) => {
                        todo.push(Todo::new(task, part_of, todo.len() - 1));
                        continue;
                    }
                    Next::Stood => {
                        todo.pop();
                        continue;
                    }
                    Next::IsComputed(lanes, number, begins) => {
                        (active, part_of, is_new) = (lanes, number, begins);
                    }
                }
            }
            self.opens.goes_on_in(part_of);
            if is_new && part_of != 0 {
                self.note_what_it_begins_with(at, &active);
            }
            if waits_in.is_none_or(|lanes| !within(&active, &lanes)) {
                if is_new && begins_with_a_kernel(&self.scoped.roles[at.1]) {
                    self.brings_what_is_needed();
                }
                self.begin(at, &active)?;
                if let Some(why) = self.failed.take() {
                    self.has_no_value(at, why);
                    continue;
                }
                self.needs(at, &active, needs);
                let done = todo.len();
                let asks_once = asks_once(&self.scoped.roles[at.1]);
                let mut goes_on = true;
                for task in needs.drain(..) {
                    let task = self.of_the_owner(task);
                    let part_of = self.note(at.0, &task);
                    if !task.active.contains(&true) || self.is_done(task.at, &task.active) {
                        continue;
                    }
                    let literal = match task.active.len() {
                        1 => self.known_literal(task.at.1),
                        _ => None,
                    };
                    match literal {
                        Some(literal) => {
                            self.takes_over(task.at, literal)?;
                            // What begins with its arguments looks at them again.
                            goes_on &= asks_once;
                        }
                        None => todo.push(Todo::new(task, part_of, done - 1)),
                    }
                }
                if todo.len() > done {
                    goes_on = false;
                    if self.reaches_the_limit && self.gives_up(at, &active) {
                        todo.truncate(done);
                    } else {
                        todo[done..].reverse();
                        if asks_once || self.asks_no_more(at, &active) {
                            todo[done - 1].waits_in = Some(active.clone());
                        }
                    }
                }
                if !goes_on {
                    continue;
                }
            }
            if self.lacks_any && self.passes_on(at, &active)? {
                continue;
            }
            self.more_steps(EXPRESSION + active.len() + self.outward(at, active.len()))?;
            if let Some(late) = self.late_of_another(at, &active) {
                if let Role::Body { bound, .. } = &self.scoped.roles[at.1] {
                    self.write_bound(at.0, bound);
                }
                self.gives_late(at, late, may_stand);
                if !self.reaches_the_limit {
                    todo.pop();
                }
                continue;
            }
            if let Some(column) = self.of_another(at, &active) {
                // It counts like one of its own: where lanes come to it later, it becomes one.
                self.weigh(at, &column)?;
                let (instance, id) = at;
                match &self.scoped.roles[id] {
                    Role::Body { bound, .. } => self.write_bound(instance, bound),
                    // Also what its cell has gathered in the ticks before.
                    Role::Prev { .. } => self.more_elements(column.data.entries(true))?,
                    _ => {}
                }
                let column = self.shows(at, column)?;
                let frame = self.frames.get_mut(&instance).expect("it computes");
                frame.share(id, column);
                if may_stand {
                    self.stands_from_now_on(at);
                }
                if !self.reaches_the_limit {
                    todo.pop();
                }
                continue;
            }
            let compared = self.compared(at);
            self.more_steps(compared.saturating_mul(active.len()))?;
            self.parts += compared;
            let mut column = self.compute(at, active.clone())?;
            if let Some(late) = self.is_late.take() {
                if !self.shows_a_cell(at) {
                    let late = match self.has_a_format(at) {
                        true => self.late.in_format(late),
                        false => late,
                    };
                    self.gives_late(at, late, may_stand);
                    if !self.reaches_the_limit {
                        todo.pop();
                    }
                    continue;
                }
                column = Column::clone(late.column());
            }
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
            let column = match column.active == active {
                true => column,
                false => Column {
                    active: active.clone(),
                    ..column
                },
            };
            let column = self.in_its_format(at, column);
            // What it has copied.
            self.more_steps(column.data.entries(false))?;
            self.weigh(at, &column)?;
            self.flows(at, &column.data);
            let (instance, id) = at;
            let column = self.shows(at, column.into())?;
            let frame = self.frames.get_mut(&instance).expect("it computes");
            frame.set(id, column);
            if may_stand {
                self.stands_from_now_on(at);
            }
            // Where a call lies too deep, what needs this one may need no more.
            if !self.reaches_the_limit {
                todo.pop();
            }
        }
        Ok(())
    }

    /// The value of a literal, which nothing else is needed for.
    fn takes_over(
        &mut self,
        (instance, node): Key,
        literal: Arc<Column>,
    ) -> Result<(), &'static str> {
        self.more_steps(EXPRESSION + 1)?;
        let literal = self.shows((instance, node), literal)?;
        let frame = self.frames.get_mut(&instance).expect("it computes");
        frame.share(node, literal);
        Ok(())
    }

    /// The column of another node that is that of this one as it is: that of what a name stands for, or
    /// of the last expression of a body or of an operator that is called.
    fn of_another(&self, at: Key, active: &Mask) -> Option<Arc<Column>> {
        let (instance, id) = at;
        if self.frames[&instance].computed(id).is_some() || self.is_an_unfinished_kernel(id) {
            return None;
        }
        if let Role::Prev {
            target: Target::Name(used),
            delay: None,
            ..
        } = &self.scoped.roles[id]
        {
            return self.held_as_it_is(at, *used, active);
        }
        let (owner, node) = self.other_node(at)?;
        let column = self.frames[&owner].shared(node)?;
        (column.active == *active).then(|| Arc::clone(column))
    }

    /// The same, where the value of the other node comes late.
    fn late_of_another(&self, at: Key, active: &[bool]) -> Option<Arc<Late>> {
        if self.late.is_empty()
            || active != [true]
            || self.shows_a_cell(at)
            || self.is_an_unfinished_kernel(at.1)
        {
            return None;
        }
        let (owner, node) = self.other_node(at)?;
        self.frames[&owner].late(node).cloned()
    }

    /// The node whose value this one takes as it is, if it is no `prev`.
    fn other_node(&self, at: Key) -> Option<Key> {
        let (instance, id) = at;
        Some(match &self.scoped.roles[id] {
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
                let result = self.result_of(self.called(at)?);
                // What a GPU body gives has the format of its colours only outside of that (RASTER-50).
                if self.is_on_the_gpu(result) && !self.is_on_the_gpu(at) {
                    return None;
                }
                result
            }
            _ => return None,
        })
    }

    /// This value of the expression at this place comes late.
    fn gives_late(&mut self, at: Key, late: Arc<Late>, may_stand: bool) {
        let frame = self.frames.get_mut(&at.0).expect("it computes");
        frame.comes_late(at.1, late);
        if may_stand {
            self.stands_from_now_on(at);
        }
    }

    /// Counts the parts of the values that this node has made, or gives the reason to stop at too
    /// many.
    fn weigh(&mut self, (instance, id): Key, column: &Column) -> Result<(), &'static str> {
        let makes_one = match &self.scoped.roles[id] {
            Role::Record { .. } | Role::Case { .. } | Role::With { .. } => true,
            Role::Generic { of, .. } => *of == Generic::Pair,
            // An `Option` has a single part, and a step pays for each.
            _ => false,
        };
        if makes_one {
            self.parts += column.data.parts();
        }
        let size = column.data.size();
        if size > MOST_IN_A_VALUE
            || self.parts > self.most.parts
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
            | Role::StateTime(_)
            | Role::Call { .. } => self.steps_outward(instance, lanes),
            _ => 0,
        }
    }

    fn steps_outward(&self, instance: usize, lanes: usize) -> usize {
        self.frames[&instance].outward() * 2 * (EXPRESSION / 8 + lanes)
    }

    /// What a node does once its condition or its arguments are computed, before anything else in
    /// it: an `if` sets the bits of its branches, a `match` gives the names of its patterns their
    /// values, an `xfade` does both, a `reset-when` takes state away, an `every-when` decides whether its body runs, a call
    /// makes its instance. In each lane once in the tick.
    fn begin(&mut self, at: Key, active: &Mask) -> Result<(), &'static str> {
        let role = &self.scoped.roles[at.1];
        // It asks for the size of reference before anything else (RASTER-18).
        if matches!(role, Role::Rel(_)) && self.scoped.size == crate::Size::Unknown {
            return Err(OUTPUT_SIZE);
        }
        if asks_once(role) || matches!(role, Role::Literal | Role::Prev { .. }) {
            return Ok(());
        }
        if self.is_an_unfinished_kernel(at.1) {
            return Ok(());
        }
        if !self.typed.unfinished.reads.is_empty() && self.gets_a_hole(at, active)? {
            return Ok(());
        }
        match self.loops.get(&at) {
            None | Some(Loop::Long(_) | Loop::Playing(_)) => {}
            Some(Loop::Each(_)) => return self.advance_each(at, active),
            Some(Loop::Sequence(_)) => return self.advance_sequence(at),
            Some(Loop::States(_)) => return self.advance_states(at),
            Some(Loop::Asking(_)) => return self.advance_asking(at),
            Some(Loop::Mixing(_)) => return self.advance_the_mixing(at),
            Some(_) => return self.advance(at),
        }
        match role {
            Role::Fade { .. } => self.begin_to_mix_the_branches(at, active)?,
            Role::Reads(reading) if !reading.clips.is_empty() => {
                self.begin_to_mix_the_branches(at, active)?;
            }
            Role::OverScores(call) => self.begin_to_mix_the_layers(at, call, active)?,
            _ => {}
        }
        let active: &Mask = &match self.frames[&at.0].begun(at.1) {
            Some(begun) => {
                let lanes = active.iter().zip(&**begun);
                lanes.map(|(&a, &b)| a && !b).collect()
            }
            None => active.clone(),
        };
        if !active.contains(&true) {
            return Ok(());
        }
        let begun = match role {
            Role::If {
                condition,
                then,
                otherwise,
            } => self.begin_if(at, *condition, [*then, *otherwise], active),
            Role::Match { value, branches } => self.begin_match(at, *value, branches, active)?,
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
            Role::States { .. } => self.begin_states(at, active)?,
            Role::Generate { size, delegate } => {
                self.begin_generate(at, *size, *delegate, active)?
            }
            Role::Draw(drawing) => self.begin_draw(at, drawing, active)?,
            Role::Reads(reading) => self.begin_the_clips(at, reading, active)?,
            Role::OverScores(call) if call.of == OverScores::Play => {
                self.begin_a_play(at, call, active)?
            }
            Role::Read(read) | Role::Fired(read) => self.begin_read(at, *read, active)?,
            Role::Content { of, .. } => self.begin_content(at, *of, active)?,
            role if mixes(role) => self.begin_to_mix(at, active)?,
            Role::Stateful { of, args, .. } if *of == Stateful::Smooth => {
                self.begin_to_smooth(at, args, active)?
            }
            _ => false,
        };
        if begun {
            let frame = self.frames.get_mut(&at.0).expect("it computes");
            frame.begins(at.1, active.clone());
        }
        Ok(())
    }

    /// Whether the node has begun in all of these lanes.
    fn has_begun(&self, at: Key, active: &[bool]) -> bool {
        let begun = self.frames[&at.0].begun(at.1);
        begun.is_some_and(|begun| within(active, begun))
    }

    /// What the node needs before it can be computed under these lanes, as far as that can be said
    /// by now: the branches of an `if`, a `match` or an `xfade` and the body of a `reset-when` or `every-when`
    /// once its condition is computed, and the body of a call once its arguments are.
    fn needs(&self, at: Key, active: &Mask, needs: &mut Vec<Task>) {
        let (instance, id) = at;
        if self.is_an_unfinished_kernel(id) {
            let nodes = self.beside_the_kernel(id);
            return needs.extend(Task::of_each(instance, nodes, active));
        }
        if let Some(asked) = self.comes_first.get(&at) {
            return needs.extend(asked.iter().cloned());
        }
        let role = &self.scoped.roles[id];
        match role {
            Role::Literal => return,
            Role::Operator(_) if !mixes(role) => {
                let args = self.arguments(id).iter().copied();
                return needs.extend(Task::of_each(instance, args, active));
            }
            Role::Name(used) => {
                return needs.extend(Task::of_each(instance, [self.expression(*used)], active));
            }
            Role::Prev {
                target: Target::Name(used),
                delay: None,
                ..
            } if self.held_as_it_is(at, *used, active).is_some() => return,
            Role::Body { bound, body } => {
                let nodes = self.needs_of_a_body(bound, body);
                return needs.extend(Task::of_each(instance, nodes, active));
            }
            Role::Call { args, .. } if !self.generated.contains_key(&at) => {
                match self.callee_of(at, active) {
                    Some(callee) => needs.extend(self.tasks_of(callee, active)),
                    None => {
                        let args = args.iter().copied();
                        let written = args.filter(|&k| !self.scoped.is_default(k));
                        needs.extend(Task::of_each(instance, written, active));
                    }
                }
                return;
            }
            _ => {}
        }
        needs.extend(self.needs_of(at, active));
    }

    fn needs_of(&self, at: Key, active: &Mask) -> Vec<Task> {
        let (instance, id) = at;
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
            Role::Param => Task::each(instance, self.scoped.default_of(id), active),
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
            Role::Call { args, .. } => {
                let written = || args.iter().copied().filter(|&k| !self.scoped.is_default(k));
                let needs = self.needs_of_the_texels(at);
                needs.unwrap_or_else(|| Task::each(instance, written(), active))
            }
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
            Role::States { .. } => self.needs_of_states(at),
            Role::StateTime(timing) => self.needs_of_a_time(instance, *timing, active),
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
            Role::Layout(of) => Task::each(instance, of.parts(), active),
            Role::Hud { picture, text } => Task::each(instance, [*picture, *text], active),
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
            Role::Reads(reading) => self.needs_of_a_reading(at, reading, active),
            Role::OverScores(call) => self.needs_of_a_play(at, call, active),
            Role::ToWrite { args, .. } | Role::Osc(args) => {
                Task::each(instance, args.iter().copied(), active)
            }
            Role::Hole { args, .. } => Task::each(instance, args.iter().copied(), active),
            Role::Fn { .. } => Task::each(instance, self.scoped.captures(id), active),
            _ => Vec::new(),
        }
    }

    /// Whether the node needs nothing more once what it has just named is computed: what else it does first, it has
    /// done.
    fn asks_no_more(&self, at: Key, active: &[bool]) -> bool {
        match self.scoped.roles[at.1] {
            Role::Call { .. } => {
                let callee = self.callee_of(at, active);
                !self.generated.contains_key(&at)
                    && callee.is_some_and(|callee| !self.owes(callee, active))
            }
            Role::If { condition, .. } | Role::ResetWhen { condition, .. } => {
                self.has((at.0, condition), active)
            }
            _ => false,
        }
    }

    /// How many parts of values the node compares or mixes, once all it needs is computed.
    fn compared(&self, (instance, id): Key) -> usize {
        let size = |of: usize| self.computed((instance, of)).data.size();
        match self.scoped.roles[id] {
            Role::Operator(Op::Equal | Op::Library(Head::NotEqual)) => size(self.arguments(id)[0]),
            Role::Operator(Op::Less | Op::Library(_)) => {
                // A number and a vector have few parts, whatever the program says, and nothing else comes late.
                let first = self.arguments(id)[0];
                if self.frames[&instance].late(first).is_some() {
                    return 0;
                }
                let first = &self.computed((instance, first)).data;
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
    fn compute(&mut self, at: Key, active: Mask) -> Result<Column, &'static str> {
        let (instance, id) = at;
        match self.typed.unfinished.kernels.get(&id) {
            Some(true) if !self.is_a_function(id) => return Ok(self.fails(&active, &Lack::hole())),
            Some(false) if !self.is_a_function(id) => return Err(SIGNATURES),
            _ => {}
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
            Role::Constant(x) => Column::new(Data::Float(Row::all(*x, active.len())), active),
            Role::Name(used) => self.compute_name(at, *used, active)?,
            Role::Param => self.compute_param(at, active)?,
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
            Role::Apply(_) => match self.late_of_the_applied(at) {
                Some(late) => self.comes_late(late),
                None => self.applied(at, &active),
            },
            Role::List(items) => self.compute_list(instance, items, active)?,
            Role::Map(items) => self.compute_map(instance, items, active)?,
            Role::Empty(_) => empty_lists(active),
            Role::Operation { of, args, options } => {
                let column = self.compute_operation(at, *of, args, options, active)?;
                let is_there = |pools: &Pools| pools.kinds.iter().any(|kind| kind.on_the_gpu);
                match &self.computed((instance, args[0])).data {
                    // What is on the GPU gives a value there (GPU-61), also to a GPU body.
                    Data::Pool(pools) if of.is_aggregate() && is_there(pools) => {
                        let data = in_format(column.data, &column.active);
                        Column::new(data, column.active)
                    }
                    _ => column,
                }
            }
            Role::Pool { kind, .. } => self.compute_pool(at, *kind, active),
            Role::ForEach { .. } => self.compute_each(at, active)?,
            Role::Sequence(_) => self.compute_sequence(at, &active)?,
            Role::States { .. } => self.compute_states(at)?,
            Role::StateTime(timing) => self.compute_state_time(instance, *timing, active)?,
            Role::Rel(k) => self.compute_size(instance, &[*k], active)?,
            Role::Sides(sides) => self.compute_size(instance, sides, active)?,
            Role::SizeOf(raster) => self.compute_size_of((instance, *raster), active),
            Role::Generate { .. } => self.compute_generate(at, active),
            Role::Fill { size, value } => self.compute_fill(instance, [*size, *value], active)?,
            Role::Draw(_) => self.compute_draw(at, active),
            Role::Layout(of) => self.compute_layout(at, of, active)?,
            &Role::Hud { picture, text } => self.compute_hud(instance, [picture, text], active)?,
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
            Role::Content { of, .. } => self.compute_content(at, *of, active)?,
            Role::Save { of, value, .. } => self.compute_save(at, *of, *value, active)?,
            Role::Fired(_) => self.compute_fired(at, active),
            Role::Merge(args) => self.compute_merge(instance, args, active)?,
            Role::Moment(moment) => self.compute_moment(at, *moment, active)?,
            Role::Status { of, status } => {
                Column::of(&self.status(*of, *status)?, &active, &self.scoped.types)
            }
            Role::Look { .. } => self.compute_look(at, self.look(id), active)?,
            Role::Reads(reading) => self.compute_a_reading(at, reading, active)?,
            Role::OverScores(call) => self.compute_over_scores(at, call, active)?,
            // SCORE-07.
            Role::NoClips(_) => {
                Column::new(Data::Score(vec![Arc::default(); active.len()]), active)
            }
            Role::Silence => self.compute_silence(id, active)?,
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
            Role::Select(args) => self.compute_select(at, args, active)?,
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
            Role::Vector { of, parts } => self.compute_vector(at, *of, parts, active)?,
            Role::Hole { .. } => self.fails(&active, &Lack::hole()),
            _ => unreachable!("the checker passes no other expression"),
        })
    }

    /// The column of a node as a value on the GPU holds it.
    fn in_its_format(&self, at: Key, column: Column) -> Column {
        match self.has_a_format(at) {
            true => Column::new(in_format(column.data, &column.active), column.active),
            false => column,
        }
    }

    /// Whether this node gives a value on the GPU outside of what computes there: that holds colours in fewer digits
    /// (RASTER-50).
    fn has_a_format(&self, at: Key) -> bool {
        let of = self.typed.gpu_values.get(&at.1);
        let of = of.filter(|_| !self.is_on_the_gpu(at));
        let of = of.map(|of| self.stands_for(at.0, of));
        matches!(of, Some(Declared::Raster(Dimensions::Zero, _)))
    }

    /// Writes down what a cell takes once the tick has ended.
    fn write(&mut self, place: Key, column: impl Into<Arc<Column>>) {
        self.written.push(Written {
            place,
            column: column.into(),
            is_taken: false,
        });
    }

    /// The same where whoever writes it down has taken each part of it as a cell does.
    fn write_as_it_is(&mut self, place: Key, column: impl Into<Arc<Column>>) {
        self.written.push(Written {
            place,
            column: column.into(),
            is_taken: true,
        });
    }

    /// The same for the value of this node.
    fn write_the_value(&mut self, place: Key, (instance, node): Key) {
        if let Some(late) = self.frames[&instance].late(node) {
            self.written_late.push((place, Arc::clone(late)));
            return;
        }
        // Without a value the cell keeps the one it has (FAIL-07).
        if let Some(column) = self.frames[&instance].shared(node) {
            self.write(place, Arc::clone(column));
        }
    }

    /// The tick has ended: the cells take over what it wrote (TICK-02).
    fn end(mut self) -> Result<(), &'static str> {
        self.leave_what_is_ahead();
        self.keep_readbacks();
        let mut written = std::mem::take(&mut self.written);
        written
            .iter_mut()
            .try_for_each(|of| self.takes_what_is_finite(of))?;
        // The device has all work of the tick now, and the CPU waits for it only once.
        self.late.come(None)?;
        self.stand_with_what_came();
        for (place, late) in std::mem::take(&mut self.written_late) {
            let mut late = Written {
                place,
                column: Arc::clone(late.column()),
                is_taken: false,
            };
            self.takes_what_is_finite(&mut late)?;
            written.push(late);
        }
        for Written {
            place,
            column,
            is_taken,
        } in written
        {
            let Column { data, active } = &*column;
            // What the device has taken it says only once it has done it. Whoever reads the cell looks again.
            let is_partly = is_taken && (data.has_away(active) || has_never(data, active));
            if is_partly {
                self.cells.partly.insert(place);
            }
            let column = column.laid(self.cells.ticks);
            if self.cells.keeps {
                let now = self.cells.ticks + 1;
                self.cells.computes(place, &column.active, now);
            }
            match self.cells.values.entry(place) {
                Entry::Vacant(cell) => {
                    cell.insert(column);
                }
                Entry::Occupied(mut cell) => {
                    Column::keep_in(cell.get_mut(), column);
                    // Also what a `readback` holds in the lines before lies at its place.
                    if !is_partly
                        && self.cells.partly.contains(&place)
                        && !self.cells.readbacks.contains_key(&place)
                        && !lies_never(&cell.get().data)
                    {
                        self.cells.partly.remove(&place);
                    }
                }
            }
        }
        self.cells.unread.retain(|_, all| {
            all.retain(|of| !of.raster.is_gone());
            !all.is_empty()
        });
        self.cells.pictures.end_a_tick(self.cells.ticks);
        self.cells.meshes.end_a_tick(self.cells.ticks);
        self.cells.ticks += 1;
        self.cells.frames = self.frames.at_the_end();
        Ok(())
    }

    /// The cell takes the parts of this that are finite (FINITE-08).
    fn takes_what_is_finite(&self, of: &mut Written) -> Result<(), &'static str> {
        if !self.is_guarded || of.is_taken {
            return Ok(());
        }
        let held = || self.cells.values.get(&of.place).map(|cell| &**cell);
        if let Some(data) = taken(&of.column, held)? {
            let active = of.column.active.clone();
            of.column = Arc::new(Column { data, active });
            of.is_taken = true;
        }
        Ok(())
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
        let mut missing = match frame.computed(node) {
            Some(computed) => {
                let lanes = active.iter().zip(computed);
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
        let computed = self.frames[&at.0].computed(at.1);
        computed.is_some_and(|computed| within(active, computed))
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

/// Whether a kernel may be made for the node.
fn begins_with_a_kernel(role: &Role) -> bool {
    match role {
        Role::ForEach { .. } | Role::Generate { .. } | Role::Draw(_) => true,
        Role::Operation { of, .. } => of.has_delegate(),
        _ => false,
    }
}

/// Whether the node does nothing before all that it needs is computed, and can name that at once.
fn asks_once(role: &Role) -> bool {
    match role {
        Role::Operator(_) => !mixes(role),
        Role::Named { .. }
        | Role::Name(_)
        | Role::Body { .. }
        | Role::Timed(_)
        | Role::Dated(_)
        | Role::Make(_)
        | Role::Text(_)
        | Role::Format(_)
        | Role::FormatTime { .. }
        | Role::List(_)
        | Role::Map(_)
        | Role::Rel(_)
        | Role::Sides(_)
        | Role::SizeOf(_)
        | Role::Is { .. }
        | Role::Fill { .. }
        | Role::Camera(_)
        | Role::Layout(_)
        | Role::Geometry { .. }
        | Role::Fit { .. }
        | Role::AnimAt { .. }
        | Role::Merge(_)
        | Role::Select(_)
        | Role::Grain { .. }
        | Role::Texel { .. }
        | Role::Vector { .. }
        | Role::Record { .. }
        | Role::Case { .. }
        | Role::With { .. }
        | Role::Send { .. }
        | Role::Save { .. }
        | Role::ToWrite { .. }
        | Role::Osc(_) => true,
        _ => false,
    }
}

/// Whether every lane that is on here is on there, too.
fn within(these: &[bool], those: &[bool]) -> bool {
    // Mostly they are the same, which is seen many lanes at a time.
    these == those || these.iter().zip(those).all(|(&a, &b)| b || !a)
}

/// The lanes that are on in one of them.
fn either(these: &[bool], those: &[bool]) -> Mask {
    these.iter().zip(those).map(|(&a, &b)| a || b).collect()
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
