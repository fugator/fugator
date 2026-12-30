//! The checker (`54-types` and the types of every other chapter): it gives each expression its type
//! and collects the findings. This file holds the walk over the expressions, what is found where a type
//! does not fit, and the end, at which the uses of each name meet; each part of the language has a file
//! of its own:
//!
//! - [`names`]: names, `let` and `do` (`30-names`);
//! - [`operators`]: calls of the eight operators and of the names of the library (`20-expressions`,
//!   `73-library`);
//! - [`state`]: `if`, `prev`, `reset-when` and `every-when` (`35-if`, `40-state`, `42-reset-when`,
//!   `44-every-when`);
//! - [`function`]: `fn`, definitions and their calls (`50-fn`, `52-defop`);
//! - [`holes`]: what stands for something that is not written yet, and what is like it (TYPE-33 to TYPE-36);
//! - [`interface`]: what a type needs: `=`, `<`, an instance (`59-interfaces`);
//! - [`record`] and [`matching`]: records, enums, `match` and `xfade` (`56-records`, `58-match`,
//!   `63-transitions`); [`generic`]: `Option`, `or-else` and the functions over lists (`73-library`);
//! - [`collections`] and [`each`]: lists, pools, the operations over them and `for-each`
//!   (`64-collections`, `48-for-each`);
//! - [`outside`]: ports, effects, Controls and `Stored` (`60-islands`, `61-ports`, `62-effects`,
//!   `65-stored`, `72-sources`); [`sources`]: the numbers in a Control;
//! - [`time`]: times, ids and random numbers (`74-time`, `75-identity`);
//! - [`text`]: the functions over text and `format` (`82-text`);
//! - [`raster`]: the forms of rasters and what comes back from the GPU (`66-gpu`, `67-rasters`);
//!   [`texels`]: what computes over texels as over values; [`places`]: which bodies compute on the GPU;
//!   [`elements`]: what computes per element there, once for each way in which it is called;
//!   [`gpu`] and [`sizes`]: what is wrong there, and with a raster;
//! - [`failing`]: what can fail, and the hints on it (`88-failure`); [`loose`]: the rasters whose sizes only the run
//!   tells;
//! - [`listed`]: what is unfinished in a program, as `check` lists it;
//! - [`hanging`]: whether something that goes out hangs on that;
//! - [`unfinished`]: what a hole leaves without a value beyond its own place (`88-failure`);
//! - [`swap`]: the types that a swap compares (`69-swap`);
//! - [`types`]: the types themselves, and how two become one;
//! - [`waiting`]: the checks that need a type which is not known yet;
//! - [`result`]: what the engine takes from all this.
//!
//! What a name is bound to has one type for all its uses (TYPE-02). While the walk goes over the
//! program, each use has a type of its own, a copy of what is known of the type of the name so far; at
//! the end the uses meet that type in the order of the text ([`Checker::settle`]). So a use that needs
//! another type than an earlier one is found at that use (TYPE-03, TYPE-22), and a place that fixed a
//! type which turns out to be another is found there ([`Checker::against`]). Every type that a place
//! fixes remembers the place ([`types::Place`]).
//!
//! What comes out of a place with a finding is any type, which fits every type and fixes none (TYPE-20, TYPE-30), so
//! that no second finding follows from the first.
//!
//! The walk goes through a program without calling itself: each expression is a step that is entered,
//! and left once everything in it has its type ([`Step`]).

mod arriving;
mod civil;
mod collections;
mod desk;
mod display;
mod draw;
mod each;
mod elements;
mod failing;
mod following;
mod function;
mod generic;
mod gpu;
mod hanging;
mod holes;
mod interface;
mod lettering;
mod listed;
mod loose;
mod matching;
mod medium;
mod names;
mod native;
mod operators;
mod outside;
mod places;
mod raster;
mod record;
mod result;
mod sequence;
mod signs;
mod sizes;
mod sources;
mod starts;
mod state;
mod stateful;
mod states;
mod swap;
mod tempo;
mod texels;
mod text;
mod time;
mod timeline;
mod types;
mod unchosen;
mod unfinished;
mod waiting;
mod ways;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use self::each::SidesOfPools;
use crate::Finding;
use crate::civil::ZoneReads;
use crate::draw::FieldDrawn;
use crate::leaf::{self, Kind};
use crate::library::Vector;
use crate::meant::Meant;
use crate::part::FAULT;
use crate::read::{Item, Tree};
use crate::scope::{Common, Declared, Given, Hole, Kinds, Role, Scoped, Status, Stays};
use crate::sign::Calls;
use display::Display;
use operators::Call;
use places::Places;
use sequence::{InSequence, Sequences};
use states::InStates;
use types::{ANY, BOOL, FLOAT, INT, KEYWORD, Left, Name, STRING, Type, Types, UNIT};
use waiting::{FoundIn, Later, Waiting};
pub(crate) use ways::{Counted, Ways};

pub(crate) use draw::BLENDS;
pub(crate) use each::DOMAINS;
pub(crate) use listed::{TypeAt, numbers_of_names, types_at, unfinished};
pub(crate) use result::{FromOutside, check, takes_from_main};
pub(crate) use signs::own_calls;
pub(crate) use sizes::shown_behind;
pub(crate) use swap::{LiesThere, Written};
pub(crate) use types::LARGE_TYPES;

/// The reason to stop where a device would have to compute with a number that is not finite (`98-finite`), which none does
/// yet (#657), and where such a number is what a lamp falls back to.
pub(crate) const NON_FINITE: &str = "non-finite";

/// The box of the model where no decided text gives a type (`20-expressions`).
const SIGNATURES: &str = "signatures";

/// The reason to stop where the value of `main` holds a function (box `function-inside` of `50-fn`).
const FUNCTION_INSIDE: &str = "function-inside";

/// What the checker says to a program.
pub(crate) struct Checked {
    pub(crate) findings: Vec<Finding>,
    /// Why the engine cannot say what is found.
    pub(crate) unstated: Option<&'static str>,
    /// Why the program cannot be computed although it has no error.
    pub(crate) open: Option<&'static str>,
    /// The first node that is why the engine stops for a reason, where one is.
    pub(crate) place: Option<(&'static str, usize)>,
    /// The first expression in a `cond` that the model reads in another way than the rules say ([`Tree::misread`]).
    pub(crate) misread: Option<usize>,
    pub(crate) typed: Typed,
    /// For each output of the program the type of its values; none where the engine sends none of it.
    pub(crate) elements: Vec<Option<Declared>>,
    /// Where another version of the program follows or comes before, the types of the values that
    /// cells can hold, by the nodes that give them ([`swap`]).
    pub(crate) held: HashMap<usize, Written>,
    /// There, too, what of its state lies on the GPU.
    pub(crate) lies_there: LiesThere,
    /// There, too, what the type variables of an operator stand for in each call of it.
    pub(crate) variables: HashMap<usize, Written>,
    /// The nodes that read the time zone of the computer, as only their types say.
    pub(crate) zone_reads: ZoneReads,
    /// The steps of its sequences behind which nothing comes (STEP-20).
    pub(crate) never_ending: HashSet<usize>,
    /// What can keep one of its sequences for ever that comes to it, what is like a hole among them (STEP-59).
    pub(crate) staying: HashSet<usize>,
    /// What nobody can compute in it, where it has something wrong or a hole.
    pub(crate) unknown: Unknown,
    /// The sequences that surely give other values than `()` (STEP-20).
    pub(crate) with_values: HashSet<usize>,
    /// The types of the values as far as the rules say them, where the engine knows more.
    pub(crate) seen: Option<HashMap<usize, Written>>,
    /// The first unfinished thing on which something hangs that the program gives to the outside (MATCH-08).
    pub(crate) hanging: Option<usize>,
    /// The output whose screen says how often `main` computes, where it writes to one.
    pub(crate) display: Option<Display>,
}

/// What a program with something wrong in it leaves open, and what it asks of its types.
#[derive(Default)]
pub(crate) struct Unknown {
    /// The expressions of which nobody knows the type.
    pub(crate) untyped: HashSet<usize>,
    /// The calls of a sign that nobody reads (FIND-12).
    pub(crate) of_unread_signs: HashSet<usize>,
    /// The forms `fn` that nobody uses (FN-08): nothing computes in them.
    pub(crate) of_nobody: Vec<usize>,
    /// For each expression that asks a type for an interface (IFACE-03) that and the type, where one is known, in the
    /// order of the text; but for those in a `fn` that nobody uses.
    pub(crate) asked: Vec<(usize, usize, Told)>,
    /// The nodes at which the model is not determined, each with the reason, and the first reason that no one node gives.
    pub(crate) stops: HashSet<(&'static str, usize)>,
    pub(crate) placeless: Option<&'static str>,
}

/// What is known of a type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Told {
    Type(Declared),
    /// No signature can name it.
    Nameless,
    /// Something of it is open, or like a hole.
    Open,
}

/// What a `changed?` or a `debounce` compares, where a value on the GPU can lie in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Compared {
    /// Its type, untyped where that is too deep to be written or no signature names it.
    pub(crate) of: Declared,
    /// Whether all that lies in it is made in the same body on the GPU, if it computes there: the body reads a
    /// single value on the GPU as its number (GPU-79), so that none lies in what it makes of that.
    pub(crate) made_there: bool,
}

/// What a tick needs to know of the types.
#[derive(Default, PartialEq)]
pub(crate) struct Typed {
    /// For each node, whether it is a number literal of type `Float` (NUM-08, NUM-09), or a call
    /// of an aggregate that gives one, also over nothing (COLL-50).
    pub(crate) floats: Vec<bool>,
    /// Of each `sum` and each `mean` over vectors their type (COLL-71).
    pub(crate) vectors: HashMap<usize, Vector>,
    /// The sums over elements of a type that the first view of the checker does not know, such as the values
    /// of a Control: which zero one of nothing is, no rule says.
    pub(crate) sums_of_anything: HashSet<usize>,
    /// The aggregates that give numbers or vectors, but of which nobody knows which, for a hole leaves the type of their
    /// elements open.
    pub(crate) open_aggregates: HashSet<usize>,
    /// For each call and each bare name of an operator whose signature has type variables, what
    /// they stand for there: in a body, maybe a variable of the operator around it.
    pub(crate) fixed: HashMap<usize, Vec<Declared>>,
    /// The sequences that give other values than `()`, or of which nobody knows what they give (STEP-20); each with
    /// whether that is known.
    pub(crate) valued: HashSet<usize>,
    /// Those of them of which no rule says what they are worth once they are at their end. Where a hole leaves open what
    /// one gives, that is `()`: no finding says that it gives another value and ends (STEP-20).
    pub(crate) endless: HashSet<usize>,
    /// The waiting steps whose answer is an `Option` (STEP-14).
    pub(crate) options: HashSet<usize>,
    /// Where the program has an instance of `Lerp` with a method of its own: for each `lerp`, `mix` and `xfade`
    /// the type of the values that it mixes (IFACE-28), as in `fixed`. The same where a number is mixed whose type a
    /// hole leaves open, which is [`Declared::Untyped`] there.
    pub(crate) mixed: HashMap<usize, Declared>,
    /// The `lerp` and `mix` over such a number that stand beside a hole, so that nobody asks what they give (TYPE-35).
    pub(crate) unread: HashSet<usize>,
    /// The `for-each` that give `Unit`, as their bodies do (EFFECT-05).
    pub(crate) units: HashSet<usize>,
    /// The functions that a cue sets for a Control. Only one without a `:default` can be one, and nothing reads that.
    pub(crate) functions_of_cues: HashSet<usize>,
    /// The calls that compute texel by texel where an argument is a raster (RASTER-31, LIB-59).
    pub(crate) lifted: HashSet<usize>,
    /// The arguments of these calls from which they have their size (RASTER-30): the textures and volumes.
    pub(crate) sizing: HashSet<usize>,
    /// The last expression of `main` and those that are sent, where one on the GPU lies in the value, each
    /// with its type (RASTER-33), none where that is too deep to be written.
    pub(crate) on_the_gpu: HashMap<usize, Option<Declared>>,
    /// The type of each expression whose value lies on the GPU by itself, or does where a variable of a type
    /// stands for such a value (RASTER-33).
    pub(crate) gpu_values: HashMap<usize, Declared>,
    /// What each `changed?` and each `debounce` compares, by its node, where a value on the GPU can lie in it
    /// (NR-121). Of a value only a raster and a pool say themselves that they lie there.
    pub(crate) compared: HashMap<usize, Compared>,
    /// The expressions that compute on the GPU although no body does: what stands in a `fill` (GPU-79).
    pub(crate) filled: HashSet<usize>,
    /// Where the program has a GPU body, the type of each expression that a name reads, and of each
    /// `prev`, if a signature can name it.
    pub(crate) outside: HashMap<usize, FromOutside>,
    /// What each `draw` and each `draw-strokes` gives its target, and of which record these are the fields.
    pub(crate) drawn: HashMap<usize, (Vec<FieldDrawn>, Option<usize>)>,
    /// What may stand from tick to tick.
    pub(crate) stays: Stays,
    /// The calls that a hole leaves unfinished as a whole.
    pub(crate) unfinished: Unfinished,
    /// Which operators count towards the depth of a recursion.
    pub(crate) counted: Counted,
}

/// What a hole leaves unfinished beyond its own place, and so a form that lacks a branch for a case.
#[derive(Default, PartialEq)]
pub(crate) struct Unfinished {
    /// The calls of which nothing runs, as they lack what must stand in the text (HOLE-05).
    pub(crate) calls: HashSet<usize>,
    /// The calls of a kernel, in which nothing fails alone: their arguments run, and they have no value (GPU-20); and the
    /// functions of which that would hold in a kernel. Behind each whether it is so whatever the type variables around it
    /// stand for.
    pub(crate) kernels: HashMap<usize, bool>,
    /// Where there is such a function: the names of functions that each `fn` and each loop over a pool on the GPU reads
    /// from outside, each by its first use.
    pub(crate) reads: HashMap<usize, Vec<usize>>,
}

/// How many literals, names and calls that waited for the types of their arguments the walk had met at a place.
#[derive(Clone, Copy)]
struct Before {
    literals: usize,
    names: usize,
    calls: usize,
}

/// What the walk does next.
enum Step {
    /// To type this expression.
    Enter(usize),
    /// Everything in this one has its type.
    Leave(usize),
    /// The expression of a binding of a `let` has its type.
    Bind(usize),
    /// The start value of a `prev` has its type; what came before it.
    Started(usize, Before),
    /// The leaf of a name that a `prev` looks back at gets its type: this use.
    Named(usize, usize),
    /// What stands behind a `:resize` has its type (RASTER-70).
    Resized(usize),
    /// The expression has its type, and its place expects this one.
    Expect(Type, usize),
    /// The pattern of a branch of this form gets the type of the value.
    Pattern(usize, usize),
    /// The condition of a case of this `cond` has its type.
    Condition(usize, usize),
    /// The value of a case of this `cond` has its type.
    Value(usize, usize),
    /// The parameters of a definition get the types of its signature.
    Begin(usize),
    /// The body of a definition has its type.
    End(usize),
    /// The collections of a `for-each` have their types.
    Elements(usize),
    /// What is to do in a `sequence`.
    InSequence(InSequence),
    InStates(InStates),
    /// The size of a `generate` has its type: this expression.
    Sized(usize, usize),
}

/// A `prev` whose start value names something from outside whose type was open (PREV-07).
struct Cell {
    prev: usize,
    target: usize,
    start: usize,
    /// The type of the start value, of the cell and of what the `prev` writes into it.
    own: Type,
    cell: Type,
    written: Type,
}

/// A place that asks a type for an interface of the library, and gets it.
#[derive(Clone, Copy)]
struct Met {
    interface: Common,
    node: usize,
    of: Type,
}

/// A field read at a name, of what lies before the point.
#[derive(Clone, Copy)]
struct FieldRead<'a> {
    of: Type,
    field: &'a str,
    node: usize,
    out: Type,
}

/// The type of a field at all its uses: of the value that this name begins with, and where the first of them stands.
#[derive(Clone, Copy)]
struct OwnField {
    binding: usize,
    own: Type,
    node: usize,
}

/// The uses of one name while they meet its type.
struct Meeting {
    /// The expression that gives the name its value.
    value: Option<usize>,
    /// It is a field, which is no name.
    is_a_field: bool,
    own: Type,
    /// Where the types stood before.
    start: usize,
    is_one_of_many: bool,
    /// The pairs of types that are one, and the types of which nothing more is fixed after a finding.
    held: Vec<(Type, Type)>,
    dropped: Vec<Type>,
    /// A use made something wrong at its own place.
    is_spoiled: bool,
    all_join: bool,
    /// What is wrong without the use that comes.
    before: FoundIn,
}

impl Meeting {
    /// These uses are one type with that of the name.
    fn hold(&mut self, uses: &[(Type, usize)]) {
        self.held
            .extend(uses.iter().map(|&(want, _)| (self.own, want)));
    }
}

/// Names whose uses have still to meet, by the order in which they got their types.
#[derive(Default)]
struct Unmet {
    /// Those whose own type is known.
    known: BTreeSet<usize>,
    open: BTreeSet<usize>,
    /// For each open type, the names of which it is the first that is open; and those of which it has changed
    /// since.
    by: HashMap<u32, Vec<usize>>,
    changed: Vec<usize>,
}

/// A fault of the checker of the model. Where one makes a difference, the engine stops ([`FAULT`]).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fault {
    /// What `finite` gives is a `Float` to it where a hole leaves the type of its first argument open, also where the other
    /// one or what the call is used for says that it is a vector or a colour (#937).
    TakesFloats,
    /// It takes the body of a `for-each` for one on the CPU as long as it does not know that this goes over a pool on the GPU:
    /// so where a name meets a use there before that is known (GPU-79), and wherever the name of the pool is wrong itself
    /// ([`Scoped::missed_pools`], TYPE-36; both #1016). The first look has this fault, as its end says which loops these
    /// are; the other one knows it from the start ([`Checker::loops_there`]).
    MissesALoop,
    /// It takes that body for one on the CPU, too, where nobody knows over what this goes, and finds there what is not wrong
    /// if a pool on the GPU comes there (FIND-17, #1016). The first look has this fault, too.
    TakesForTheCpu,
}

/// What loops go over.
type Loops = Rc<HashSet<usize>>;

/// The walk over one program, and what it has found out so far.
struct Checker<'t, 'a> {
    tree: &'t Tree<'a>,
    scoped: &'t Scoped,
    /// What the engine knows beyond the rules, on its second way through a program without an error:
    /// none on the first way ([`result`]).
    known: Option<Rc<result::Known>>,
    types: Types,
    steps: Vec<Step>,
    /// For each expression its type, once the walk has seen it.
    of: Vec<Option<Type>>,
    /// The expressions in the order in which the walk has left them: those in one before it.
    seen: Vec<usize>,
    /// For the expression of a binding, or the leaf that stands for it, the binding.
    bound: HashMap<usize, usize>,
    /// The bindings whose form binds their name more than once (LET-18, TYPE-23).
    twice: Vec<bool>,
    /// For each binding the type its expression or its place gives it, and the order in which they got it.
    own: Vec<Option<Type>>,
    names: Vec<usize>,
    /// The bindings whose uses have met in a start value.
    met: Vec<bool>,
    /// For each binding what its uses need, each with the leaf of the name; none where no use counts.
    wanted: Vec<Option<Vec<(Type, usize)>>>,
    /// The number literals without a point (NUM-08).
    literals: Vec<(usize, Type)>,
    /// The parts of them that are an `Int` since the end of a start value, where nothing else has fixed them:
    /// from here up to there.
    counted: Vec<(usize, usize)>,
    /// Where names stand, in the order of the text, each with the form that binds it; none for the name of a
    /// definition.
    uses: Vec<(usize, Option<usize>)>,
    waiting: Waiting<'a>,
    /// The checks that run once the uses of all names have met.
    at_end: Vec<Later<'a>>,
    /// The findings of the types, one for each code and line (TYPE-21), and those that come for each
    /// place.
    found: BTreeSet<(u32, &'static str)>,
    there: Vec<(u32, &'static str)>,
    /// For each finding of the types the form whose parts do not fit there; and the expression whose type the
    /// checker learns now, also in a check that waited.
    found_in: HashMap<(u32, &'static str), Option<usize>>,
    /// Those at a place that a number got from what it met. The model may name another one: what a use of a name says in a
    /// trial stays with a number behind it (#1097).
    handed: HashSet<((u32, &'static str), Option<usize>)>,
    here: Option<usize>,
    /// Each place that asks a type for an interface of the library other than `Lerp`, and gets it.
    interfaces_met: Vec<Met>,
    /// Each place that needs an instance, with the interface and the type.
    asked: Vec<(usize, usize, Type)>,
    /// For each place that needs an instance of `Lerp` the type that does ([`Typed::mixed`]).
    mixed: HashMap<usize, Type>,
    /// Those in whose type there is a number that only a hole leaves open.
    mixed_beside_a_hole: HashMap<usize, Type>,
    /// Whether the model leaves an `Int` of a number beside a hole that is a `Float` ([`Checker::a_check_made_a_float`]).
    leaves_an_int: bool,
    /// For each `prev` the type of its start value, as an earlier round found it, and as this one does.
    starts: HashMap<usize, Type>,
    next: HashMap<usize, Type>,
    cells: Vec<Cell>,
    /// The type of a cell between its start value and what is written into it, and of what the delegate of a
    /// `generate` gets between the size and the delegate. And the cells of whose start value an expression in a hole says
    /// more (TYPE-35).
    begun: HashMap<usize, Type>,
    begun_with_a_hole: HashSet<usize>,
    /// The `for-each` that give a collection, whatever type its elements still get.
    ended: HashSet<usize>,
    /// The type of the cases that the patterns of an `xfade` name.
    cases: HashMap<usize, Type>,
    /// The type of the values of a `cond`, and whether all that have theirs by now fit it.
    conds: HashMap<usize, (Type, bool)>,
    /// The sequences around, and what their waiting steps give so far.
    sequences: Sequences,
    /// What is known of each `states` around.
    states: HashMap<usize, states::Typed>,
    /// The expressions whose place expects nothing (FIND-09, FIND-16).
    unplaced: Vec<usize>,
    /// The bindings with a use that is like a hole (TYPE-23).
    unseen: Vec<usize>,
    /// The names of the definitions with options that the model does not read, in the order in which they were
    /// first used, each with the types of its uses: they say nothing, but only once the names whose type is known have
    /// met their uses.
    unread: VecDeque<(&'a str, Vec<Type>)>,
    /// The type of each hole and of what is like one, with what stands beside a type that nobody knows: what an
    /// expression there may fix (TYPE-35).
    holes: Vec<Type>,
    /// For each expression whose type only what stands in a hole fixes (TYPE-35) the open type that it had: two with the same
    /// one have one type.
    on_a_hole: HashMap<usize, u32>,
    /// For an expression in which a hole stands for a word the only types that it may get (TYPE-35).
    choices: HashMap<usize, Vec<Type>>,
    /// For each call of which all follows from its first argument, such as an `or-else`, a `count` or a `size-of`, the type of
    /// that and the others: what a hole leaves open there is open in all of them (TYPE-35).
    followers: Vec<(Type, Vec<Type>)>,
    /// The first argument of each `or-else` and `and-then`: an `Option` or a `Result`.
    taken_apart: Vec<Type>,
    /// Where a field of a value is read, in the order of the walk.
    fields: Vec<FieldRead<'a>>,
    /// For each field of a value that nothing says the type of its own at all uses.
    own_of_fields: Vec<OwnField>,
    /// The types of elements, which any type may be, and of such fields.
    of_any_type: Vec<Type>,
    /// The type of each output of `main`: that of the first send to it (PORT-34).
    sent: HashMap<usize, Type>,
    /// Whether any expression may still come into a hole of the program, also one that reads such an output (FIND-17).
    may_be_read: bool,
    /// For each output of `main` to which nothing was sent yet, the types that the inputs name which read it, each
    /// with its entry (PORT-42).
    named_of_main: HashMap<usize, Vec<(Type, usize)>>,
    /// The outputs of `main` that somebody reads and of which each reader has the type (PORT-34): none before the sends
    /// have left one of them open.
    open_outputs: Option<Rc<HashSet<usize>>>,
    /// The expressions that this look takes for a hole each ([`unchosen`]).
    emptied: Rc<HashSet<usize>>,
    /// Their readers so far, which are typed as names are.
    like_names: Vec<usize>,
    /// The type of each Control, once it is known (SRC-25).
    controls: Vec<Option<Type>>,
    /// The type of the Keys of each track of each `Timeline`, once they are read.
    tracks: Vec<Vec<Option<Type>>>,
    /// The expressions that give something to an output for sound, each with whether that is an `Audio`.
    heard: Vec<(usize, bool)>,
    /// The type of each `Stored`, once its declaration is read; what stands in a definition before that
    /// is typed without it, where the engine looks at how the model does it.
    stored: Vec<Type>,
    /// What it does as the model does it and not as the rules say, where the engine looks at how that comes out; or, with a
    /// fault that the first look has, the other way round.
    fault: Option<Fault>,
    /// The faults of the model that may make a difference here, each with what the other look knows of loops on the GPU.
    felt: BTreeMap<Fault, Loops>,
    /// What those of the [`Scoped::unsure_loops`] go over whose body computes on the GPU, where that is known from the start.
    loops_there: Option<Loops>,
    /// What each `for-each` gives that counts as a list only because nobody knows what it goes over (TYPE-35).
    lists_by_default: Vec<Type>,
    /// Whether the program has something on the GPU: else it makes no difference where a loop computes.
    has_a_gpu: bool,
    /// The [`Scoped::unsure_loops`] in whose body a name has met a use before it was known that this computes on the GPU.
    unknown_loops: BTreeSet<usize>,
    /// The nodes of the one declaration that is typed beside the definitions alone ([`sources`]).
    alone: Option<Range<usize>>,
    /// For each expression the kinds of its collection, once the types are known; and before that, once
    /// something asks where a pool lies.
    kinds: Vec<Kinds>,
    /// The sides on which the pools of the program can lie, once something asks for them.
    sides_of_pools: Option<Rc<SidesOfPools>>,
    /// For each call and bare name of an operator with type variables, what stands for each.
    instantiated: HashMap<usize, HashMap<usize, Type>>,
    /// The calls that waited for the types of their arguments, each with what stands for its type and whether
    /// it is one of an own sign.
    computed: Vec<(Call, Type, bool)>,
    own_calls: Calls,
    /// For each expression at which a type is expected, the code of its place (TYPE-24).
    codes: Vec<&'static str>,
    /// The type of each `raise`.
    raised: Vec<Type>,
    /// The calls of a sign with a value of the program's own types, where a sign of this name is not written as its
    /// chapter says: each is like a hole (FIND-12).
    of_unread_signs: HashSet<usize>,
    /// The calls that a raster may lift ([`texels`]).
    lifts: HashSet<usize>,
    /// Where the names of methods lead, once the types are known.
    ways: Rc<Ways>,
    /// Which functions each call runs, once the types are known.
    meant: Arc<Meant>,
    /// Where its functions go, once something asks what may arrive at an expression.
    flow: arriving::Flow<'t, 'a>,
    /// For each `defop` its calls and its bare names, once something asks for them.
    calls_of: Option<HashMap<usize, Vec<usize>>>,
    /// How many calls were followed for the types that they give.
    followed: usize,
    /// What is drawn.
    drawn: Vec<draw::Drawn>,
    /// Each place where a `(GpuValue T)` met a `T`, with the code of what does not fit there: whether it
    /// does, the GPU bodies say ([`places`]).
    sides: Vec<places::Side>,
    /// Where the parts of the program compute, once the types are known.
    places: Places<'t, 'a>,
    /// The forms with patterns that lack a branch for a case (HOLE-02), each with the cases in its patterns that stand
    /// where nothing says what enum the value is of.
    lacking: BTreeMap<usize, Vec<usize>>,
    /// The calls that a hole leaves unfinished as a whole ([`unfinished`]).
    unfinished: Unfinished,
    /// The output for pictures that `main` writes to first, once the types are known.
    display: Option<Display>,
    /// The names whose uses have still to meet, in the end of a round.
    unmet: Unmet,
    /// The nodes that read the time zone of the computer, as their types say (TIME-23, TIME-43, TIME-44).
    zone_reads: ZoneReads,
    /// The types of the names of which a use was wrong: it might have fixed what they leave open.
    spoiled: Vec<Type>,
    /// What is unfinished, where this is a look for the list of it.
    listed: Option<listed::Listed>,
    unstated: Option<&'static str>,
    open: Option<&'static str>,
    place: Option<(&'static str, usize)>,
    /// Every node that is why the engine stops, with the reason, and the first reason that no one node gives.
    stops: Vec<(&'static str, usize)>,
    placeless: Option<&'static str>,
}

impl<'t, 'a> Checker<'t, 'a> {
    fn new(
        tree: &'t Tree<'a>,
        scoped: &'t Scoped,
        known: Option<Rc<result::Known>>,
        types: Types,
        starts: HashMap<usize, Type>,
    ) -> Checker<'t, 'a> {
        let nodes = tree.nodes().len();
        let bindings = scoped.bindings.len();
        let form = |binding: usize| scoped.bindings[binding].form();
        let bound = scoped
            .uses
            .iter()
            .map(|used| (used.node, Some(form(used.binding))));
        let defined = scoped.defined.iter().map(|&node| (node, None));
        let mut uses: Vec<(usize, Option<usize>)> = bound.chain(defined).collect();
        uses.sort_unstable();
        let brings_a_raster = |known: &Rc<result::Known>| known.brings_a_raster(&scoped.types);
        let has_a_gpu =
            raster::computes_on_the_gpu(scoped) || known.as_ref().is_some_and(brings_a_raster);
        Checker {
            tree,
            scoped,
            known,
            types,
            steps: Vec::new(),
            of: vec![None; nodes],
            seen: Vec::new(),
            bound: (0..bindings)
                .map(|k| (scoped.bindings[k].expression, k))
                .collect(),
            twice: scoped.bound_twice(tree),
            own: vec![None; bindings],
            names: Vec::new(),
            met: vec![false; bindings],
            wanted: vec![None; bindings],
            literals: Vec::new(),
            counted: Vec::new(),
            uses,
            waiting: Waiting::default(),
            at_end: Vec::new(),
            found: scoped
                .of_types
                .iter()
                .map(|&(code, line)| (line, code))
                .collect(),
            there: Vec::new(),
            found_in: HashMap::new(),
            handed: HashSet::new(),
            here: None,
            interfaces_met: Vec::new(),
            asked: Vec::new(),
            mixed: HashMap::new(),
            mixed_beside_a_hole: HashMap::new(),
            leaves_an_int: false,
            next: starts.clone(),
            starts,
            cells: Vec::new(),
            begun: HashMap::new(),
            begun_with_a_hole: HashSet::new(),
            ended: HashSet::new(),
            cases: HashMap::new(),
            conds: HashMap::new(),
            sequences: Sequences::default(),
            states: HashMap::new(),
            unplaced: Vec::new(),
            unseen: Vec::new(),
            unread: VecDeque::new(),
            holes: Vec::new(),
            on_a_hole: HashMap::new(),
            choices: HashMap::new(),
            followers: Vec::new(),
            taken_apart: Vec::new(),
            fields: Vec::new(),
            own_of_fields: Vec::new(),
            of_any_type: Vec::new(),
            sent: HashMap::new(),
            may_be_read: scoped.takes_any_expression(tree),
            named_of_main: HashMap::new(),
            open_outputs: None,
            emptied: Rc::default(),
            like_names: Vec::new(),
            controls: Vec::new(),
            tracks: Vec::new(),
            heard: Vec::new(),
            stored: Vec::new(),
            fault: None,
            felt: BTreeMap::new(),
            loops_there: None,
            lists_by_default: Vec::new(),
            has_a_gpu,
            unknown_loops: BTreeSet::new(),
            alone: None,
            kinds: Vec::new(),
            sides_of_pools: None,
            flow: arriving::Flow::default(),
            instantiated: HashMap::new(),
            computed: Vec::new(),
            own_calls: Calls::new(),
            codes: vec![MISFIT; nodes],
            raised: Vec::new(),
            of_unread_signs: HashSet::new(),
            lifts: HashSet::new(),
            ways: Rc::default(),
            meant: Arc::default(),
            calls_of: None,
            followed: 0,
            drawn: Vec::new(),
            sides: Vec::new(),
            places: Places::default(),
            lacking: BTreeMap::new(),
            unfinished: Unfinished::default(),
            display: None,
            unmet: Unmet::default(),
            zone_reads: ZoneReads::new(),
            spoiled: Vec::new(),
            listed: None,
            unstated: scoped.unstated,
            open: scoped.open,
            place: None,
            placeless: scoped.placeless,
            stops: Vec::new(),
        }
    }

    /// Types a program.
    fn typed(
        tree: &'t Tree<'a>,
        scoped: &'t Scoped,
        known: Option<Rc<result::Known>>,
    ) -> Checker<'t, 'a> {
        Checker::new(tree, scoped, known, Types::new(), HashMap::new()).rounds()
    }

    /// The start value alone gives a cell its type (PREV-07); where it names something, that is known only
    /// at the end of a round, and the next round types the program with it, until none changes; then the same once more
    /// where the sends leave the type of an output of `main` open, which its readers say too.
    fn rounds(self) -> Checker<'t, 'a> {
        let mut checker = self;
        checker.round();
        loop {
            for _ in 0..checker.cells.len() {
                if checker.is_as_before() || checker.types.is_large() {
                    break;
                }
                checker = checker.next_round(None);
            }
            let Some(open) = checker.outputs_left_open() else {
                break;
            };
            checker = checker.next_round(Some(Rc::new(open)));
        }
        checker.look_for_missed_loops();
        if checker.listed.is_some() {
            return checker;
        }
        if checker.alone.is_none() {
            checker.at_last();
        }
        checker
    }

    /// One more round, with the types of the start values that this one found, and with these outputs of `main` open.
    fn next_round(mut self, open: Option<Rc<HashSet<usize>>>) -> Checker<'t, 'a> {
        let types = std::mem::replace(&mut self.types, Types::new());
        let starts = std::mem::take(&mut self.next);
        let mut next = Checker {
            fault: self.fault,
            felt: self.felt,
            loops_there: self.loops_there,
            alone: self.alone,
            open_outputs: open.or(self.open_outputs),
            emptied: self.emptied,
            listed: self.listed.map(listed::Listed::anew),
            leaves_an_int: self.leaves_an_int,
            ..Checker::new(self.tree, self.scoped, self.known, types, starts)
        };
        next.round();
        next
    }

    /// What is found by the types once no round changes them any more.
    fn at_last(&mut self) {
        if self.leaves_an_int {
            self.leave_open(FAULT);
        }
        let mut found = self
            .found
            .iter()
            .filter_map(|at| Some((*at, *self.found_in.get(at)?)));
        if found.any(|of| self.handed.contains(&of)) {
            self.unstated.get_or_insert(FAULT);
        }
        self.find_ways();
        self.find_meant();
        self.find_places();
        self.seconds_of_the_show();
        self.rates_of_the_display();
        self.fades_with_each_picture();
        self.find_what_is_unfinished();
        self.two_types();
        self.of_sequences();
        self.states_without_a_way();
        self.events_in_states();
        let is_wrong = !self.found.is_empty();
        self.endless_starts();
        for &value in self.tree.values() {
            if self.types.has_function(self.typ(value)) {
                self.report("E-FUNKTION-02", self.line(value));
            }
        }
        if !is_wrong {
            self.functions_in_cells();
        }
        if let Some(&last) = self.scoped.main(self.tree).last() {
            let of_main = self.typ(last);
            if self.types.is_function(of_main) {
                self.report("E-FUNKTION-02", self.line(last)); // FN-32
            } else if !is_wrong && self.types.has_function(of_main) {
                self.leave_open_at(last, FUNCTION_INSIDE);
            }
        }
    }

    /// No cell holds a function (FN-27). The model asks that of the start value, and misses it where a hole leaves the type
    /// of that open and only the value says it.
    fn functions_in_cells(&mut self) {
        let scoped = self.scoped;
        let cells = scoped.roles.iter().filter_map(|role| match role {
            Role::Prev { target, .. } => Some(scoped.looked_at(*target)),
            _ => None,
        });
        let mut cells = cells.filter(|&of| self.types.has_function(self.typ(of)));
        if cells.next().is_some() {
            self.unstated.get_or_insert(FAULT);
        }
    }

    /// Whether this round found the start values to be of the types it began with.
    fn is_as_before(&mut self) -> bool {
        let next: Vec<(usize, Type)> = self.next.iter().map(|(&k, &t)| (k, t)).collect();
        next.len() == self.starts.len()
            && next.into_iter().all(|(k, t)| {
                let before = self.starts.get(&k).copied();
                before.is_some_and(|before| self.types.are_same(before, t))
            })
    }

    fn round(&mut self) {
        for (of, node) in &self.scoped.texels {
            let is_a_variable = matches!(of, Declared::Variable(_));
            if !is_a_variable {
                let of = self.declared(of);
                self.at_end.push(Later::Texel { of, node: *node });
            }
        }
        for (geometry, of, node) in &self.scoped.vertices {
            let of = self.declared(of);
            self.vertex(*geometry, of, *node, false);
        }
        for (of, node) in &self.scoped.keys {
            let of = self.declared(of);
            self.key(of, *node);
        }
        self.types_on_top();
        // The definitions, those of the operators before those of the instances.
        let defops = 0..self.scoped.defops.len();
        let has_a_body = |&k: &usize| self.scoped.defops[k].method.is_none();
        let (methods, own): (Vec<usize>, Vec<usize>) = defops
            .filter(has_a_body)
            .partition(|&k| self.scoped.defops[k].free);
        for k in own.into_iter().chain(methods) {
            self.steps.push(Step::Begin(k));
            self.walk();
        }
        if self.alone.is_some() {
            self.walk_alone();
            return self.settle();
        }
        self.walk_outside();
        self.walk_desk();
        let main = self.scoped.main(self.tree);
        self.walk_these(main.iter().copied());
        self.body(&main);
        // A value of a script is one more expression behind the program.
        let values = self.tree.values();
        self.walk_these(values.iter().copied());
        let scoped = self.scoped;
        if let (Some(of), &[value]) = (&scoped.of_a_value, values) {
            let of = self.declared(of);
            self.expect(of, self.typ(value), value, MISFIT);
        }
        for island in &scoped.outside.islands {
            self.walk_these(island.body.iter().copied());
            self.body(&island.body);
        }
        self.settle();
    }

    /// The expressions that no other expression around them holds, one after the other.
    fn walk_these(&mut self, nodes: impl IntoIterator<Item = usize>) {
        for node in nodes {
            self.steps.push(Step::Enter(node));
            self.walk();
        }
    }

    fn walk(&mut self) {
        while let Some(step) = self.steps.pop() {
            if self.types.is_large() {
                self.unstated.get_or_insert(LARGE_TYPES);
                self.steps.clear();
                return;
            }
            self.here = self.place_of(&step);
            match step {
                Step::Enter(id) | Step::Named(id, _) if self.emptied.contains(&id) => {
                    let of = self.hole(id);
                    self.of[id] = Some(of);
                    self.seen.push(id);
                }
                Step::Enter(id) => self.enter(id),
                Step::Leave(id) => {
                    let of = self.leave(id);
                    self.of[id] = Some(of);
                    self.seen.push(id);
                }
                Step::Bind(expression) => self.bind_value(expression),
                Step::Named(node, used) => {
                    let of = self.name(node, used);
                    self.of[node] = Some(of);
                    self.seen.push(node);
                }
                Step::Expect(want, node) => {
                    self.expect(want, self.typ(node), node, MISFIT);
                }
                Step::Started(id, before) => self.started(id, before),
                Step::Resized(how) => self.resized(how),
                Step::Pattern(form, branch) => self.pattern_of(form, branch),
                Step::Condition(_, node) => self.condition(node),
                Step::Value(form, node) => self.value_of_a_case(form, node),
                Step::Begin(defop) => self.begin(defop),
                Step::End(defop) => self.end(defop),
                Step::Elements(id) => self.elements(id),
                Step::InSequence(task) => self.in_sequence(task),
                Step::InStates(task) => self.in_states(task),
                Step::Sized(id, size) => self.sized(id, size),
            }
        }
    }

    /// The expression whose type this step learns.
    fn place_of(&self, step: &Step) -> Option<usize> {
        match *step {
            Step::Enter(id)
            | Step::Leave(id)
            | Step::Named(id, _)
            | Step::Started(id, ..)
            | Step::Pattern(id, _)
            | Step::Condition(id, _)
            | Step::Value(id, _)
            | Step::Elements(id)
            | Step::Sized(id, _) => Some(id),
            Step::Bind(node) | Step::Expect(_, node) | Step::Resized(node) => {
                self.tree.parent(node)
            }
            Step::InSequence(_) | Step::InStates(_) => self.here,
            Step::Begin(_) | Step::End(_) => None,
        }
    }

    /// These expressions one after the other, and then the form they stand in.
    fn then(&mut self, id: usize, parts: &[usize]) {
        self.steps.push(Step::Leave(id));
        self.steps
            .extend(parts.iter().rev().map(|&k| Step::Enter(k)));
    }

    /// What stands in a call behind its head, or in a vector.
    fn args(&self, id: usize) -> &'t [usize] {
        let children = self.children(id);
        match self.tree.nodes()[id].item {
            Item::Seq {
                bracket: crate::read::Bracket::Round,
                ..
            } => children.get(1..).unwrap_or(&[]),
            _ => children,
        }
    }

    fn children(&self, id: usize) -> &'t [usize] {
        match &self.tree.nodes()[id].item {
            Item::Seq { children, .. } => children,
            Item::Leaf(_) => &[],
        }
    }

    /// Enters an expression: what stands in it comes first.
    fn enter(&mut self, id: usize) {
        let scoped = self.scoped;
        match &scoped.roles[id] {
            Role::Body { bound, body } => {
                self.then(id, body);
                for &expression in bound.iter().rev() {
                    self.steps.push(Step::Bind(expression));
                    self.steps.push(Step::Enter(expression));
                }
            }
            Role::Fn { params, body, .. } => {
                self.parameters(params);
                self.then(id, body);
            }
            Role::Prev { delay: Some(_), .. } => self.enter_readback(id),
            Role::Prev { .. } => self.enter_prev(id),
            Role::Match { value, branches } => self.enter_branches(id, *value, None, branches),
            Role::Fade {
                value,
                time,
                branches,
                ..
            } => self.enter_branches(id, *value, *time, branches),
            Role::ForEach { .. } => self.enter_each(id),
            Role::Sequence(steps) => self.enter_sequence(id, steps),
            Role::States { .. } => self.enter_states(id),
            Role::Generate { size, delegate } => {
                self.then(id, &[*delegate]);
                self.steps.push(Step::Sized(id, *size));
                self.steps.push(Step::Enter(*size));
            }
            Role::If { otherwise, .. } if self.tree.goes_on(*otherwise) => {
                self.enter_cases(id, &scoped.cases(self.tree, id));
            }
            role => {
                let parts = self.parts(id, role);
                self.then(id, &parts);
            }
        }
    }

    /// What stands in a form that types it all before itself, in the order of the text.
    fn parts(&self, id: usize, role: &Role) -> Vec<usize> {
        match role {
            Role::If {
                condition,
                then,
                otherwise,
            } if otherwise < condition => vec![*condition, *then],
            Role::If {
                condition,
                then,
                otherwise,
            } => vec![*condition, *then, *otherwise],
            Role::ResetWhen { condition, body }
            | Role::EveryWhen {
                condition, body, ..
            } => {
                let mut parts = vec![*condition];
                parts.extend(body);
                parts
            }
            Role::Operator(_)
            | Role::Apply(_)
            | Role::Vector { .. }
            | Role::Timed(_)
            | Role::Dated(_)
            | Role::Make(_)
            | Role::Text(_)
            | Role::Format(_)
            | Role::Pulse { .. }
            | Role::StateTime(_)
            | Role::Texel { .. } => self.args(id).to_vec(),
            Role::Call { args, .. } => {
                let is_written = |&arg: &usize| !self.scoped.is_default(arg);
                let mut args: Vec<usize> = args.iter().copied().filter(is_written).collect();
                args.sort_unstable();
                args
            }
            Role::Generic { args, .. }
            | Role::Merge(args)
            | Role::FormatTime { args, .. }
            | Role::Miscalled { args, .. }
            | Role::Apart(args)
            | Role::Hole { args, .. } => args.clone(),
            Role::Named { args, .. } => {
                let mut args = args.clone();
                args.sort_unstable();
                args
            }
            Role::Grain {
                picture,
                strength,
                scale,
            } => [*picture, *strength].into_iter().chain(*scale).collect(),
            Role::List(items) | Role::Stateful { args: items, .. } => items.clone(),
            Role::Reads(reading) => reading.args.clone(),
            // First its keys, and then its values.
            Role::Map(items) => {
                let of = |side: usize| items.iter().copied().skip(side).step_by(2);
                of(0).chain(of(1)).collect()
            }
            Role::Operation { args, options, .. } => {
                let mut parts = args.clone();
                parts.extend(options.iter().map(|&(_, value)| value));
                parts.sort_unstable();
                parts
            }
            Role::Pool {
                capacity,
                init,
                beside,
                ..
            } => {
                let mut parts: Vec<usize> = vec![*capacity];
                parts.extend(init.iter().chain(beside));
                parts.sort_unstable();
                parts
            }
            Role::Record { values, .. } => {
                let mut parts: Vec<usize> = values.iter().map(|&(_, value)| value).collect();
                parts.sort_unstable();
                parts
            }
            Role::Case { parts, .. } => parts.clone(),
            // In an `output` that is not written as one the checker reads nothing.
            Role::Act if self.tree.head(id) == Some("output") => Vec::new(),
            Role::Act => {
                let children = self.tree.children(id);
                children.get(1..).unwrap_or_default().to_vec()
            }
            Role::With { record, values, .. } => {
                let mut parts = vec![*record];
                parts.extend(values.iter().map(|&(_, value)| value));
                parts
            }
            Role::Send { value, .. } | Role::Save { value, .. } => vec![*value],
            Role::Rel(of) | Role::SizeOf(of) | Role::Catch(of) | Role::Is { value: of, .. } => {
                vec![*of]
            }
            Role::Read(read) => self.scoped.outside.reads[*read].init.into_iter().collect(),
            Role::Sides(sides) => sides.clone(),
            Role::Select(sides) => sides.to_vec(),
            Role::Look {
                args,
                on,
                otherwise,
                ..
            } => {
                let mut parts: Vec<usize> =
                    args.iter().chain(on).chain(otherwise).copied().collect();
                parts.sort_unstable();
                parts
            }
            Role::ToWrite { args, .. } | Role::Osc(args) => args.clone(),
            Role::Waits(waiting) => waiting.expressions().collect(),
            Role::Repeat { .. } | Role::Together(_) => self.args(id).to_vec(),
            Role::Fill { size, value } => vec![*size, *value],
            Role::Camera(fields) => fields.iter().map(|&(_, value)| value).collect(),
            Role::Geometry { list, .. } => vec![*list],
            Role::AnimAt { anim, time } => vec![*anim, *time],
            Role::Fit {
                list, tolerance, ..
            } => {
                let mut parts = vec![*list, *tolerance];
                parts.sort_unstable();
                parts
            }
            Role::Draw(drawing) => {
                let mut parts = drawing.parts();
                parts.sort_unstable();
                parts
            }
            Role::Layout(of) => {
                let mut parts = of.parts();
                parts.sort_unstable();
                parts
            }
            Role::Hud { picture, text } => vec![*picture, *text],
            _ => Vec::new(),
        }
    }

    /// The type of an expression, once everything in it has its type.
    fn leave(&mut self, id: usize) -> Type {
        let scoped = self.scoped;
        match &scoped.roles[id] {
            Role::Literal => self.literal(id),
            Role::Name(used) => self.name(id, *used),
            Role::Operator(op) => self.operator(id, *op),
            Role::Named { op, fits, args } => self.named(id, *op, *fits, args),
            Role::Apply(used) => self.apply(id, *used),
            Role::Body { body, .. } => self.let_or_do(id, body),
            Role::If {
                condition,
                then,
                otherwise,
            } if otherwise < condition => {
                // `when` (EFFECT-18).
                self.condition(*condition);
                self.expect(UNIT, self.typ(*then), *then, MISFIT);
                UNIT
            }
            Role::If { otherwise, .. } if self.tree.goes_on(*otherwise) => self.choice_of_cases(id),
            Role::If {
                condition,
                then,
                otherwise,
            } => self.choice(id, [*condition, *then, *otherwise]),
            Role::Match { value, branches } => self.leave_match(id, *value, branches),
            Role::Is { value, case } => self.is_of_a_case(id, *value, *case),
            Role::Fade {
                value, branches, ..
            } => self.leave_fade(id, *value, branches),
            Role::Prev {
                target,
                start,
                delay: Some(_),
            } => self.leave_readback(id, *target, *start),
            Role::Prev { target, start, .. } => self.leave_prev(id, *target, *start),
            Role::ResetWhen { condition, body }
            | Role::EveryWhen {
                condition, body, ..
            } => {
                self.condition(*condition);
                let of = self.body(body);
                self.no_function(of, id)
            }
            Role::Pulse { every, .. } => {
                // The `n` of an `every` is a literal that nobody else looks at (REWRITE-02), and begins where it stands.
                if self.tree.leaf(id).is_some() && i32::try_from(*every).is_err() {
                    let alone = self.line(id) & sources::ALONE;
                    self.report(MISFIT, self.tree.nodes()[id].line | alone);
                }
                BOOL
            }
            Role::Entered { .. } | Role::Fired(_) => BOOL,
            Role::Status { status, .. } => match status {
                Status::Ok | Status::Ready => BOOL,
                Status::Age => types::DURATION,
            },
            Role::Look {
                look,
                of,
                args,
                on,
                otherwise,
            } => {
                let read = medium::Read {
                    look: *look,
                    of: *of,
                    args,
                    on: *on,
                    otherwise: *otherwise,
                };
                self.look(id, &read)
            }
            Role::Silence => self.sound(id),
            // What it gives, the signature says.
            Role::Native(_) => ANY,
            Role::Reads(reading) => self.reads_a_timeline(id, reading),
            Role::ToWrite { is_a_picture, args } => self.file_to_write(id, *is_a_picture, args),
            Role::Osc(args) => self.osc_message(id, args),
            Role::Fn { params, body, .. } => self.leave_fn(params, body),
            Role::Call {
                defop, args, fits, ..
            } => match fits {
                true => self.call(id, *defop, args),
                false => self.call_that_misses(id, *defop, args),
            },
            Role::Bare { defop, .. } => {
                let of = self.bare(id, *defop);
                self.fields(id, of)
            }
            Role::BareBuilder => {
                self.report("E-AUFRUF-02", self.line(id)); // REC-16
                ANY
            }
            Role::BareOperator => self.bare_operator(id),
            Role::Miscalled { args, gives, .. } => {
                self.miscalled(id, args);
                self.of_a_miscalled(gives, args)
            }
            Role::Hole {
                of: Hole::Defop, ..
            } => self.unread(id),
            Role::Hole { args, .. } => self.at_a_hole(id, args),
            Role::Apart(_) if self.scoped.of_any_type.contains(&id) => ANY,
            Role::Apart(parts) => self.apart(id, parts),
            Role::Vector { of, parts } => self.vector(id, *of, parts),
            Role::Generic { of, args } => self.generic(id, *of, args),
            Role::List(items) => self.list_of(id, items),
            Role::Map(items) => self.map_of(id, items),
            Role::Stateful { of, args, .. } => self.stateful(id, *of, args),
            Role::Empty(of) => {
                let element = self.declared(of);
                self.types.list(element)
            }
            Role::Operation { of, args, options } => self.operation(id, *of, args, options),
            Role::Pool {
                of,
                capacity,
                init,
                side,
                ..
            } => self.pool(id, of.as_ref(), *capacity, *init, side.lies_there()),
            Role::ForEach { .. } => self.leave_each(id),
            Role::Sequence(_) => self.leave_sequence(id),
            Role::States { .. } => self.leave_states(id),
            Role::StateTime(_) => self.time_of_a_state(id),
            role @ (Role::Waits(_) | Role::Repeat { .. } | Role::Together(_)) => {
                self.step_elsewhere(&self.parts(id, role))
            }
            Role::Record { of, values, paired } => self.record(id, *of, values, *paired),
            Role::Case { of, case, parts } => self.case(id, *of, *case, parts),
            Role::With { record, .. } => self.with(id, *record),
            Role::Nothing | Role::Act => UNIT,
            Role::Send { value, goal } => self.send(*value, *goal),
            Role::Catch(caught) => self.catch(id, *caught),
            Role::Read(read) => self.read(*read),
            Role::Merge(args) => self.merge(id, args),
            Role::Content { of, .. } => self.of_a_stored(*of),
            Role::Save { of, value, .. } => self.save(*of, *value),
            Role::Moment(moment) => self.moment(id, *moment),
            Role::Constant(_) => self.fields(id, FLOAT),
            Role::Timed(timed) => self.timed(id, *timed),
            Role::Dated(dated) => self.dated(id, *dated),
            Role::FormatTime { args, .. } => self.format_time(id, args),
            Role::Make(maker) => self.make(id, *maker),
            Role::Text(of) => self.text(id, *of),
            Role::Format(parts) => self.format(id, parts),
            Role::Rel(k) => self.rel(*k),
            Role::Sides(sides) => self.size_of_sides(sides),
            Role::SizeOf(raster) => self.size_of(id, *raster),
            Role::Generate { size, delegate } => self.generate(id, *size, *delegate),
            Role::Fill { size, value } => self.fill(id, *size, *value),
            Role::Select(args) => self.select(id, *args),
            Role::Grain {
                picture,
                strength,
                scale,
            } => self.grain(*picture, *strength, *scale),
            Role::Layout(of) => self.layout(of),
            Role::Hud { picture, text } => self.hud(*picture, *text),
            Role::Camera(fields) => self.camera(fields),
            Role::Geometry { of, list } => self.geometry(id, *of, *list),
            Role::Fit {
                of,
                list,
                tolerance,
            } => self.fitted(id, *of, *list, *tolerance),
            Role::AnimAt { anim, time } => self.key_at(id, *anim, *time),
            Role::Draw(drawing) => self.drawing(id, drawing),
            Role::Texel {
                raster,
                place,
                filter,
                ..
            } => self.texel(id, *raster, *place, *filter),
            _ => ANY,
        }
    }

    /// A leaf that is no name.
    fn literal(&mut self, id: usize) -> Type {
        let text = self.tree.leaf(id).expect("a literal is a leaf");
        match leaf::kind(text) {
            Kind::Number if text.contains('.') => FLOAT,
            Kind::Number => {
                // An `Int`, unless a `Float` is expected (NUM-08).
                let of = self.types.number(self.line(id));
                self.literals.push((id, of));
                of
            }
            Kind::Bool => BOOL,
            Kind::String => STRING,
            Kind::Keyword => KEYWORD,
            Kind::TimeOfDay => types::TIME_OF_DAY,
            Kind::Date => types::DATE,
            _ => ANY,
        }
    }

    /// The line of a node; one that no other has for each in a declaration that is typed alone.
    fn line(&self, node: usize) -> u32 {
        let line = self.scoped.line(self.tree, node);
        match &self.alone {
            Some(alone) if alone.contains(&node) => line | sources::ALONE,
            _ => line,
        }
    }

    /// Whether a node lies in another one, or is it.
    fn lies_in(&self, node: usize, form: usize) -> bool {
        (form..self.scoped.ends[form]).contains(&node)
    }

    /// The type of an expression that the walk has seen.
    fn typ(&self, id: usize) -> Type {
        self.of[id].unwrap_or(ANY)
    }

    /// The type a signature or a definition names. It is not deep.
    fn declared(&mut self, declared: &Declared) -> Type {
        match declared {
            Declared::Int => INT,
            Declared::Float => FLOAT,
            Declared::Bool => BOOL,
            Declared::String => STRING,
            Declared::Keyword => KEYWORD,
            Declared::Unit => UNIT,
            Declared::ShowTime => types::SHOW_TIME,
            Declared::Duration => types::DURATION,
            Declared::Audio => types::AUDIO,
            Declared::Layout => types::LAYOUT,
            Declared::ToWrite { is_a_picture } => {
                let is_a_picture = *is_a_picture;
                self.types.atom(Name::ToWrite { is_a_picture })
            }
            Declared::OscMessage => self.types.atom(Name::OscMessage),
            Declared::Civil(of) => types::civil(*of),
            Declared::Id => types::ID,
            Declared::StrokeId => self.types.atom(Name::StrokeId),
            Declared::Untyped => ANY,
            Declared::Named(of) => self.types.atom(Name::Defined(*of)),
            Declared::Variable(of) => self.types.atom(Name::Rigid(*of)),
            Declared::Vector(of) => self.types.atom(Name::Vector(*of)),
            Declared::List(of) => {
                let element = self.declared(of);
                self.types.list(element)
            }
            Declared::Option(of) => {
                let held = self.declared(of);
                self.option(held)
            }
            Declared::Result(of) | Declared::Pair(of) | Declared::Map(of) => {
                let parts = [0, 1].map(|k| self.declared(&of[k]));
                let name = match declared {
                    Declared::Result(_) => Name::Result,
                    Declared::Pair(_) => Name::Pair,
                    _ => Name::Map,
                };
                self.types.made(name, &parts)
            }
            Declared::Events(of) => {
                let element = self.declared(of);
                self.types.made(Name::Events, &[element])
            }
            Declared::Raster(of, texel) => {
                let texel = self.declared(texel);
                self.types.raster(*of, texel)
            }
            Declared::Geometry(of, vertex) => {
                let vertex = self.declared(vertex);
                self.types.made(Name::Geometry(*of), &[vertex])
            }
            Declared::Camera => self.types.atom(Name::Camera),
            Declared::Function(parts) => {
                let params: Vec<Type> = parts.0.iter().map(|part| self.declared(part)).collect();
                let result = self.declared(&parts.1);
                self.types.function(&params, result)
            }
        }
    }

    /// A finding of the types: one for each code and line (TYPE-21).
    fn report(&mut self, code: &'static str, line: u32) {
        self.find_in((line, code), self.here);
    }

    /// The same, in this form.
    fn find_in(&mut self, at: (u32, &'static str), form: Option<usize>) {
        self.found.insert(at);
        self.found_in.entry(at).or_insert(form);
    }

    /// The program is not determined where it has no error.
    fn leave_open(&mut self, reason: &'static str) {
        self.placeless.get_or_insert(reason);
        self.open.get_or_insert(reason);
    }

    /// The same, because of this node.
    fn leave_open_at(&mut self, node: usize, reason: &'static str) {
        self.place.get_or_insert((reason, node));
        self.stops.push((reason, node));
        self.open.get_or_insert(reason);
    }

    /// A call whose arguments do not fit the parameters (DEFOP-34): which of them is one too many, or
    /// stands in the place of a missing one, no rule says, so nothing is expected of any (FIND-16).
    fn miscalled(&mut self, id: usize, args: &[usize]) {
        self.report("E-AUFRUF-01", self.line(id));
        self.unplaced.extend(args);
    }

    /// What a call gives whose arguments do not fit.
    fn of_a_miscalled(&mut self, given: &Given, args: &[usize]) -> Type {
        match given {
            Given::Generic(of) => self.of_a_wrong_generic(*of, args),
            Given::Bool => BOOL,
            Given::Unit => UNIT,
            Given::Camera => self.type_of_a_camera(),
            Given::Picture => self.type_of_a_picture(),
            Given::Layout => types::LAYOUT,
            Given::Hole => ANY,
            Given::Of(operation) => self.of_a_wrong_call(*operation),
            Given::State(of) => self.of_a_wrong_stateful(*of),
            Given::Pool {
                of, written, side, ..
            } => {
                let element = self.declared(of);
                if let Some(node) = *written {
                    self.soon(Later::FixedSize {
                        of: element,
                        node,
                        on_the_gpu: side.lies_there(),
                    });
                }
                self.types.made(Name::Pool, &[element])
            }
        }
    }

    /// A type is expected at the place of this expression, which has the type `got`. Is it another one,
    /// that is a finding with the code of the place (TYPE-24), in the line where what gives the value
    /// begins ([`Checker::origin`]). What the place fixes remembers it.
    fn expect(&mut self, want: Type, got: Type, node: usize, code: &'static str) -> bool {
        let having = self.having(want, got, node);
        self.expect_with(want, got, node, code, Some(&having), None)
    }

    /// The same of a part of the two types, such as their elements (TYPE-38).
    fn expect_a_part(&mut self, want: Type, got: Type, node: usize) -> bool {
        self.expect_with(want, got, node, MISFIT, None, None)
    }

    fn expect_with(
        &mut self,
        want: Type,
        got: Type,
        node: usize,
        code: &'static str,
        having: Option<&HashMap<u32, (usize, bool)>>,
        beside: Option<usize>,
    ) -> bool {
        self.codes[node] = code;
        let (mark, met) = (self.types.mark(), self.types.met());
        let given: HashSet<u32> = self.types.open(got).into_iter().collect();
        let wanted = self.types.open(want);
        let open = given.iter().copied().chain(wanted);
        let knew = open
            .filter(|&v| self.types.is_known(Type::Var(v)))
            .collect();
        if self.types.unify(want, got) {
            self.types.fixed_here(mark, &knew, |v| {
                let place = having.and_then(|having| having.get(&v));
                let (node, whole) = place.copied().unwrap_or((node, false));
                types::Place::new(code, node, given.contains(&v), whole).compared_with(beside)
            });
            if self.types.met() != met {
                self.sides.push(places::Side::new(node, code));
            }
            return true;
        }
        self.misplaced(want, got, node, code, having.is_some());
        self.give_up(&[want, got]);
        false
    }

    /// The open types in these two, each with the expression that has it, and whether it is the whole type of that
    /// expression: of a `fn` written out what is open in its result the last expression of its body has (TYPE-37).
    fn having(&mut self, want: Type, got: Type, node: usize) -> HashMap<u32, (usize, bool)> {
        let mut having = HashMap::new();
        let (mut want, mut got, mut node) = (want, got, node);
        loop {
            let both = [want, got];
            let texels = both.map(|of| self.types.open_texel(of));
            let of_them = both.into_iter().chain(texels.into_iter().flatten());
            let whole: Vec<u32> = of_them.filter_map(|of| self.types.root(of)).collect();
            for v in both
                .into_iter()
                .flat_map(|of| self.types.open(of))
                .collect::<Vec<_>>()
            {
                having.insert(v, (node, whole.contains(&v)));
            }
            if !both.iter().all(|&of| self.types.is_function(of)) || self.types.is_large() {
                return having;
            }
            let Some(last) = self.result_of_a_fn(node) else {
                return having;
            };
            let result = |of: Type| *self.types.args(of).last().expect("a function has a result");
            (want, got, node) = (result(want), result(got), last);
        }
    }

    /// Where this expression gives a `fn` that is written out, the last expression of its body.
    fn result_of_a_fn(&mut self, node: usize) -> Option<usize> {
        let (node, _) = self.origin(node, MISFIT);
        match &self.scoped.roles[node] {
            Role::Fn { body, .. } => body.last().copied(),
            _ => None,
        }
    }

    /// The finding that the type of this expression is not the one its place expects, or that the two are not as parts of
    /// these types; of a `fn` whose parameters fit, it is the finding of its result, at the last expression of its body
    /// (TYPE-37). Where it stands, and in which form.
    fn misplaced(
        &mut self,
        want: Type,
        got: Type,
        node: usize,
        code: &'static str,
        is_whole: bool,
    ) -> ((u32, &'static str), Option<usize>) {
        // That a case is of another type is a mistake of the pattern, which for an `is` stands where it does (LIB-56).
        if code == "E-MUSTER-02" {
            let (at, form) = ((self.line(node), code), self.tree.parent(node));
            self.find_in(at, form);
            return (at, form);
        }
        let (mut want, mut got) = (want, got);
        let (mut node, mut code) = self.origin(node, code);
        while is_whole
            && let Role::Fn { body, .. } = &self.scoped.roles[node]
            && self.types.is_function(want)
            && self.types.is_function(got)
            && self.have_the_same_parameters(want, got)
        {
            let result = |of: Type| *self.types.args(of).last().expect("a function has a result");
            (want, got) = (result(want), result(got));
            (node, code) = self.origin(*body.last().expect("a body has an expression"), code);
        }
        if is_whole {
            code = self.mismatch(want, got, code);
        }
        let (at, form) = ((self.line(node), code), self.tree.parent(node));
        self.find_in(at, form);
        (at, form)
    }

    fn have_the_same_parameters(&mut self, a: Type, b: Type) -> bool {
        let [a, b] = [a, b].map(|of| {
            let mut args = self.types.args(of).to_vec();
            *args.last_mut().expect("a function has a result") = ANY;
            self.types.made(Name::Function, &args)
        });
        self.types.fits(a, b)
    }

    /// The code of a type that does not fit: an element where a collection is expected (COLL-61), or a
    /// collection where an element is (COLL-03), but not where a function is (TYPE-38); a code of its own at the
    /// place comes first.
    fn mismatch(&self, want: Type, got: Type, code: &'static str) -> &'static str {
        if code != MISFIT {
            return code;
        }
        match (self.types.is_many(want), self.types.is_many(got)) {
            // STATE-33.
            (true, false) if self.types.name(want) == Some(Name::Events) => code,
            (true, false) => "E-TYP-07",
            (false, true) if !self.types.is_function(want) => "E-TYP-06",
            _ => code,
        }
    }

    /// The expression that gives the value of this one, and the code of its place: of a form with a body the
    /// last expression of the body (TYPE-28); of a parameter of a `fn` whose type came from outside, the
    /// argument or the name that brought it (TYPE-32).
    fn origin(&mut self, node: usize, code: &'static str) -> (usize, &'static str) {
        let (mut node, mut code) = (node, code);
        // No place is met twice on the way.
        let mut seen = HashSet::new();
        while seen.insert(node) {
            self.types.visited += 1;
            node = match &self.scoped.roles[node] {
                Role::Body { body, .. }
                | Role::ResetWhen { body, .. }
                | Role::EveryWhen { body, .. } => *body.last().expect("a body has an expression"),
                Role::Name(_) | Role::Other => match self.brought(node) {
                    Some(place) => {
                        code = place.code;
                        place.node
                    }
                    None => break,
                },
                _ => break,
            };
        }
        (node, code)
    }

    /// The line in which the expression begins that gives the value of this one ([`Checker::origin`]), and the
    /// code of its place.
    fn blamed(&mut self, node: usize, code: &'static str) -> (u32, &'static str) {
        // That a case is of another type is a mistake of the pattern, which for an `is` stands where it does (LIB-56).
        if code == "E-MUSTER-02" {
            return (self.line(node), code);
        }
        let (node, code) = self.origin(node, code);
        (self.line(node), code)
    }

    /// The place that gave this parameter of a `fn` its type from outside the `fn`: the argument of a
    /// call, or the name of the `fn` where a function is expected.
    fn brought(&self, node: usize) -> Option<types::Place> {
        let around = self.tree.parent(node).map(|call| &self.scoped.roles[call]);
        let used = match (&self.scoped.roles[node], around) {
            (&Role::Name(used), _) => used,
            // The head of a call that is a name.
            (_, Some(&Role::Apply(used))) if self.scoped.uses[used].node == node => used,
            _ => return None,
        };
        let binding = self.scoped.uses[used].binding;
        let form = self.scoped.bindings[binding].form();
        if self.tree.leaf(node)?.contains('.')
            || !matches!(self.scoped.roles[form], Role::Fn { .. })
        {
            return None;
        }
        let place = self.types.fixed_by(self.own[binding]?)?;
        (!self.lies_in(place.node, form)).then_some(place)
    }

    /// A type that something had before it was known turns out to be another: a finding of the place that
    /// fixed it, or at the node where no place did; of two functions each parameter and the result by
    /// itself. It gives the pairs of types that did fit, and the types of which nothing more is fixed
    /// after the finding.
    fn against(&mut self, own: Type, want: Type, node: usize) -> (Vec<(Type, Type)>, Vec<Type>) {
        let (mut held, mut dropped) = (Vec::new(), Vec::new());
        // Whether the two are a part of others, which may fit by itself.
        let mut todo = vec![(own, want, false)];
        while let Some((own, want, is_a_part)) = todo.pop() {
            self.types.visited += 1;
            if self.types.is_large() {
                break;
            }
            if is_a_part && self.types.unify(own, want) {
                held.push((own, want));
                continue;
            }
            let by = match is_a_part {
                true => self.types.fixed_by(want),
                false => self.types.fixed_by_or_like(want),
            };
            let (a, b) = (self.types.args(own), self.types.args(want));
            let functions = self.types.is_function(own) && self.types.is_function(want);
            if by.is_none() && functions && a.len() == b.len() {
                let parts = a.iter().zip(b).rev().map(|(&a, &b)| (a, b, true));
                todo.extend(parts);
                continue;
            }
            let is_handed = self.types.is_handed_to_a_number(want);
            let (code, mut place) = by.map_or((self.codes[node], node), |by| (by.code, by.node));
            let is_whole = by.is_none_or(|by| by.whole);
            let (now, before) = (self.types.now(own), self.types.now(want));
            let mut is_given = by.is_none_or(|by| by.given);
            // In a comparison the collection is wrong, not the element beside it (TYPE-27).
            if let Some(beside) = by.and_then(|by| by.beside)
                && !is_given
                && self.types.is_many(own)
                && !self.types.is_many(want)
            {
                (place, is_given) = (beside, true);
            }
            let (wanted, is) = match is_given {
                true => (before, now),
                false => (now, before),
            };
            let found = self.misplaced(wanted, is, place, code, is_whole);
            if is_handed {
                self.handed.insert(found);
            }
            // What the place with this finding fixed, nothing else fixes (TYPE-20).
            self.types.let_go(want);
            dropped.extend([before, now]);
        }
        (held, dropped)
    }

    /// The type of this expression is known now; `out` stood for it until now.
    fn becomes(&mut self, of: Type, out: Type, node: usize) {
        self.becomes_with(of, out, node, places::Side::of_a_use);
    }

    /// The same; `side` says where that is where one of the GPU met one of the CPU.
    fn becomes_with(
        &mut self,
        of: Type,
        out: Type,
        node: usize,
        side: fn(usize, Option<types::Place>) -> places::Side,
    ) {
        let (by, met) = (self.types.fixed_by(out), self.types.met());
        if !self.types.unify(of, out) {
            let (_, dropped) = self.against(of, out, node);
            self.give_up(&dropped);
        } else if self.types.met() != met {
            self.sides.push(side(node, by));
        }
    }

    /// After a finding, what is still open in these types nothing else fixes (TYPE-20). Of a list or events only what
    /// its elements are is open.
    fn give_up(&mut self, types: &[Type]) {
        for &of in types {
            for v in self.types.open(of) {
                if self.types.open_elements(Type::Var(v)).is_none() {
                    self.types.unify(Type::Var(v), ANY);
                }
            }
        }
    }

    /// A condition is a `Bool` (IF-04, RESET-01, EVERY-01); that it is no texture and no volume, and where it may
    /// be a value on the GPU, GPU-30 says.
    fn condition(&mut self, condition: usize) {
        let of = self.typ(condition);
        if !self.types.has_sides(of) {
            let of = self.types.texel_view(of);
            self.expect(BOOL, of, condition, MISFIT);
        }
    }

    /// A body: each expression before the last has the type `Unit` (LET-12); its type is that of the
    /// last.
    fn body(&mut self, body: &[usize]) -> Type {
        let Some((&last, before)) = body.split_last() else {
            return ANY;
        };
        for &k in before {
            self.expect(UNIT, self.typ(k), k, "E-TYP-08");
        }
        self.typ(last)
    }

    /// The type of a form that gives the value of one of these expressions, each with its type: they get it together
    /// (TYPE-04). Where they do not fit, only that is a finding, and the form fits every place (TYPE-25).
    fn together(&mut self, given: &[(Type, usize)]) -> Type {
        let (whole, mut fit) = (given[0].0, true);
        for &(got, node) in &given[1..] {
            fit &= self.expect(whole, got, node, MISFIT);
        }
        if fit { whole } else { ANY }
    }

    /// The type of what a pure operator of the library takes for a list: a list of these elements or events (COLL-74);
    /// where nothing else says which of the two, a list.
    pub(super) fn listed(&mut self, element: Type, node: usize) -> Type {
        let of = self.types.listed(self.line(node), element);
        self.at_end.push(Later::Listed(of, element));
        of
    }

    /// What `if`, `match` and the other forms that choose a value give is no function (FN-29): the check
    /// waits until the type is known.
    fn no_function(&mut self, got: Type, node: usize) -> Type {
        self.soon(Later::Chosen { got, node });
        got
    }

    /// The end of a round: the uses of each name meet (TYPE-02), the checks that wait run, literals that
    /// nothing fixes are an `Int` (NUM-08), and what is still open is `E-TYP-01`.
    fn settle(&mut self) {
        for k in 0..self.wanted.len() {
            if self.wanted[k].is_some() && self.own[k].is_none() {
                self.own(k, ANY);
            }
        }
        self.meet_all();
        self.run_waiting();
        self.fields_meet();
        // What waits for the end may bring more that does, as in `(count (count (count _)))`.
        while !self.at_end.is_empty() {
            for check in std::mem::take(&mut self.at_end) {
                self.run(check);
                self.run_waiting();
            }
        }
        self.note_what_is_open();
        // What a name stands for that is used in a hole or where nothing is checked, and what stands where nothing is
        // expected, an expression there may fix (FIND-04, FIND-13, TYPE-35).
        let own_of = |&k: &usize| self.own[k].unwrap_or(ANY);
        let under = self.scoped.under_unknown.iter().chain(&self.unseen);
        let unknown: Vec<Type> = under.map(own_of).collect();
        let beside = self.scoped.beside_holes.iter().map(own_of);
        let holes = unknown.iter().copied().chain(beside);
        let holes = holes.chain(self.holes.iter().copied()).collect();
        let around = self.beside(holes);
        let under = match self.listed {
            // There nothing is left to an expression that is still to come.
            Some(_) => Vec::new(),
            None => around.clone(),
        };
        let unplaced: Vec<Type> = self.unplaced.iter().filter_map(|&k| self.of[k]).collect();
        let around: Vec<Type> = around.into_iter().chain(unplaced.clone()).collect();
        let free: Vec<Type> = under.iter().copied().chain(unplaced.clone()).collect();
        let beside_a_hole = self.cells_beside(&under);
        self.never_fit(&under);
        let open = self.open_literals();
        self.whatever_there(&free);
        self.either_number(&free);
        self.floats_there(around);
        self.leaves_an_int |= self.a_check_made_a_float(&open);
        self.on_both_sides(&free);
        let numbers = self.literals.iter().map(|&(_, of)| self.types.root(of));
        let numbers: Vec<Option<u32>> = numbers.collect();
        let mixed = self.open_where_it_mixes();
        let open = self.open_without(unknown.into_iter().chain(unplaced).collect());
        self.give_up_with_calls(free);
        let is_any = |node: &usize| self.of[*node].is_some_and(|of| self.types.is_any(of));
        self.on_a_hole = open.into_iter().filter(|(node, _)| is_any(node)).collect();
        self.give_up_beside_any();
        self.raised_beside(0, &HashSet::new());
        let known: Vec<Type> = self.of.iter().chain(&self.own).copied().flatten().collect();
        self.errors_left_open(known, &HashSet::new());
        self.one_value();
        self.numbers_beside_signs();
        let literals = self.literals.clone();
        let of_literals: Vec<Type> = literals.iter().map(|&(_, of)| of).collect();
        self.are_ints(&of_literals, None);
        // The numbers whose type a hole leaves open.
        let mut open = HashSet::new();
        for (&(id, of), number) in literals.iter().zip(numbers) {
            match self.types.now(of) {
                INT if self.is_too_large(id) => {
                    self.report("E-TYP-09", self.line(id)); // NUM-19
                }
                ANY if !self.is_too_large(id) => _ = open.insert(number),
                _ => {}
            }
        }
        let is_a_number = |of: &u32| open.contains(&Some(*of));
        let mixed = mixed
            .into_iter()
            .filter(|(.., open)| open.iter().any(is_a_number));
        self.mixed_beside_a_hole = mixed.map(|(node, of, _)| (node, of)).collect();
        self.next.extend(beside_a_hole);
        self.settle_cells();
        let left = self.types.left_open();
        for id in 0..self.of.len() {
            // A name in a pattern is no expression: what is open there is so at its value or at a use. And what stands
            // last in a `let` or a `do` says itself what is open in it.
            let is_another = matches!(self.scoped.roles[id], Role::Caught | Role::Body { .. });
            if let (false, Some(of)) = (is_another, self.of[id]) {
                self.still_open(id, of, &left);
            }
        }
        if self.types.is_large() {
            self.unstated.get_or_insert(LARGE_TYPES);
        }
    }

    /// The cells of whose start value one of these types says more, each with what is known of its own (TYPE-35).
    fn cells_beside(&mut self, types: &[Type]) -> Vec<(usize, Type)> {
        let open = self.open_in(types);
        let mut known = Vec::new();
        for k in 0..self.cells.len() {
            let Cell { prev, own, .. } = self.cells[k];
            if self.types.open(own).iter().any(|v| open.contains(v)) {
                let own = self.types.closed(own);
                known.extend((!self.types.is_any(own)).then_some((prev, own)));
            }
        }
        known
    }

    /// What a `prev` beside a hole writes into its cell and does not fit there now, nothing in the hole makes fit
    /// (TYPE-35).
    fn never_fit(&mut self, types: &[Type]) {
        let open = self.open_in(types);
        for k in 0..self.cells.len() {
            let Cell {
                own,
                cell,
                written,
                target,
                ..
            } = self.cells[k];
            if self.types.open(own).iter().any(|v| open.contains(v)) {
                // First what is computed from the cell, then what is written into it.
                self.types.unify(own, cell);
                self.run_waiting();
                self.fits_cell(own, written, target);
            }
        }
    }

    /// What is still open in a call of the library that waits, where another type of the call is any by now: a finding or
    /// what only the library knows took the type that would fix it (TYPE-20, FIND-04). A number stays one.
    fn give_up_beside_any(&mut self) {
        let mut open = Vec::new();
        for (call, out, is_own) in &self.computed {
            let types = call.args.iter().map(|&(of, _)| of).chain([*out]);
            if !is_own && types.clone().any(|of| self.types.is_any(of)) {
                open.extend(types.filter(|&of| self.types.is_plain(of)));
            }
        }
        self.give_up(&open);
    }

    /// The cells whose start value names something from outside.
    fn settle_cells(&mut self) {
        let mut cells = std::mem::take(&mut self.cells);
        for of in &cells {
            // One in which something is open or any does not count: a finding of this round may have left it so.
            if self.types.has_function(of.own) || !self.types.has_hole(of.own) {
                let own = self.types.closed(of.own);
                self.next.insert(of.prev, own);
            }
        }
        for of in &mut cells {
            // The start value has no whole type, and the finding stands where it is open.
            if self.types.has_open(of.own) {
                if !self.types.fits(of.own, of.written) {
                    self.fits_cell(of.own, of.written, of.target);
                }
                let left = self.types.left_open();
                self.still_open(of.start, of.own, &left);
            }
            self.give_up(&[of.cell]);
        }
        self.cells = cells;
    }

    /// Where nothing else fixes what stands for a number, it is an `Int` (NUM-08), and the checks that
    /// waited for it run.
    fn are_ints(&mut self, types: &[Type], place: Option<usize>) {
        for &of in types {
            self.types.shorten(of);
            if self.types.is_open(of) && self.types.is_number(of) {
                self.types.unify(of, INT);
            }
        }
        self.run_waiting_in(place);
    }

    /// `E-TYP-01` for what nothing has fixed in the type at this place, unless it lies in a `fn` that
    /// nobody uses (FN-08).
    fn still_open(&mut self, node: usize, of: Type, left: &HashMap<u32, (Left, u32)>) {
        self.types.shorten(of);
        if self.types.has_open(of) && !self.is_unused(node) {
            self.left_in(of, left, false);
        }
    }

    /// `E-TYP-01` for what is open in this type (TYPE-29): at the first empty value of the type that is
    /// open, else at the first call, else at the first parameter. What only waits for another type is no
    /// finding of its own, nor what has another finding at a name, unless it is `whole`, the type of a start value.
    fn left_in(&mut self, of: Type, left: &HashMap<u32, (Left, u32)>, whole: bool) {
        for v in self.types.open(of) {
            match left.get(&v) {
                Some(&(Left::Waits, _)) if !whole => {}
                _ if !whole && self.types.is_of_any_name(v) => {}
                Some(&(what, line)) if what != Left::Waits => self.report("E-TYP-01", line),
                _ => self.report("E-TYP-01", self.types.line(v)),
            }
        }
    }

    /// Whether the node lies in a `fn` that nobody uses.
    fn is_unused(&self, node: usize) -> bool {
        let mut named = self.scoped.functions.iter();
        let mut others = self.scoped.functions_of_nobody.iter();
        named.any(|&(form, owner)| self.lies_in(node, form) && self.wanted[owner].is_none())
            || others.any(|&form| self.lies_in(node, form))
    }

    /// The uses of the names meet, first those of each whose own type is known: it says what they are; then those of a
    /// `defop` with options that the model does not read, for those say nothing. Those of a name in a start value have
    /// met there.
    fn meet_all(&mut self) {
        self.unmet = Unmet::default();
        for k in 0..self.names.len() {
            if !self.met[self.names[k]] {
                self.unmet.open.insert(k);
                self.unmet.changed.push(k);
            }
        }
        while !self.types.is_large() {
            for k in std::mem::take(&mut self.unmet.changed) {
                let own = self.own[self.names[k]].expect("it has a type of its own");
                self.types.shorten(own);
                match self.types.first_open(own) {
                    _ if !self.unmet.open.contains(&k) => {}
                    Some(v) => self.unmet.by.entry(v).or_default().push(k),
                    None => {
                        self.unmet.open.remove(&k);
                        self.unmet.known.insert(k);
                    }
                }
            }
            let next = self.unmet.known.pop_first();
            if next.is_none()
                && let Some((_, uses)) = self.unread.pop_front()
            {
                self.give_up(&uses);
                self.run_waiting();
                continue;
            }
            let Some(next) = next.or_else(|| self.unmet.open.pop_first()) else {
                break;
            };
            self.meet(self.names[next]);
            self.run_waiting();
        }
    }

    /// The uses of one name meet its own type (TYPE-02), in the order of the text. A use that fits that
    /// type alone but not together with an earlier one is `E-TYP-10` (TYPE-03, TYPE-22, FN-10); one that
    /// does not fit because the type of the name has become another is a finding of the place that fixed
    /// it. A use that makes something wrong at its own place or in the expression of the name fixes nothing after that
    /// finding (TYPE-20); one that makes something wrong elsewhere, such as at a later use, holds (TYPE-22). A use at a
    /// hole fixes nothing (TYPE-06). Where a value on the GPU and one of the CPU meet, the GPU
    /// bodies say whether that is one (GPU-79). Whether each joins the others is what it gives.
    fn meet(&mut self, binding: usize) -> bool {
        let mut uses = self.wanted[binding].clone().unwrap_or_default();
        uses.sort_by_key(|&(_, node)| node);
        let own = self.own[binding].expect("it has a type of its own");
        self.uses_meet(own, uses, self.value_of(binding), false)
    }

    /// The same for a name, or for a field that has one type at each use, with this type of its own. What gives it its value
    /// stands at `value`.
    fn uses_meet(
        &mut self,
        own: Type,
        uses: Vec<(Type, usize)>,
        value: Option<usize>,
        is_a_field: bool,
    ) -> bool {
        let here = self.here;
        let mut meeting = Meeting {
            value,
            is_a_field,
            own,
            start: self.types.mark(),
            is_one_of_many: uses.len() > 1,
            held: Vec::new(),
            dropped: Vec::new(),
            is_spoiled: false,
            all_join: true,
            before: FoundIn::new(),
        };
        let is_there = |&(_, node): &(Type, usize)| {
            self.scoped.may_be_in_a_gpu_body(node)
                || self.has_a_gpu && self.scoped.unsure_loops_around(node).next().is_some()
        };
        let may_be_either = uses.iter().any(is_there) && self.types.has_open(own);
        let meet_at_once = meeting.is_one_of_many && !may_be_either;
        // Where nothing is wrong, all of them meet at once.
        if !(meet_at_once && self.all_meet(&mut meeting, &uses)) {
            if meeting.is_one_of_many {
                // What is wrong without this name is no fault of a use.
                meeting.before = self.findings_now();
            }
            let mut uses = uses.as_slice();
            while let Some((&(want, node), others)) = uses.split_first() {
                self.here = Some(node);
                self.meet_one(&mut meeting, want, node);
                uses = match meet_at_once {
                    true => &others[self.meet_those_that_fit(&mut meeting, others)..],
                    false => others,
                };
            }
        }
        self.here = here;
        for (a, b) in meeting.held {
            self.types.unify(a, b);
        }
        if meeting.is_spoiled {
            // What the other uses leave open in it, the one with the finding might have fixed. Whether it is a raster or
            // one value, its texels say.
            for v in self.types.open(own) {
                if self.types.open_texel(Type::Var(v)).is_none() {
                    self.types.unify(Type::Var(v), ANY);
                }
            }
            self.spoiled.push(own);
        }
        meeting.all_join
    }

    /// All uses of a name meet its type, if each of them fits and nothing is wrong with what they fix: then the checks
    /// that waited for them have run. Where one of them has a hole, they are only tried: what it leaves open is open
    /// before those checks run.
    fn all_meet(&mut self, meeting: &mut Meeting, uses: &[(Type, usize)]) -> bool {
        let trial = self.try_out();
        let all_fit = self.fit(meeting.own, uses);
        let mut types = uses.iter().map(|&(want, _)| want).chain([meeting.own]);
        let has_a_hole = types.any(|of| self.types.has_any(of));
        let met = self.types.met();
        if all_fit {
            self.run_waiting();
        }
        // Where one value lies on the GPU and one on the CPU, the first one says the type, and after fewer uses that may be the
        // other one.
        let meets = self.types.met() != met;
        if !all_fit || meets || !self.found.is_empty() || self.types.is_large() {
            self.go_back(trial);
            return false;
        }
        if has_a_hole {
            self.go_back(trial);
            self.fit(meeting.own, uses);
        } else {
            self.keep(trial);
        }
        meeting.hold(uses);
        true
    }

    /// Whether these uses fit the type of a name one after the other, which they then have met.
    fn fit(&mut self, own: Type, uses: &[(Type, usize)]) -> bool {
        uses.iter().all(|&(want, _)| {
            let met = self.types.met();
            self.types.unify_without_holes(own, want) && self.types.met() == met
        })
    }

    /// The next uses of a name meet its type, as many as fit without that more is wrong than before: how many that are.
    /// What is wrong after some of them is so after all of them, as long as no value on the GPU meets one on the CPU, and so
    /// are found those that fit by trying a few numbers and not each.
    fn meet_those_that_fit(&mut self, meeting: &mut Meeting, uses: &[(Type, usize)]) -> usize {
        let (mut fit, mut too_many) = (0, uses.len() + 1);
        while fit + 1 < too_many {
            let tried = match too_many > uses.len() {
                true => (2 * fit).clamp(1, uses.len()),
                false => fit.midpoint(too_many),
            };
            let trial = self.try_out();
            let mut all_fit = self.fit(meeting.own, &uses[..tried]);
            if all_fit {
                let met = self.types.met();
                self.run_waiting();
                all_fit = tried == 1 || self.types.met() == met;
            }
            let now = self.go_back(trial);
            if all_fit && now.keys().all(|at| meeting.before.contains_key(at)) {
                (fit, meeting.before) = (tried, now);
            } else {
                too_many = tried;
            }
        }
        let uses = &uses[..fit];
        self.fit(meeting.own, uses);
        meeting.hold(uses);
        fit
    }

    /// Whether the node stands in a body that computes on the GPU, or may, as far as that is known by now.
    fn may_be_in_a_gpu_body(&mut self, node: usize) -> bool {
        let scoped = self.scoped;
        let is_shown = scoped.may_be_in_a_gpu_body(node);
        if is_shown || !self.has_a_gpu {
            return is_shown;
        }
        for pool in scoped.unsure_loops_around(node) {
            if self.is_known_to_loop_there(pool) {
                return true;
            }
            self.unknown_loops.insert(pool);
        }
        false
    }

    /// Whether a loop over this computes on the GPU, as far as that is known by now (GPU-05).
    fn is_known_to_loop_there(&mut self, pool: usize) -> bool {
        match &self.loops_there {
            Some(known) => known.contains(&pool),
            None => self.has_the_type_of_a_pool_there(pool),
        }
    }

    /// Whether the type of this says by now that it is a pool, and what makes it, or all pools of the program, that it lies
    /// on the GPU (GPU-03).
    fn has_the_type_of_a_pool_there(&mut self, pool: usize) -> bool {
        self.types.name(self.typ(pool)) == Some(Name::Pool)
            && self.kind_of_the_pool(pool) == Some(Kinds::GPU_POOL)
    }

    /// Whether it is open that this is a pool on the GPU: a hole leaves open its type or its side, or the program makes pools
    /// on both, and nobody knows which one this is.
    fn may_be_a_pool_there(&mut self, pool: usize) -> bool {
        match self.types.now(self.typ(pool)) {
            Type::Var(_) | ANY => true,
            of if self.types.name(of) == Some(Name::Pool) => match self.kind_of_the_pool(pool) {
                Some(kind) => kind.lies_there().is_none(),
                None => self.makes_a_pool(),
            },
            of => self.is_a_list_by_default(of),
        }
    }

    /// Whether this is a list only because nobody knows what a `for-each` goes over: it may as well be a pool.
    fn is_a_list_by_default(&self, of: Type) -> bool {
        let of = self.types.now(of);
        self.lists_by_default
            .iter()
            .any(|&list| self.types.now(list) == of)
    }

    /// Now that all types are known: whether a name has met a use in the body of a loop before it was known that this
    /// computes on the GPU, and whether there are loops of which nobody knows it. Then the program is looked at once more
    /// with what is known now ([`Checker::other_look`]).
    fn look_for_missed_loops(&mut self) {
        let scoped = self.scoped;
        if !self.has_a_gpu {
            return;
        }
        let unknown = std::mem::take(&mut self.unknown_loops);
        if let Some(known) = &self.loops_there {
            // Now that more is known, there may be still more.
            let known = Rc::clone(known);
            let mut others = unknown.iter().filter(|&pool| !known.contains(pool));
            if others.any(|&pool| self.has_the_type_of_a_pool_there(pool)) {
                self.leave_open(FAULT);
            }
            return;
        }
        let (mut there, mut maybe) = (HashSet::new(), HashSet::new());
        let mut is_missed = false;
        for &(pool, _) in &scoped.unsure_loops {
            let has_no_type = scoped.missed_pools.contains(&pool);
            if has_no_type || self.is_known_to_loop_there(pool) {
                there.insert(pool);
                is_missed |= has_no_type || unknown.contains(&pool);
            } else if self.may_be_a_pool_there(pool) {
                maybe.insert(pool);
            }
        }
        if !maybe.is_empty() {
            maybe.extend(&there);
            self.felt.insert(Fault::TakesForTheCpu, Rc::new(maybe));
        }
        if is_missed {
            self.felt.insert(Fault::MissesALoop, Rc::new(there));
        }
    }

    /// The other look at a program at which this fault of the model has made itself felt, with what the first look has found
    /// of its loops.
    fn other_look(
        tree: &'t Tree<'a>,
        scoped: &'t Scoped,
        fault: Fault,
        loops: Loops,
    ) -> Checker<'t, 'a> {
        let knows_loops = matches!(fault, Fault::MissesALoop | Fault::TakesForTheCpu);
        Checker {
            fault: Some(fault),
            loops_there: knows_loops.then_some(loops),
            ..Checker::new(tree, scoped, None, Types::new(), HashMap::new())
        }
    }

    /// One use of a name meets its type.
    fn meet_one(&mut self, meeting: &mut Meeting, want: Type, node: usize) {
        let own = meeting.own;
        let may_be_either = self.may_be_in_a_gpu_body(node) && self.types.has_open(own);
        let want = match may_be_either {
            true => self.on_either_side(want, node),
            false => want,
        };
        let (mark, met) = (self.types.mark(), self.types.met());
        let joins = self.types.unify_without_holes(own, want);
        let meets = self.types.met() != met;
        if joins && meeting.is_one_of_many {
            let now = self.findings_now();
            let more = now
                .iter()
                .filter(|(at, _)| !meeting.before.contains_key(at));
            let more: Vec<_> = more.map(|(&at, &form)| (at, form)).collect();
            let value = meeting.value;
            let is_its_own = |&(_, form): &(_, Option<usize>)| {
                form.is_some_and(|form| {
                    self.lies_in(node, form) || value.is_some_and(|value| self.lies_in(form, value))
                })
            };
            if more.iter().any(is_its_own) {
                // Where the use stands, not also where the name does.
                let is_there = |&&(_, form): &&(_, Option<usize>)| {
                    form.is_some_and(|form| self.lies_in(node, form))
                };
                let there: Vec<_> = more.iter().filter(is_there).copied().collect();
                for (at, form) in if there.is_empty() { more } else { there } {
                    self.find_in(at, form);
                }
                self.types.undo(mark);
                meeting.dropped.push(want);
                meeting.is_spoiled = true;
                meeting.all_join = false;
                self.give_up(&[want]);
                return;
            }
            meeting.before = now;
        }
        if joins {
            meeting.held.push((own, want));
            if !meets {
                return;
            }
        }
        meeting.all_join &= joins;
        let by = self.types.fixed_by(want);
        self.types.undo(meeting.start);
        let met = self.types.met();
        let alone = self.types.unify(own, want);
        let meets = self.types.met() != met;
        self.types.undo(meeting.start);
        for &(a, b) in &meeting.held {
            self.types.unify_without_holes(a, b);
        }
        if joins && meets {
            self.sides.push(places::Side::of_a_use(node, by));
        } else if joins {
            self.sides.push(places::Side::new(node, "E-TYP-10"));
        } else if alone {
            match meeting.is_a_field {
                true => _ = self.against(own, want, node),
                false => self.report("E-TYP-10", self.line(node)),
            }
            meeting.dropped.push(want);
            self.spoiled.push(own); // What is left open at the end, too.
        } else {
            let (more, gone) = self.against(own, want, node);
            meeting.held.extend(more);
            meeting.dropped.extend(gone);
        }
        self.give_up(&meeting.dropped);
    }

    /// The expression that gives a name its value.
    fn value_of(&self, binding: usize) -> Option<usize> {
        let of = &self.scoped.bindings[binding];
        match &self.scoped.roles[of.form()] {
            Role::Body { .. } => Some(of.expression),
            Role::ForEach { pairs, .. } => {
                let mut pairs = pairs.iter();
                let pair = pairs.find(|&&(name, _)| name == of.name);
                pair.map(|&(_, collection)| collection)
            }
            _ => None,
        }
    }

    /// Every finding, one for each code and line where the rules say so (TYPE-21, FIND-06), in the order
    /// of the text.
    fn findings(&self) -> Vec<Finding> {
        let mut once = HashSet::new();
        let found = self
            .found
            .iter()
            .chain(&self.there)
            .map(|&(line, code)| Finding {
                code: code.to_string(),
                line,
            });
        let mut findings: Vec<Finding> =
            self.scoped.findings.iter().cloned().chain(found).collect();
        findings.retain(|of| !is_one_for_a_line(&of.code) || once.insert(of.clone()));
        findings.sort_by(|a, b| (a.line, &a.code).cmp(&(b.line, &b.code)));
        findings
    }
}

/// The code of a type that does not fit where no other rule names one (TYPE-04).
const MISFIT: &str = "E-TYP-09";

/// Whether a finding with this code comes once for a line, whatever stands in it (TYPE-21, FIND-06).
fn is_one_for_a_line(code: &str) -> bool {
    ["E-TYP-", "E-AUFRUF-", "E-FUNKTION-"]
        .iter()
        .any(|part| code.starts_with(part))
        || [
            "E-MUSTER-02",
            "E-MUSTER-03",
            "E-SAMMLUNG-07",
            "E-SPEICHER-01",
            "E-ZEICHNEN-01",
            "E-ANIMATION-01",
            "W-HINWEIS-13",
            "W-HINWEIS-14",
        ]
        .contains(&code)
}
