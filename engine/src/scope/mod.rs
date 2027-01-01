//! The expressions of a program: what each node is, which binding each name means, where its
//! state is, and the findings that need no types. This file holds what the parts of the language
//! share and the walk over the program; each part has a file of its own:
//!
//! - [`names`]: names, `let` and `do` (`30-names`);
//! - [`branch`]: `if` (`35-if`);
//! - [`state`]: `prev` (`40-state`);
//! - [`renew`]: `reset-when`, `every-when`, `every`, `pulse-every` and `(entered?)`
//!   (`42-reset-when`, `44-every-when`, `46-entered`);
//! - [`function`]: `fn` (`50-fn`);
//! - [`definitions`]: what the names of the definitions mean, and the findings on them (`52-defop`,
//!   `56-records`, `59-interfaces`);
//! - [`defop`]: the signature of a `defop`, its body and its calls (`52-defop`);
//! - [`each`]: `for-each` (`48-for-each`);
//! - [`collections`]: lists, pools and the operations over collections (`64-collections`);
//! - [`generic`]: `Some`, `None`, `or-else` and the functions over lists (`73-library`);
//! - [`raster`]: `rel`, `vox`, `size-of`, `generate` and what reads a raster (`67-rasters`);
//! - [`texel`]: what a raster and a pool hold (`67-rasters`, `64-collections`);
//! - [`library`]: the calls of the library with named arguments, `pi` and `tau` (`78-math`);
//! - [`gpu`]: which bodies are written to compute on the GPU (`66-gpu`);
//! - [`interface`]: interfaces, their instances and `derive` (`59-interfaces`);
//! - [`record`]: records and enums, what builds a value of one, and `with` (`56-records`);
//! - [`matching`]: `match`, its patterns (`58-match`) and `xfade` (`63-transitions`);
//! - [`modules`]: `module`, `use` and the names a module does not see (`70-modules`);
//! - [`purity`]: where state arises over the calls (`53-purity`);
//! - [`effect`]: `send`, `emit`, `output`, `(nothing)` and `when` (`62-effects`);
//! - [`island`]: `defisland` (`60-islands`);
//! - [`port`]: `port`, and what goes in and out of an island (`61-ports`);
//! - [`events`]: where a value is events (`61-ports`);
//! - [`source`]: Controls and triggers, `control` and `fired?` (`72-sources`);
//! - [`desk`]: `Presets`, `Cues` and `Bindings` (`99-cues`);
//! - [`device`]: devices, the outputs for a picture, `ok?`, `ready?` and `age` (`86-devices`);
//! - [`stored`]: `Stored`, `stored` and `Save` (`65-stored`);
//! - [`stateful`]: the operators with state of the library, such as `rising` (`83-state-operators`);
//! - [`states`]: `states` and `state-time` (`94-states`);
//! - [`time`]: `now`, `tick-dt`, `tick-rate`, `wall-clock` and the functions over times (`74-time`);
//! - [`identity`]: `random`, `new-id`, `id-of`, `hash` and `hash-float` (`75-identity`);
//! - [`text`]: the functions over text, and the pattern of a `format` (`82-text`);
//! - [`unknown`]: forms that are not written as they must be, and what nobody knows (ADR-0109, ADR-0010);
//! - [`eager`]: which bindings a tick computes though nobody reads them (`INCR-01`, `INCR-27`).
//!
//! The walk is in reading order and keeps its own stack, so that no program, however deep, makes
//! it recurse (ADR-0053 sentence 5). Under a form that nobody knows or that the engine lacks, it reads
//! nothing, and goes on beside it (FIND-01, FIND-02).
//!
//! Where no rule says what the checker reports, it names a reason to stop instead (ADR-0054
//! sentence 5, `AGENTS.md` rule 26). The file of a part says what its reasons are.

mod branch;
mod collections;
mod cond;
mod definitions;
mod defop;
mod desk;
mod device;
mod draw;
mod each;
mod eager;
mod effect;
mod events;
mod failure;
mod file;
mod function;
mod gathering;
mod generic;
mod gpu;
pub(crate) mod identity;
mod interface;
mod island;
mod lettering;
mod library;
pub(crate) mod matching;
mod messages;
mod modules;
mod names;
mod native;
mod port;
mod purity;
mod raster;
pub(crate) mod rates;
mod record;
mod renew;
mod score;
mod sequence;
mod sign;
mod small;
mod source;
mod state;
mod stateful;
pub(crate) mod states;
mod stay;
mod stored;
mod texel;
mod text;
mod time;
mod timeline;
mod unknown;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::sync::OnceLock;

use crate::bare::Numbers;
use crate::civil::{self, Dated, Language, ZoneReads};
use crate::collection::{Operation, PoolKind};
use crate::compute::OfAll;
use crate::effect::Goal;
use crate::healed::Named;
use crate::identity::Maker;
use crate::leaf::{self, Kind};
use crate::library::{Generic, Input, Noise, OverScores, Vector, case_of_an_input};
use crate::medium::Look;
use crate::module::{self, Modules};
use crate::native::{CODE, DEFNATIVE, Native};
use crate::op::Op;
use crate::part;
use crate::port::Outside;
use crate::read::{Bracket, Clips, Item, Tree};
use crate::reading::{Edge, Filter};
use crate::stateful::Stateful;
use crate::text::{Part, Text};
use crate::time::{Moment, Timed};
use crate::typeface::Faces;
use crate::{Finding, Size};
use definitions::{Definitions, Meaning};
use effect::Effects;
use purity::Site;
use record::Builder;

pub(crate) use collections::{Kinds, kinds, sides_besides, sides_of_pools};
pub(crate) use cond::Cases;
pub(crate) use defop::{Declared, Defop};
pub(crate) use device::{SOUND_TYPES, Status, is_an_output};
pub(crate) use draw::{Drawing, Draws, FIELDS_OF_A_CAMERA, Geometry, Says};
pub(crate) use effect::top_of;
pub(crate) use events::{Elsewhere, Shown};
pub(crate) use gpu::{GpuBody, makes_a_collection, most};
pub(crate) use interface::{Common, Interface, Variable};
pub(crate) use lettering::{Lettering, Sets};
pub(crate) use names::circles;
pub(crate) use purity::MANY_FINDINGS;
pub(crate) use raster::{OUTPUT_SIZE, SIGNATURES as RASTER_SIGNATURES};
pub(crate) use record::{Defined, Parts, Spelling};
pub(crate) use score::ScoreCall;
pub(crate) use sequence::{Limited, Sequences, Waiting, What};
pub(crate) use small::{OfTypes, Small};
pub(crate) use source::declared_name;
pub(crate) use states::{Line, Timing};
pub(crate) use stay::{Stay, Stays, stays};
pub(crate) use texel::{Dimensions, Holder};
pub(crate) use timeline::{Reader, TimelineRead};

/// The keywords that a form with this head knows, where the checker has a list of them.
pub(crate) fn keywords(head: &str) -> Vec<&'static str> {
    match head {
        "defisland" => island::WORDS.iter().map(|of| of.0).collect(),
        "Control" => source::WORDS.to_vec(),
        "Stored" => stored::WORDS.to_vec(),
        "pool" => collections::OF_A_POOL.to_vec(),
        _ => Operation::of(head).map_or(Vec::new(), |of| of.options().to_vec()),
    }
}

/// The names of the nineteen core forms, which no program binds (LET-10, STEP-01, STATES-01).
pub(crate) const CORE_FORMS: [&str; 19] = [
    "module",
    "use",
    "defop",
    "defrecord",
    "defenum",
    "definterface",
    "instance",
    "defisland",
    "fn",
    "let",
    "if",
    "match",
    "for-each",
    "prev",
    "reset-when",
    "every-when",
    "catch",
    "sequence",
    "states",
];

/// The forms that stand on the top level alone (DEFOP-06, MOD-25), beside the declarations, whose
/// names begin with a capital letter.
pub(crate) const TOP_LEVEL_FORMS: [&str; 9] = [
    "module",
    "use",
    "defop",
    "defrecord",
    "defenum",
    "definterface",
    "instance",
    "defisland",
    "derive",
];

/// The core forms, the heads of rewrites (kern 1.1 and 1.2, LET-11) and the steps of a `sequence`: no
/// stage of a chain (DEFOP-32), but for `for-each` (DEFOP-31).
pub(crate) const KERN_FORMS: [&str; 32] = [
    "module",
    "use",
    "defop",
    "defrecord",
    "defenum",
    "definterface",
    "instance",
    "defisland",
    "fn",
    "let",
    "if",
    "match",
    "prev",
    "reset-when",
    "every-when",
    "catch",
    "sequence",
    "states",
    "frame",
    "try",
    "when",
    "hold-when",
    "every",
    "xfade",
    "derive",
    "|>",
    "cond",
    "wait",
    "wait-for",
    "stay",
    "repeat",
    "together",
];

/// What is like a hole, as far as something is known of it all the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hole {
    Anything,
    /// The name of a record, or a call of one: no function runs in it (INCR-20).
    Builder,
    /// The same of a case, where no record and no operator has its name.
    Case,
    /// The name of a `defop` with `:gpu` before its body (box `options`): nothing says what type it has, but each
    /// use of it is one of some type.
    Defop,
    /// The name of a method that an interface declares, or a call of one, where another definition has the name, too.
    Method,
}

/// What a node is for the checker and the tick.
#[derive(Clone, Debug, Default)]
pub(crate) enum Role {
    /// No expression of its own: a name a `let` binds, the vector of its bindings, the head of
    /// a call of an operator.
    #[default]
    Other,
    /// A leaf that is no name.
    Literal,
    /// A `fn` (FN-01): the leaves of its parameters, its body, and the context it stands in,
    /// where it reads (FN-04): the branch and the `every-when` as for [`Role::Entered`].
    Fn {
        params: Vec<usize>,
        body: Vec<usize>,
        branch: Option<usize>,
        reader: Option<usize>,
    },
    /// The leaf of a parameter of a `fn`, the expression of its binding.
    Arg,
    /// The bare name of a `defop`, a function value (FN-16), and the context it stands in.
    Bare {
        defop: usize,
        branch: Option<usize>,
        reader: Option<usize>,
    },
    /// The bare name of a record or of a case, which stands for no function (REC-16).
    BareBuilder,
    /// The bare name of an operator of the library, as long as the `fn` that calls it does not stand there
    /// ([`Tree::with_names_called`]); then only that of one whose uses want different numbers of arguments (LIB-63).
    BareOperator,
    /// A name, or a field path that begins with one (LET-07): this use.
    Name(usize),
    /// A call of an operator over the other children.
    Operator(Op),
    /// A call of the value of a name (20-expressions): the use at its head.
    Apply(usize),
    /// A body: a `let` or a `do` (LET-05, LET-14). The expressions of the bindings, then those of
    /// the body.
    Body { bound: Vec<usize>, body: Vec<usize> },
    /// An `if` with its condition and two branches (IF-01).
    If {
        condition: usize,
        then: usize,
        otherwise: usize,
    },
    /// A `prev` (PREV-01): what it looks back at, and its start value; without one it is an
    /// error (`E-ZUSTAND-02`). A `readback` is state like a `prev` over an expression without a name
    /// (GPU-54), and has a `delay`: how many ticks it looks back (GPU-55, GPU-57), 0 where the text
    /// gives no such number (GPU-56).
    Prev {
        target: Target,
        start: Option<usize>,
        delay: Option<usize>,
    },
    /// A `reset-when` with its condition and its body (RESET-01).
    ResetWhen { condition: usize, body: Vec<usize> },
    /// An `every-when` with its condition and its body (EVERY-01), and the branch of an `if` it
    /// stands in, if it stands in one. An `every` is one whose condition is the `pulse-every`
    /// at the place of its `n` (REWRITE-02).
    EveryWhen {
        condition: usize,
        body: Vec<usize>,
        branch: Option<usize>,
    },
    /// A `pulse-every` that counts to `every` (EVERY-14): the call, or the `n` of an `every`. It is true where
    /// `first` activations and any number of whole rounds lie before (EVERY-23).
    Pulse { every: usize, first: usize },
    /// `(entered?)`: the branch of an `if` that is its context, none on the top level
    /// (ENTER-02, ENTER-03), and the innermost `every-when` in whose body it stands inside that
    /// context (ENTER-08).
    Entered {
        branch: Option<usize>,
        reader: Option<usize>,
    },
    /// A call of an operator with state of the library (STATE-01), its arguments as [`Stateful::args`] gives them, and
    /// the context it stands in, as for [`Role::Entered`].
    Stateful {
        of: Stateful,
        args: Vec<usize>,
        branch: Option<usize>,
        reader: Option<usize>,
    },
    /// A call of a built-in form with arguments it does not take (DEFOP-34), and what it gives all the
    /// same. That of a form with a cell of its own counts (EVERY-14, STATE-02).
    Miscalled {
        args: Vec<usize>,
        gives: Given,
        counts: bool,
    },
    /// A form that is not written as it must be, or that nobody knows: like a hole (FIND-03, FIND-12). The
    /// checker looks at these parts of it (FIND-09, FIND-10).
    Apart(Vec<usize>),
    /// A name that is like a hole, or a call of one, or `_`: the checker looks at these arguments.
    Hole { args: Vec<usize>, of: Hole },
    /// `(nothing)`, also the one that `when` stands for (EFFECT-03, EFFECT-18).
    Nothing,
    /// A `send` (PORT-13) or an `output` (DEVICE-62) with its value.
    Send { value: usize, goal: Goal },
    /// Another call of the type `Unit` (EFFECT-19) that the engine does not compute.
    Act,
    /// A reader of a port (PORT-13): this one of [`Outside::reads`]; for an input the leaf of its
    /// name, the expression of its binding.
    Read(usize),
    /// A declaration on the top level that the engine reads: for a Control this one of
    /// [`Sources::controls`](crate::source::Sources).
    Source(Option<usize>),
    /// A `Stored` on the top level.
    Stored,
    /// `(stored x)` (STORE-01): the leaf of the name, and which one of [`Outside::stored`] has it.
    Content { name: usize, of: Option<usize> },
    /// `(Save x value)`: the name as at [`Role::Content`], and the value.
    Save {
        name: usize,
        of: Option<usize>,
        value: usize,
    },
    /// `(fired? t)`: this one of [`Outside::reads`].
    Fired(usize),
    /// `(merge a b)` over these (EACH-33).
    Merge(Vec<usize>),
    /// `(ok? g)`, `(ready? g)` or `(age g)`: this one of [`Sources::devices`](crate::source::Sources), none
    /// where the program has no such device.
    Status { of: Option<usize>, status: Status },
    /// A read of a source from a file (FILE-76): which device it is, none where no source of the name gives that;
    /// the arguments behind its name, and what stands behind `:on` and `:else`. What a `File` gives is a
    /// [`Role::Read`].
    Look {
        look: Look,
        of: Option<usize>,
        args: Vec<usize>,
        on: Option<usize>,
        otherwise: Option<usize>,
    },
    /// A form that reads a `Timeline` (`95-timeline`).
    Reads(TimelineRead),
    /// `(silence)` (FILE-21).
    Silence,
    /// `(WriteText name text)` or `(WriteImage name picture)` (FILE-88) with its arguments.
    ToWrite {
        is_a_picture: bool,
        args: Vec<usize>,
    },
    /// `(osc address x…)` (DEVICE-91) with its arguments.
    Osc(Vec<usize>),
    /// `now`, `tick-dt` or `tick-rate` (TIME-03, TIME-04, ISLAND-30), also at the head of a field
    /// path.
    Moment(Moment),
    /// `pi` or `tau`, also at the head of a field path (MATH-07, MATH-08).
    Constant(f32),
    /// A call of `seconds` or `cycle` over the other children (TIME-09, TIME-12).
    Timed(Timed),
    /// A call of a function over civil time (`74-time`, from TIME-33 on) over the other children.
    Dated(Dated),
    /// A `format-time` (TIME-44): its arguments; its pattern, where that stands in the text of the call; and what
    /// stands behind `:lang`, in which no language is one that nobody knows (TIME-47).
    FormatTime {
        args: Vec<usize>,
        pattern: Option<Vec<civil::Part>>,
        lang: Option<Option<Language>>,
    },
    /// A call of a function of `75-identity` over the other children.
    Make(Maker),
    /// A call of a function of `82-text` over the other children.
    Text(Text),
    /// A `format` with the parts of its pattern, over the other children (TEXT-12).
    Format(Vec<Part>),
    /// A `defisland` on the top level.
    Island,
    /// A `defop` on the top level or a method in an instance: this one of [`Scoped::defops`]. It
    /// gives no value and is no expression of `main` (TICK-03).
    Defop(usize),
    /// A definition of a type or an interface on the top level, an instance or a `derive`: it gives
    /// no value and is no expression of `main` (REC-14, IFACE-06).
    Definition,
    /// A value of a record is built (REC-01): its type, and each value with the number of the field before it;
    /// whether they are pairs of a field and its value, no field twice, and then in the order of the fields.
    Record {
        of: usize,
        values: Vec<(Option<usize>, usize)>,
        paired: bool,
    },
    /// A value of an enum is built (ENUM-05): its type, its case and the parts of its payload.
    Case {
        of: usize,
        case: usize,
        parts: Vec<usize>,
    },
    /// `with` (REC-09): the record, and each value with the keyword before it; whether they are
    /// pairs of a keyword and a value.
    With {
        record: usize,
        values: Vec<(Option<usize>, usize)>,
        paired: bool,
    },
    /// A `catch` (FAIL-21): the expression whose failure it catches.
    Catch(usize),
    /// A `match` (MATCH-09): the value, and the brackets of its branches.
    Match { value: usize, branches: Vec<usize> },
    /// An `xfade` (FADE-22): the value of the enum that gives the weights, the expression after
    /// `:time`, whether it says `:inactive :reset`, and the brackets of its branches.
    Fade {
        value: usize,
        time: Option<usize>,
        resets: bool,
        branches: Vec<usize>,
    },
    /// The bracket of a branch of a `match` or of an `xfade`, the form that binds the names of its
    /// pattern: the value that is matched, the pattern, the expression, and that `xfade`.
    Branch {
        value: usize,
        pattern: usize,
        expression: usize,
        fade: Option<usize>,
    },
    /// A name in a pattern, the expression of its binding (MATCH-02).
    Caught,
    /// A case in a pattern: its type, its number, and a pattern for each part of its payload
    /// (MATCH-01).
    Pattern {
        of: usize,
        case: usize,
        parts: Vec<usize>,
    },
    /// The leaf of a parameter of a `defop`, the expression of its binding: every call gives its
    /// instance the value.
    Param,
    /// A call of a `defop` with its arguments in the order of its parameters, and the context it
    /// stands in, as for [`Role::Entered`]. Where they do not fit the parameters (DEFOP-34), the arguments are
    /// those written, without keywords.
    Call {
        defop: usize,
        args: Vec<usize>,
        fits: bool,
        branch: Option<usize>,
        reader: Option<usize>,
    },
    /// A `for-each` (EACH-01): the leaf of the binder of each collection and the collection, the
    /// leaf after `:index`, the expression after `:key`, whether it says `:wrap true`, and its
    /// body. The first expression of the body stands for the context that the body is (EACH-14).
    ForEach {
        pairs: Vec<(usize, usize)>,
        index: Option<usize>,
        key: Option<usize>,
        wrap: bool,
        body: Vec<usize>,
    },
    /// The leaf of a binder of a `for-each`, the expression of its binding.
    Element,
    /// A list with its elements (COLL-05).
    List(Vec<usize>),
    /// A map in braces: each key and behind it its value (DATA-09).
    Map(Vec<usize>),
    /// The empty list of a type that is written (COLL-60).
    Empty(Declared),
    /// A call of an operation over collections (COLL-01): its arguments, and its options, each with
    /// the leaf of its keyword and its value.
    Operation {
        of: Operation,
        args: Vec<usize>,
        options: Vec<(usize, usize)>,
    },
    /// A pool (COLL-14): the type of its values, none where no type stands there, how many places it has and
    /// the function that fills them; what else stands in it and is no word of the call; and on which side it lies, or
    /// that a hole says it.
    Pool {
        of: Option<Declared>,
        capacity: usize,
        init: Option<usize>,
        beside: Vec<usize>,
        kind: PoolKind,
        side: Kinds,
    },
    /// `(rel k)`: the size of reference times `k` (RASTER-18).
    Rel(usize),
    /// `(vox x y z)` or `(pixels x y)`: a size of these sides (RASTER-20, RASTER-65).
    Sides(Vec<usize>),
    /// `(size-of r)`: the size of a raster.
    SizeOf(usize),
    /// `(generate size delegate)`: a raster of this size, each texel from its place (RASTER-09).
    Generate { size: usize, delegate: usize },
    /// `(fill size value)`: a raster of this size, each texel of which is the value (RASTER-89).
    Fill { size: usize, value: usize },
    /// `(select c a b)`: for each texel that of `a` where `c` holds, else that of `b` (RASTER-35).
    Select([usize; 3]),
    /// `(texel r place)` and `(sample r place)`: what is read of a raster at a place (RASTER-42 to
    /// RASTER-49).
    Texel {
        raster: usize,
        place: usize,
        edge: Option<Edge>,
        filter: Option<Filter>,
    },
    /// The foreign code of a native operator, the body of the `defop` as which it is written out (NATIVE-23).
    Native(Native),
    /// `camera` (CAM-04): each value with the number of its field in [`FIELDS_OF_A_CAMERA`].
    Camera(Vec<(usize, usize)>),
    /// `(curve xs)`, `(mesh xs)` or `(anim xs)`: what the vertices of a list make (DRAW-03, DRAW-19), or its keys
    /// (ANIM-05).
    Geometry { of: Geometry, list: usize },
    /// `(fit-curve xs :tolerance e)`: the curve along the vertices of a list (DRAW-73), or `fit-anim`: the animation
    /// along its keys (ANIM-16).
    Fit {
        of: Geometry,
        list: usize,
        tolerance: usize,
    },
    /// `(anim-at a x)`: the key of an animation at a time (ANIM-07).
    AnimAt { anim: usize, time: usize },
    /// `clip`, `score`, `clips`, `score-at`, `play`, `record` or `edit` (SCORE-04 to SCORE-36).
    OverScores(ScoreCall),
    /// `(score A)`: the empty score whose clips carry this (SCORE-07).
    NoClips(Declared),
    /// `draw`, `draw-strokes`, `draw-text` or `text` (DRAW-21, DRAW-54, LETTER-30, LETTER-41), also one that does not
    /// take what it is called with.
    Draw(Drawing),
    /// `(layout s …)` (LETTER-08).
    Layout(Lettering),
    /// `(hud b s)`: a picture and the text over it (LETTER-43).
    Hud { picture: usize, text: usize },
    /// A call of a name of the library some of whose arguments have a name: all of them, in the order in which
    /// the name takes them ([`Head::Noise`](crate::library::Head::Noise)).
    Named {
        op: Op,
        /// Whether the name takes them. Where it does not, `op` says only what it would give.
        fits: bool,
        args: Vec<usize>,
    },
    /// `paper-grain` over a picture (MATH-49).
    Grain {
        picture: usize,
        strength: usize,
        scale: Option<usize>,
    },
    /// `vec2`, `vec3`, `ivec2` or `ivec3` over these (LIB-31).
    Vector { of: Vector, parts: Vec<usize> },
    /// A `sequence` with its steps (STEP-01).
    Sequence(Vec<usize>),
    /// A waiting step (STEP-02).
    Waits(Waiting),
    /// A `repeat` with the number behind `:times` and its steps (STEP-24).
    Repeat {
        times: Option<usize>,
        steps: Vec<usize>,
    },
    /// A `together` with its parts (STEP-26).
    Together(Vec<usize>),
    /// A `states` (STATES-01): its `start`, what stands behind `:events`, and the brackets of its groups.
    States {
        start: usize,
        events: Option<usize>,
        groups: Vec<usize>,
    },
    /// The bracket of a group of a `states`, the form that binds the names of its pattern, and those of its lines
    /// (STATES-02).
    Group { pattern: usize, lines: Vec<usize> },
    /// The bracket of such a line, the form that binds the names of the pattern behind its `:on`. The names in a
    /// pattern behind `back-to` belong to that pattern itself.
    Line(Line),
    /// `(state-time)` or `(state-time x)`.
    StateTime(Timing),
    /// A call of one of these names of the library, which take values of any type.
    Generic { of: Generic, args: Vec<usize> },
    /// `(is value F)`: whether the value is of the case `F`, by the number of its enum and its own (LIB-56);
    /// none where nobody knows a case of that name. In a `(became? value F)` it stands at the `F` (STATE-09).
    Is {
        value: usize,
        case: Option<(usize, usize)>,
    },
}

/// What a call gives that does not fit.
#[derive(Clone, Debug)]
pub(crate) enum Given {
    Bool,
    Unit,
    /// What this operation gives whatever its arguments are (TYPE-30).
    Of(Operation),
    /// The same for this operator with state.
    State(Stateful),
    /// A pool of this type, which is written there, and the side where it lies. Where its options cannot be told apart, one
    /// may say that this is the CPU.
    Pool {
        of: Declared,
        written: Option<usize>,
        side: Kinds,
        is_read: bool,
    },
    /// What this name of the library gives, and nobody knows of what.
    Generic(Generic),
    /// The same of a function over scores.
    OverScores(OverScores),
    /// A camera (CAM-04).
    Camera,
    /// A picture in colour (MATH-49, LETTER-43).
    Picture,
    /// A text that is set (LETTER-08).
    Layout,
    /// Nobody knows.
    Hole,
}

impl Role {
    /// A call of a built-in form with these arguments, which it does not take, and whose type nobody knows.
    fn miscalled(args: &[usize]) -> Role {
        Role::Miscalled {
            args: args.to_vec(),
            gives: Given::Hole,
            counts: false,
        }
    }

    /// Whether it is a `let`, or a `do`, which stands for one (LET-14).
    pub(crate) fn is_let(&self) -> bool {
        matches!(self, Role::Body { .. })
    }

    /// Whether it is one of the forms of rasters, or a vector, which is a place in one.
    pub(crate) fn is_of_rasters(&self) -> bool {
        matches!(
            self,
            Role::Rel(_)
                | Role::Sides(_)
                | Role::SizeOf(_)
                | Role::Generate { .. }
                | Role::Fill { .. }
                | Role::Select(_)
                | Role::Texel { .. }
                | Role::Draw(_)
                | Role::Hud { .. }
                | Role::Grain { .. }
                | Role::Miscalled {
                    gives: Given::Picture,
                    ..
                }
                | Role::Vector { .. }
                | Role::Prev { delay: Some(_), .. }
        )
    }

    /// Whether it builds a value of a record or an enum, at whose head stands the name of the type
    /// or of the case.
    pub(crate) fn is_built(&self) -> bool {
        matches!(self, Role::Record { .. } | Role::Case { .. })
    }

    /// How many cells of its own a form of the library has, which no `prev` of the text shows
    /// (EVERY-14, FADE-30, FADE-41, STATE-02, STEP-04, STATES-04).
    pub(crate) fn cells(&self) -> usize {
        match self {
            Role::Pulse { .. }
            | Role::Stateful { .. }
            | Role::Miscalled { counts: true, .. }
            | Role::Sequence(_)
            | Role::States { .. } => 1,
            Role::Fade { time, resets, .. } => usize::from(time.is_some()) + usize::from(*resets),
            Role::Operation {
                of: Operation::Retain,
                ..
            } => 1,
            // The time since the last event (FILE-17).
            Role::Look { on: Some(_), .. } => 1,
            Role::Native(of) => usize::from(of.state),
            // The place of the tick before (LINE-21, LINE-26).
            Role::Reads(of) => usize::from(of.by.has_state()),
            _ => 0,
        }
    }

    /// Whether a cell arises here, or the bit of a context is read. A `prev` over a hole makes no cell (HOLE-04).
    pub(crate) fn is_state(&self, tree: &Tree<'_>) -> bool {
        match self {
            Role::Prev {
                target: Target::Unsaid(leaf),
                ..
            } => !tree.is_blank(*leaf),
            Role::Prev { .. } | Role::EveryWhen { .. } | Role::Entered { .. } => true,
            _ => self.cells() > 0,
        }
    }

    /// Whether it is a list or a map, or goes over a collection: none of these is small (INCR-17).
    fn is_over_a_collection(&self) -> bool {
        match self {
            Role::List(_)
            | Role::Map(_)
            | Role::Empty(_)
            | Role::Operation { .. }
            | Role::Pool { .. }
            | Role::ForEach { .. }
            | Role::Merge(_)
            | Role::Geometry { .. }
            | Role::Fit { .. }
            | Role::Draw(_) => true,
            Role::NoClips(_) => true,
            Role::OverScores(call) => call.of.goes_over_all(),
            Role::Generic { of, .. } => of.goes_over_a_collection(),
            _ => false,
        }
    }

    /// Whether it makes, sets or reads a text, also of a time: none of these is small (`82-text`, `96-lettering`).
    fn is_over_a_text(&self) -> bool {
        match self {
            Role::Text(_) | Role::Format(_) | Role::FormatTime { .. } => true,
            Role::Layout(_) | Role::Hud { .. } => true,
            Role::Dated(of) => of.reads_a_text(),
            _ => false,
        }
    }
}

/// What a `prev` looks back at.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Target {
    /// A name, or a field path that begins with one: this use. The cell is that of the name,
    /// one for all who look back at it (PREV-02, PREV-04). The model gives a field path a cell of
    /// its own (#312), so the checker passes none.
    Name(usize),
    /// Any other expression: the cell is at the place of the `prev` (PREV-02).
    Expression(usize),
    /// The leaf at this node: `_`, a field path without a name before its first point, or a name that no form
    /// of the program binds. Whose cell it is, nobody says.
    Unsaid(usize),
}

/// A name a `let` binds.
#[derive(Debug)]
pub(crate) struct Binding {
    /// The leaf of the name.
    pub(crate) name: usize,
    /// Its `let`, the `fn` or `defop` whose parameter it is, the `for-each` whose binder, or the branch
    /// of a `match` or an `xfade`, the group or the line of a `states` whose pattern it stands in.
    form: usize,
    /// A `prev` or a `readback` looks back at it: it has a cell.
    pub(crate) looked: bool,
    /// A `prev` does: so it shows what its cell holds after the tick (FINITE-16).
    pub(crate) shows_its_cell: bool,
    /// Its expression; for a parameter or a name in a pattern its leaf, which gets its value.
    pub(crate) expression: usize,
    /// What it reads: its expression, or for a name in a pattern the value that is matched, in a `states` that form.
    pub(crate) reads: usize,
}

impl Binding {
    /// The form that binds the name.
    pub(crate) fn form(&self) -> usize {
        self.form
    }
}

/// A reference of a name to a binding.
#[derive(Debug)]
pub(crate) struct Use {
    /// The leaf.
    pub(crate) node: usize,
    pub(crate) binding: usize,
    /// The binding comes later than the reference (LET-03).
    pub(crate) forward: bool,
    /// It is what a `prev` looks back at: no path of this tick goes over it (CYCLE-01).
    pub(crate) in_prev: bool,
    /// It stands in a default and means a parameter of the same `defop` (DEFOP-39).
    is_unseen: bool,
    /// The binding whose expression the reference is in; none in a body of `main` and under `_`
    /// (LET-09).
    owner: Option<usize>,
}

impl Use {
    /// Whether the name has no value where it stands (LET-03, DEFOP-39).
    pub(crate) fn is_too_early(&self) -> bool {
        self.is_unseen || self.forward && !self.in_prev
    }
}

/// What a place says of the type of a value that is computed for it.
#[derive(Clone, Debug)]
pub(crate) enum OfAValue {
    /// It has this type.
    Is(Declared),
    /// What the value leaves open of its type, as `(None)` and `[]` do, this one says (PORT-17).
    Says(Declared),
}

/// A program of which the engine lacks no part, with its names resolved.
#[derive(Debug)]
pub(crate) struct Scoped {
    pub(crate) roles: Vec<Role>,
    /// The expressions, each after what stands in it, and what stands before before what follows.
    pub(crate) order: Vec<usize>,
    pub(crate) bindings: Vec<Binding>,
    pub(crate) uses: Vec<Use>,
    /// The patterns whose head is no case (MATCH-12).
    pub(crate) no_cases: HashSet<usize>,
    /// Those whose head is one of two cases of one name, or one of an enum that shares its name (TYPE-33).
    pub(crate) doubled_cases: HashSet<usize>,
    /// The forms whose type nobody knows, unlike that of a hole: beside one nothing is wrong.
    pub(crate) of_any_type: HashSet<usize>,
    /// For each binding, whether it lies on a circle.
    pub(crate) on_circle: Vec<bool>,
    /// The findings that need no types.
    pub(crate) findings: Vec<Finding>,
    /// The forms that take a size of reference where nobody says one, and whether an output of `main` would.
    pub(crate) unmeasured: Vec<usize>,
    pub(crate) lacks_an_output: bool,
    /// The holes with which an output may come, and the calls that lack their operator (FIND-17).
    pub(crate) may_show: Vec<usize>,
    /// The same with each form that is not written as it must be, or that uses the name of a definition that is not: there it
    /// is not settled either what the program computes (FIND-12).
    pub(crate) unsettled: Vec<usize>,
    /// The lines of the instances and of the `derive`s after which another module gives the same (MOD-50).
    pub(crate) given_in_two_modules: Vec<u32>,
    /// The names that are like a hole wherever they stand (FIND-12, TYPE-33), and whether an expression can mean one: it
    /// means no enum and no interface.
    pub(crate) like_holes: HashMap<String, bool>,
    /// The findings that come from the types that the definitions name, each with its line.
    pub(crate) of_types: Vec<(&'static str, u32)>,
    /// For the expression of a binding, whether it is computed with its `let` although no one may
    /// read it: a cell of its name, or one that arises in it, runs (INCR-01, INCR-27).
    pub(crate) eager: Vec<bool>,
    /// Why the findings cannot be given: no rule says what they are, or the engine lacks a part that the
    /// program needs.
    pub(crate) unstated: Option<&'static str>,
    /// The box or the question the model stops at where the program has no error (FIND-01).
    pub(crate) open: Option<&'static str>,
    /// Of the reasons to stop those that one node gives, each time with its node.
    places: Vec<(&'static str, usize)>,
    /// The first reason to stop that no one node gives.
    pub(crate) placeless: Option<&'static str>,
    /// The names in the forms where the checker does not look (FIND-04, FIND-14).
    pub(crate) under_unknown: Vec<usize>,
    /// The bindings of the names that an expression in a hole can use, whose type that one may fix (TYPE-35).
    pub(crate) beside_holes: Vec<usize>,
    /// Each `fn` in the expression of a binding, and that binding (FN-08).
    pub(crate) functions: Vec<(usize, usize)>,
    /// For each `fn` the expressions of the names from outside that it reads (FN-03): it needs them like arguments
    /// (FAIL-02).
    captures: HashMap<usize, Vec<usize>>,
    /// Each function that, as the step of a `fold`, only puts something behind what that has so far.
    pub(crate) gathering: HashSet<usize>,
    /// Each `fn` in what a `let` computes for a `_`, where no binding holds it: nobody can use it.
    pub(crate) functions_of_nobody: Vec<usize>,
    /// The names of definitions of the program as values, and the calls of them.
    pub(crate) defined: Vec<usize>,
    /// The leaves with a name that is like a hole (FIND-12), where the name means something. That of an
    /// output, of a port or of a case in a pattern is none.
    holes: HashSet<usize>,
    /// The nodes where a definition that is like a hole is meant, and the calls of one, each with whether another
    /// definition has the name too (TYPE-33).
    of_holes: HashMap<usize, bool>,
    /// Where the definitions give the names that two of them have, for each such name.
    pub(crate) doubled: Vec<Vec<Named>>,
    /// The words that mean a name which two `use` bring (MOD-12).
    pub(crate) brought_twice: Vec<usize>,
    /// For each name that is like a hole the first operator with it in the text.
    first_operators: HashMap<String, usize>,
    /// Each form that stands for another tree: `cond`, `hold-when`, and `prev` with `:reset`. As long as there is one,
    /// nothing else here says anything ([`Tree::rewritten`]).
    pub(crate) rewrites: HashSet<usize>,
    /// Each form that reads a track in which a `fn` computes, as long as that is not written out beside it (LINE-41). Nor does
    /// anything else here say anything then.
    pub(crate) clips: HashMap<usize, Clips>,
    /// The bare names of operators of the library ([`Role::BareOperator`]), each with the numbers of arguments that the
    /// operator may have.
    pub(crate) bare: Vec<(usize, Numbers)>,
    /// The first expression in a wrong `cond` that the model reads in another way than the rules say ([`Tree::misread`]).
    pub(crate) misread: Option<usize>,
    /// Each chain of `|>` that is written as one, in a tree in which they still stand
    /// ([`Tree::chains_written_out`]).
    pub(crate) chains: Vec<usize>,
    /// Each form with the head `defnative` that nothing binds, in a tree in which they still stand
    /// ([`Tree::natives_written_out`]).
    pub(crate) natives: Vec<usize>,
    /// What stands behind each `:init` of a pool, or of another operation over collections.
    pub(crate) inits: Vec<usize>,
    /// The effects of the program and where they stand.
    effects: Effects,
    /// The islands of the program and its ports.
    pub(crate) outside: Outside,
    /// For each node the place after the last node in it: the nodes are numbered in reading
    /// order, so what lies in a node is a range.
    pub(crate) ends: Vec<usize>,
    /// What the steps of a tick need to know of all of it, once the first island has asked for that.
    pub(crate) of_all: OnceLock<OfAll>,
    /// For the expression of a binding with a cell, the leaf of its name, and whether it shows what that holds.
    cell_names: Vec<Option<(usize, bool)>>,
    /// Each `states` whose time a `(state-time)` says.
    pub(crate) timed: HashSet<usize>,
    /// For each `for-each`, whether its elements have state; empty where there is none.
    pub(crate) state_of_elements: Vec<bool>,
    /// For each node, whether state arises in it: a cell, or the bit of a context that something in it reads.
    pub(crate) state_inside: Vec<bool>,
    /// Each `readback` over a hole, in reading order: it makes no cell (HOLE-04), but holds its start value (GPU-59).
    pub(crate) starts_over_holes: Vec<usize>,
    /// The `defop` on the top level and the methods of interfaces and instances, in reading order.
    pub(crate) defops: Vec<Defop>,
    /// The defaults of their parameters, which stand in the definitions (DEFOP-30).
    defaults: HashSet<usize>,
    /// The same for each parameter that has one, by the leaf of its name.
    stand_ins: HashMap<usize, usize>,
    /// The types of the texels that the definitions write, each with the node of the raster (RASTER-90).
    pub(crate) texels: Vec<(Declared, usize)>,
    /// The same for the vertices of curves and meshes (DRAW-06, DRAW-17) and the keys of animations (ANIM-03).
    pub(crate) vertices: Vec<(Geometry, Declared, usize)>,
    /// The same for the keys of maps (DATA-08).
    pub(crate) keys: Vec<(Declared, usize)>,
    /// The variables of the types in their signatures (TYPE-08).
    pub(crate) variables: Vec<Variable>,
    /// The operators of which an own sign is not read (FIND-12).
    pub(crate) unread_signs: Vec<Op>,
    /// The interfaces, in reading order.
    pub(crate) interfaces: Vec<Interface>,
    /// What each form names that would be an instance or a `derive` but is none (FIND-15).
    maybe_given: Vec<interface::MaybeGiven>,
    /// For each node the innermost `every-when` in whose body it stands, also through a `fn`; empty
    /// where the program does not read the time (EVERY-07).
    pub(crate) slower: Vec<Option<usize>>,
    /// The call sites of `random`, `new-id` and the operators of the program (RAND-02), where it
    /// calls one of the first two; or why it has none.
    pub(crate) sites: HashMap<usize, String>,
    /// Whether it calls `new-id`, which asks for the elements around it (ID-03).
    pub(crate) makes_ids: bool,
    /// The nodes that read the time zone of the computer, as only their types say.
    zone_reads: ZoneReads,
    /// The calls that name a `Font`, each with the number of that among the devices, where it is one (LETTER-06).
    pub(crate) fonts: HashMap<usize, Option<usize>>,
    /// The fonts that whoever runs the program has.
    pub(crate) faces: Faces,
    /// What the place says for which the value that stands behind the program is computed.
    pub(crate) of_a_value: Option<OfAValue>,
    /// The size of the device `main` writes to (RASTER-16).
    pub(crate) size: Size,
    /// What each `generate` computes with, behind the names that stand for it.
    pub(crate) delegates: HashSet<usize>,
    /// For each node whether it stands in a body that is written to compute on the GPU, or may; empty where there is
    /// none.
    may_be_on_the_gpu: Vec<bool>,
    /// The pools on the GPU over which a `for-each` runs and that have no type, as their name is wrong itself, where only
    /// more than the name shows the side: the model takes these for pools on the CPU (#1332).
    pub(crate) missed_pools: HashSet<usize>,
    /// What each `for-each` goes over of which the text alone does not say whether its body computes on the GPU, with the
    /// nodes of that body. One over a pool there or here, or over a list, is not among them.
    pub(crate) unsure_loops: Vec<(usize, Range<usize>)>,
    /// Each `prev` that looks back at a name that no form of the program binds, whose cell belongs to nothing here, or at a
    /// hole: it has no cell and gives its first value (HOLE-04). A `readback` has its cell where it stands (GPU-54).
    pub(crate) unbound: HashSet<usize>,
    /// For each `readback` with a `:scale`, the number behind it.
    pub(crate) scales: HashMap<usize, usize>,
    /// For each `prev` with a `:resize`, what stands behind it.
    pub(crate) resizes: HashMap<usize, usize>,
    /// The holes: each `_` where an expression may stand, or where a call wants something written in the text
    /// (HOLE-03, HOLE-05).
    pub(crate) blanks: BTreeSet<usize>,
    /// The holes in the fields, the entries and the lists of a declaration, where no expression stands.
    pub(crate) blank_fields: BTreeSet<usize>,
    /// Whether a hole stands in what a lamp falls back to: nobody says what a run gives then, and yet the program performs, with
    /// the lamp dark in that step (FALLBACK-16).
    pub(crate) leaves_a_lamp_open: bool,
    /// The calls that lack what they want written in the text: nothing in them runs (HOLE-05).
    pub(crate) unfinished: HashSet<usize>,
    /// Each `prev` with something behind its start value that may not stand there (PREV-16).
    pub(crate) miswritten: HashSet<usize>,
    /// The records and enums, in reading order, and behind them those that are built in and those of the library.
    pub(crate) types: Vec<Defined>,
    /// Which of them `Option`, `Result`, `Weekday` and `Error` are.
    pub(crate) option: usize,
    result: usize,
    pub(crate) weekday: usize,
    pub(crate) error: usize,
    /// Whether each of them has `=`.
    equalities: Vec<bool>,
    /// A value of its script reads, acts or has state.
    pub(crate) binds_values: bool,
    /// It is one of several versions of a program.
    pub(crate) versions: bool,
    /// What each step of its sequences is.
    pub(crate) sequences: Sequences,
}

impl Scoped {
    /// The line of a node. The beat of an `(every n …)` stands at the place of its `n` (REWRITE-01), but it is a
    /// `(pulse-every n)` that begins where the form does (FIND-07).
    pub(crate) fn line(&self, tree: &Tree<'_>, node: usize) -> u32 {
        let is_a_beat = matches!(self.roles[node], Role::Pulse { .. }) && tree.leaf(node).is_some();
        let form = tree.parent(node).filter(|_| is_a_beat);
        tree.nodes()[form.unwrap_or(node)].line
    }

    /// The `fn`s and the `defop`s around a node.
    pub(crate) fn functions_around(
        &self,
        tree: &Tree<'_>,
        node: usize,
    ) -> impl Iterator<Item = usize> {
        let around = std::iter::successors(tree.parent(node), |&k| tree.parent(k));
        around.filter(|&k| match self.roles[k] {
            Role::Fn { .. } => true,
            Role::Defop(_) => tree.head(k) == Some("defop"),
            _ => false,
        })
    }

    /// What the `fn`, the `defop` or the method at this node computes, in the order of the text; nothing at another node.
    pub(crate) fn body_of(&self, form: usize) -> &[usize] {
        match &self.roles[form] {
            Role::Fn { body, .. } => body,
            Role::Defop(defop) => &self.defops[*defop].body,
            _ => &[],
        }
    }

    /// The node of what a `prev` or a `readback` looks back at.
    pub(crate) fn looked_at(&self, target: Target) -> usize {
        match target {
            Target::Name(used) => self.uses[used].node,
            Target::Expression(node) | Target::Unsaid(node) => node,
        }
    }

    /// A finding that needs no types.
    pub(crate) fn found(&mut self, code: &str, line: u32) {
        self.findings.push(finding(code, line));
    }

    /// The model is not determined (FIND-01).
    pub(crate) fn open(&mut self, reason: &'static str) {
        self.placeless.get_or_insert(reason);
        self.open.get_or_insert(reason);
    }

    /// The same, because of this node.
    pub(crate) fn open_at(&mut self, node: usize, reason: &'static str) {
        self.stops_at(node, reason);
        self.open.get_or_insert(reason);
    }

    /// This node is why the engine stops for a reason.
    pub(crate) fn stops_at(&mut self, node: usize, reason: &'static str) {
        self.places.push((reason, node));
    }

    /// Why the engine stops: each reason and its node.
    pub(crate) fn stops(&self) -> impl Iterator<Item = (&'static str, usize)> {
        self.places.iter().copied()
    }

    /// The first node that is why the engine stops for a reason, where one is.
    pub(crate) fn place(&self, reason: &str) -> Option<usize> {
        let mut places = self.places.iter();
        places.find(|of| of.0 == reason).map(|of| of.1)
    }

    /// The `defop` in whose body or defaults a node lies, if it lies in one.
    pub(crate) fn defop_around(&self, node: usize) -> Option<usize> {
        let after = self.defops.partition_point(|d| d.node < node);
        let defop = after.checked_sub(1)?;
        (node < self.ends[self.defops[defop].node]).then_some(defop)
    }

    /// Whether a `prev` looks back at the name at this leaf.
    pub(crate) fn is_read_back(&self, name: usize) -> bool {
        self.roles.iter().any(|role| match role {
            Role::Prev {
                target: Target::Name(used),
                ..
            } => self.bindings[self.uses[*used].binding].name == name,
            _ => false,
        })
    }

    /// The nodes with such a role, in reading order.
    pub(crate) fn all(&self, wanted: impl Fn(&Role) -> bool) -> Vec<usize> {
        let nodes = 0..self.roles.len();
        nodes.filter(|&node| wanted(&self.roles[node])).collect()
    }

    /// The expressions of `main`: the forms on the top level that are no definition (TICK-03) and
    /// no declaration (TICK-05).
    pub(crate) fn main(&self, tree: &Tree<'_>) -> Vec<usize> {
        let tops = tree.tops().iter().copied();
        let names_derive = module::names_derive(tree, tree.tops());
        let is_none = |top: usize| {
            module::is_a_definition(tree, top, names_derive) || unknown::declares(tree, top)
        };
        tops.filter(|&top| !is_none(top)).collect()
    }

    /// What the `fn` at this node reads from outside ([`Scoped::captures`]).
    pub(crate) fn captures(&self, function: usize) -> impl Iterator<Item = usize> {
        self.captures.get(&function).into_iter().flatten().copied()
    }

    /// Whether something in the node, or it itself, is like a hole (FIND-03, FIND-12): then nothing can be
    /// missing in it.
    pub(crate) fn is_incomplete(&self, tree: &Tree<'_>, node: usize) -> bool {
        (node..self.ends[node]).any(|k| self.is_like_a_hole(tree, k))
    }

    /// Whether the node itself is like one.
    pub(crate) fn is_like_a_hole(&self, tree: &Tree<'_>, node: usize) -> bool {
        match self.roles[node] {
            Role::Apart(_) => means_nothing(tree, node),
            // E-ZUSTAND-02.
            Role::Prev {
                start: None,
                delay: None,
                ..
            } => true,
            Role::Prev { .. } if self.miswritten.contains(&node) => true,
            _ => self.holes.contains(&node),
        }
    }

    /// Whether nobody knows what collection this expression gives: a hole, a form that is like one, a name that nothing binds,
    /// or a leaf that is wrong wherever a collection stands.
    pub(crate) fn is_known_by_nobody(&self, tree: &Tree<'_>, node: usize) -> bool {
        let is_no_name = |text| !matches!(leaf::kind(text), Kind::Name | Kind::FieldPath);
        tree.leaf(node).is_some_and(is_no_name)
            || self.is_a_written_hole(tree, node)
            || self.is_unheard_of(tree, node)
    }

    /// The same without such a leaf.
    pub(crate) fn is_unheard_of(&self, tree: &Tree<'_>, node: usize) -> bool {
        match self.roles[node] {
            Role::Hole { .. } => {
                let text = tree.leaf(node);
                text.is_some_and(|text| !text.contains('.')) && !self.is_of_a_definition(node)
            }
            Role::Apart(_) => means_nothing(tree, node),
            Role::Prev { start: None, .. } => true,
            Role::Prev { .. } => self.miswritten.contains(&node),
            _ => false,
        }
    }

    /// Whether a definition that is like a hole is meant here, or called (FIND-12).
    pub(crate) fn is_of_a_definition(&self, node: usize) -> bool {
        self.of_holes.contains_key(&node)
    }

    /// Whether two definitions have the name of it (TYPE-33).
    pub(crate) fn has_two_definitions(&self, node: usize) -> bool {
        self.of_holes.get(&node) == Some(&true)
    }

    /// The nodes where a definition that is like a hole is meant or called, each with the operator that is the first in the
    /// text with this name, if that is read. Where two definitions have the name, what comes of it is told only as every
    /// repair shows it ([`crate::healed`]).
    pub(crate) fn first_operators(&self, tree: &Tree<'_>) -> HashMap<usize, usize> {
        let nodes = self.of_holes.keys().filter_map(|&node| {
            let name = tree.leaf(node).or_else(|| tree.head(node))?;
            match self.roles[*self.first_operators.get(name)?] {
                Role::Defop(defop) => Some((node, defop)),
                _ => None,
            }
        });
        nodes.collect()
    }

    /// The names of the definitions that are meant or called somewhere and are like a hole there.
    pub(crate) fn definitions_used_like_holes<'a>(
        &'a self,
        tree: &'a Tree<'_>,
    ) -> impl Iterator<Item = String> + 'a {
        let nodes = self.of_holes.keys();
        let names = nodes.filter_map(|&node| tree.leaf(node).or_else(|| tree.head(node)));
        names.map(|name| module::without_fields(name).to_string())
    }

    /// Whether a `_` stands here that is a hole, or a call with one at its head (HOLE-01, HOLE-03).
    pub(crate) fn is_a_written_hole(&self, tree: &Tree<'_>, node: usize) -> bool {
        let text = tree.leaf(node).or_else(|| tree.head(node));
        matches!(self.roles[node], Role::Hole { .. })
            && text.is_some_and(|text| leaf::kind(text) == Kind::Blank)
    }

    /// Whether this is a `_`, or a call with one at its head, which may give anything as well (HOLE-03).
    pub(crate) fn is_of_a_hole(&self, tree: &Tree<'_>, node: usize) -> bool {
        tree.is_blank(node) || self.is_a_written_hole(tree, node)
    }

    /// Whether any expression may come into a hole of the program: not at the head of a call, where it becomes an operator
    /// (HOLE-03), nor where a call wants something written in the text (HOLE-05).
    pub(crate) fn takes_any_expression(&self, tree: &Tree<'_>) -> bool {
        let is_a_head = |hole: usize| {
            let call = tree.parent(hole).filter(|&call| tree.head(call).is_some());
            call.is_some_and(|call| tree.children(call)[0] == hole)
        };
        let mut holes = self.blanks.iter();
        holes.any(|&hole| !is_a_head(hole) && !crate::meant::is_written(tree, hole))
    }

    /// Whether a hole stands here, or a form that is not written as it must be, which is like one (FIND-12, PREV-16).
    pub(crate) fn is_unfinished(&self, tree: &Tree<'_>, node: usize) -> bool {
        match self.roles[node] {
            Role::Apart(_) => tree.leaf(node).is_none(),
            Role::Hole { .. } => self.is_a_written_hole(tree, node),
            Role::Prev { start: None, .. } => tree.head(node) == Some("prev"),
            _ => self.miswritten.contains(&node),
        }
    }

    /// Whether the node stands under `:init` or behind `:size` in the head of an island.
    pub(crate) fn is_in_a_head(&self, node: usize) -> bool {
        let expression = self.outside.head_at(node);
        expression.is_some_and(|of| node < self.ends[of])
    }

    /// Whether the node stands behind `:size` at the head of an island, where the checker of the model does not look at
    /// the types (#1068).
    pub(crate) fn is_in_a_size(&self, node: usize) -> bool {
        let mut sizes = self.outside.islands.iter().filter_map(|of| of.size);
        sizes.any(|of| (of..self.ends[of]).contains(&node))
    }

    /// Whether the node is what stands behind `:size` at the head of an island (RASTER-67).
    pub(crate) fn is_a_size_of_an_island(&self, node: usize) -> bool {
        let mut islands = self.outside.islands.iter();
        islands.any(|of| of.size == Some(node))
    }

    /// Whether the node is the default of a parameter, which stands in the definition and not in
    /// the call that leaves it out (DEFOP-30).
    pub(crate) fn is_default(&self, node: usize) -> bool {
        self.defaults.contains(&node)
    }

    /// What stands for the argument that a call leaves out for this parameter (DEFOP-33).
    pub(crate) fn default_of(&self, param: usize) -> Option<usize> {
        self.stand_ins.get(&param).copied()
    }

    /// For a binder of a `for-each`, the collection that its elements come from; the index comes
    /// from none.
    pub(crate) fn value_of(&self, binding: usize) -> Option<usize> {
        let of = &self.bindings[binding];
        let Role::ForEach { pairs, .. } = &self.roles[of.form] else {
            return None;
        };
        let pair = pairs.iter().find(|&&(name, _)| name == of.name);
        pair.map(|&(_, collection)| collection)
    }

    /// The place of the cell that the value of this expression goes into: the name it is bound
    /// to, where a `prev` looks back at that name.
    pub(crate) fn cell_of(&self, expression: usize) -> Option<usize> {
        self.cell_names[expression].map(|(name, _)| name)
    }

    /// The same where the name shows what its cell holds after the tick (FINITE-16).
    pub(crate) fn shown_cell_of(&self, expression: usize) -> Option<usize> {
        let of = self.cell_names[expression];
        of.filter(|&(_, shows)| shows).map(|(name, _)| name)
    }
}

/// Where a part of the walk stands.
#[derive(Clone, Copy, Default)]
struct Context {
    /// The binding whose expression it is in; none under `_` (LET-09).
    owner: Option<usize>,
    /// Whether it is under a `_`.
    is_for_nobody: bool,
    /// The innermost branch or body of a `for-each` around, the context of `(entered?)` (ENTER-02,
    /// EACH-14); a `fn` begins without one.
    branch: Option<usize>,
    /// The innermost `every-when` inside that branch in whose body the walk is.
    reader: Option<usize>,
    /// As `branch`, also around the `fn` the walk is in.
    through: Option<usize>,
    /// Whether a branch is around, which may rest while a body of a `for-each` never does.
    rests: bool,
    /// Whether one is around that may rest, or one in which state begins anew: a step, or a branch in one.
    is_in_a_branch: bool,
}

enum Step {
    Enter(usize, Context),
    Leave(usize),
    /// A method of an instance.
    Method(usize),
    /// The inputs of an island and its body: its `defisland`, and which one it is.
    Inputs(usize, usize),
    /// A branch of a `match` or an `xfade`: its bracket, the value, the context of the form, and
    /// that `xfade`.
    Branch(usize, usize, Context, Option<usize>),
    /// The expressions of this many pairs of a `let` are behind.
    Ready(usize, usize),
    Exit(usize),
    /// What follows is in the start value that begins with this node.
    Start(usize),
    /// The start value is behind.
    Started,
    /// The same of the start value of the places of a pool (PURE-12).
    Init(usize),
    InitDone,
    /// What follows is in the body of this `fn`, or behind the `:key` of this `for-each`.
    Function(usize),
    /// The body, or what stands behind `:key`, is behind.
    FunctionDone,
    /// What follows is as pure as the body of a `fn`, which is at this place of a `states` (STATES-25).
    Pure(usize),
    PureDone,
    /// What follows sees no name but those of the program, as the `fn` of a clip in its `Timeline` (LINE-41).
    OnTop,
    OnTopDone,
    /// The collections of this `for-each` are behind.
    Elements(usize, Context),
    /// A group of this `states`: its bracket first.
    Group(usize, usize, Context),
    /// A line of a group of this `states`.
    Line(usize, usize, Context),
}

/// A form that binds names, while the walk is in it.
struct Frame {
    /// The number of pairs whose names have their value (LET-06).
    ready: usize,
    /// The names it binds, with their bindings.
    names: Vec<usize>,
}

/// For each name its bindings: frame, pair, binding.
type Sight<'a> = HashMap<&'a str, Vec<(usize, usize, usize)>>;

struct Walk<'t, 'a> {
    tree: &'t Tree<'a>,
    modules: &'t Modules,
    out: Scoped,
    frames: Vec<Frame>,
    /// For each name the bindings of it in sight, the innermost last: frame, pair, binding.
    sight: Sight<'a>,
    /// Those of a form in which the walk is where the `fn` of a clip stands beside it.
    out_of_sight: Vec<Sight<'a>>,
    steps: Vec<Step>,
    definitions: Definitions<'a>,
    /// The definitions on the top level that are not written as one, each with the lines of its findings.
    wrong: HashMap<usize, Vec<u32>>,
    /// What stands where only certain words may stand, and is none of them ([`Walk::no_word`]).
    no_words: Vec<usize>,
    /// The calls of what nobody knows.
    of_nobody: HashSet<usize>,
    /// For each instance, its methods.
    methods: HashMap<usize, Vec<usize>>,
    /// The `instance` that gives an interface to a type.
    given: HashMap<(usize, Declared), usize>,
    /// The same for a type that nobody knows, by its name.
    unknown: HashSet<(usize, &'a str)>,
    /// The start values the walk is in, the outermost first.
    starts: Vec<usize>,
    /// How many of them are the `:init` of a pool.
    pools: usize,
    /// The `fn` the walk is in, the outermost first, and each `for-each` behind whose `:key` it is: no state
    /// arises in either (FN-02, COLL-58).
    fns: Vec<usize>,
    /// How many of them are a `for-each`.
    keys: usize,
    /// How many are a part of a `states` (STATES-25).
    pure: usize,
    /// Where state arises or the bit of a context is read, as far as a form of the text shows it.
    sites: Vec<Site>,
    /// What stands in each `generate` as its delegate.
    delegates: HashSet<usize>,
    /// The words that a module does not see and that nothing binds where they stand.
    meant: HashSet<usize>,
    /// How often the walk has met something at which the model is not determined.
    opened: usize,
    /// The nodes that the walk meets and of which the checker takes no type.
    untyped: Vec<Range<usize>>,
    /// The patterns whose case no enum has that the engine knows, each with the word at its head.
    unknown_cases: Vec<(usize, &'a str)>,
}

fn finding(code: &str, line: u32) -> Finding {
    Finding {
        code: code.to_string(),
        line,
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    fn leaf(&self, node: usize) -> Option<&'a str> {
        match self.tree.nodes()[node].item {
            Item::Leaf(text) => Some(text),
            Item::Seq { .. } => None,
        }
    }

    fn line(&self, node: usize) -> u32 {
        self.out.line(self.tree, node)
    }

    fn is_an_each(&self, node: usize) -> bool {
        matches!(self.out.roles[node], Role::ForEach { .. })
    }

    /// A finding that needs no types. Each place has its own (FIND-05, PURE-09).
    fn found(&mut self, code: &str, line: u32) {
        self.out.found(code, line);
    }

    /// The same for one that comes from the types that a definition names: the checker gives one for each code
    /// and line (TYPE-21).
    fn of_a_type(&mut self, code: &'static str, line: u32) {
        self.out.of_types.push((code, line));
    }

    fn unstated(&mut self, reason: &'static str) {
        self.out.unstated.get_or_insert(reason);
    }

    /// The model is not determined here: without an error, the engine stops, too.
    fn open(&mut self, reason: &'static str) {
        self.opened += 1;
        self.out.open(reason);
    }

    /// The same as `unstated`, because of this node.
    fn unstated_at(&mut self, node: usize, reason: &'static str) {
        self.out.stops_at(node, reason);
        self.unstated(reason);
    }

    /// The same as `open`, because of this node.
    fn open_at(&mut self, node: usize, reason: &'static str) {
        self.opened += 1;
        self.out.open_at(node, reason);
    }

    fn walk(&mut self) {
        while let Some(step) = self.steps.pop() {
            match step {
                Step::Enter(node, context) => self.enter(node, context),
                Step::Leave(node) => self.out.order.push(node),
                Step::Method(node) => self.operator(node),
                Step::Inputs(node, island) => self.body_of_island(node, island),
                Step::Branch(node, value, context, fade) => {
                    self.branch_of_a_match(node, value, context, fade);
                }
                Step::Ready(frame, pairs) => self.frames[frame].ready = pairs,
                Step::Start(start) => self.starts.push(start),
                Step::Started => _ = self.starts.pop(),
                Step::Init(start) => {
                    self.starts.push(start);
                    self.pools += 1;
                }
                Step::InitDone => {
                    self.starts.pop();
                    self.pools -= 1;
                }
                Step::Function(node) => {
                    self.fns.push(node);
                    self.keys += usize::from(self.is_an_each(node));
                }
                Step::FunctionDone => {
                    let node = self.fns.pop().expect("the walk is in it");
                    self.keys -= usize::from(self.is_an_each(node));
                }
                Step::Pure(place) => {
                    self.fns.push(place);
                    self.pure += 1;
                }
                Step::PureDone => {
                    self.fns.pop();
                    self.pure -= 1;
                }
                Step::OnTop => self.out_of_sight.push(std::mem::take(&mut self.sight)),
                Step::OnTopDone => self.sight = self.out_of_sight.pop().expect("they were seen"),
                Step::Elements(node, context) => self.elements(node, context),
                Step::Group(node, states, context) => {
                    self.group_of_states(node, states, context);
                }
                Step::Line(node, states, context) => self.line_of_states(node, states, context),
                Step::Exit(frame) => self.leave_frame(frame),
            }
        }
    }

    fn enter(&mut self, node: usize, context: Context) {
        let tree = self.tree;
        let context = self.out.sequences.context(node, context);
        let (bracket, children) = match &tree.nodes()[node].item {
            Item::Leaf(text) => return self.name_or_value(node, text, context),
            Item::Seq { bracket, children } => (*bracket, children),
        };
        match bracket {
            Bracket::Square => return self.list(node, children, context),
            Bracket::Curly => return self.map(node, children, context),
            Bracket::Round => {}
        }
        if let Some(top) = tree.nodes()[node].sign() {
            let Role::Defop(defop) = self.out.roles[top] else {
                unreachable!("only a sign that is read has calls")
            };
            // Like a hole is also a sign that two are for the same types (TYPE-33).
            let meaning = match self.definitions.signs_of_two.contains(&top) {
                true => Meaning::Hole,
                false => Meaning::Operator(defop),
            };
            return self.meant(node, meaning, children, context);
        }
        let Some(head) = children.first().and_then(|&k| self.leaf(k)) else {
            return self.nobody_knows(node, part::HEADLESS);
        };
        match leaf::kind(head) {
            Kind::Name => {}
            // A field path at the head is no name that a `let` binds (20-expressions).
            Kind::FieldPath => return self.nobody_knows(node, part::UNKNOWN),
            // What stands behind a hole is read for itself (HOLE-03). The bare name of a type or of a case is no fault
            // there: a name such as `list` may still come at the head, which takes it as it stands (FIND-17).
            Kind::Blank => {
                let args = children[1..].iter().copied();
                let args: Vec<usize> = args.filter(|&k| !self.is_a_bare_builder(k)).collect();
                self.out.blanks.insert(children[0]);
                let place = self.place(node);
                self.out.effects.headless.push(place);
                self.under_a_hole(node);
                self.children(node, &args, context);
                self.out.roles[node] = Role::Hole {
                    args,
                    of: Hole::Anything,
                };
                return;
            }
            _ => return self.nobody_knows(node, part::HEADLESS),
        }
        // A core form is meant at the head whatever is bound (LET-10); every other name is a name
        // like any other, and a binding hides it (LET-08, LET-11).
        if !CORE_FORMS.contains(&head) {
            if let Some(used) = self.resolve(children[0], head, context, false) {
                self.out.roles[node] = Role::Apply(used);
                return self.children(node, &children[1..], context);
            }
            // On the top level it always defines an operator (NATIVE-23), elsewhere a definition of this name hides it.
            let is_top = tree.tops().binary_search(&node).is_ok();
            if head == DEFNATIVE && (is_top || self.defined(children[0], head).is_none()) {
                self.out.natives.push(node);
                return self.apart(node, &[], context);
            }
            // A definition hides what is built in and what the library names (DEFOP-08, MOD-30).
            if let Some(meaning) = self.defined(children[0], head) {
                if is_top && unknown::declares(tree, node) {
                    self.out.defined.push(node);
                    // What the declaration of a record or a case means, no rule says (REC-15); an operator with such a
                    // name has its finding (DEFOP-12).
                    return match meaning {
                        Meaning::Builder(_) => self.nobody_knows(node, part::LIBRARY),
                        _ => self.apart(node, &[], context),
                    };
                }
                if is_top && module::is_a_definition(tree, node, self.definitions.hides_derive) {
                    // The model takes a `derive` that a method, a record or a case has the name of for no expression of
                    // `main`, though it means that (LET-11).
                    self.unstated(part::FAULT);
                }
                return self.meant(node, meaning, children, context);
            }
            // Such a head is no name, also where an island elsewhere is called that.
            self.meant.remove(&children[0]);
            if module::is_prefixed(head) {
                return self.apart(node, &[], context);
            }
        }
        // A declaration: a call on the top level whose head begins with a capital letter (TICK-05).
        if tree.tops().binary_search(&node).is_ok() && leaf::begins_with_a_capital(head) {
            // An operator, but what one is there, no rule says.
            if self.is_made(node, head) {
                self.open_at(node, part::LIBRARY);
                return self.children(node, &children[1..], context);
            }
            return self.declaration(node, head, children, context);
        }
        match head {
            "module" | "use" => self.module_form(node),
            "|>" => self.chain(node, context),
            CODE => self.native_code(node, children, context),
            "defop" | "defrecord" | "defenum" | "definterface" | "instance" | "derive" => {
                self.definition(node);
            }
            "with" => self.with_form(node, children, context),
            "fn" => self.function_form(node, children, context),
            "let" => self.binding_form(node, children, context),
            "if" => self.condition_form(node, children, context),
            "cond" => self.cond_form(node, context),
            "match" => self.match_form(node, children, context),
            "is" | "became?" => self.is_form(node, children, context),
            "xfade" => self.fade_form(node, context),
            "prev" => self.state_form(node, children, context),
            "readback" => self.readback_form(node, children, context),
            "hold-when" => self.hold_form(node, children, context),
            "for-each" => self.each_form(node, children, context),
            "sequence" => self.sequence_form(node, children, context),
            "states" => self.states_form(node, context),
            "state-time" => self.state_time_form(node, children, context),
            "wait" | "wait-for" | "stay" => self.waiting_form(node, head, children, context),
            "repeat" | "together" => self.group_form(node, head, children, context),
            "reset-when" | "every-when" => self.renewing_form(node, head, children, context),
            "every" => self.every_form(node, children, context),
            "pulse-every" => self.pulse_call(node, children, context),
            "entered?" => self.entered_call(node, children, context),
            "do" => self.do_form(node, children, context),
            "rel" | "vox" | "pixels" | "size-of" | "generate" | "fill" | "select" | "texel"
            | "sample" => self.raster_form(node, head, children, context),
            "camera" | "curve" | "mesh" | "fit-curve" | "draw" | "draw-strokes" | "anim"
            | "anim-at" | "fit-anim" | "draw-text" | "text" => {
                self.drawing_form(node, head, children, context);
            }
            "layout" => self.layout_form(node, children, context),
            "hud" => self.hud_form(node, children, context),
            _ if let Some(of) = Noise::of(head) => self.noise_call(node, of, children, context),
            "pose" | "project" => self.pose_call(node, head, children, context),
            // `(Model name …)` is the source, `(Model :field …)` the record (MODEL-12).
            _ if let Some(of) = self.record_of_the_library(head)
                && !unknown::names_a_source(self.tree, node) =>
            {
                self.library_record(node, of, children, context);
            }
            "Error" => self.library_record(node, self.out.error, children, context),
            "Clip" => self.library_record(node, self.out.clip(), children, context),
            "catch" => self.catch_form(node, &children[1..], context),
            "try" => self.try_form(node, &children[1..], context),
            "paper-grain" => self.grain_call(node, children, context),
            _ if let Some(of) = Vector::of(head) => {
                let parts = children[1..].to_vec();
                self.children(node, &parts, context);
                self.out.roles[node] = Role::Vector { of, parts };
            }
            _ if let Some(of) = Generic::of(head) => {
                self.generic(node, of, &children[1..], context)
            }
            _ if let Some(of) = OverScores::named(head) => {
                self.over_scores(node, of, &children[1..], context);
            }
            "send" | "emit" | "nothing" | "when" | "output" => {
                self.effect(node, head, children, context);
            }
            "defisland" => self.island_form(node, context),
            "port" => self.port_form(node, children, context),
            "control" => self.control_form(node, children, context),
            "fired?" => self.fired_form(node, children),
            "merge" => self.merge_form(node, &children[1..], context),
            "ok?" | "ready?" | "age" | "position" => self.status_form(node, head, children),
            "texture" | "audio" | "ended?" | "duration" | "count" | "file" | "model"
                if self.look_form(node, head, children, context).is_some() => {}
            "silence" => self.silence_form(node, children, context),
            "WriteText" | "WriteImage" => self.file_to_write(node, children, context),
            "osc" => {
                let args = children[1..].to_vec();
                self.children(node, &args, context);
                self.out.roles[node] = Role::Osc(args);
            }
            _ if let Some(by) = Reader::of(head) => {
                self.reads_a_timeline(node, by, children, context);
            }
            "stored" => self.stored_call(node, children),
            "Save" => self.save_call(node, children, context),
            crate::moved::MOVED => {
                self.found("E-FORM-04", self.line(node));
                self.hole(node, part::LIBRARY);
            }
            // They are declarations on the top level alone.
            "Stored" => self.stored_elsewhere(node, children),
            _ if source::is_source(head) || head == "Timeline" => {
                // What stands behind the `:else` of a file is an expression, also here (FILE-41).
                let is_a_file =
                    crate::device::Kind::of(head).is_some_and(crate::device::Kind::has_a_path);
                let mut words = children.iter().filter_map(|&word| self.tree.keyword(word));
                if is_a_file && words.any(|word| word == ":else") {
                    self.unstated_at(node, part::LIBRARY);
                }
                // The type of the record with this name is known to nobody here (MODEL-12).
                if head == "Model" {
                    return self.nobody_knows_its_type(node, part::LIBRARY);
                }
                self.hole(node, part::LIBRARY);
            }
            "format" => self.format_form(node, children, context),
            "format-time" => self.format_time_form(node, children, context),
            _ if let Some((of, case)) = self.case_of_the_library(head) => {
                let case = Some(case);
                self.build(node, Builder { of, case }, &children[1..], context);
            }
            _ if self.is_timed(node, head)
                || self.is_dated(node, head)
                || self.is_made(node, head)
                || self.is_of_a_text(node, head) =>
            {
                self.children(node, &children[1..], context);
            }
            _ if let Some(of) = Stateful::of(head) => {
                self.stateful_call(node, of, children, context);
            }
            _ if collections::is_of_collections(head) => {
                self.operation(node, head, children, context)
            }
            _ => match Op::of(head) {
                Some(op) => {
                    self.out.roles[node] = Role::Operator(op);
                    self.children(node, &children[1..], context);
                }
                None => self.unknown_name(node, head),
            },
        }
    }

    /// The enum of the library that has a case of this name, and the number of the case: a day of the week (TIME-26) or
    /// what a key of a piano does (DEVICE-38).
    fn case_of_the_library(&self, name: &str) -> Option<(usize, usize)> {
        let of_a_weekday = civil::weekday(name).map(|case| (self.out.weekday, case));
        of_a_weekday.or_else(|| case_of_an_input(name).map(|(of, case)| (self.out.input(of), case)))
    }

    fn children(&mut self, node: usize, children: &[usize], context: Context) {
        self.steps.push(Step::Leave(node));
        for &child in children.iter().rev() {
            self.steps.push(Step::Enter(child, context));
        }
    }

    fn name_or_value(&mut self, node: usize, text: &'a str, context: Context) {
        let name = match leaf::kind(text) {
            Kind::Name => text,
            // A field path refers to the name before its first point (LET-07).
            Kind::FieldPath => match name_before(text) {
                Some(name) => name,
                None => return self.hole(node, part::NAMELESS_PATH),
            },
            Kind::Blank => {
                self.out.blanks.insert(node);
                let place = self.place(node);
                self.out.effects.holes.push(place);
                self.under_a_hole(node);
                return self.no_value(node);
            }
            Kind::NoNumber if self.may_read_a_leaf(node) => return self.hole(node, part::LIBRARY),
            // READ-20, READ-21, READ-23.
            Kind::NoNumber => {
                self.found("E-BLATT-01", self.line(node));
                return self.apart(node, &[], context);
            }
            _ => {
                self.out.roles[node] = Role::Literal;
                return self.out.order.push(node);
            }
        };
        if let Some(used) = self.resolve(node, name, context, false) {
            self.out.roles[node] = Role::Name(used);
            return self.out.order.push(node);
        }
        match self.defined(node, name) {
            Some(meaning) => self.meant(node, meaning, &[], context),
            None if module::is_prefixed(name) => self.apart(node, &[], context),
            // REC-16 for the cases and the records of the library that it has as a program would, too.
            None if is_built_by_the_library(name) => {
                self.out.roles[node] = Role::BareBuilder;
                self.out.order.push(node);
            }
            // What a name means that nothing binds, the language or the part of its name says.
            None => self.given_name(node, name),
        }
    }
}

/// Whether what stands here and is no form, and no name that something binds, means nothing: brackets, and a word with a
/// prefix that its module does not see (MOD-23). What it sees nobody knows where a `use` of it names a module that is not
/// there (MOD-52): there the word is one that nothing binds.
fn means_nothing(tree: &Tree<'_>, node: usize) -> bool {
    let is_unseen = |word| module::is_prefixed(word) && tree.nodes()[node].unseen().is_some();
    tree.leaf(node).is_none_or(is_unseen)
}

/// Whether the library has a record or a case with this name.
fn is_built_by_the_library(name: &str) -> bool {
    name == "Error"
        || civil::weekday(name).is_some()
        || case_of_an_input(name).is_some()
        || Input::record(name).is_some()
        || Generic::of(name).is_some_and(|of| of.case().is_some())
}

/// The name before the first point of a field path (LET-07); none where no name stands there.
pub(crate) fn name_before(path: &str) -> Option<&str> {
    let before = path.split('.').next().unwrap_or("");
    (!before.is_empty() && leaf::kind(before) == Kind::Name).then_some(before)
}

/// For each node the place after the last node in it. Found once: a walk down for each
/// `reset-when` in each tick would make a tick quadratic in the depth of a program.
fn ends(tree: &Tree<'_>) -> Vec<usize> {
    let nodes = tree.nodes();
    let mut ends = vec![0; nodes.len()];
    for id in (0..nodes.len()).rev() {
        // The `fn` of a clip that stands beside a form lies behind all that its text holds.
        let clip = tree.clips(id).and_then(|clips| Some(clips.last()?.1));
        let last = clip.or_else(|| tree.children(id).last().copied());
        ends[id] = last.map_or(id + 1, |last| ends[last]);
    }
    ends
}

/// The chains of `|>` in a program that are written as DEFOP-31 shows it, but for those inside others, and the forms with
/// the head `defnative`.
pub(crate) fn chains_and_natives(tree: &Tree<'_>, modules: &Modules) -> (Vec<usize>, Vec<usize>) {
    let mut walk = Walk::new(tree, modules, Size::Unknown, &ends(tree));
    walk.through(&HashSet::new());
    (walk.out.chains, walk.out.natives)
}

/// Resolves the names of a program that the engine has read. A program with no node has an empty `main`
/// (TICK-04).
pub(crate) fn resolve(tree: &Tree<'_>, modules: &Modules, size: Size) -> Scoped {
    resolve_with(tree, modules, size, &ZoneReads::new())
}

/// The same where these nodes read the time zone of the computer, as their types say.
pub(crate) fn resolve_with(
    tree: &Tree<'_>,
    modules: &Modules,
    size: Size,
    zone_reads: &ZoneReads,
) -> Scoped {
    resolve_beside(tree, modules, size, zone_reads, &HashMap::new())
}

/// The same where these names are like holes, which a definition has that is not here (FIND-12).
pub(crate) fn resolve_beside(
    tree: &Tree<'_>,
    modules: &Modules,
    size: Size,
    zone_reads: &ZoneReads,
    holes: &HashMap<String, bool>,
) -> Scoped {
    let ends = ends(tree);
    let words = (0..tree.size()).filter_map(|node| tree.leaf(node));
    let words = words.map(module::without_fields);
    let missing = words.filter_map(|word| Some((word, *holes.get(word)?)));
    let missing: HashMap<&str, bool> = missing.collect();
    // What the first word of a pattern would define, nothing defines.
    let new = |patterns: HashSet<usize>| {
        let mut walk = Walk::new(tree, modules, size, &ends);
        walk.out.zone_reads.clone_from(zone_reads);
        walk.definitions.missing.clone_from(&missing);
        walk.definitions.in_patterns = patterns;
        walk
    };
    let mut walk = new(HashSet::new());
    walk.through(&HashSet::new());
    // What the name of a definition means that the checker does not meet, only its uses say.
    let mut unmet = walk.unmet_definitions();
    unmet.extend(walk.unmet_instances());
    if !unmet.is_empty() {
        walk = new(walk.definitions.in_patterns);
        walk.through(&unmet);
    }
    // What a step is for its sequence, only the whole program says.
    let sequences = walk.out.sequences(tree);
    if !sequences.is_empty() {
        walk = new(walk.definitions.in_patterns);
        walk.out.sequences = sequences;
        walk.through(&unmet);
    }
    if !walk.out.rewrites.is_empty() || !walk.out.clips.is_empty() {
        return walk.out;
    }
    walk.after()
}

impl<'t, 'a> Walk<'t, 'a> {
    fn new(tree: &'t Tree<'a>, modules: &'t Modules, size: Size, ends: &[usize]) -> Walk<'t, 'a> {
        let count = tree.nodes().len();
        Walk {
            tree,
            modules,
            out: Scoped {
                roles: vec![Role::Other; count],
                order: Vec::new(),
                bindings: Vec::new(),
                uses: Vec::new(),
                on_circle: Vec::new(),
                findings: Vec::new(),
                unmeasured: Vec::new(),
                lacks_an_output: false,
                may_show: Vec::new(),
                unsettled: Vec::new(),
                given_in_two_modules: Vec::new(),
                like_holes: HashMap::new(),
                of_types: Vec::new(),
                texels: Vec::new(),
                vertices: Vec::new(),
                keys: Vec::new(),
                eager: Vec::new(),
                unstated: None,
                open: None,
                places: Vec::new(),
                placeless: None,
                of_all: OnceLock::new(),
                under_unknown: Vec::new(),
                beside_holes: Vec::new(),
                functions: Vec::new(),
                captures: HashMap::new(),
                gathering: HashSet::new(),
                functions_of_nobody: Vec::new(),
                defined: Vec::new(),
                no_cases: HashSet::new(),
                doubled_cases: HashSet::new(),
                of_any_type: HashSet::new(),
                holes: HashSet::new(),
                of_holes: HashMap::new(),
                doubled: Vec::new(),
                brought_twice: Vec::new(),
                first_operators: HashMap::new(),
                rewrites: HashSet::new(),
                clips: HashMap::new(),
                bare: Vec::new(),
                misread: None,
                chains: Vec::new(),
                natives: Vec::new(),
                inits: Vec::new(),
                effects: Effects::default(),
                outside: Outside::default(),
                ends: ends.to_vec(),
                cell_names: vec![None; count],
                timed: HashSet::new(),
                state_of_elements: Vec::new(),
                starts_over_holes: Vec::new(),
                state_inside: Vec::new(),
                defops: Vec::new(),
                variables: Vec::new(),
                interfaces: Vec::new(),
                unread_signs: Vec::new(),
                maybe_given: Vec::new(),
                slower: Vec::new(),
                sites: HashMap::new(),
                makes_ids: false,
                zone_reads: ZoneReads::new(),
                fonts: HashMap::new(),
                defaults: HashSet::new(),
                stand_ins: HashMap::new(),
                size,
                delegates: HashSet::new(),
                may_be_on_the_gpu: Vec::new(),
                missed_pools: HashSet::new(),
                unsure_loops: Vec::new(),
                scales: HashMap::new(),
                resizes: HashMap::new(),
                blanks: BTreeSet::new(),
                blank_fields: BTreeSet::new(),
                leaves_a_lamp_open: false,
                unfinished: HashSet::new(),
                miswritten: HashSet::new(),
                unbound: HashSet::new(),
                types: Vec::new(),
                option: 0,
                result: 0,
                weekday: 0,
                error: 0,
                equalities: Vec::new(),
                binds_values: false,
                versions: false,
                faces: Faces::default(),
                of_a_value: None,
                sequences: Sequences::default(),
            },
            frames: Vec::new(),
            sight: HashMap::new(),
            out_of_sight: Vec::new(),
            steps: Vec::new(),
            definitions: Definitions::default(),
            wrong: HashMap::new(),
            no_words: Vec::new(),
            of_nobody: HashSet::new(),
            methods: HashMap::new(),
            given: HashMap::new(),
            unknown: HashSet::new(),
            starts: Vec::new(),
            pools: 0,
            fns: Vec::new(),
            keys: 0,
            pure: 0,
            sites: Vec::new(),
            delegates: HashSet::new(),
            meant: HashSet::new(),
            opened: 0,
            untyped: Vec::new(),
            unknown_cases: Vec::new(),
        }
    }

    /// Reads the definitions, whose names hold everywhere, and walks over the program. The checker does not
    /// meet these definitions and instances.
    fn through(&mut self, unmet: &HashSet<usize>) {
        self.gather_definitions(unmet);
        self.outside();
        self.define(unmet);
        self.types_of_ports();
        let tree = self.tree;
        let tops = tree.tops().iter().chain(tree.values()).rev();
        self.steps = tops
            .map(|&top| Step::Enter(top, Context::default()))
            .collect();
        self.walk();
    }

    /// What only the whole program shows.
    fn after(mut self) -> Scoped {
        let (tree, modules) = (self.tree, self.modules);
        self.names_of_definitions();
        self.types_of_texels();
        self.circles();
        self.purity();
        self.of_sequences();
        self.times_of_states();
        self.own_signs();
        self.hints_of_for_each();
        self.rasters();
        self.state_in_delegates();
        self.start_values();
        self.edges_by_hand();
        self.histories_of_outer_names();
        self.stateful_in_branches();
        self.readers();
        self.sources();
        self.desk();
        self.devices();
        self.types_at_devices();
        self.holes_in_declarations();
        self.stored();
        self.values_of_keys();
        self.clips_that_read_their_track();
        self.of_modules();
        self.effects();
        let holes = self.definitions.holes.keys();
        let holes = holes.map(|&name| (name.to_string(), !self.names_only_a_type(name)));
        self.out.like_holes = holes.collect();
        let mut out = self.out;
        time::add(tree, &mut out);
        identity::add(tree, modules, &mut out);
        messages::add(tree, &mut out);
        out.eager = eager::eager(tree, &out);
        out.captures = function::captures(&out);
        out.gathering = gathering::gathering(tree, &out);
        for binding in out.bindings.iter().filter(|binding| binding.looked) {
            out.cell_names[binding.expression] = Some((binding.name, binding.shows_its_cell));
        }
        out
    }
}
