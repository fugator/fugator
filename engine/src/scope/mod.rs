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
//! - [`defop`]: definitions, their signatures and their calls (`52-defop`);
//! - [`each`]: `for-each` (`48-for-each`);
//! - [`collections`]: lists, pools and the operations over collections (`64-collections`);
//! - [`raster`]: `rel`, `vox`, `size-of` and `generate`, and what computes on the GPU
//!   (`67-rasters`, `66-gpu`);
//! - [`interface`]: interfaces, their instances and `derive` (`59-interfaces`);
//! - [`record`]: records and enums, what builds a value of one, and `with` (`56-records`);
//! - [`matching`]: `match`, its patterns (`58-match`) and `xfade` (`63-transitions`);
//! - [`modules`]: `module`, `use` and the names a module does not see (`70-modules`);
//! - [`purity`]: where state arises over the calls (`53-purity`);
//! - [`effect`]: `send`, `emit`, `output`, `(nothing)` and `when` (`62-effects`);
//! - [`island`]: `defisland` (`60-islands`);
//! - [`port`]: `port`, and what goes in and out of an island (`61-ports`);
//! - [`source`]: Controls, triggers and devices, `control` and `fired?` (`72-sources`);
//! - [`stored`]: `Stored`, `stored` and `Save` (`65-stored`);
//! - [`time`]: `now`, `tick-dt`, `tick-rate`, `seconds` and `cycle` (`74-time`);
//! - [`identity`]: `random`, `new-id`, `id-of`, `hash` and `hash-float` (`75-identity`);
//! - [`unknown`]: what nobody knows, over which the walk passes (ADR-0010, `TICK-05`);
//! - [`eager`]: which bindings a tick computes though nobody reads them (`INCR-01`, `INCR-27`).
//!
//! The walk is in reading order and keeps its own stack, so that no program, however deep, makes
//! it recurse (ADR-0053 sentence 5). It stops at the first node whose part the engine lacks, and
//! passes over what nobody knows (ADR-0010, TICK-05; `scope/unknown.rs`).
//!
//! Where no rule says what the checker reports, it names a reason to stop instead (ADR-0054
//! sentence 5, `AGENTS.md` rule 26). The file of a part says what its reasons are.

mod branch;
mod collections;
mod defop;
mod each;
mod eager;
mod effect;
mod function;
mod identity;
mod interface;
mod island;
mod matching;
mod modules;
mod names;
mod port;
mod purity;
mod raster;
mod record;
mod renew;
mod shown;
mod small;
mod source;
mod state;
mod stored;
mod time;
mod unknown;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::calls;
use crate::collection::{Operation, PoolKind};
use crate::column::Names;
use crate::effect::Goal;
use crate::hints;
use crate::identity::Maker;
use crate::leaf::{self, Initial, Kind};
use crate::library::Vector;
use crate::module::{self, Modules};
use crate::op::Op;
use crate::part;
use crate::port::Outside;
use crate::read::{Bracket, Item, Tree};
use crate::reading::Reading;
use crate::time::{Moment, Timed};
use crate::{Finding, Size};
use defop::Header;
use effect::Effects;
use purity::Named;
use raster::GpuBody;
use record::Builder;
use shown::Shown;

pub(crate) use collections::{COLLECTION_FINDINGS, Kinds, kinds};
pub(crate) use defop::{Declared, Defop};
pub(crate) use function::FN_FINDINGS;
pub(crate) use interface::{Interface, Variable};
pub(crate) use matching::MATCH_ENTRY;
pub(crate) use names::{CIRCLE, NAMES};
pub(crate) use raster::{GPU_BODIES, RASTER_TYPES};
pub(crate) use record::{Defined, Equality, KEYWORD_AS_VALUE, Parts, RECORD_FINDINGS};
pub(crate) use shown::{Dimensions, Texel};
pub(crate) use source::{declared_name, values_compute};
use state::CIRCLE_THROUGH_PREV;
pub(crate) use state::MANY_FINDINGS;

/// The reason to stop where a name begins beyond ASCII and no rule says whether with a capital or a
/// small letter (`leaf::initial`).
pub(crate) const LETTERS: &str = "capital and small letters";

/// The names of the seventeen core forms, which no program binds (LET-10).
pub(crate) const CORE_FORMS: [&str; 17] = [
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

/// The core forms and the heads of rewrites (kern 1.1 and 1.2, LET-11): no stage of a chain
/// (DEFOP-32), but for `for-each` (DEFOP-31).
pub(crate) const KERN_FORMS: [&str; 24] = [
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
    "frame",
    "try",
    "when",
    "hold-when",
    "every",
    "xfade",
    "derive",
    "|>",
];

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
    /// A `pulse-every` that counts to `n` (EVERY-14): the call, or the `n` of an `every`.
    Pulse(u32),
    /// `(entered?)`: the branch of an `if` that is its context, none on the top level
    /// (ENTER-02, ENTER-03), and the innermost `every-when` in whose body it stands inside that
    /// context (ENTER-08).
    Entered {
        branch: Option<usize>,
        reader: Option<usize>,
    },
    /// A call of `(entered?)` or `pulse-every` with arguments it does not take (DEFOP-34).
    Misused,
    /// Not written as its form says (FORM-01), or without an argument it needs (DEFOP-34).
    Broken,
    /// `(nothing)`, also the one that `when` stands for (EFFECT-03, EFFECT-18).
    Nothing,
    /// A `send` with its value (PORT-13).
    Send { value: usize, goal: Goal },
    /// Another call of the type `Unit` (EFFECT-19) that the engine does not compute.
    Act,
    /// A reader of a port (PORT-13): this one of [`Outside::reads`]; for an input the leaf of its
    /// name, the expression of its binding.
    Read(usize),
    /// `(count e)` over the events that `e` gives.
    Count(usize),
    /// A declaration on the top level that the engine reads: for a Control this one of
    /// [`Sources::controls`](crate::source::Sources).
    Source(Option<usize>),
    /// A `Stored` on the top level: this one of [`Outside::stored`].
    Stored(usize),
    /// `(stored x)` (STORE-01): the leaf of the name, and which one of [`Outside::stored`] has it.
    Content { name: usize, of: Option<usize> },
    /// `(Save x value)`: the name as at [`Role::Content`], and the value.
    Save {
        name: usize,
        of: Option<usize>,
        value: usize,
    },
    /// `(fired? t)`: this one of [`Outside::reads`]; none where no name of a trigger stands in it.
    Fired(Option<usize>),
    /// `now`, `tick-dt` or `tick-rate` (TIME-03, TIME-04, ISLAND-30), also at the head of a field
    /// path.
    Moment(Moment),
    /// A call of `seconds` or `cycle` over the other children (TIME-09, TIME-12).
    Timed(Timed),
    /// A call of a function of `75-identity` over the other children.
    Make(Maker),
    /// A `defisland` on the top level: this one of [`Outside::islands`].
    Island(usize),
    /// A `defop` on the top level or a method in an instance: this one of [`Scoped::defops`]. It
    /// gives no value and is no expression of `main` (TICK-03).
    Defop(usize),
    /// A definition of a type or an interface on the top level, an instance or a `derive`: it gives
    /// no value and is no expression of `main` (REC-14, IFACE-06).
    Definition,
    /// A value of a record is built (REC-01): its type, and each value with the number of the field
    /// before it, in the order of the fields where every field has its value once.
    Record {
        of: usize,
        values: Vec<(Option<usize>, usize)>,
        complete: bool,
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
    Param(Declared),
    /// A call of a `defop` with its arguments in the order of its parameters, and the context it
    /// stands in, as for [`Role::Entered`].
    Call {
        defop: usize,
        args: Vec<usize>,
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
    /// The leaf of a binder of a `for-each`, the expression of its binding: its collection, none
    /// for the index.
    Element(Option<usize>),
    /// A list with its elements (COLL-05).
    List(Vec<usize>),
    /// The empty list of a type that is written (COLL-60).
    Empty(Declared),
    /// A call of an operation over collections (COLL-01): its arguments, and its options, each with
    /// the leaf of its keyword and its value.
    Operation {
        of: Operation,
        args: Vec<usize>,
        options: Vec<(usize, usize)>,
    },
    /// A pool (COLL-14): the type of its values, how many places it has and the function that fills
    /// them.
    Pool {
        of: Declared,
        capacity: Option<usize>,
        init: Option<usize>,
        kind: PoolKind,
    },
    /// What nobody knows: nothing under it is read (ADR-0010).
    Unknown,
    /// A `prev` that looks back at what nobody knows, and its start value.
    PrevOfUnknown { start: Option<usize> },
    /// `(rel k)`: the size of reference times `k` (RASTER-18).
    Rel(usize),
    /// `(vox x y z)`: a size of three sides (RASTER-20).
    Vox([usize; 3]),
    /// `(size-of r)`: the size of a raster.
    SizeOf(usize),
    /// `(generate size delegate)`: a raster of this size, each texel from its place (RASTER-09).
    Generate { size: usize, delegate: usize },
    /// `(select c a b)`: for each texel that of `a` where `c` holds, else that of `b` (RASTER-35).
    Select([usize; 3]),
    /// `(texel r place)` and `(sample r place)`: what is read of a raster at a place (RASTER-42 to
    /// RASTER-49).
    Texel {
        raster: usize,
        place: usize,
        how: Reading,
    },
    /// `vec2`, `vec3`, `ivec2` or `ivec3` over these (LIB-31).
    Vector { of: Vector, parts: Vec<usize> },
}

impl Role {
    /// Whether it is a `let`, or a `do`, which stands for one (LET-14).
    pub(crate) fn is_let(&self) -> bool {
        matches!(self, Role::Body { .. })
    }

    /// Whether no rule says that it is state or that it is none: it is written wrong, or it looks
    /// back at what nobody knows.
    pub(crate) fn may_be_state(&self) -> bool {
        matches!(
            self,
            Role::Misused | Role::Broken | Role::PrevOfUnknown { .. }
        )
    }

    /// Whether it is one of the forms of rasters, or a vector, which is a place in one.
    pub(crate) fn is_of_rasters(&self) -> bool {
        matches!(
            self,
            Role::Rel(_)
                | Role::Vox(_)
                | Role::SizeOf(_)
                | Role::Generate { .. }
                | Role::Select(_)
                | Role::Texel { .. }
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
    /// (EVERY-14, FADE-30, FADE-41).
    pub(crate) fn cells(&self) -> usize {
        match self {
            Role::Pulse(_) => 1,
            Role::Fade { time, resets, .. } => usize::from(time.is_some()) + usize::from(*resets),
            Role::Operation {
                of: Operation::Retain,
                ..
            } => 1,
            _ => 0,
        }
    }

    /// Whether it is a list, or goes over a collection: none of these is small (INCR-17).
    fn is_over_a_collection(&self) -> bool {
        matches!(
            self,
            Role::List(_)
                | Role::Empty(_)
                | Role::Operation { .. }
                | Role::Pool { .. }
                | Role::ForEach { .. }
        )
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
    /// The name at this node, which the language gives a value: the model does not know where its
    /// cell is (box `time-values`).
    Given(usize),
}

/// A name a `let` binds.
#[derive(Debug)]
pub(crate) struct Binding {
    /// The leaf of the name.
    pub(crate) name: usize,
    /// Its `let`, the `fn` or `defop` whose parameter it is, the `for-each` whose binder, or the branch
    /// of a `match` or an `xfade` whose pattern it stands in.
    form: usize,
    /// A `prev` looks back at it: it has a cell.
    pub(crate) looked: bool,
    /// Its expression; for a parameter or a name in a pattern its leaf, which gets its value.
    pub(crate) expression: usize,
    /// What it reads: its expression, or for a name in a pattern the value that is matched.
    pub(crate) reads: usize,
    /// The binding in whose expression its `let` stands.
    outer: Option<usize>,
    /// Another binding of the same `let` has this name (LET-02).
    pub(crate) twice: Option<usize>,
}

impl Binding {
    /// The form that binds the name.
    pub(crate) fn form(&self) -> usize {
        self.form
    }
}

/// What state arises for each element in the body of a `for-each`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ElementState {
    None,
    /// Only the bit of the element, or of a branch, that the bare name of a `defop` reads (FN-16).
    Named,
    /// A cell, or a bit that `(entered?)` or a call reads (EACH-12, EACH-39).
    Some,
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
    in_prev: bool,
    /// A `prev` stands between the reference and the binding whose expression it is in.
    under_prev: bool,
    /// It can mean the later name of a `let` or one further out (LET-04).
    pub(crate) ambiguous: bool,
    /// The binding whose expression the reference is in; none in a body of `main` and under `_`
    /// (LET-09).
    owner: Option<usize>,
    /// The innermost binding in whose expression the reference stands, also over `_`.
    enclosing: Option<usize>,
}

/// A program of which the engine lacks no part, with its names resolved.
#[derive(Debug)]
pub(crate) struct Scoped {
    pub(crate) roles: Vec<Role>,
    /// The expressions, each after what stands in it, and what stands before before what follows.
    pub(crate) order: Vec<usize>,
    pub(crate) bindings: Vec<Binding>,
    pub(crate) uses: Vec<Use>,
    /// For each binding, whether it lies on a circle.
    pub(crate) on_circle: Vec<bool>,
    /// The findings that need no types.
    pub(crate) findings: Vec<Finding>,
    /// Findings of one code in one line that are several for sure: a warning for each `prev` over
    /// an expression without a name (PREV-05), an `E-REIN-05` for each further place (PURE-09).
    pub(crate) repeated: Vec<Finding>,
    /// For the expression of a binding, whether it is computed with its `let` although no one may
    /// read it: a cell of its name, or one that arises in it, runs (INCR-01, INCR-27).
    pub(crate) eager: Vec<bool>,
    /// Why the findings cannot be given: no rule says what they are.
    pub(crate) unstated: Option<&'static str>,
    /// A call of an operation whose options are not whole (DEFOP-34).
    pub(crate) half_read: Option<usize>,
    /// The box of the model that the program stops at, where the checker finds no error in it.
    pub(crate) boxed: Option<&'static str>,
    /// As `boxed`, where the findings hold beside the box.
    pub(crate) open: Option<&'static str>,
    /// The effects of the program and where they stand.
    effects: Effects,
    /// The islands of the program and its ports.
    pub(crate) outside: Outside,
    /// The first part, in reading order, that nobody knows: without an error the program is not
    /// computed.
    pub(crate) unknown: Option<&'static str>,
    /// For each node the place after the last node in it: the nodes are numbered in reading
    /// order, so what lies in a node is a range.
    pub(crate) ends: Vec<usize>,
    /// For the expression of a binding with a cell, the leaf of its name.
    cell_names: Vec<Option<usize>>,
    /// For each `for-each`, what state its elements have; empty where there is none.
    pub(crate) state_of_elements: Vec<ElementState>,
    /// The `defop` on the top level and the methods of interfaces and instances, in reading order.
    pub(crate) defops: Vec<Defop>,
    /// The defaults of their parameters, which stand in the definitions (DEFOP-30).
    defaults: HashSet<usize>,
    /// The variables of the types in their signatures (TYPE-08).
    pub(crate) variables: Vec<Variable>,
    /// The interfaces, in reading order.
    pub(crate) interfaces: Vec<Interface>,
    /// Among them that of the library which `lerp` needs, where the program names it.
    pub(crate) lerp: Option<usize>,
    /// An instance is a second one, or a method of one does not fit (IFACE-05, IFACE-09): whether
    /// what is in it has findings of its own, no rule says.
    pub(crate) wrong_instances: bool,
    /// For each node the innermost `every-when` in whose body it stands, also through a `fn`; empty
    /// where the program does not read the time (EVERY-07).
    pub(crate) slower: Vec<Option<usize>>,
    /// The call sites of `random`, `new-id` and the operators of the program (RAND-02), where it
    /// calls one of the first two; or why it has none.
    pub(crate) sites: Result<HashMap<usize, String>, &'static str>,
    /// The islands and declarations on the top level, and the definitions there that are not read:
    /// no expressions of `main` either (TICK-03, TICK-05).
    unread: HashSet<usize>,
    /// The size of the device `main` writes to (RASTER-16).
    pub(crate) size: Size,
    /// The `fn` that are the delegates of a `generate`, each with the dimensions of its size.
    pub(crate) delegates: HashMap<usize, Dimensions>,
    /// The bodies that compute on the GPU, and those their calls reach.
    pub(crate) gpu_bodies: Vec<GpuBody>,
    /// Each `fn` beside the value of a name that a GPU body reads, and the bodies its calls reach: for
    /// the model they are GPU bodies, too.
    pub(crate) beside_gpu_bodies: Vec<usize>,
    /// The records and enums, in reading order.
    pub(crate) types: Vec<Defined>,
    /// Whether each of them has `=`.
    equalities: Vec<Equality>,
    /// It is one of several versions of a program.
    pub(crate) versions: bool,
    /// What the text shows of its rasters.
    shown: Shown,
    /// For each node the kinds a collection there can have, before the types are known; empty where no
    /// pool lies on the GPU.
    pub(crate) kinds: Vec<Kinds>,
    /// For each `defop`, whether it has a finding where it is lifted; empty without a raster.
    pub(crate) not_lifted: Vec<bool>,
}

impl Scoped {
    /// Takes over the names of the types that the programs before it define alike, so that a value of
    /// one is a value of the other, and adds those that none of them has.
    pub(crate) fn name_as(&mut self, before: &mut Vec<Rc<Names>>) {
        let mut own = Vec::new();
        for of in &mut self.types {
            match before.iter().find(|&names| *names == of.names) {
                Some(names) => of.names = Rc::clone(names),
                None => own.push(Rc::clone(&of.names)),
            }
        }
        before.append(&mut own);
    }

    /// The expressions of `main`: the forms on the top level that are no definition (TICK-03) and
    /// no declaration (TICK-05).
    pub(crate) fn main(&self, tree: &Tree<'_>) -> Vec<usize> {
        let tops = tree.tops().iter().copied();
        tops.filter(|&top| {
            !matches!(self.roles[top], Role::Defop(_) | Role::Definition)
                && !self.unread.contains(&top)
                && !unknown::declares(tree, top)
        })
        .collect()
    }

    /// Whether a node with such a role stands in a branch of a `match`.
    pub(crate) fn in_a_match(&self, wanted: impl Fn(&Role) -> bool) -> bool {
        // The nodes are in reading order: where the outermost branch around a node ends.
        let mut end = 0;
        self.roles.iter().enumerate().any(|(node, role)| {
            if matches!(role, Role::Branch { fade: None, .. }) {
                end = end.max(self.ends[node]);
            }
            node < end && wanted(role)
        })
    }

    /// Whether something in the node, or it itself, is a part that nobody knows.
    pub(crate) fn holds_unknown(&self, node: usize) -> bool {
        let mut roles = self.roles[node..self.ends[node]].iter();
        roles.any(|role| matches!(role, Role::Unknown | Role::PrevOfUnknown { .. }))
    }

    /// Whether the node stands under `:init` in the head of an island.
    pub(crate) fn is_in_a_head(&self, node: usize) -> bool {
        let init = self.outside.head_at(node);
        init.is_some_and(|init| node < self.ends[init])
    }

    /// Whether the node is the default of a parameter, which stands in the definition and not in
    /// the call that leaves it out (DEFOP-30).
    pub(crate) fn is_default(&self, node: usize) -> bool {
        self.defaults.contains(&node)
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
        self.cell_names[expression]
    }
}

/// Where a part of the walk stands.
#[derive(Clone, Copy, Default)]
struct Context {
    owner: Option<usize>,
    enclosing: Option<usize>,
    under_prev: bool,
    /// The innermost branch of an `if` or an `xfade` around.
    branch: Option<usize>,
    /// The innermost `every-when` inside that branch in whose body the walk is.
    reader: Option<usize>,
    /// The innermost branch of an `if` around, also one outside the `fn` the walk is in, where
    /// `branch` begins anew.
    through: Option<usize>,
    /// Whether a branch of an `if` is around, which may rest while a body of a `for-each` never
    /// does.
    rests: bool,
}

enum Step {
    Enter(usize, Context),
    Leave(usize),
    /// A method of an instance.
    Method(usize),
    /// A branch of a `match` or an `xfade`: its bracket, the value, the context of the form, and
    /// that `xfade`.
    Branch(usize, usize, Context, Option<usize>),
    /// The expressions of this many pairs of a `let` are behind.
    Ready(usize, usize),
    Body(usize),
    Exit(usize),
    /// What follows is in the start value that begins with this node.
    Start(usize),
    /// The start value is behind.
    Started,
    /// What follows is in the body of this `fn`.
    Function(usize),
    /// The body of the `fn` is behind.
    FunctionDone,
    /// The collections of this `for-each` are behind.
    Elements(usize, Context),
}

/// A `let` the walk is in.
struct Frame {
    /// The number of pairs whose names have their value (LET-06).
    ready: usize,
    in_body: bool,
    /// The names it binds, with their bindings.
    names: Vec<usize>,
}

struct Walk<'t, 'a> {
    tree: &'t Tree<'a>,
    modules: &'t Modules,
    /// The words the walk read as the name of a definition or as one that nothing binds, among those
    /// that mean what their module does not see.
    meant: HashSet<usize>,
    out: Scoped,
    frames: Vec<Frame>,
    /// For each name the bindings of it in sight, the innermost last: frame, pair, binding.
    sight: HashMap<&'a str, Vec<(usize, usize, usize)>>,
    steps: Vec<Step>,
    /// The start values the walk is in, the outermost first.
    starts: Vec<usize>,
    /// How many `E-REIN-05` there are.
    in_starts: usize,
    /// The names the `defop` define, each with its `defop`; none where the engine does not read
    /// it, or where the name is defined twice. A name of a `defop` holds in the whole program
    /// (DEFOP-07).
    defined: HashMap<&'a str, Result<usize, &'static str>>,
    /// The core forms that a `defop` has as its name (LET-10).
    core_names: HashSet<&'a str>,
    /// The definitions on the top level that are not read, by their node.
    unread: HashMap<usize, Header>,
    /// How many definitions each name of an operator has, and whether one of them is a method.
    namings: HashMap<&'a str, (usize, bool)>,
    /// The interfaces by their names (REC-14); none where the engine does not know which one is
    /// meant.
    interfaces: HashMap<&'a str, Result<usize, &'static str>>,
    /// For each instance, its methods.
    methods: HashMap<usize, Vec<usize>>,
    /// Each `derive` of `Eq` that is not the first for a record, with its type.
    derives: Vec<(usize, Declared)>,
    /// The types that records and enums define, by their names, which hold in the whole program
    /// (REC-14); none where the engine does not know which one is meant.
    types: HashMap<&'a str, Result<usize, &'static str>>,
    /// The names that build a value: those of the records and of the cases.
    builders: HashMap<&'a str, Result<Builder, &'static str>>,
    /// The `fn` the walk is in, the outermost first, and each `for-each` in whose `:key` it is:
    /// no state arises in either (FN-02, COLL-58).
    fns: Vec<usize>,
    /// How many places the `fn` around the states of a program have together.
    in_fns: usize,
    /// Each call and bare name of a `defop` in a start value or a `fn`, and each bare name.
    named: Vec<Named>,
    /// What stands in each `generate` as its delegate.
    delegates: HashSet<usize>,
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
        self.tree.nodes()[node].line
    }

    fn unstated(&mut self, reason: &'static str) {
        self.out.unstated.get_or_insert(reason);
    }

    /// The model is not determined here: without an error, the engine stops, too.
    fn open(&mut self, reason: &'static str) {
        self.out.open.get_or_insert(reason);
    }

    fn walk(&mut self) -> Result<(), &'static str> {
        while let Some(step) = self.steps.pop() {
            match step {
                Step::Enter(node, context) => self.enter(node, context)?,
                Step::Leave(node) => self.out.order.push(node),
                Step::Method(node) => self.operator(node),
                Step::Branch(node, value, context, fade) => {
                    self.branch_of_a_match(node, value, context, fade)?
                }
                Step::Ready(frame, pairs) => self.frames[frame].ready = pairs,
                Step::Body(frame) => self.frames[frame].in_body = true,
                Step::Start(start) => self.starts.push(start),
                Step::Started => {
                    self.starts.pop();
                }
                Step::Function(node) => self.fns.push(node),
                Step::FunctionDone => {
                    self.fns.pop();
                }
                Step::Elements(node, context) => self.elements(node, context),
                Step::Exit(frame) => {
                    for binding in std::mem::take(&mut self.frames[frame].names) {
                        let name = self.leaf(self.out.bindings[binding].name).expect("a name");
                        self.sight.get_mut(name).expect("it is in sight").pop();
                    }
                }
            }
        }
        Ok(())
    }

    fn enter(&mut self, node: usize, context: Context) -> Result<(), &'static str> {
        let tree = self.tree;
        let (bracket, children) = match &tree.nodes()[node].item {
            Item::Leaf(text) => return self.name_or_value(node, text, context),
            Item::Seq { bracket, children } => (*bracket, children),
        };
        match bracket {
            Bracket::Square => {
                self.list(node, children, context);
                return Ok(());
            }
            Bracket::Curly => return self.pass_over(node, part::MAPS),
            Bracket::Round => {}
        }
        let Some(head) = children.first().and_then(|&k| self.leaf(k)) else {
            return self.pass_over(node, part::HEADLESS);
        };
        match leaf::kind(head) {
            Kind::Name => {}
            // A field path at the head is no name that a `let` binds (20-expressions).
            Kind::FieldPath => return self.pass_over(node, part::UNKNOWN),
            _ => return self.pass_over(node, part::HEADLESS),
        }
        // A declaration, whatever is defined: a call on the top level whose head begins with a
        // capital letter (TICK-05).
        if tree.tops().binary_search(&node).is_ok() {
            match leaf::initial(head) {
                Initial::Capital if source::is_source(head) => {
                    self.source_form(node, children, context);
                    return Ok(());
                }
                Initial::Capital if head == "Stored" => {
                    return self.stored_form(node, children, context);
                }
                // What it saves there, no rule says (TICK-05).
                Initial::Capital if head == "Save" => {
                    self.not_read(node, part::LIBRARY);
                    return Ok(());
                }
                Initial::Capital if matches!(head, "Keep" | "Moved") => {
                    self.not_read(node, part::HINTS);
                    return Ok(());
                }
                Initial::Capital => return self.declaration(node, head, &children[1..]),
                Initial::Unsaid => return Err(LETTERS),
                Initial::Small | Initial::Neither => {}
            }
        }
        // A core form is meant at the head whatever is bound (LET-10); every other name is a name
        // like any other, and a binding hides it (LET-08, LET-11).
        if !CORE_FORMS.contains(&head)
            && let Some(used) = self.resolve(children[0], head, context, false)
        {
            self.call_of_a_value(node, used, children, context);
            return Ok(());
        }
        // A `defop` hides what is built in and what the library names (DEFOP-08).
        if !CORE_FORMS.contains(&head)
            && let Some(&defop) = self.defined.get(head)
        {
            let defop = defop?;
            return self.call(node, defop, children, context);
        }
        // A type or a case hides a name of the library (MOD-30).
        if !CORE_FORMS.contains(&head)
            && let Some(&builder) = self.builders.get(head)
        {
            self.build(node, builder?, &children[1..], context);
            return Ok(());
        }
        if module::is_prefixed(head) {
            self.waits_for_its_prefix(node);
            return Ok(());
        }
        match head {
            "module" | "use" => {
                self.module_form(node, children);
                Ok(())
            }
            // A chain that is written as DEFOP-31 shows it stands written out already, so
            // this one is not (DEFOP-31, DEFOP-32), unless a program may bind a head of a chain.
            "|>" => self.broken_chain(node),
            "defop" => self.definition(node),
            "defrecord" | "defenum" | "definterface" | "derive" => self.type_definition(node),
            "instance" => self.instance_form(node),
            "with" => {
                self.with_form(node, children, context);
                Ok(())
            }
            "fn" => {
                self.function_form(node, children, context);
                Ok(())
            }
            "let" => self.binding_form(node, children, context),
            "if" => {
                self.condition_form(node, children, context);
                Ok(())
            }
            "match" => {
                self.match_form(node, children, context);
                Ok(())
            }
            "xfade" => {
                self.fade_form(node, children, context);
                Ok(())
            }
            "prev" => self.state_form(node, children, context),
            "readback" => self.readback_form(node, children, context),
            "for-each" => {
                self.each_form(node, children, context);
                Ok(())
            }
            "reset-when" | "every-when" => {
                self.renewing_form(node, head, children, context);
                Ok(())
            }
            "every" => self.every_form(node, children, context),
            "pulse-every" => self.pulse_call(node, children, context),
            "entered?" => self.entered_call(node, children, context),
            "do" => {
                self.do_form(node, children, context);
                Ok(())
            }
            "rel" | "vox" | "size-of" | "generate" | "select" | "texel" | "sample" => {
                self.raster_form(node, head, children, context)
            }
            _ if let Some(of) = Vector::of(head) => {
                let parts = children[1..].to_vec();
                self.children(node, &parts, context);
                self.out.roles[node] = Role::Vector { of, parts };
                Ok(())
            }
            "send" | "emit" | "nothing" | "when" | "output" => {
                self.effect(node, head, children, context)
            }
            "defisland" => {
                self.island_form(node);
                Ok(())
            }
            "port" => {
                self.port_form(node, children, context);
                Ok(())
            }
            "control" => {
                self.control_form(node, children, context);
                Ok(())
            }
            "fired?" => {
                self.fired_form(node, children);
                Ok(())
            }
            "Keep" | "Moved" => {
                self.not_read(node, part::HINTS);
                Ok(())
            }
            "stored" => {
                self.stored_call(node, children);
                Ok(())
            }
            "Save" => {
                self.save_call(node, children, context);
                Ok(())
            }
            _ if self.is_timed(node, head) || self.is_made(node, head) => {
                self.children(node, &children[1..], context);
                Ok(())
            }
            "count" if self.counts_events(node, children) => {
                self.children(node, &children[1..], context);
                Ok(())
            }
            _ if Self::is_of_collections(head) => self.operation(node, head, children, context),
            _ => match Op::of(head) {
                Some(op) => {
                    self.out.roles[node] = Role::Operator(op);
                    self.children(node, &children[1..], context);
                    Ok(())
                }
                None => {
                    // A head that nobody knows is no use of a name, whichever module has it
                    // (ADR-0010).
                    self.meant.remove(&children[0]);
                    self.call_of_unbound(node, head)
                }
            },
        }
    }

    /// The findings on `draw` and what else computes on the GPU hold wherever such a call is
    /// written, also in a form that is written wrong and that the walk does not read
    /// (`66-gpu`, `77-draw`): there its part names the reason to stop. The model takes the bracket
    /// of a branch with such a name for a `draw`, too.
    fn unread_parts(&mut self) {
        for node in 0..self.out.roles.len() {
            let Item::Seq {
                bracket: Bracket::Round,
                children,
            } = &self.tree.nodes()[node].item
            else {
                continue;
            };
            let head = children.first().and_then(|&k| self.leaf(k));
            let Some(head) = head else {
                continue;
            };
            match (&self.out.roles[node], part::of_head(head)) {
                (Role::Branch { .. }, part) if matches!(head, "draw" | "draw-strokes") => {
                    self.unstated(part);
                }
                (Role::Other, part @ "draw") => self.unstated(part),
                // What a `sample` there reads, the text shows all the same (GPU-40), and that a
                // `readback` has a state (GPU-54).
                (Role::Other, _) if matches!(head, "sample" | "readback") => {
                    self.unstated(RASTER_TYPES);
                }
                _ => {}
            }
        }
    }

    fn children(&mut self, node: usize, children: &[usize], context: Context) {
        self.steps.push(Step::Leave(node));
        for &child in children.iter().rev() {
            self.steps.push(Step::Enter(child, context));
        }
    }

    fn name_or_value(
        &mut self,
        node: usize,
        text: &'a str,
        context: Context,
    ) -> Result<(), &'static str> {
        let name = match leaf::kind(text) {
            Kind::Name => text,
            // A field path refers to the name before its first point (LET-07).
            Kind::FieldPath => {
                let before = text.split('.').next().unwrap_or("");
                if before.is_empty() || leaf::kind(before) != Kind::Name {
                    return self.pass_over(node, part::NAMELESS_PATH);
                }
                before
            }
            Kind::Blank => return self.pass_over(node, part::HOLES),
            Kind::NoNumber if self.in_a_declaration(node) => {
                self.unknown_leaf(node);
                return Ok(());
            }
            _ => {
                self.out.roles[node] = Role::Literal;
                self.out.order.push(node);
                return Ok(());
            }
        };
        match self.resolve(node, name, context, false) {
            Some(used) => {
                self.out.roles[node] = Role::Name(used);
                self.out.order.push(node);
                Ok(())
            }
            None if self.defined.contains_key(name) => self.bare_name(node, name, text, context),
            None if let Some(&builder) = self.builders.get(name) => {
                self.bare_builder(node, builder?, name != text)
            }
            None if module::is_prefixed(name) => {
                self.waits_for_its_prefix(node);
                Ok(())
            }
            // What a name means that nothing binds, the language or the part of its name says.
            None => self.given_name(node, name),
        }
    }

    /// A form that is not written as its chapter says, or lacks an argument: a finding, and
    /// nothing under it is read.
    fn broken(&mut self, node: usize, code: &str) {
        self.out.roles[node] = Role::Broken;
        self.out.order.push(node);
        self.out.findings.push(finding(code, self.line(node)));
        self.conditions_unread(node);
    }

    fn all_in_line(&self, node: usize, parts: &[usize]) -> bool {
        parts.iter().all(|&k| self.line(k) == self.line(node))
    }
}

/// For each node the place after the last node in it. Found once: a walk down for each
/// `reset-when` in each tick would make a tick quadratic in the depth of a program.
fn ends(tree: &Tree<'_>) -> Vec<usize> {
    let nodes = tree.nodes();
    let mut ends = vec![0; nodes.len()];
    for id in (0..nodes.len()).rev() {
        ends[id] = match &nodes[id].item {
            Item::Seq { children, .. } => children.last().map_or(id + 1, |&last| ends[last]),
            Item::Leaf(_) => id + 1,
        };
    }
    ends
}

/// Resolves the names of a program the engine has read, or names the part of the first node, in
/// reading order, that it lacks. A program with no node has an empty `main` (TICK-04).
pub(crate) fn resolve(
    tree: &Tree<'_>,
    modules: &Modules,
    size: Size,
) -> Result<Scoped, &'static str> {
    let count = tree.nodes().len();
    let mut walk = Walk {
        tree,
        modules,
        meant: HashSet::new(),
        out: Scoped {
            roles: vec![Role::Other; count],
            order: Vec::new(),
            bindings: Vec::new(),
            uses: Vec::new(),
            on_circle: Vec::new(),
            findings: Vec::new(),
            repeated: Vec::new(),
            eager: Vec::new(),
            unstated: None,
            boxed: None,
            open: None,
            effects: Effects::default(),
            outside: Outside::default(),
            unknown: None,
            ends: Vec::new(),
            cell_names: Vec::new(),
            state_of_elements: Vec::new(),
            half_read: None,
            defops: Vec::new(),
            variables: Vec::new(),
            interfaces: Vec::new(),
            lerp: None,
            wrong_instances: false,
            slower: Vec::new(),
            sites: Ok(HashMap::new()),
            defaults: HashSet::new(),
            unread: HashSet::new(),
            size,
            delegates: HashMap::new(),
            gpu_bodies: Vec::new(),
            beside_gpu_bodies: Vec::new(),
            types: Vec::new(),
            equalities: Vec::new(),
            versions: false,
            shown: Shown::default(),
            kinds: Vec::new(),
            not_lifted: Vec::new(),
        },
        frames: Vec::new(),
        sight: HashMap::new(),
        steps: tree
            .tops()
            .iter()
            .chain(tree.values())
            .rev()
            .map(|&top| Step::Enter(top, Context::default()))
            .collect(),
        starts: Vec::new(),
        in_starts: 0,
        defined: HashMap::new(),
        core_names: HashSet::new(),
        unread: HashMap::new(),
        namings: HashMap::new(),
        interfaces: HashMap::new(),
        methods: HashMap::new(),
        derives: Vec::new(),
        types: HashMap::new(),
        builders: HashMap::new(),
        fns: Vec::new(),
        in_fns: 0,
        named: Vec::new(),
        delegates: HashSet::new(),
    };
    walk.out.ends = ends(tree);
    walk.outside()?;
    walk.define_types();
    walk.define();
    walk.walk()?;
    walk.unread_parts();
    walk.circles();
    walk.purity()?;
    walk.hints_of_for_each();
    walk.rasters();
    walk.reading_methods();
    walk.bits_of_matches();
    walk.readers();
    walk.sources();
    walk.stored();
    walk.of_modules();
    effect::add(tree, &mut walk.out);
    let called = walk.out.roles.iter().any(|role| {
        matches!(
            role,
            Role::Call { .. } | Role::Fn { .. } | Role::Bare { .. } | Role::Apply(_)
        )
    });
    let resets = |role: &Role| matches!(role, Role::Fade { resets: true, .. });
    if called || walk.out.roles.iter().any(resets) {
        calls::add(tree, &mut walk.out);
    } else {
        hints::add(tree, &mut walk.out);
    }
    let mut hinted = hints::add_elsewhere(tree, &mut walk.out);
    time::add(tree, &mut walk.out, &mut hinted);
    identity::add(tree, modules, &mut walk.out, &hinted);
    walk.out.eager = eager::eager(tree, &walk.out);
    walk.out.cell_names = vec![None; count];
    for binding in walk.out.bindings.iter().filter(|binding| binding.looked) {
        walk.out.cell_names[binding.expression] = Some(binding.name);
    }
    Ok(walk.out)
}
