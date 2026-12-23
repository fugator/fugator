//! The checker (`54-types` and the types of every other chapter): it gives each expression its type
//! and collects the findings. A name has one type for all its uses, which its expression and every
//! use fix together (TYPE-02). This file holds what the parts of the language share and the walk
//! over the expressions; each part has a file of its own:
//!
//! - [`literal`]: leaves that are values;
//! - [`operators`]: calls of the eight operators (`20-expressions`);
//! - [`library`]: calls of the names of the library over single numbers and `Bool` (`73-library`);
//! - [`names`]: names, `let` and `do` (`30-names`);
//! - [`branch`]: `if` (`35-if`);
//! - [`state`]: `prev` and its cell (`40-state`);
//! - [`renew`]: `reset-when` and `every-when` (`42-reset-when`, `44-every-when`);
//! - [`function`]: `fn` and calls of its value (`50-fn`);
//! - [`collections`]: lists, pools and the operations over them (`64-collections`);
//! - [`each`]: `for-each` (`48-for-each`);
//! - [`defop`]: definitions and their calls (`52-defop`);
//! - [`raster`]: `rel`, `vox`, `size-of`, `generate` and `select`, and what is lifted over rasters
//!   (`67-rasters`);
//! - [`on_the_gpu`]: what is found in a GPU body, and [`looped`] what a loop there makes of the
//!   texels it reads (`66-gpu`);
//! - [`readback`]: `readback` (`66-gpu`);
//! - [`interface`]: type variables and the interfaces they need (`59-interfaces`);
//! - [`record`]: what builds a record or an enum, field paths and `with` (`56-records`);
//! - [`matching`]: `match` (`58-match`);
//! - [`effect`]: `send`, `(nothing)` and `when` (`62-effects`);
//! - [`island`] and [`port`]: `defisland`, readers of ports and events (`60-islands`, `61-ports`);
//! - [`source`]: Controls, triggers and `fired?` (`72-sources`);
//! - [`time`]: times, `seconds` and `cycle` (`74-time`);
//! - [`identity`]: `random`, `new-id`, `id-of`, `hash` and `hash-float` (`75-identity`);
//! - [`swap`]: the types that a swap compares (`69-swap`);
//! - [`unknown`]: the type of what nobody knows (TYPE-06, TYPE-07, TYPE-13);
//! - [`types`]: the types themselves, and how two become one;
//! - [`later`]: what can only be told once every type that is fixed is known.
//!
//! Where no rule says what the checker reports, it names a reason to stop instead (ADR-0054
//! sentence 5, `AGENTS.md` rule 26). The first reason is the one the program stops with, so the
//! order in which the checker looks counts. The reasons of more than one part:
//!
//! - [`NUMBER_OF_FINDINGS`]: whether two findings of one type code in one line are two or one, and
//!   whether a finding of a type follows from another, at a call over a call with a finding, at an
//!   argument of a call with the wrong number of arguments, or where a value that is written into
//!   a cell does not have its type beside an expression without one. `54-types` and ADR-0063
//!   record what the model does there as a reading that no sentence says (issue #342).
//! - [`unknown::BESIDE_UNKNOWN`]: what a type is that met only that of a part nobody knows, and
//!   whether a finding on it stays (#447).
//! - [`LINE_OF_A_FINDING`]: in which line a finding of a type stands, where a call and its
//!   arguments, or a name, begin in different lines (#342, #357).
//! - [`FINDINGS_ON_PREV_AND_IF`]: what the checker reports on a `prev` or an `if`: how many hints
//!   more than two `prev` of one name give, whether two start values that are the same expression
//!   in another text are written alike (PREV-04), in which line a finding stands where the form
//!   spans two, and what is found beside a `prev` without a start value (#362).
//! - [`CODE_OF_A_FINDING`]: what is written into a cell has another type, is no bare name, and
//!   takes its type from a name; or an `if` or a `prev` that takes its type from a name stands in
//!   a body before the last expression. Here a rule does speak (PREV-12, LET-12) and the model
//!   gives the finding at the uses of the name, with another code; the engine stops because the
//!   model judges it (#362).
//!   And three places where no rule says which of two findings it is: arithmetic over a parameter
//!   whose use needs another type than a number, as in `(not (+ x x))`; a `fn` with a `prev` in it
//!   that does not have the type a signature names; and any finding where a cell gives its type to
//!   what a call of the value of a name brings (#362).
//!
//! A name brings more places of the first two. A call with a finding and a name in it that stands
//! in another line has no sure line. Where two uses of a name need two types (TYPE-03), the engine
//! gives `E-TYP-10` only for a program of one line with one name of the two types and nothing else
//! to report, and not at a call of more than two arguments. And in a program that uses names, a
//! finding of a type leaves open what follows from it for them: the engine gives it only where it
//! is the only one, no call was passed over because an argument of it has no type, no value of a
//! name with such a finding goes on into another call, and neither of two clashing types of number
//! is one that the uses of a name fix.

mod branch;
mod collections;
mod defop;
mod each;
mod effect;
mod function;
mod hidden;
mod identity;
mod interface;
mod island;
mod later;
mod library;
mod literal;
mod looped;
mod matching;
mod names;
mod on_the_gpu;
mod operators;
mod port;
mod raster;
mod readback;
mod reading;
mod record;
mod renew;
mod source;
mod state;
mod stored;
mod swap;
mod time;
mod types;
mod unknown;

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::Finding;
use crate::collection::Operation;
use crate::library::Vector;
use crate::port::Element;
use crate::read::{Item, Tree};
use crate::scope::{
    CIRCLE, COLLECTION_FINDINGS, Declared, Dimensions, FN_FINDINGS, Kinds, NAMES, RASTER_TYPES,
    RECORD_FINDINGS, Role, Scoped,
};
use effect::Sent;
use function::Functions;
use hidden::Hidden;
use later::Later;
use renew::RENEWED_CODE;
use state::Sources;
use types::{MOST_VISITED, Number, Numbers, Type, Types};
use unknown::Reading;

pub(crate) use literal::NON_FINITE;
pub(crate) use port::check;
pub(crate) use renew::RENEWED;
pub(crate) use state::PREV_OF_A_FIELD;
pub(crate) use swap::Written;
pub(crate) use types::LARGE_TYPES;

/// The reason to stop where no rule says how many findings there are.
pub(crate) const NUMBER_OF_FINDINGS: &str = "number of findings";

/// The reason to stop where no rule says in which line a finding stands.
pub(crate) const LINE_OF_A_FINDING: &str = "line of a finding";

/// The reason to stop where no rule says which code a finding has.
const CODE_OF_A_FINDING: &str = "code of a finding";

/// The reason to stop where no rule says what the checker reports on a `prev` or an `if`.
pub(crate) const FINDINGS_ON_PREV_AND_IF: &str = "findings on prev and if";

/// The reason to stop where the value of `main` is a function, or holds one.
const MAIN_FUNCTION: &str = "NR-93";

/// What the checker says to a program.
pub(crate) struct Checked {
    /// Every finding.
    pub(crate) findings: Vec<Finding>,
    /// Why the findings cannot be given: no rule says what they are.
    pub(crate) unstated: Option<&'static str>,
    /// Why the program cannot be computed although it has no error.
    pub(crate) open: Option<&'static str>,
    /// It has findings that the model may not have given before the box at which it stops.
    pub(crate) withheld: bool,
    pub(crate) typed: Typed,
    /// Whether it left out the type of a call that the model may not see: what stands around it
    /// has then not got its type from there.
    hides: bool,
    /// The bodies of the `for-each` over a pool, and those that have no type here as they read a port.
    over_pools: HashSet<usize>,
    untyped: HashSet<usize>,
    /// For what each `send` sends its type, and whether the model sees it.
    sent: HashMap<usize, (Element, bool)>,
    /// For each output of the program the type of its values, and whether the model sees it.
    pub(crate) elements: Vec<(Element, bool)>,
    /// Where another version of the program follows or comes before, the types of the values that
    /// cells can hold, by the nodes that give them ([`swap`]).
    pub(crate) held: HashMap<usize, Written>,
    /// The nodes of those values that lie on the GPU, or hold others that do.
    pub(crate) held_on_the_gpu: HashSet<usize>,
    /// The same as far as the model sees them, where that can be less ([`port`]).
    pub(crate) seen: Option<HashMap<usize, Written>>,
}

/// What a tick needs to know of the types.
#[derive(PartialEq)]
pub(crate) struct Typed {
    /// For each node, whether it is a number literal of type `Float` (NUM-08, NUM-09), or a call
    /// of an aggregate that gives one, also over nothing (COLL-50).
    pub(crate) floats: Vec<bool>,
    /// For each call and each bare name of an operator whose signature has type variables, what
    /// they stand for there: in a body, maybe a variable of the operator around it.
    pub(crate) fixed: HashMap<usize, Vec<Declared>>,
    /// The `for-each` that give `Unit`, as their bodies do (EFFECT-05).
    pub(crate) units: HashSet<usize>,
    /// The last expression of `main` and those that are sent, where the value is one on the GPU
    /// (RASTER-33).
    pub(crate) on_the_gpu: HashSet<usize>,
    /// Every `readback` that reads a value of no dimension on the GPU with the type of its start value
    /// (GPU-51).
    pub(crate) readbacks: HashSet<usize>,
    /// The `sum` that nothing is computed for where the collection is empty
    /// (`Checker::sums_on_the_gpu`).
    pub(crate) sums_on_the_gpu: HashSet<usize>,
    /// Where the program has a GPU body, the type of each expression that a name reads, and of each
    /// `prev`, if a signature can name it and it holds other values.
    pub(crate) outside: HashMap<usize, FromOutside>,
}

/// A type whose values a kernel can get from outside.
#[derive(PartialEq)]
pub(crate) enum FromOutside {
    Of(Declared),
    /// A list of vectors, which a definition cannot name yet.
    Vectors(Vector),
}

/// What the checker knows of an expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Given {
    /// It has this type.
    Typed(Type),
    /// No rule gives it a type: it has a finding, or it depends on a name that looks forward or
    /// lies on a circle. An operator would give a value of this type, where the engine knows one.
    Spoiled(Option<Type>),
    /// It is no value: a leaf that is no number (`E-BLATT-01`), or no expression.
    NoValue,
}

impl Given {
    /// The type it has, or would have.
    fn any_type(self) -> Option<Type> {
        match self {
            Given::Typed(t) => Some(t),
            Given::Spoiled(t) => t,
            Given::NoValue => None,
        }
    }
}

/// What the checker has found out about one node.
#[derive(Clone, Copy, Debug)]
struct Node {
    given: Given,
    /// The type of number that the expression has by what stands in it alone, whatever stands
    /// around it.
    anchor: Option<Number>,
    /// The first and the last line of the names in it.
    names: Option<(u32, u32)>,
    /// The first node of a name bound that a name in it means.
    outer: usize,
    /// A literal with a point reaches it through the operators and branches alone.
    pointed: bool,
    /// It is a name, or names behind `let` and `if`, with no operator and no literal, and so is
    /// all that a `let` in it binds.
    bare: bool,
    /// Its type comes from a name: behind `let`, `if`, `prev` and `+ - * /` without a literal
    /// with a point.
    named: bool,
    /// Its type comes through a call of the value of a name, or through a cell whose start value is
    /// a bare name: it is one of them, a name for one, or `+ - * /` or an `if` over one.
    applied: bool,
    /// It holds a name whose own type comes from a name.
    deep: bool,
    /// It holds an operator over such a name.
    chained: bool,
    /// An `if`, a `prev`, a `reset-when` or an `every-when` gives its value, and its type comes
    /// from a name.
    chosen: bool,
    /// Its value can be that of a `reset-when` or an `every-when`.
    renewed: bool,
    /// A finding of a type is in it, or in the expression of a name in it.
    flawed: bool,
    /// Its value is that of a name whose expression has such a finding.
    tainted: bool,
}

impl Node {
    /// Takes over what holds of a form wherever it holds of a part of it.
    fn take(&mut self, part: Node) {
        self.names = span(self.names, part.names);
        self.outer = self.outer.min(part.outer);
        self.deep |= part.deep;
        self.chained |= part.chained;
        self.flawed |= part.flawed;
    }
}

const UNSEEN: Node = Node {
    given: Given::NoValue,
    anchor: None,
    names: None,
    outer: usize::MAX,
    pointed: false,
    bare: false,
    named: false,
    applied: false,
    deep: false,
    chained: false,
    chosen: false,
    renewed: false,
    flawed: false,
    tainted: false,
};

fn span(a: Option<(u32, u32)>, b: Option<(u32, u32)>) -> Option<(u32, u32)> {
    match (a, b) {
        (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.max(b.1))),
        (a, b) => a.or(b),
    }
}

/// Whether every name in it stands in this line.
fn within(names: Option<(u32, u32)>, line: u32) -> bool {
    names.is_none_or(|names| names == (line, line))
}

/// The walk of the checker over one program, and what it has found out so far.
struct Checker<'t, 'a> {
    tree: &'t Tree<'a>,
    scoped: &'t Scoped,
    /// The line in which every expression of the program stands, if it is one; the definitions of
    /// records, enums and interfaces hold none.
    one_line: Option<u32>,
    /// For each output of the program the type of its values, where the program is checked with them
    /// ([`port`]).
    ports: Option<&'t [(Element, bool)]>,
    /// What the whole program says about its functions before any type is known.
    functions: Functions,
    /// For each node, and for the end, how many nodes before it begin in another line than the
    /// one before them.
    breaks: Vec<usize>,
    /// What is known of each node, once the walk has seen it.
    known: Vec<Node>,
    types: Types,
    numbers: Numbers,
    /// What can only be told once every type that is fixed is known.
    later: Vec<Later>,
    /// The loops in GPU bodies whose value is a number or a `Bool` for the checker, though a step gives
    /// a value on the GPU ([`looped`]).
    texel_loops: Vec<usize>,
    /// The field paths and `with` over a value whose type nothing fixes.
    unsettled: Vec<usize>,
    /// The `prev` with a start value, in the order they are checked.
    cells: Vec<usize>,
    /// For the expression of a binding that is a function, its type before any use.
    own: HashMap<usize, Type>,
    /// What is sent, as far as it is known.
    sent: Sent<'a>,
    /// The number literals without a point: each may become a `Float` (NUM-08).
    pointless: Vec<(usize, &'a str, usize)>,
    floats: Vec<bool>,
    /// The parameters of the `fn` that a `generate` computes with, each with the dimensions of
    /// the place it gets.
    places: HashMap<usize, Dimensions>,
    /// For each parameter of a `fn` that is written as the argument of an operation, which argument of
    /// that gives it its value, and whether it is an element of that.
    given_to: HashMap<usize, (usize, bool)>,
    /// Whether one of them is a raster or a value on the GPU.
    in_a_loop: bool,
    /// The leaves whose type the model gives up (`Checker::given_up_in_rasters`).
    given_up: Vec<bool>,
    /// Whether an `[]` stands in the program.
    of_nothing: bool,
    fixed: HashMap<usize, Vec<Declared>>,
    /// What the model does not see while the types of the ports are not known.
    hidden: Hidden,
    /// The type variables whose definition lacks an interface in its `:where`, each with that
    /// interface.
    missing: HashSet<(usize, Option<usize>)>,
    /// The findings that need no types.
    findings: Vec<Finding>,
    /// Those that two sentences on GPU bodies have, the second one.
    repeated: Vec<Finding>,
    /// The findings of the types, as often as they come.
    faults: Vec<Finding>,
    /// The groups of numbers in which two uses need two types (TYPE-03).
    torn: Vec<(usize, usize)>,
    /// The groups of numbers of two types that each side has by itself.
    clashed: Vec<(usize, usize)>,
    /// The type of the result of each `fn` whose last expression has a finding, and the type that
    /// expression has by itself.
    lost: Vec<(Type, Type)>,
    /// The kinds that each expression can have, once something asks for them.
    kinds: Option<Vec<Kinds>>,
    /// Where each expression has its type from, once something asks for it.
    sources: Option<Vec<Sources>>,
    /// The expressions before the last of a body that nothing else gave a type.
    units: Vec<usize>,
    /// The elements of a `for-each` whose type their collection does not give.
    open_elements: Vec<usize>,
    /// What it keeps of the calls of the library.
    library: library::Seen,
    /// Whether a cell gave its type to what a call of the value of a name brings.
    fixed_by_a_cell: bool,
    /// Each `prev` that looks back at a value whose type was open there.
    looks_at_open: HashSet<usize>,
    /// The `with` over a number, which is no record.
    with_a_number: BTreeSet<usize>,
    /// The groups of numbers without a type yet that did not fit a pattern.
    refused: HashSet<usize>,
    /// The type that the patterns of each `xfade` have together.
    cases_of_fades: HashMap<usize, Type>,
    /// Whether an operator was passed over because an argument has no type.
    passed_over: bool,
    /// Whether a value on the GPU has a type that the signature says: a call of a `defop` over a raster
    /// (RASTER-31), a `count`, an `any` or an `all` over one (RASTER-33).
    gives_a_type: bool,
    /// Whether a vector whose type the model does not know, such as `p.px`, met one that it knows.
    lends_a_vector: bool,
    /// Whether there was a list that says nothing of the type of its elements.
    empty: bool,
    /// The types that met one that is not known: the model does not see to the end what they are.
    beside: Vec<Type>,
    /// How many of the faults cannot reach a name or a cell: those of calling the value of a
    /// name, those of an element where a collection is expected, whatever its type (COLL-61), and
    /// those in an expression with no name and no `prev` in it.
    apart: usize,
    unstated: Option<&'static str>,
    open: Option<&'static str>,
    /// What becomes of an open type that meets the unknown one, and whether that can matter.
    reading: Reading,
    apart_in_readings: bool,
    /// The groups of numbers that a finding names and that nothing had fixed by then.
    named: Vec<usize>,
}

/// Checks a program of which the engine lacks no part (`scope::resolve`), with the types of the
/// values of its ports where they are given, and without those of the `Stored` that the nodes
/// `unread` read or save.
fn check_with(
    tree: &Tree<'_>,
    scoped: &Scoped,
    ports: Option<&[(Element, bool)]>,
    unread: &HashSet<usize>,
) -> Checked {
    let (least, apart) = check_in(tree, scoped, ports, unread, Reading::Least);
    if !apart {
        return least;
    }
    let most = check_in(tree, scoped, ports, unread, Reading::Most).0;
    unknown::agreed(least, most)
}

/// Checks a program in one reading of what meets the unknown type, and says whether the other one
/// can differ.
fn check_in(
    tree: &Tree<'_>,
    scoped: &Scoped,
    ports: Option<&[(Element, bool)]>,
    unread: &HashSet<usize>,
    reading: Reading,
) -> (Checked, bool) {
    let mut checker = Checker {
        tree,
        scoped,
        one_line: line_of_all(tree, scoped),
        ports,
        functions: Functions::of(tree, scoped),
        breaks: before_each(tree.nodes().len(), |id| {
            id > 0 && tree.nodes()[id].line != tree.nodes()[id - 1].line
        }),
        known: vec![UNSEEN; tree.nodes().len()],
        types: Types::default(),
        numbers: Numbers::default(),
        later: Vec::new(),
        texel_loops: Vec::new(),
        unsettled: Vec::new(),
        cells: Vec::new(),
        own: HashMap::new(),
        sent: Sent::default(),
        pointless: Vec::new(),
        floats: vec![false; tree.nodes().len()],
        places: places(scoped),
        given_to: given_to(scoped),
        in_a_loop: false,
        given_up: vec![false; tree.nodes().len()],
        of_nothing: false,
        fixed: HashMap::new(),
        hidden: match ports {
            Some(_) => Hidden::default(),
            None => Hidden::new(scoped, unread.clone()),
        },
        missing: HashSet::new(),
        findings: scoped.findings.clone(),
        repeated: Vec::new(),
        faults: Vec::new(),
        torn: Vec::new(),
        clashed: Vec::new(),
        lost: Vec::new(),
        kinds: None,
        sources: None,
        units: Vec::new(),
        open_elements: Vec::new(),
        library: library::Seen::default(),
        fixed_by_a_cell: false,
        looks_at_open: HashSet::new(),
        with_a_number: BTreeSet::new(),
        refused: HashSet::new(),
        cases_of_fades: HashMap::new(),
        passed_over: false,
        gives_a_type: false,
        lends_a_vector: false,
        empty: false,
        beside: Vec::new(),
        apart: 0,
        unstated: scoped.unstated,
        open: None,
        reading,
        apart_in_readings: false,
        named: Vec::new(),
    };
    checker.walk();
    checker.after_the_walk();
    let apart = checker.apart_in_readings;
    (checker.checked(), apart)
}

impl Checker<'_, '_> {
    /// Gives each expression its type, each after what stands in it.
    fn walk(&mut self) {
        let scoped = self.scoped;
        // A default is a literal of the definition, and a call may stand before that (DEFOP-07,
        // DEFOP-30).
        let defaults = (0..self.known.len()).filter(|&id| scoped.is_default(id));
        let others = scoped.order.iter().copied();
        for id in defaults.chain(others.filter(|&id| !scoped.is_default(id))) {
            let (before, apart_before) = (self.faults.len(), self.apart);
            let mut node = self.node(id);
            self.in_a_head(id, before);
            // A body counts those of its own in `unit_before_last`.
            let apart = match self.scoped.roles[id] {
                // The type of a parameter may reach the start value of a `prev` given to it.
                Role::Apply(_) => !self.functions.holds_a_prev(self.scoped, id),
                Role::Param(_) | Role::Defop(_) | Role::Island(_) => false,
                Role::Body { .. } | Role::ResetWhen { .. } | Role::EveryWhen { .. } => false,
                _ => node.names.is_none(),
            };
            if apart {
                self.apart = apart_before + self.faults.len() - before;
            }
            node.flawed |= self.faults.len() > before;
            self.known[id] = node;
            self.note_hidden(id);
            self.written_in_a_fn(id);
            if self.faults.len() > before || !self.torn.is_empty() {
                // Where two uses of a parameter meet in a finding, it may be the one of two uses
                // that need two types (TYPE-03), which no rule says.
                if self.faults.len() > before && self.functions.shares(self.scoped, id) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                if before == 0 && self.faults.len() > before && self.meets_another_call(id) {
                    self.unstated(FN_FINDINGS);
                }
                // Whether the `fn` has a finding of its own in its line where what its call gives
                // does not fit, no rule says; in one line the two are one (#342).
                let several_lines = self.breaks.last() != Some(&0);
                if several_lines && self.faults.len() > before && self.over_a_call(id) {
                    self.unstated(LINE_OF_A_FINDING);
                }
                self.spoil_at(id);
            }
            self.keep_own(id);
            if self.types.visited > MOST_VISITED {
                self.unstated(LARGE_TYPES);
                break;
            }
        }
    }

    /// What the checker finds out about one node: each role in the file of its part.
    fn node(&mut self, id: usize) -> Node {
        let given = |given| Node { given, ..UNSEEN };
        match &self.scoped.roles[id] {
            Role::Other | Role::Definition | Role::Caught | Role::Pattern { .. } => UNSEEN,
            Role::Literal => self.check_literal(id),
            Role::Name(used) => self.check_name(id, *used),
            Role::Operator(op) => self.check_operator(id, *op),
            Role::Body { bound, body } => self.check_body(id, bound, body),
            Role::If {
                condition,
                then,
                otherwise,
            } if otherwise < condition => self.check_when(*condition, *then),
            Role::If {
                condition,
                then,
                otherwise,
            } => self.check_if(id, [*condition, *then, *otherwise]),
            Role::Match { value, branches } => self.check_match(id, *value, branches),
            Role::Fade {
                value,
                time,
                branches,
                ..
            } => self.check_fade(id, *value, *time, branches),
            Role::Branch {
                value,
                pattern,
                fade,
                ..
            } => {
                let whole = match fade {
                    None => self.known[*value],
                    Some(fade) => self.cases_of(*fade),
                };
                self.check_pattern(whole, *pattern)
            }
            Role::Prev {
                target,
                start,
                delay: None,
            } => self.check_prev(id, *target, *start),
            Role::Prev { target, start, .. } => self.check_readback(*target, *start),
            Role::ResetWhen { condition, body } => self.check_renewing(id, false, *condition, body),
            Role::EveryWhen {
                condition, body, ..
            } => self.check_renewing(id, true, *condition, body),
            Role::Pulse(_) | Role::Entered { .. } | Role::Misused => self.check_cue(id),
            Role::PrevOfUnknown { start } => self.check_prev_of_unknown(id, *start),
            Role::Unknown => given(Given::Typed(Type::Unknown)),
            Role::Broken => given(Given::Spoiled(None)),
            Role::Fn { params, body, .. } => self.check_fn(id, params, body),
            Role::Arg => self.check_arg(id),
            Role::Apply(used) => self.check_apply(id, *used),
            Role::Bare { defop, .. } => self.check_bare(id, *defop),
            Role::Param(declared) => self.check_param(id, declared),
            Role::Call { defop, args, .. } => self.check_call(id, *defop, args),
            Role::Defop(defop) => self.check_defop(id, *defop),
            Role::ForEach { .. } => self.check_for_each(id),
            Role::Element(collection) => self.check_element(id, *collection),
            Role::List(items) => self.check_list(id, items),
            Role::Empty(declared) => self.check_empty(declared),
            Role::Operation { of, args, options } => self.check_operation(id, *of, args, options),
            Role::Pool {
                of, capacity, init, ..
            } => self.check_pool(id, of, *capacity, *init),
            Role::Rel(k) => self.check_size(&[*k], Number::Float, Dimensions::Two),
            Role::Vox(sides) => self.check_size(sides, Number::Int, Dimensions::Three),
            Role::SizeOf(raster) => self.check_size_of(*raster),
            Role::Generate { size, delegate } => self.check_generate(id, *size, *delegate),
            Role::Select(parts) => self.check_select(id, *parts),
            Role::Texel { raster, place, how } => self.check_texel(id, *raster, *place, *how),
            Role::Vector { of, parts } => self.check_vector(id, *of, parts),
            Role::Record {
                of,
                values,
                complete,
            } => self.check_record(id, *of, values, *complete),
            Role::Case { of, case, parts } => self.check_case(id, *of, *case, parts),
            Role::With {
                record,
                values,
                paired,
            } => self.check_with(id, *record, values, *paired),
            Role::Nothing | Role::Act | Role::Send { .. } => self.check_act(id),
            Role::Island(island) => self.check_island(*island),
            Role::Read(read) => self.check_read(id, *read),
            Role::Count(of) => self.check_count(*of),
            Role::Stored(stored) => self.check_stored(id, *stored),
            Role::Content { of, .. } => self.check_content(id, *of),
            Role::Save { of, value, .. } => self.check_save(id, *of, *value),
            Role::Source(control) => self.check_source(*control),
            Role::Fired(_) => self.check_fired(),
            Role::Moment(moment) => self.check_moment(id, *moment),
            Role::Timed(timed) => self.check_timed(id, *timed),
            Role::Make(maker) => self.check_made(id, *maker),
        }
    }

    /// The arguments of a call of a name that the language gives, what they bring into the call, and
    /// whether all of it stands in one line.
    fn parts_of(&mut self, id: usize) -> (Vec<Node>, Node, bool) {
        let nodes = self.tree.nodes();
        let Item::Seq { children, .. } = &nodes[id].item else {
            unreachable!("a call is a bracket")
        };
        let args: Vec<Node> = children[1..].iter().map(|&k| self.known[k]).collect();
        if args.iter().any(|arg| arg.tainted) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let line = nodes[id].line;
        let mut all = UNSEEN;
        for &arg in &args {
            all.take(arg);
        }
        all.chained |= all.deep;
        all.deep = false;
        let same_line =
            children[1..].iter().all(|&k| nodes[k].line == line) && within(all.names, line);
        (args, all, same_line)
    }

    /// What can only be told once the walk has seen every expression. The order counts: a
    /// program stops with the first reason that is named.
    fn after_the_walk(&mut self) {
        // Several expressions of `main` are a body (TICK-06), and a definition is none of them
        // (TICK-03).
        if let Some((_, before_last)) = self.scoped.main(self.tree).split_last() {
            self.unit_before_last(before_last);
        }
        self.operations_by_kind();
        self.two_starts();
        self.calls_in_starts();
        self.written_at_last();
        self.meet_readers();
        let before = self.faults.len();
        self.solve();
        self.named_unknown();
        self.lost_results();
        self.read_back();
        self.open_types();
        self.each_by_kind();
        self.elements_fixed_later();
        self.starts();
        self.bound_twice();
        // Where a program uses names and has a finding of a type, no rule says what follows from
        // it for their other uses: neither a second finding, nor what a call over the first one
        // fixes.
        if !self.scoped.uses.is_empty()
            && (self.faults.len() > 1 || !self.faults.is_empty() && self.passed_over)
        {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        self.ambiguous_names();
        self.without_a_start();
        self.library_beside();
        self.clashes_with_names();
        self.two_types();
        self.findings_on_calls();
        self.given_up_in_rasters();
        self.values_on_the_gpu();
        self.beside_a_type();
        self.rasters_of_elements();
        self.loops_over_a_type();
        if self.numbers.strangers || self.lends_a_vector && !self.faults.is_empty() {
            self.unstated(RASTER_TYPES);
        }
        if self.scoped.wrong_instances && !self.faults.is_empty() {
            self.unstated(RECORD_FINDINGS);
        }
        self.late_in_a_head(before);
    }

    /// Every finding, and why the program may not be computed.
    fn checked(mut self) -> Checked {
        let mut once = HashSet::new();
        self.findings.append(&mut self.faults);
        // Two of one code in one line: no rule says whether they are one. A leaf that is no
        // number is a finding for each leaf (READ-20).
        let second = self
            .findings
            .iter()
            .filter(|f| f.code != "E-BLATT-01")
            .find(|&f| !once.insert(f));
        if let Some(second) = second {
            self.unstated(of_a_second(self.tree, self.scoped, second));
        }
        self.findings.extend(self.scoped.repeated.iter().cloned());
        self.findings.append(&mut self.repeated);
        self.two_starts();
        self.hints();
        self.findings
            .sort_by(|a, b| (a.line, &a.code).cmp(&(b.line, &b.code)));
        let wrong = self.findings.iter().any(Finding::is_error);
        if !wrong && let Some(open) = self.scoped.open.or_else(|| self.functions_sent()) {
            self.open.get_or_insert(open);
        }
        // Whether `main` may give a function, the question NR-93 asks.
        if !wrong
            && let Some(&last) = self.scoped.main(self.tree).last()
            && let Given::Typed(of) = self.now(self.known[last].given)
            && self.types.has_function(of)
        {
            self.open = Some(MAIN_FUNCTION);
        }
        let on_the_gpu = self.given_from_the_gpu();
        let readbacks = self.readbacks_of_values();
        self.pointless_literals(wrong);
        self.aggregates();
        let sums_on_the_gpu = self.sums_on_the_gpu();
        let outside = self.types_outside();
        // What else is found on a call whose options are not whole, and whether it says of a name
        // what its type is, no rule says.
        if let Some(call) = self.scoped.half_read
            && (self.findings.len() > 1 || self.passed_over || self.known[call].outer < call)
        {
            self.unstated(COLLECTION_FINDINGS);
        }
        let sent = self.elements_sent();
        let units = self.each_of_units();
        let (over_pools, untyped) = self.bodies_over_pools();
        let (held, held_on_the_gpu) = match self.scoped.versions {
            true => self.held(),
            false => Default::default(),
        };
        Checked {
            findings: self.findings,
            unstated: self.unstated,
            open: self.open,
            withheld: false,
            typed: Typed {
                floats: self.floats,
                fixed: self.fixed,
                units,
                on_the_gpu,
                readbacks,
                sums_on_the_gpu,
                outside,
            },
            hides: self.hidden.hides,
            over_pools,
            untyped,
            sent,
            elements: Vec::new(),
            held,
            held_on_the_gpu,
            seen: None,
        }
    }

    fn line(&self, node: usize) -> u32 {
        self.tree.nodes()[node].line
    }

    /// Whether all that stands in the node begins in its line.
    fn in_one_line(&self, node: usize) -> bool {
        self.breaks[self.scoped.ends[node]] == self.breaks[node + 1]
    }

    fn fault(&mut self, code: &str, line: u32) {
        self.faults.push(Finding {
            code: code.to_string(),
            line,
        });
    }

    fn unstated(&mut self, reason: &'static str) {
        self.unstated.get_or_insert(reason);
    }

    /// What is known of an expression, as far as its type is fixed by now.
    fn now(&mut self, given: Given) -> Given {
        match given {
            Given::Typed(t) => Given::Typed(self.seen(t)),
            Given::Spoiled(t) => Given::Spoiled(t.map(|t| self.seen(t))),
            Given::NoValue => Given::NoValue,
        }
    }

    /// Whether two types, as far as the engine knows them, can be one.
    fn alike(&mut self, a: Option<Type>, b: Option<Type>) -> bool {
        match (a, b) {
            (Some(a), Some(b)) => self.can_be_one(a, b),
            _ => true,
        }
    }

    /// Marks the types at this node and at what stands in it as touched by a finding.
    fn spoil_at(&mut self, id: usize) {
        let scoped = self.scoped;
        let tree = self.tree;
        let mut at = vec![id];
        if let Item::Seq { children, .. } = &tree.nodes()[id].item {
            at.extend(children);
        }
        if let Role::Apply(used) = scoped.roles[id] {
            at.push(scoped.bindings[scoped.uses[used].binding].expression);
        }
        for k in at {
            if let Some(t) = self.known[k].given.any_type() {
                self.types.spoil(t);
            }
        }
    }
}

/// For each parameter of a `fn` that a `generate` computes with, the dimensions of its place.
fn places(scoped: &Scoped) -> HashMap<usize, Dimensions> {
    let mut places = HashMap::new();
    for (&node, &dimensions) in &scoped.delegates {
        if let Role::Fn { params, .. } = &scoped.roles[node] {
            places.extend(params.iter().map(|&param| (param, dimensions)));
        }
    }
    places
}

/// For each parameter of a `fn` that is written as the argument of an operation, the argument that
/// gives it its value, and whether it is an element of that: the value so far of a loop, and the
/// element of a `fold` and of a `filter` (COLL-28, COLL-39).
fn given_to(scoped: &Scoped) -> HashMap<usize, (usize, bool)> {
    let mut given_to = HashMap::new();
    for role in &scoped.roles {
        let Role::Operation { of, args, .. } = role else {
            continue;
        };
        // The arguments stand before the function, so they are there with it.
        let mut give = |delegate: usize, param: usize, from: usize, element: bool| {
            if let Some(&delegate) = args.get(delegate)
                && let Role::Fn { params, .. } = &scoped.roles[delegate]
                && let Some(&param) = params.get(param)
            {
                given_to.insert(param, (args[from], element));
            }
        };
        for &delegate in of.delegates() {
            give(delegate, 0, 0, false);
        }
        match of {
            Operation::Fold => give(2, 1, 1, true),
            Operation::Filter => give(1, 0, 0, true),
            _ => {}
        }
    }
    given_to
}

/// The line in which every expression of the program stands, if it is one.
fn line_of_all(tree: &Tree<'_>, scoped: &Scoped) -> Option<u32> {
    let main = tree.tops().iter().copied();
    let main = main.filter(|&top| !matches!(scoped.roles[top], Role::Definition));
    // The methods of the instances stand in definitions.
    let methods = scoped.defops.iter().filter(|of| of.free).map(|of| of.node);
    let nodes = main.chain(methods);
    let mut lines = nodes.flat_map(|node| &tree.nodes()[node..scoped.ends[node]]);
    let first = lines.next()?.line;
    lines.all(|node| node.line == first).then_some(first)
}

/// The reason to stop at a second finding of one code in one line: which question it is.
fn of_a_second(tree: &Tree<'_>, scoped: &Scoped, second: &Finding) -> &'static str {
    // Whether a form with one of these heads, not written as one, stands in this line.
    let at = |heads: &[&str]| {
        tree.nodes().iter().enumerate().any(|(id, node)| {
            matches!(scoped.roles[id], Role::Broken)
                && node.line == second.line
                && matches!(&node.item, Item::Seq { children, .. }
                    if matches!(tree.nodes()[children[0]].item,
                        Item::Leaf(head) if heads.contains(&head)))
        })
    };
    let at_a_prev = || at(&["prev"]);
    let at_a_renewing = || at(&["reset-when", "every-when", "every"]);
    match second.code.as_str() {
        "W-HINWEIS-13" | "W-HINWEIS-14" => RENEWED,
        "E-AUFRUF-01"
            if scoped
                .roles
                .iter()
                .any(|role| matches!(role, Role::Misused)) =>
        {
            RENEWED
        }
        "E-KAUSAL-01" | "E-NAME-01" => CIRCLE,
        "E-NAME-02" | "E-NAME-04" => NAMES,
        "E-FORM-03" if at_a_renewing() => RENEWED,
        "E-FORM-03" if !at_a_prev() => NAMES,
        "E-FORM-02" | "E-FORM-03" | "E-NAME-03" | "E-REIN-05" | "E-ZUSTAND-02" => {
            FINDINGS_ON_PREV_AND_IF
        }
        _ => NUMBER_OF_FINDINGS,
    }
}

/// The reason to stop where the model gives another code than a rule at this expression.
fn code_of_a(node: Node) -> &'static str {
    if node.renewed {
        RENEWED_CODE
    } else {
        CODE_OF_A_FINDING
    }
}

/// For each node, and for the end, how many nodes before it are `wanted`.
fn before_each(nodes: usize, mut wanted: impl FnMut(usize) -> bool) -> Vec<usize> {
    let mut before = vec![0];
    for node in 0..nodes {
        before.push(before[node] + usize::from(wanted(node)));
    }
    before
}
