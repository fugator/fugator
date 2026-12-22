//! Names, `let`, `if`, `prev`, `reset-when`, `every-when`, `(entered?)` and `defop` (`30-names`,
//! `35-if`, `40-state`, `42-reset-when`, `44-every-when`, `46-entered`, `52-defop`,
//! `53-purity`): which expressions a program has,
//! which binding each name means, where its state is, and the findings that need no types
//! (FORM-01, IF-01, PREV-01, PREV-05, PREV-06, LET-02, LET-03, LET-04, LET-10, CYCLE-01,
//! CYCLE-02, RESET-01, RESET-05, EVERY-01, EVERY-03, EVERY-14, EVERY-15, ENTER-09, DEFOP-07 to
//! DEFOP-12, DEFOP-17 to DEFOP-19, DEFOP-34, DEFOP-36, DEFOP-37, PREV-09, PURE-09).
//!
//! The walk is in reading order and keeps its own stack, so that no program, however deep, makes
//! it recurse (ADR-0053 sentence 5). It stops at the first node whose part the engine lacks.
//!
//! Where no rule says what the checker reports, it names a reason to stop instead (ADR-0054
//! sentence 5, `AGENTS.md` rule 26). Issue #357 asks the first two, #362 the next two:
//!
//! - [`CIRCLE`]: whether a reference is one that looks forward or lies on a circle, where a
//!   reference goes from one circle to another (CYCLE-02 speaks of a reference on a circle), where
//!   the binding it stands in and the graph of "which binding needs which" differ (a name used
//!   under `_` or in an inner binding, inside the expression of the binding it means), where
//!   two later bindings of one name could be the one a reference means, and how many findings
//!   circles give that overlap, or several circles or forward references in one line.
//! - [`NAMES`]: how many findings a name bound more than twice gives, which binding a use of a
//!   name bound twice means, and whether anything is checked in a form not written as one.
//! - [`CIRCLE_THROUGH_PREV`]: whether a circle through a start value, or through what a `prev`
//!   computes (not the bare name it looks back at), runs through a `prev` (CYCLE-01).
//! - [`FINDINGS_ON_PREV_AND_IF`]: in which line a finding stands, where an `if` or a `prev` and
//!   what stands in it begin in two lines, and what is found in an `if` not written as one.
//! - [`LINE_OF_A_FINDING`]: in which line a finding stands, where a binding and its expression
//!   begin in two lines (`E-KAUSAL-01`, `E-NAME-02`, `E-NAME-04`; #357).
//! - [`RENEWED`]: what the checker reports in a `reset-when` or `every-when` not written as one,
//!   in the arguments of a call of `(entered?)` or `pulse-every` that takes fewer, in an `every`
//!   without a body, and in which line a finding stands where such a form spans two (#373).
//! - [`FN_FINDINGS`]: what the checker reports on a `fn`, a `defop` or a function value, or what
//!   it means, where no rule says so (#434); a default that is no literal and a chain beside a bound
//!   head of a rewrite have reasons of their own.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::Finding;
use crate::calls;
use crate::check::{FINDINGS_ON_PREV_AND_IF, LARGE_TYPES, LINE_OF_A_FINDING, RENEWED};
use crate::hints;
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::part;
use crate::read::{Bracket, Item, Tree};

/// The reason to stop where no rule says whether a reference is a circle or looks forward.
pub(crate) const CIRCLE: &str = "circle or forward reference";

/// The reason to stop where no rule says what the checker reports on a `fn`, a `defop` or a
/// function value, or what it means.
pub(crate) const FN_FINDINGS: &str = "findings on fn and defop";

/// The reason to stop where no rule says whether a circle runs through a `prev`.
pub(crate) const CIRCLE_THROUGH_PREV: &str = "circle through prev";

/// The reason to stop where no rule says what the checker reports on a name bound twice or in a
/// form not written as one.
pub(crate) const NAMES: &str = "findings on names";

/// The reason to stop where an `E-REIN-05` would be given more often than the engine counts.
pub(crate) const MANY_FINDINGS: &str = "more findings than the engine counts";

/// The reason to stop where the model does not compute an operator with state at several places
/// (box `instances` of `52-defop`).
const INSTANCES: &str = "instances";

/// How many `E-REIN-05` a program may have before the engine stops with [`MANY_FINDINGS`]: each
/// place has its finding (PURE-09), so their number can grow with the square of the depth. So many
/// take less than a megabyte.
const MOST_IN_STARTS: usize = 10_000;

/// The reason to stop at a chain in a program that may bind the head of a rewrite (LET-11): the
/// engine writes chains out before it knows what is bound where.
const BOUND_HEAD: &str = "chain beside a bound head of a rewrite";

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
    /// error (`E-ZUSTAND-02`).
    Prev {
        target: Target,
        start: Option<usize>,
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
    /// A `defop` on the top level: this one of [`Scoped::defops`]. It gives no value and is no
    /// expression of `main` (TICK-03).
    Defop(usize),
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
}

impl Role {
    /// Whether it is a `let`, or a `do`, which stands for one (LET-14).
    pub(crate) fn is_let(&self) -> bool {
        matches!(self, Role::Body { .. })
    }
}

/// A type that a signature of a `defop` names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Declared {
    Int,
    Float,
    Bool,
    String,
    Keyword,
    /// `(Fn [A] B)` (FN-28): the types of the arguments and that of the result.
    Function(Rc<(Vec<Declared>, Declared)>),
}

/// How deep the engine reads function types in one another; a signature with more it does not
/// read. So no walk over such a type is deep.
const DEEPEST_TYPE: usize = 8;

impl Declared {
    fn of(name: &str) -> Option<Declared> {
        Some(match name {
            "Int" => Declared::Int,
            "Float" => Declared::Float,
            "Bool" => Declared::Bool,
            "String" => Declared::String,
            "Keyword" => Declared::Keyword,
            _ => return None,
        })
    }
}

/// The reason to stop at a default that is no literal. NR-87 asks what else may stand there; a
/// function value may (DEFOP-30), which the engine lacks.
const DEFAULTS: &str = "default that is no literal";

/// Whether a leaf is a literal of a type that a signature names, or a keyword.
fn is_literal(text: &str) -> bool {
    literal_type(text).is_some() || leaf::kind(text) == Kind::Keyword
}

/// The type of a literal.
fn literal_type(text: &str) -> Option<Declared> {
    match leaf::kind(text) {
        Kind::Number if text.contains('.') => Some(Declared::Float),
        Kind::Number => Some(Declared::Int),
        Kind::Bool => Some(Declared::Bool),
        _ => None,
    }
}

/// What the engine reads of a `defop` on the top level.
enum Header {
    Read(Defop),
    /// It is not written as its chapter says (DEFOP-01, DEFOP-21, DEFOP-30): `E-FORM-03` in
    /// this line.
    Wrong(u32),
    /// It holds a part the engine lacks.
    Lacks(&'static str),
}

/// The options of a `defop` (DEFOP-21) and where its body begins.
struct Options {
    pure: bool,
    gpu: bool,
    bounded: bool,
    first_of_body: usize,
}

/// Where the body of a `defop` without options begins: after its head, name, parameters, `->` and
/// type.
const BODY: usize = 5;

impl Default for Options {
    fn default() -> Options {
        Options {
            pure: false,
            gpu: false,
            bounded: false,
            first_of_body: BODY,
        }
    }
}

/// A `defop` on the top level, as far as the engine reads it: parameters with the types of
/// [`Declared`], the named ones after the positional ones (DEFOP-22, DEFOP-23), such a result,
/// at most `:pure`, and a body (DEFOP-01).
#[derive(Debug)]
pub(crate) struct Defop {
    pub(crate) node: usize,
    /// The leaf of each parameter.
    pub(crate) params: Vec<usize>,
    /// The keyword of each named parameter, which are the last of the parameters.
    named: Vec<String>,
    /// For each parameter, the literal that stands for a missing argument (DEFOP-30, DEFOP-33).
    pub(crate) defaults: Vec<Option<usize>>,
    types: Vec<Declared>,
    pub(crate) result: Declared,
    pub(crate) body: Vec<usize>,
    /// It promises to be pure (PURE-16).
    pure: bool,
    /// State arises in it or in what it calls (DEFOP-19).
    pub(crate) stateful: bool,
    /// It reads `(entered?)` in the context of its call (DEFOP-17).
    pub(crate) reads: bool,
    /// The circle of calls and bare names it lies on, if it is recursive (PURE-25).
    pub(crate) circle: Option<usize>,
    /// A cell arises in its own body (DEFOP-19).
    cells: bool,
}

/// What a `prev` looks back at.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Target {
    /// A name, or a field path that begins with one: this use. The cell is that of the name,
    /// one for all who look back at it (PREV-02, PREV-04). The model gives a field path a cell of
    /// its own (#312); the engine never computes one, as no type it has holds a field.
    Name(usize),
    /// Any other expression: the cell is at the place of the `prev` (PREV-02).
    Expression(usize),
}

/// A name a `let` binds.
#[derive(Debug)]
pub(crate) struct Binding {
    /// The leaf of the name.
    pub(crate) name: usize,
    /// Its `let`, or the `fn` or `defop` whose parameter it is.
    form: usize,
    /// A `prev` looks back at it: it has a cell.
    pub(crate) looked: bool,
    /// Its expression.
    pub(crate) expression: usize,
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
    /// The box of the model that the program stops at, where the checker finds no error in it.
    pub(crate) boxed: Option<&'static str>,
    /// For each node the place after the last node in it: the nodes are numbered in reading
    /// order, so what lies in a node is a range.
    pub(crate) ends: Vec<usize>,
    /// For the expression of a binding with a cell, the leaf of its name.
    cell_names: Vec<Option<usize>>,
    /// The `defop` on the top level, in reading order.
    pub(crate) defops: Vec<Defop>,
    /// The `defop` on the top level that are not read: no expressions of `main` either.
    unread: HashSet<usize>,
}

impl Scoped {
    /// The expressions of `main`: the forms on the top level that are no `defop` (TICK-03).
    pub(crate) fn main(&self, tree: &Tree<'_>) -> Vec<usize> {
        let tops = tree.tops().iter().copied();
        tops.filter(|&top| {
            !matches!(self.roles[top], Role::Defop(_)) && !self.unread.contains(&top)
        })
        .collect()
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
    /// The innermost branch of an `if` around.
    branch: Option<usize>,
    /// The innermost `every-when` inside that branch in whose body the walk is.
    reader: Option<usize>,
    /// The innermost branch of an `if` around, also one outside the `fn` the walk is in, where
    /// `branch` begins anew.
    through: Option<usize>,
}

enum Step {
    Enter(usize, Context),
    Leave(usize),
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
}

/// A `let` the walk is in.
struct Frame {
    /// The number of pairs whose names have their value (LET-06).
    ready: usize,
    in_body: bool,
    /// The names it binds, with their bindings.
    names: Vec<usize>,
}

/// The pairs of name and expression of a `let`, and its body.
struct Parts {
    pairs: Vec<(usize, usize)>,
    body: Vec<usize>,
}

/// What a circle holds.
struct Circle {
    /// Its binding in the first line.
    first: usize,
    members: usize,
    /// The references among its members.
    references: HashSet<(usize, usize)>,
}

/// A place that names a `defop` and may bring its state or what it reads.
struct Named {
    node: usize,
    starts: Vec<usize>,
    fns: Vec<usize>,
    through: Option<usize>,
}

struct Walk<'t, 'a> {
    tree: &'t Tree<'a>,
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
    /// The `defop` on the top level that are not read, by their node.
    unread: HashMap<usize, Header>,
    /// The `fn` the walk is in, the outermost first.
    fns: Vec<usize>,
    /// How many places the `fn` around the states of a program have together.
    in_fns: usize,
    /// Each call and bare name of a `defop` in a start value or a `fn`, and each bare name.
    named: Vec<Named>,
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

    /// The use a name makes, or none where no `let` in sight binds it. What a `prev` looks back
    /// at means the innermost `let` that binds the name, also where its binding comes later
    /// (LET-03, LET-04).
    fn resolve(
        &mut self,
        node: usize,
        name: &str,
        context: Context,
        in_prev: bool,
    ) -> Option<usize> {
        let entries = self.sight.get(name)?;
        let (mut ready, mut later, mut both) = (None, None, false);
        let mut ambiguous = false;
        if in_prev {
            let &(innermost, ..) = entries.last()?;
            let first = entries.partition_point(|&(frame, ..)| frame < innermost);
            let &(frame, pair, binding) = &entries[first];
            if pair < self.frames[frame].ready {
                ready = Some((frame, binding));
            } else {
                later = Some((frame, binding));
                ambiguous = first > 0;
            }
        } else {
            for &(frame, pair, binding) in entries.iter().rev() {
                if pair < self.frames[frame].ready {
                    ready = Some((frame, binding));
                    break;
                }
                match later {
                    None => later = Some((frame, binding)),
                    Some((inner, _)) => both |= inner != frame,
                }
            }
        }
        let forward = ready.is_none() && !ambiguous;
        let (frame, binding) = ready.or(later)?;
        if forward && both {
            self.unstated(CIRCLE);
        }
        // Which of two bindings of one name is meant, no rule says (LET-02 names only the error).
        if self.out.bindings[binding].twice.is_some() && !self.frames[frame].in_body {
            self.unstated(NAMES);
        }
        self.out.uses.push(Use {
            node,
            binding,
            forward,
            in_prev,
            under_prev: context.under_prev,
            ambiguous,
            owner: context.owner,
            enclosing: context.enclosing,
        });
        Some(self.out.uses.len() - 1)
    }

    fn walk(&mut self) -> Result<(), &'static str> {
        while let Some(step) = self.steps.pop() {
            match step {
                Step::Enter(node, context) => self.enter(node, context)?,
                Step::Leave(node) => self.out.order.push(node),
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
            Bracket::Square => return Err(part::COLLECTIONS),
            Bracket::Curly => return Err(part::MAPS),
            Bracket::Round => {}
        }
        let Some(head) = children.first().and_then(|&k| self.leaf(k)) else {
            return Err(part::HEADLESS);
        };
        match leaf::kind(head) {
            Kind::Name => {}
            // A field path at the head is no name that a `let` binds (20-expressions).
            Kind::FieldPath => return Err(part::UNKNOWN),
            _ => return Err(part::HEADLESS),
        }
        // A declaration, whatever is defined: a call on the top level whose head begins with a
        // capital letter (TICK-05).
        if head.starts_with(char::is_uppercase) && self.tree.tops().binary_search(&node).is_ok() {
            return Err(part::of_head(head));
        }
        // A core form is meant at the head whatever is bound (LET-10); every other name is a name
        // like any other, and a binding hides it (LET-08, LET-11).
        if !CORE_FORMS.contains(&head)
            && let Some(used) = self.resolve(children[0], head, context, false)
        {
            self.out.roles[node] = Role::Apply(used);
            self.children(node, &children[1..], context);
            return Ok(());
        }
        // A `defop` hides what is built in and what the library names (DEFOP-08).
        if !CORE_FORMS.contains(&head)
            && let Some(&defop) = self.defined.get(head)
        {
            let defop = defop?;
            // `derive` is a definition (TICK-03): whether a call on the top level is one where a
            // `defop` has that name, no rule says.
            if head == "derive" && self.tree.tops().binary_search(&node).is_ok() {
                return Err(FN_FINDINGS);
            }
            return self.call(node, defop, children, context);
        }
        match head {
            // A chain that is written as DEFOP-31 shows it stands written out already, so
            // this one is not (DEFOP-31, DEFOP-32), unless a program may bind a head of a chain.
            "|>" if self.tree.bindable() => Err(BOUND_HEAD),
            "|>" => {
                let line = self.line(node);
                let inside = node + 1..self.out.ends[node];
                // At which line, where the chain stands in several, no rule says.
                if inside
                    .into_iter()
                    .any(|k| self.tree.nodes()[k].line != line)
                {
                    self.unstated(LINE_OF_A_FINDING);
                }
                // What follows from it inside another form, no rule says.
                if self.tree.tops().binary_search(&node).is_err() {
                    self.unstated(crate::check::NUMBER_OF_FINDINGS);
                }
                self.broken(node, "E-FORM-03");
                Ok(())
            }
            "defop" => self.definition(node),
            "fn" => {
                self.function_form(node, children, context);
                Ok(())
            }
            "let" => self.binding_form(node, children, context),
            "if" => {
                self.condition_form(node, children, context);
                Ok(())
            }
            "prev" => self.state_form(node, children, context),
            "reset-when" | "every-when" => {
                self.renewing_form(node, head, children, context);
                Ok(())
            }
            "every" => self.every_form(node, children, context),
            "pulse-every" => self.pulse_call(node, children, context),
            "entered?" => self.entered_call(node, children, context),
            // (do a …) stands for (let [] a …) (LET-14).
            "do" if children.len() > 1 => {
                self.out.roles[node] = Role::Body {
                    bound: Vec::new(),
                    body: children[1..].to_vec(),
                };
                self.children(node, &children[1..], context);
                Ok(())
            }
            "do" => {
                self.broken(node, "E-AUFRUF-01");
                Ok(())
            }
            _ => match Op::of(head) {
                Some(op) => {
                    self.out.roles[node] = Role::Operator(op);
                    self.children(node, &children[1..], context);
                    Ok(())
                }
                None => Err(part::of_head(head)),
            },
        }
    }

    /// The findings on `draw` and what else computes on the GPU hold wherever such a call is
    /// written, also in a form that is written wrong and that the walk does not read
    /// (`66-gpu`, `77-draw`): there its part names the reason to stop.
    fn unread_parts(&mut self) {
        for (node, role) in self.out.roles.iter().enumerate() {
            let Item::Seq {
                bracket: Bracket::Round,
                children,
            } = &self.tree.nodes()[node].item
            else {
                continue;
            };
            let head = children.first().and_then(|&k| self.leaf(k));
            if matches!(role, Role::Other)
                && let Some(head) = head
                && let part @ ("draw" | "rasters" | "gpu") = part::of_head(head)
            {
                self.out.unstated.get_or_insert(part);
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
                    return Err(part::NAMELESS_PATH);
                }
                before
            }
            Kind::Blank => return Err(part::HOLES),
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
            // A bare name of a `defop` is a function value (FN-16).
            None if self.defined.contains_key(name) && name == text => {
                let defop = self.defined[name]?;
                // What a named parameter is for a function value, no rule says.
                if !self.out.defops[defop].named.is_empty() {
                    return Err(FN_FINDINGS);
                }
                self.out.roles[node] = Role::Bare {
                    defop,
                    branch: context.branch,
                    reader: context.reader,
                };
                self.out.order.push(node);
                self.name_of_defop(node, context);
                Ok(())
            }
            // No rule says what a field path on the name of a `defop` means.
            None if self.defined.contains_key(name) => Err(FN_FINDINGS),
            // What a name means that nothing binds, the part of its name says.
            None => Err(part::of_head(name)),
        }
    }

    /// A call of a `defop` (DEFOP-02).
    fn call(
        &mut self,
        node: usize,
        defop: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let written = children[1..].to_vec();
        let (args, walked) = if self.out.defops[defop].named.is_empty() {
            (written.clone(), written)
        } else {
            match self.arguments(defop, &written) {
                Some(found) => found,
                None => return self.unfitting(node, defop, &written),
            }
        };
        if !self.starts.is_empty() || !self.fns.is_empty() {
            self.name_of_defop(node, context);
        }
        self.out.roles[node] = Role::Call {
            defop,
            args,
            branch: context.branch,
            reader: context.reader,
        };
        self.children(node, &walked, context);
        Ok(())
    }

    /// The arguments of a call of a `defop` with named parameters, in the order of the
    /// parameters, and those that are written, in the order of the text (DEFOP-24, DEFOP-25,
    /// DEFOP-33). None where they do not fit (DEFOP-34).
    fn arguments(&self, defop: usize, written: &[usize]) -> Option<(Vec<usize>, Vec<usize>)> {
        let of = &self.out.defops[defop];
        let positional = of.params.len() - of.named.len();
        if written.len() < positional {
            return None;
        }
        let mut slots: Vec<Option<usize>> = vec![None; of.params.len()];
        let mut walked = written[..positional].to_vec();
        for (slot, &arg) in slots.iter_mut().zip(&walked) {
            *slot = Some(arg);
        }
        let mut pairs = written[positional..].chunks(2);
        pairs.try_for_each(|pair| {
            let &[word, value] = pair else {
                return None;
            };
            let word = self.leaf(word)?;
            let k = positional + of.named.iter().position(|n| n == word)?;
            if slots[k].replace(value).is_some() {
                return None;
            }
            walked.push(value);
            Some(())
        })?;
        let slots = slots.into_iter().zip(&of.defaults);
        let args = slots.map(|(slot, &default)| slot.or(default));
        Some((args.collect::<Option<Vec<_>>>()?, walked))
    }

    /// DEFOP-34: `E-AUFRUF-01` where the arguments do not fit the parameters. What else such a
    /// call has, no rule says, so the engine gives this only for a form on the top level whose
    /// values are literals of the types of their parameters.
    fn unfitting(
        &mut self,
        node: usize,
        defop: usize,
        written: &[usize],
    ) -> Result<(), &'static str> {
        let of = &self.out.defops[defop];
        let line = self.line(node);
        let positional = of.params.len() - of.named.len();
        let fits = |param: usize, arg: usize| {
            let value = self.leaf(arg).and_then(literal_type);
            value.is_some_and(|value| of.types.get(param) == Some(&value))
        };
        let mut plain = self.tree.tops().binary_search(&node).is_ok()
            && written.iter().all(|&k| self.tree.nodes()[k].line == line);
        let (first, rest) = written.split_at(positional.min(written.len()));
        plain &= first.iter().enumerate().all(|(k, &arg)| fits(k, arg));
        for pair in rest.chunks(2) {
            let word = self.leaf(pair[0]);
            let keyword = word.is_some_and(|text| leaf::kind(text) == Kind::Keyword);
            plain &= match *pair {
                // A keyword and the value of its parameter, which has some literal type where
                // there is no such parameter.
                [_, value] if keyword => match of.named.iter().position(|n| Some(&**n) == word) {
                    Some(k) => fits(positional + k, value),
                    None => self.leaf(value).is_some_and(is_literal),
                },
                [_] => keyword || word.is_some_and(is_literal),
                _ => false,
            };
        }
        if !plain {
            return Err(FN_FINDINGS);
        }
        self.out.roles[node] = Role::Broken;
        self.out.order.push(node);
        self.out.findings.push(finding("E-AUFRUF-01", line));
        Ok(())
    }

    fn name_of_defop(&mut self, node: usize, context: Context) {
        if self.starts.len() + self.fns.len() > MOST_IN_STARTS - self.in_fns {
            self.unstated(MANY_FINDINGS);
            return;
        }
        self.in_fns += self.starts.len() + self.fns.len();
        self.named.push(Named {
            node,
            starts: self.starts.clone(),
            fns: self.fns.clone(),
            through: context.through,
        });
    }

    /// `(fn [name …] body…)` (FN-01): the parameters are names of the innermost level.
    fn function_form(&mut self, node: usize, children: &[usize], context: Context) {
        let parts = match children {
            [_, vector, body @ ..] if !body.is_empty() => match &self.tree.nodes()[*vector].item {
                Item::Seq {
                    bracket: Bracket::Square,
                    children: entries,
                } if entries.iter().all(|&k| {
                    self.leaf(k)
                        .is_some_and(|text| matches!(leaf::kind(text), Kind::Name | Kind::Blank))
                }) =>
                {
                    Some((entries.clone(), body.to_vec()))
                }
                _ => None,
            },
            _ => None,
        };
        let Some((params, body)) = parts else {
            self.broken(node, "E-FORM-03");
            self.hidden(children);
            return;
        };
        for &param in &params {
            self.out.roles[param] = Role::Arg;
            self.out.order.push(param);
        }
        let frame = self.frames.len();
        // FN-07: each later parameter of a name has a finding.
        let names = self.parameters(node, &params, frame);
        self.out.roles[node] = Role::Fn {
            params,
            body: body.clone(),
            branch: context.branch,
            reader: context.reader,
        };
        self.frames.push(Frame {
            ready: usize::MAX,
            in_body: false,
            names,
        });
        let inside = Context {
            branch: None,
            reader: None,
            ..context
        };
        self.steps.push(Step::Exit(frame));
        self.steps.push(Step::Leave(node));
        self.steps.push(Step::FunctionDone);
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, inside));
        }
        self.steps.push(Step::Function(node));
    }

    /// Brings the parameters of a `fn` or a `defop` into sight (DEFOP-13).
    fn parameters(&mut self, form: usize, params: &[usize], frame: usize) -> Vec<usize> {
        let mut names = Vec::new();
        let mut bound: HashMap<&str, (usize, u32)> = HashMap::new();
        for &param in params {
            let text = self.leaf(param).expect("a name or _");
            // _ binds nothing (LET-09, DEFOP-36).
            if leaf::kind(text) == Kind::Blank {
                continue;
            }
            let binding = self.out.bindings.len();
            self.out.bindings.push(Binding {
                name: param,
                expression: param,
                form,
                looked: false,
                outer: None,
                twice: None,
            });
            names.push(binding);
            self.sight
                .entry(text)
                .or_default()
                .push((frame, 0, binding));
            if CORE_FORMS.contains(&text) {
                self.out
                    .findings
                    .push(finding("E-NAME-04", self.line(param)));
            }
            match bound.get_mut(text) {
                None => {
                    bound.insert(text, (binding, 1));
                }
                // FN-07, DEFOP-10: at the line of the later parameter.
                Some((first, count)) => {
                    let first = *first;
                    *count += 1;
                    if *count > 2 && self.tree.nodes()[form].written().starts_with("(defop") {
                        self.unstated(NAMES);
                    }
                    let found = finding("E-NAME-02", self.line(param));
                    if *count > 2 {
                        // FN-07 gives each later one its finding.
                        self.out.repeated.push(found);
                    } else {
                        self.out.findings.push(found);
                    }
                    // Which of the two a use means, no rule says.
                    self.out.bindings[first].twice = Some(binding);
                    self.out.bindings[binding].twice = Some(first);
                }
            }
        }
        names
    }

    /// A `defop` the walk meets. On the top level it has its place in [`Scoped::defops`] already,
    /// or the engine does not read it.
    fn definition(&mut self, node: usize) -> Result<(), &'static str> {
        let Role::Defop(index) = self.out.roles[node] else {
            // DEFOP-06: nothing in it is read, and it defines no name.
            if self.tree.tops().binary_search(&node).is_err() {
                self.broken(node, "E-FORM-04");
                return Ok(());
            }
            return match self.unread.get(&node) {
                Some(&Header::Wrong(line)) => {
                    self.out.roles[node] = Role::Broken;
                    self.out.order.push(node);
                    self.out.findings.push(finding("E-FORM-03", line));
                    Ok(())
                }
                Some(&Header::Lacks(part)) => Err(part),
                _ => unreachable!("define met every form on the top level"),
            };
        };
        let defop = &self.out.defops[index];
        let (params, types, body) = (
            defop.params.clone(),
            defop.types.clone(),
            defop.body.clone(),
        );
        let frame = self.frames.len();
        for (&param, declared) in params.iter().zip(&types) {
            self.out.roles[param] = Role::Param(declared.clone());
            self.out.order.push(param);
        }
        let names = self.parameters(node, &params, frame);
        self.frames.push(Frame {
            ready: usize::MAX,
            in_body: false,
            names,
        });
        self.steps.push(Step::Exit(frame));
        self.steps.push(Step::Leave(node));
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, Context::default()));
        }
        // A default is a literal; it is checked at the definition (DEFOP-30).
        let defaults = self.out.defops[index].defaults.clone();
        for default in defaults.into_iter().flatten() {
            self.out.roles[default] = Role::Literal;
            self.out.order.push(default);
        }
        Ok(())
    }

    /// The `defop` on the top level: their names hold everywhere, before the walk begins.
    fn define(&mut self) {
        let tree = self.tree;
        for &top in tree.tops() {
            let Item::Seq {
                bracket: Bracket::Round,
                children,
            } = &tree.nodes()[top].item
            else {
                continue;
            };
            if children.first().and_then(|&k| self.leaf(k)) != Some("defop") {
                continue;
            }
            let header = self.header(top, children);
            let name = children.get(1).and_then(|&k| self.leaf(k));
            let name = name.filter(|text| matches!(leaf::kind(text), Kind::Name | Kind::Blank));
            // What a call of its name means.
            let meaning = match header {
                Header::Read(defop) => {
                    self.out.defops.push(defop);
                    self.out.roles[top] = Role::Defop(self.out.defops.len() - 1);
                    Ok(self.out.defops.len() - 1)
                }
                Header::Wrong(line) => {
                    self.out.unread.insert(top);
                    // Whether a name twice among its parameters is a finding too (DEFOP-10), no
                    // rule says.
                    if self.twice_a_parameter(children) {
                        self.unstated(FN_FINDINGS);
                    }
                    self.unread.insert(top, Header::Wrong(line));
                    // No rule says what a call of it is.
                    Err(FN_FINDINGS)
                }
                Header::Lacks(part) => {
                    self.unread.insert(top, Header::Lacks(part));
                    Err(part)
                }
            };
            // _ defines no name (DEFOP-37).
            let Some(name) = name.filter(|text| leaf::kind(text) == Kind::Name) else {
                continue;
            };
            let line = self.line(top);
            let named = self.line(children[1]);
            // LET-10: a core form keeps its meaning, so no call means this `defop`.
            let core = CORE_FORMS.contains(&name);
            if core {
                if meaning.is_err() {
                    self.unstated(FN_FINDINGS);
                }
                self.out.findings.push(finding("E-NAME-04", named));
            }
            // DEFOP-12: at the definition, also where the name stands in the next line.
            let small = name.starts_with(|c: char| c.is_ascii_lowercase());
            if !small || name.starts_with("def") {
                // Whether a form that is written wrong has this finding too, no rule says.
                if self.unread.contains_key(&top) {
                    self.unstated(FN_FINDINGS);
                }
                self.out.findings.push(finding("E-NAME-04", line));
            }
            if core {
                continue;
            }
            match self.defined.get_mut(name) {
                None => {
                    self.defined.insert(name, meaning);
                }
                // DEFOP-11: at the later definition. Which one a call means, no rule says.
                Some(first) => {
                    let unread = first.is_err() || meaning.is_err();
                    *first = Err(FN_FINDINGS);
                    if line != named {
                        self.unstated(LINE_OF_A_FINDING);
                    }
                    if unread {
                        self.unstated(FN_FINDINGS);
                    }
                    self.out.findings.push(finding("E-NAME-02", line));
                }
            }
        }
    }

    /// Whether two parameters of a `defop` that is written wrong have one name.
    fn twice_a_parameter(&self, children: &[usize]) -> bool {
        let Some(Item::Seq {
            bracket: Bracket::Square,
            children: entries,
        }) = children.get(2).map(|&k| &self.tree.nodes()[k].item)
        else {
            return false;
        };
        let mut names = HashSet::new();
        entries.iter().any(|&entry| {
            let Item::Seq { children, .. } = &self.tree.nodes()[entry].item else {
                return false;
            };
            let name = children.first().and_then(|&k| self.leaf(k));
            name.is_some_and(|text| leaf::kind(text) == Kind::Name && !names.insert(text))
        })
    }

    /// A type as a signature writes it: one of the plain ones or `(Fn [A …] B)` (FN-28).
    fn declared(&self, node: usize, depth: usize) -> Option<Declared> {
        let children = match &self.tree.nodes()[node].item {
            Item::Leaf(name) => return Declared::of(name),
            Item::Seq {
                bracket: Bracket::Round,
                children,
            } => children,
            Item::Seq { .. } => return None,
        };
        let &[head, arguments, result] = children.as_slice() else {
            return None;
        };
        let Item::Seq {
            bracket: Bracket::Square,
            children: entries,
        } = &self.tree.nodes()[arguments].item
        else {
            return None;
        };
        if self.leaf(head) != Some("Fn") || depth >= DEEPEST_TYPE {
            return None;
        }
        let arguments = entries.iter().map(|&k| self.declared(k, depth + 1));
        let arguments = arguments.collect::<Option<Vec<_>>>()?;
        let result = self.declared(result, depth + 1)?;
        Some(Declared::Function(Rc::new((arguments, result))))
    }

    /// `(defop name [(p Type) …] -> Type [:pure] body…)` (DEFOP-01, DEFOP-21).
    fn header(&self, node: usize, children: &[usize]) -> Header {
        match self.options(node, children) {
            Ok(options) => self.signature(node, children, options),
            // An option is wrong. Where the rest of the form is wrong too, in another line, no
            // rule says which of the two lines the finding names.
            Err(line) => match self.signature(node, children, Options::default()) {
                Header::Wrong(other) if other != line => Header::Lacks(FN_FINDINGS),
                _ => Header::Wrong(line),
            },
        }
    }

    /// DEFOP-21: every keyword before the body is an option, and after `:where` its vector. Else
    /// the line of the one that is none, stands there twice or has no body behind it.
    fn options(&self, node: usize, children: &[usize]) -> Result<Options, u32> {
        let (mut pure, mut gpu, mut bounded) = (false, false, false);
        let mut first_of_body = BODY;
        let mut last = self.line(node);
        while let Some(&k) = children.get(first_of_body) {
            let Some(word) = self.leaf(k).filter(|w| leaf::kind(w) == Kind::Keyword) else {
                break;
            };
            last = self.tree.nodes()[k].line;
            let seen = match word {
                ":pure" => &mut pure,
                ":gpu" => &mut gpu,
                ":where" => &mut bounded,
                _ => return Err(last),
            };
            if std::mem::replace(seen, true) {
                return Err(last);
            }
            first_of_body += 1 + usize::from(word == ":where");
        }
        if first_of_body > BODY && first_of_body >= children.len() {
            return Err(last);
        }
        Ok(Options {
            pure,
            gpu,
            bounded,
            first_of_body,
        })
    }

    /// The form of a `defop` with these options.
    fn signature(&self, node: usize, children: &[usize], options: Options) -> Header {
        let form = self.line(node);
        let Options {
            pure,
            gpu,
            bounded,
            first_of_body,
        } = options;
        let &[_, name, vector, arrow, result, ..] = children else {
            return Header::Wrong(form);
        };
        let Item::Seq {
            bracket: Bracket::Square,
            children: entries,
        } = &self.tree.nodes()[vector].item
        else {
            return Header::Wrong(form);
        };
        let named_name = self
            .leaf(name)
            .is_some_and(|text| matches!(leaf::kind(text), Kind::Name | Kind::Blank));
        if !named_name || self.leaf(arrow) != Some("->") || first_of_body >= children.len() {
            return Header::Wrong(form);
        }
        let (mut params, mut named, mut written) = (Vec::new(), Vec::new(), Vec::new());
        let mut keyword = None;
        for &entry in entries {
            if let Some(word) = self.leaf(entry) {
                if leaf::kind(word) != Kind::Keyword || keyword.is_some() {
                    return Header::Wrong(form);
                }
                keyword = Some(word);
                continue;
            }
            let Item::Seq {
                bracket: Bracket::Round,
                children,
            } = &self.tree.nodes()[entry].item
            else {
                return Header::Wrong(form);
            };
            let (param, declared, default) = match *children.as_slice() {
                [param, declared] => (param, declared, None),
                [param, declared, word, default]
                    if keyword.is_some() && self.leaf(word) == Some(":default") =>
                {
                    (param, declared, Some(default))
                }
                _ => return Header::Wrong(form),
            };
            let blank_or_name = self
                .leaf(param)
                .is_some_and(|text| matches!(leaf::kind(text), Kind::Name | Kind::Blank));
            if !blank_or_name {
                return Header::Wrong(form);
            }
            match keyword.take() {
                // TYPE-12: the keyword and the name are one.
                Some(word) if word.strip_prefix(':') != self.leaf(param) => {
                    return Header::Wrong(form);
                }
                Some(word) => named.push(word.to_string()),
                // No rule says where a positional parameter after a named one stands.
                None if !named.is_empty() => return Header::Lacks(FN_FINDINGS),
                None => {}
            }
            params.push(param);
            written.push((declared, default));
        }
        if keyword.is_some() {
            return Header::Wrong(form);
        }
        if gpu {
            return Header::Lacks(part::of_head("readback"));
        }
        if bounded {
            return Header::Lacks(part::of_head("definterface"));
        }
        let Some(result) = self.declared(result, 0) else {
            return Header::Lacks(self.lacking_type(result));
        };
        let (mut types, mut defaults) = (Vec::new(), Vec::new());
        for (declared, default) in written {
            let Some(of) = self.declared(declared, 0) else {
                return Header::Lacks(self.lacking_type(declared));
            };
            types.push(of);
            if let Some(default) = default {
                match self.leaf(default).map(leaf::kind) {
                    Some(
                        Kind::Name | Kind::FieldPath | Kind::Blank | Kind::NoNumber | Kind::Beyond,
                    ) => {
                        return Header::Lacks(DEFAULTS);
                    }
                    Some(_) => {}
                    None => return Header::Lacks(DEFAULTS),
                }
            }
            defaults.push(default);
        }
        Header::Read(Defop {
            node,
            params,
            named,
            defaults,
            types,
            result,
            body: children[first_of_body..].to_vec(),
            pure,
            stateful: false,
            reads: false,
            circle: None,
            cells: false,
        })
    }

    /// The part that a type brings which [`Walk::declared`] does not read: the first one in it.
    fn lacking_type(&self, node: usize) -> &'static str {
        let mut todo = vec![(node, 0)];
        while let Some((node, depth)) = todo.pop() {
            let children = match &self.tree.nodes()[node].item {
                Item::Leaf(name) if Declared::of(name).is_some() => continue,
                Item::Leaf(name) => return Self::part_of_type(name),
                Item::Seq { children, .. } => children,
            };
            let head = children.first().and_then(|&k| self.leaf(k)).unwrap_or("");
            if head != "Fn" {
                return Self::part_of_type(head);
            }
            if depth >= DEEPEST_TYPE {
                return LARGE_TYPES;
            }
            let &[_, arguments, result] = children.as_slice() else {
                break;
            };
            let Item::Seq {
                bracket: Bracket::Square,
                children: entries,
            } = &self.tree.nodes()[arguments].item
            else {
                break;
            };
            let parts = entries.iter().chain([&result]).rev();
            todo.extend(parts.map(|&part| (part, depth + 1)));
        }
        // Not written as a type (TYPE-09).
        Self::part_of_type("")
    }

    fn part_of_type(name: &str) -> &'static str {
        match name {
            "List" | "Range" | "Array" | "Map" | "Set" | "Seq" | "Pool" => part::COLLECTIONS,
            "Vec2" | "Vec3" | "Vec4" | "IVec2" | "IVec3" | "Color" => part::LIBRARY,
            "Unit" | "Events" => part::of_head("send"),
            "Time" | "ShowTime" | "Duration" => part::of_head("now"),
            "Id" => part::of_head("new-id"),
            "Camera" => part::of_head("camera"),
            "Curve" | "Mesh" | "Canvas" => part::of_head("draw"),
            "Raster" | "Size" => part::of_head("rel"),
            // A variable of a type, which interfaces bound.
            name if name.len() == 1 => part::of_head("definterface"),
            // A record, or no type at all (TYPE-09).
            _ => part::of_head("defrecord"),
        }
    }

    /// What the calls of the `defop` bring, once every body is read: which of them has state
    /// (DEFOP-19), which reads `(entered?)` at its call (DEFOP-17), and the findings of purity.
    fn purity(&mut self) -> Result<(), &'static str> {
        let count = self.out.defops.len();
        // The calls in each body, and in the whole program the calls of each `defop`.
        let mut calls = vec![Vec::new(); count];
        let mut callers = vec![0usize; count];
        let mut branched = vec![false; count];
        for (node, role) in self.out.roles.iter().enumerate() {
            if let Role::Call { defop, branch, .. } | Role::Bare { defop, branch, .. } = *role {
                callers[defop] += 1;
                branched[defop] |= branch.is_some();
                if let Some(of) = self.lies_in(node) {
                    calls[of].push(defop);
                }
            }
        }
        // A `defop` on a circle of calls is recursive (PURE-25).
        for (defop, circle) in circles(&calls).iter().enumerate() {
            self.out.defops[defop].circle = *circle;
        }
        // Each after those it calls.
        let mut order = Vec::with_capacity(count);
        let mut seen = vec![false; count];
        for start in 0..count {
            if std::mem::replace(&mut seen[start], true) {
                continue;
            }
            let mut path = vec![(start, 0)];
            while let Some(&(defop, edge)) = path.last() {
                if let Some(&to) = calls[defop].get(edge) {
                    path.last_mut().expect("the defop").1 += 1;
                    if !std::mem::replace(&mut seen[to], true) {
                        path.push((to, 0));
                    }
                    continue;
                }
                order.push(defop);
                path.pop();
            }
        }
        // Who calls each, to look again where what a callee brings has grown.
        let mut callers_of = vec![Vec::new(); count];
        for (caller, callees) in calls.iter().enumerate() {
            for &callee in callees {
                callers_of[callee].push(caller);
            }
        }
        let mut queued = vec![true; count];
        let mut queue: std::collections::VecDeque<usize> = order.into_iter().collect();
        // Each of the two facts of a `defop` only ever grows, so this ends.
        while let Some(defop) = queue.pop_front() {
            queued[defop] = false;
            let (first, end) = (self.out.defops[defop].node, self.out.defops[defop].node);
            let end = self.ends_of(end);
            let (mut stateful, mut reads, mut cells) = (false, false, false);
            // The innermost branch around each `fn` of this body, looking through the `fn`.
            let mut around: Vec<(usize, Option<usize>)> = Vec::new();
            for node in first..end {
                around.retain(|&(f, _)| node < self.out.ends[f]);
                let outside = around.last().and_then(|&(_, branch)| branch);
                match self.out.roles[node] {
                    Role::Prev { .. } | Role::EveryWhen { .. } | Role::Pulse(_) => cells = true,
                    Role::Fn { branch, .. } => around.push((node, branch.or(outside))),
                    // DEFOP-19: in an own branch it is state, also behind a `fn` (FN-02).
                    Role::Entered { branch, .. } => {
                        cells |= branch.or(outside).is_some();
                        reads |= branch.or(outside).is_none();
                    }
                    // A bare name reads where it stands (FN-16). Whether that in an own branch
                    // is state of this operator, DEFOP-18 does not say.
                    Role::Bare { defop, branch, .. } => {
                        let callee = &self.out.defops[defop];
                        if callee.reads && branch.or(outside).is_some() {
                            self.out.unstated.get_or_insert(FN_FINDINGS);
                        }
                        reads |= callee.reads;
                    }
                    Role::Call { defop, branch, .. } => {
                        let callee = &self.out.defops[defop];
                        // DEFOP-18: the bit of an own branch is state of this operator. It says
                        // so of a call without a `fn` in between.
                        if callee.reads && branch.is_none() && outside.is_some() {
                            self.out.unstated.get_or_insert(FN_FINDINGS);
                        }
                        stateful |= callee.stateful || callee.reads && branch.is_some();
                        reads |= callee.reads && branch.is_none();
                    }
                    _ => {}
                }
            }
            let of = &mut self.out.defops[defop];
            of.cells = cells;
            stateful |= cells;
            if (of.stateful, of.reads) != (stateful, reads) {
                (of.stateful, of.reads) = (stateful, reads);
                for &caller in &callers_of[defop] {
                    if !std::mem::replace(&mut queued[caller], true) {
                        queue.push_back(caller);
                    }
                }
            }
        }
        // DEFOP-04: an operator with state that is called at more than one place, one of them in a
        // branch, is what the model does not compute (box `instances`).
        if (0..count).any(|d| self.out.defops[d].stateful && callers[d] > 1 && branched[d]) {
            self.out.boxed = Some(INSTANCES);
        }
        self.named_places();
        self.places_of_a_defop();
        Ok(())
    }

    /// PREV-09, DEFOP-18, FN-12, FN-13, FN-15: what a call or a bare name of a `defop` brings
    /// into the start values and the `fn` around it, once for each it lies in (PURE-09,
    /// PURE-57).
    fn named_places(&mut self) {
        for named in std::mem::take(&mut self.named) {
            let node = named.node;
            let (defop, branch, called) = match self.out.roles[node] {
                Role::Call { defop, branch, .. } => (defop, branch, true),
                Role::Bare { defop, branch, .. } => (defop, branch, false),
                _ => continue,
            };
            let callee = &self.out.defops[defop];
            let (stateful, reads) = (callee.stateful, callee.reads);
            // The starts and the `fn` that the branch stands in, from the branch around the
            // node, also behind a `fn`.
            let through = |places: &[usize]| {
                let branch = named.through;
                branch.map_or(0, |branch| places.partition_point(|&p| p < branch))
            };
            if !called {
                // FN-15: a finding at the name itself.
                if stateful {
                    self.out
                        .findings
                        .push(finding("E-REIN-01", self.line(node)));
                    // Whether a start value, a `fn` or a `:pure` body around the name has a
                    // finding of its own for it, no rule says.
                    if !named.starts.is_empty() || !named.fns.is_empty() {
                        self.unstated(FN_FINDINGS);
                    }
                } else if reads && (through(&named.starts) > 0 || through(&named.fns) > 0) {
                    self.unstated(FN_FINDINGS);
                }
                continue;
            }
            let places = |around: &[usize], sure: bool| {
                if stateful {
                    (around.len(), true)
                } else if reads {
                    // DEFOP-18 speaks of a call in a start value without a `fn` in between.
                    let own = branch.map_or(0, |b| around.partition_point(|&p| p < b));
                    (own, sure || through(around) == own)
                } else {
                    (0, true)
                }
            };
            let (in_starts, mut sure) = places(&named.starts, false);
            let (in_fns, _) = places(&named.fns, true);
            // FN-12 reaches through an inner `fn`: the bit of a branch around it.
            let in_fns = if reads && !stateful {
                through(&named.fns)
            } else {
                in_fns
            };
            sure &= in_starts == 0 || in_fns == 0 || stateful;
            if !sure {
                self.unstated(FN_FINDINGS);
            }
            self.state_in_a_start(node, in_starts, true);
            self.state_in_a_fn(node, in_fns, true);
        }
    }

    /// A `fn` has no state of its own (FN-02): what arises at `node` has its finding, one for
    /// each of the `places` `fn` it arises in (PURE-09).
    fn state_in_a_fn(&mut self, node: usize, places: usize, one_line: bool) {
        self.state_finding("E-REIN-01", node, places, one_line);
    }

    /// The `defop` in whose body a node lies, if it lies in one.
    fn lies_in(&self, node: usize) -> Option<usize> {
        let after = self.out.defops.partition_point(|d| d.node < node);
        let defop = after.checked_sub(1)?;
        (node < self.ends_of(self.out.defops[defop].node)).then_some(defop)
    }

    /// The place after the last node in a node.
    fn ends_of(&self, node: usize) -> usize {
        self.out.ends[node]
    }

    /// PURE-19, PURE-10: what is not pure in the body of a `defop` that promises to be, at the
    /// cell or at the call that leads to one. PURE-27, PURE-24: the same places in a recursive
    /// operator with state. A body that is both has a finding for each (PURE-56), a call one of
    /// each (PURE-57).
    fn places_of_a_defop(&mut self) {
        let mut found = Vec::new();
        for defop in &self.out.defops {
            let recursive = defop.circle.is_some() && defop.stateful;
            if !defop.pure && !recursive {
                continue;
            }
            let mut names = HashSet::new();
            let mut unsure = false;
            // The innermost branch around each `fn` of this body, looking through the `fn`.
            let mut around: Vec<(usize, Option<usize>)> = Vec::new();
            for node in defop.node..self.ends_of(defop.node) {
                around.retain(|&(f, _)| node < self.out.ends[f]);
                let outside = around.last().and_then(|&(_, branch)| branch);
                let impure = match self.out.roles[node] {
                    Role::Prev {
                        target: Target::Name(used),
                        ..
                    } => {
                        // Whether two `prev` of one name are one place or two, no rule says.
                        if !names.insert(self.out.uses[used].binding) {
                            self.out.unstated.get_or_insert(FN_FINDINGS);
                        }
                        true
                    }
                    // The beat of an `every` stands at the place of its `n`. In which of two lines
                    // its finding stands, no rule says.
                    Role::EveryWhen { condition, .. } => {
                        if self.leaf(condition).is_some()
                            && matches!(self.out.roles[condition], Role::Pulse(_))
                            && self.line(condition) != self.line(node)
                        {
                            self.out.unstated.get_or_insert(RENEWED);
                        }
                        true
                    }
                    Role::Prev { .. } | Role::Pulse(_) => true,
                    Role::Fn { branch, .. } => {
                        around.push((node, branch.or(outside)));
                        false
                    }
                    // DEFOP-19: in an own branch it is state, also behind a `fn` (FN-02).
                    Role::Entered { branch, .. } => branch.or(outside).is_some(),
                    Role::Call {
                        defop: called,
                        branch,
                        ..
                    } => {
                        let callee = &self.out.defops[called];
                        // A call that stays on the circle leads to a cell where the callee holds
                        // one itself. Where its state is only that of this operator, it is no
                        // place of its own; where it may be that of a third, no rule says.
                        let stays = defop.circle.is_some() && callee.circle == defop.circle;
                        let state = if stays && callee.node != defop.node {
                            unsure |= callee.stateful && !callee.cells;
                            callee.cells
                        } else {
                            !stays && callee.stateful
                        };
                        state || callee.reads && branch.is_some()
                    }
                    _ => false,
                };
                if impure {
                    let line = self.line(node);
                    found.extend(defop.pure.then_some(("E-REIN-06", line)));
                    found.extend(recursive.then_some(("E-REKURSION-01", line)));
                }
            }
            if unsure {
                self.out.unstated.get_or_insert(FN_FINDINGS);
            }
        }
        found.sort_unstable();
        for (k, &(code, line)) in found.iter().enumerate() {
            if k > 0 && found[k - 1] == (code, line) {
                self.out.repeated.push(finding(code, line));
            } else {
                self.out.findings.push(finding(code, line));
            }
        }
    }

    /// A form that is not written as its chapter says, or lacks an argument: a finding, and
    /// nothing under it is read.
    fn broken(&mut self, node: usize, code: &str) {
        self.out.roles[node] = Role::Broken;
        self.out.order.push(node);
        self.out.findings.push(finding(code, self.line(node)));
    }

    /// An `if` has its condition and two branches (IF-01); every one is read (IF-03).
    fn condition_form(&mut self, node: usize, children: &[usize], context: Context) {
        let items = &children[1..];
        if let &[condition, then, otherwise] = items {
            self.out.roles[node] = Role::If {
                condition,
                then,
                otherwise,
            };
            self.one_line(node, items);
            self.steps.push(Step::Leave(node));
            for &branch in [otherwise, then].iter() {
                let inside = Context {
                    branch: Some(branch),
                    reader: None,
                    through: Some(branch),
                    ..context
                };
                self.steps.push(Step::Enter(branch, inside));
            }
            self.steps.push(Step::Enter(condition, context));
            return;
        }
        self.broken(node, "E-FORM-02");
        self.one_line(node, items);
        // No rule says what the checker reports in an `if` that is not written as one; only
        // where it holds values alone, and a `Bool` first, there is nothing it could report.
        let plain = items.iter().enumerate().all(|(k, &item)| {
            self.leaf(item).is_some_and(|text| match leaf::kind(text) {
                Kind::Bool => true,
                Kind::Number | Kind::String | Kind::Keyword => k > 0,
                _ => false,
            })
        });
        if !plain {
            self.unstated(FINDINGS_ON_PREV_AND_IF);
        }
    }

    /// `reset-when` and `every-when` have a condition and a body (RESET-01, EVERY-01, FORM-01).
    fn renewing_form(&mut self, node: usize, head: &str, children: &[usize], context: Context) {
        let [_, condition, body @ ..] = children else {
            return self.malformed(node, "E-FORM-03", &children[1..]);
        };
        let (condition, body) = (*condition, body.to_vec());
        if body.is_empty() {
            return self.malformed(node, "E-FORM-03", &children[1..]);
        }
        let every = head == "every-when";
        self.out.roles[node] = if every {
            let one_line = self.all_in_line(node, children);
            self.state_in_a_start(node, self.starts.len(), one_line);
            self.state_in_a_fn(node, self.fns.len(), one_line);
            Role::EveryWhen {
                condition,
                body: body.clone(),
                branch: context.branch,
            }
        } else {
            Role::ResetWhen {
                condition,
                body: body.clone(),
            }
        };
        let inside = Context {
            reader: if every { Some(node) } else { context.reader },
            ..context
        };
        self.steps.push(Step::Leave(node));
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, inside));
        }
        self.steps.push(Step::Enter(condition, context));
    }

    /// `(every n k)` is `(every-when (pulse-every n) k)`, the body at its written places and the
    /// beat at the place of `n` (REWRITE-01, REWRITE-02).
    fn every_form(
        &mut self,
        node: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let [_, count, body @ ..] = children else {
            self.unstated(RENEWED);
            self.malformed(node, "E-FORM-03", &children[1..]);
            return Ok(());
        };
        if body.is_empty() {
            // FORM-01 speaks of the core forms, and `every` is none.
            self.unstated(RENEWED);
            self.malformed(node, "E-FORM-03", &children[1..]);
            return Ok(());
        }
        let count = *count;
        let n = self.counted(count)?;
        let one_line = self.all_in_line(node, children);
        self.out.roles[count] = Role::Pulse(n);
        self.out.roles[node] = Role::EveryWhen {
            condition: count,
            body: body.to_vec(),
            branch: context.branch,
        };
        // Its run is state (EVERY-03), and so is the count of its beat (EVERY-14).
        self.state_in_a_start(node, self.starts.len(), one_line);
        self.state_in_a_start(count, self.starts.len(), one_line);
        // The two places in each `fn` around it (FN-02, PURE-09).
        self.state_in_a_fn(node, self.fns.len(), one_line);
        self.state_in_a_fn(count, self.fns.len(), one_line);
        let inside = Context {
            reader: Some(node),
            ..context
        };
        self.steps.push(Step::Leave(node));
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, inside));
        }
        self.steps.push(Step::Leave(count));
        Ok(())
    }

    /// The `n` of a `pulse-every`: an `Int` of at least 1 in the text. What else it may be, the
    /// question NR-88 asks.
    fn counted(&self, node: usize) -> Result<u32, &'static str> {
        self.leaf(node)
            .filter(|text| leaf::kind(text) == Kind::Number)
            .and_then(|text| text.parse::<i32>().ok())
            .and_then(|n| u32::try_from(n).ok())
            .filter(|&n| n >= 1)
            .ok_or(part::PULSE_COUNT)
    }

    /// `(pulse-every n)` takes `n`, and `:phase`, which is the library's (EVERY-14).
    fn pulse_call(
        &mut self,
        node: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        match children {
            [_, count] => {
                let n = self.counted(*count)?;
                self.out.roles[node] = Role::Pulse(n);
                self.out.order.push(node);
                let one_line = self.all_in_line(node, children);
                self.state_in_a_start(node, self.starts.len(), one_line);
                self.state_in_a_fn(node, self.fns.len(), one_line);
                Ok(())
            }
            [_, _, phase, _] if self.leaf(*phase) == Some(":phase") => Err(part::LIBRARY),
            _ => {
                // What such a call counts, no rule says, so it is state nowhere.
                if !self.starts.is_empty() || !self.fns.is_empty() {
                    self.unstated(RENEWED);
                }
                self.misused(node, children, context);
                Ok(())
            }
        }
    }

    /// `(entered?)` takes no argument (ENTER-01, DEFOP-34). In a branch of a start value it is
    /// state of its own (ENTER-09).
    fn entered_call(
        &mut self,
        node: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        if children.len() > 1 {
            self.misused(node, children, context);
            return Ok(());
        }
        self.out.roles[node] = Role::Entered {
            branch: context.branch,
            reader: context.reader,
        };
        self.out.order.push(node);
        // The starts and the `fn` that the branch stands in. A `fn` in a branch reads the
        // bit of that branch, which is state of a `fn` around the branch (FN-02).
        let inside = |places: &[usize], branch: Option<usize>| {
            branch.map_or(0, |branch| places.partition_point(|&p| p < branch))
        };
        let places = inside(&self.starts, context.branch);
        if inside(&self.starts, context.through) != places {
            self.unstated(FN_FINDINGS);
        }
        let one_line = self.all_in_line(node, children);
        self.state_in_a_start(node, places, one_line);
        self.state_in_a_fn(node, inside(&self.fns, context.through), one_line);
        Ok(())
    }

    /// A call of a built-in value or function with arguments it does not take: `E-AUFRUF-01`.
    /// What the checker reports in arguments that are more than values, no rule says.
    fn misused(&mut self, node: usize, children: &[usize], context: Context) {
        let plain = children[1..].iter().all(|&item| {
            self.leaf(item).is_some_and(|text| {
                matches!(
                    leaf::kind(text),
                    Kind::Bool | Kind::Number | Kind::String | Kind::Keyword
                )
            })
        });
        if !plain || !self.all_in_line(node, children) || context.under_prev {
            self.unstated(RENEWED);
        }
        self.out.roles[node] = Role::Misused;
        self.out.order.push(node);
        self.out
            .findings
            .push(finding("E-AUFRUF-01", self.line(node)));
    }

    /// A form not written as one. No rule says what the checker reports under it, so only where
    /// it holds nothing, or a `Bool`, is there nothing it could report.
    fn malformed(&mut self, node: usize, code: &str, items: &[usize]) {
        self.broken(node, code);
        let plain = items.len() <= 1
            && items.iter().all(|&item| {
                self.leaf(item)
                    .is_some_and(|text| leaf::kind(text) == Kind::Bool)
            });
        if !plain || !self.all_in_line(node, items) {
            self.unstated(RENEWED);
        }
    }

    fn all_in_line(&self, node: usize, parts: &[usize]) -> bool {
        parts.iter().all(|&k| self.line(k) == self.line(node))
    }

    /// Stops where a finding on this form has no sure line: its parts begin in other lines.
    fn one_line(&mut self, node: usize, parts: &[usize]) {
        let broken = matches!(self.out.roles[node], Role::Broken);
        if broken && parts.iter().any(|&k| self.line(k) != self.line(node)) {
            self.unstated(FINDINGS_ON_PREV_AND_IF);
        }
    }

    /// `(prev e start)` (PREV-01). With more than these, it is a rewrite (`40-state`).
    fn state_form(
        &mut self,
        node: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let (target, start) = match children {
            [_] => {
                self.broken(node, "E-FORM-03");
                return Ok(());
            }
            [_, target] => (*target, None),
            [_, target, start] => (*target, Some(*start)),
            _ => return Err(part::REWRITES),
        };
        let inside = Context {
            under_prev: true,
            ..context
        };
        let one_line = children.iter().all(|&k| self.line(k) == self.line(node));
        // A bare name or a field path is what the `prev` looks back at; anything else is an
        // expression without a name (PREV-02, PREV-05).
        let name = match self.leaf(target).map(|text| (text, leaf::kind(text))) {
            Some((text, Kind::Name)) => Some(text),
            Some((text, Kind::FieldPath)) => {
                let before = text.split('.').next().unwrap_or("");
                if before.is_empty() || leaf::kind(before) != Kind::Name {
                    return Err(part::NAMELESS_PATH);
                }
                Some(before)
            }
            Some((_, Kind::Blank)) => return Err(part::HOLES),
            _ => None,
        };
        let looked = match name {
            Some(name) => {
                let Some(used) = self.resolve(target, name, context, true) else {
                    // What a `prev` on the name of a `defop` looks back at, no rule says.
                    return Err(if self.defined.contains_key(name) {
                        FN_FINDINGS
                    } else {
                        part::of_head(name)
                    });
                };
                let binding = self.out.uses[used].binding;
                self.out.bindings[binding].looked = true;
                if self.out.uses[used].ambiguous {
                    if !one_line {
                        self.unstated(FINDINGS_ON_PREV_AND_IF);
                    }
                    self.out
                        .findings
                        .push(finding("E-NAME-03", self.line(target)));
                }
                Target::Name(used)
            }
            None => {
                if !one_line {
                    self.unstated(FINDINGS_ON_PREV_AND_IF);
                }
                self.out
                    .repeated
                    .push(finding("W-ZUSTAND-03", self.line(node)));
                Target::Expression(target)
            }
        };
        if start.is_none() {
            if !one_line {
                self.unstated(FINDINGS_ON_PREV_AND_IF);
            }
            self.out
                .findings
                .push(finding("E-ZUSTAND-02", self.line(node)));
        }
        // A cell that arises in a start value: that of a `prev` without a name, or of a name
        // bound in it.
        let places = match looked {
            Target::Expression(_) => self.starts.len(),
            Target::Name(used) => {
                let form = self.out.bindings[self.out.uses[used].binding].form;
                self.starts.partition_point(|&start| start <= form)
            }
        };
        self.state_in_a_start(node, places, one_line);
        let places = match looked {
            Target::Expression(_) => self.fns.len(),
            Target::Name(used) => {
                let form = self.out.bindings[self.out.uses[used].binding].form;
                self.fns.partition_point(|&f| f <= form)
            }
        };
        self.state_in_a_fn(node, places, one_line);
        self.out.roles[node] = Role::Prev {
            target: looked,
            start,
        };
        self.steps.push(Step::Leave(node));
        if let Some(start) = start {
            self.steps.push(Step::Started);
            self.steps.push(Step::Enter(start, inside));
            self.steps.push(Step::Start(start));
        }
        if let Target::Expression(target) = looked {
            self.steps.push(Step::Enter(target, inside));
        }
        Ok(())
    }

    /// A start value has no state of its own (PREV-06, EVERY-03, ENTER-09): the state that arises
    /// at `node` has its finding, one for each of the `places` start values it arises in (PURE-09).
    fn state_in_a_start(&mut self, node: usize, places: usize, one_line: bool) {
        self.state_finding("E-REIN-05", node, places, one_line);
    }

    fn state_finding(&mut self, code: &str, node: usize, places: usize, one_line: bool) {
        if places == 0 {
            return;
        }
        if places > MOST_IN_STARTS - self.in_starts {
            self.unstated(MANY_FINDINGS);
            return;
        }
        self.in_starts += places;
        if !one_line {
            let prev = matches!(self.out.roles[node], Role::Prev { .. } | Role::Other);
            self.unstated(if prev {
                FINDINGS_ON_PREV_AND_IF
            } else {
                RENEWED
            });
        }
        let found = finding(code, self.line(node));
        for _ in 1..places {
            self.out.repeated.push(found.clone());
        }
        self.out.findings.push(found);
    }

    /// The pairs and the body of a `let` that is written as one (LET-01, LET-13).
    fn parts(&self, children: &[usize]) -> Option<Parts> {
        let [_, vector, body @ ..] = children else {
            return None;
        };
        let Item::Seq {
            bracket: Bracket::Square,
            children: entries,
        } = &self.tree.nodes()[*vector].item
        else {
            return None;
        };
        let named = entries.iter().step_by(2).all(|&k| {
            self.leaf(k)
                .is_some_and(|text| matches!(leaf::kind(text), Kind::Name | Kind::Blank))
        });
        if body.is_empty() || !entries.len().is_multiple_of(2) || !named {
            return None;
        }
        let expressions = entries.iter().skip(1).step_by(2);
        Some(Parts {
            pairs: entries
                .iter()
                .step_by(2)
                .copied()
                .zip(expressions.copied())
                .collect(),
            body: body.to_vec(),
        })
    }

    /// What a form that is not written as one holds: no rule says whether the checker reports
    /// anything in it, so where it holds what could bring a finding if it were read as a `let`,
    /// the engine stops: a name twice among the names of its vector (LET-02), an expression in
    /// its body before the last (LET-12), a name where an expression of the vector stands
    /// (LET-03, CYCLE-01), and anywhere a call, the name of a core form (LET-10) or a leaf that
    /// is no value.
    fn hidden(&mut self, children: &[usize]) {
        if children.len() > 3 {
            self.unstated(NAMES);
        }
        // Each node still to see, and whether it stands where an expression of the vector does.
        let mut todo = Vec::new();
        for (k, &child) in children.iter().enumerate().skip(1) {
            match &self.tree.nodes()[child].item {
                Item::Seq {
                    bracket: Bracket::Square,
                    children: entries,
                } if k == 1 => {
                    let mut names = HashSet::new();
                    let twice = entries.iter().step_by(2).any(|&e| {
                        self.leaf(e)
                            .is_some_and(|text| text != "_" && !names.insert(text))
                    });
                    if twice {
                        self.unstated(NAMES);
                    }
                    todo.extend(entries.iter().enumerate().map(|(i, &e)| (e, i % 2 == 1)));
                }
                _ => todo.push((child, false)),
            }
        }
        while let Some((node, expression)) = todo.pop() {
            match &self.tree.nodes()[node].item {
                Item::Leaf(text) => {
                    let plain = match leaf::kind(text) {
                        Kind::Number | Kind::Bool | Kind::String | Kind::Keyword | Kind::Blank => {
                            true
                        }
                        Kind::Name => !expression && !CORE_FORMS.contains(text),
                        _ => false,
                    };
                    if !plain {
                        self.unstated(NAMES);
                    }
                }
                Item::Seq {
                    bracket: Bracket::Square,
                    children,
                } => todo.extend(children.iter().map(|&k| (k, expression))),
                Item::Seq { .. } => self.unstated(NAMES),
            }
        }
    }

    fn binding_form(
        &mut self,
        node: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let Some(Parts { pairs, body }) = self.parts(children) else {
            self.broken(node, "E-FORM-03");
            self.hidden(children);
            return Ok(());
        };
        let frame = self.frames.len();
        let mut names = Vec::new();
        let mut bound: HashMap<&str, (usize, u32)> = HashMap::new();
        let mut contexts = vec![
            Context {
                owner: None,
                under_prev: false,
                ..context
            };
            pairs.len()
        ];
        for (pair, &(name, expression)) in pairs.iter().enumerate() {
            let text = self.leaf(name).expect("a name or _");
            // _ binds nothing (LET-09), and its expression belongs to no binding.
            if leaf::kind(text) == Kind::Blank {
                continue;
            }
            let binding = self.out.bindings.len();
            self.out.bindings.push(Binding {
                name,
                expression,
                form: node,
                looked: false,
                outer: context.enclosing,
                twice: None,
            });
            contexts[pair] = Context {
                owner: Some(binding),
                enclosing: Some(binding),
                under_prev: false,
                ..context
            };
            names.push(binding);
            self.sight
                .entry(text)
                .or_default()
                .push((frame, pair, binding));
            let line = self.line(name);
            if CORE_FORMS.contains(&text) {
                // LET-10 says "at the binding"; its name and its expression may stand in two lines.
                if line != self.line(expression) {
                    self.unstated(LINE_OF_A_FINDING);
                }
                self.out.findings.push(finding("E-NAME-04", line));
            }
            match bound.get_mut(text) {
                None => {
                    bound.insert(text, (binding, 1));
                }
                Some((first, count)) => {
                    let first = *first;
                    *count += 1;
                    // Of three bindings of a name, how many findings there are, no rule says.
                    if *count > 2 {
                        self.unstated(NAMES);
                    }
                    self.out.bindings[first].twice = Some(binding);
                    self.out.bindings[binding].twice = Some(first);
                    // LET-02 names no line; the name and its expression may stand in two.
                    if line != self.line(expression) {
                        self.unstated(LINE_OF_A_FINDING);
                    }
                    self.out.findings.push(finding("E-NAME-02", line));
                }
            }
        }
        self.out.roles[node] = Role::Body {
            bound: pairs.iter().map(|p| p.1).collect(),
            body: body.clone(),
        };
        self.frames.push(Frame {
            ready: 0,
            in_body: false,
            names,
        });
        self.steps.push(Step::Exit(frame));
        self.steps.push(Step::Leave(node));
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, context));
        }
        self.steps.push(Step::Body(frame));
        for (pair, &(_, expression)) in pairs.iter().enumerate().rev() {
            self.steps.push(Step::Ready(frame, pair + 1));
            self.steps.push(Step::Enter(expression, contexts[pair]));
        }
        Ok(())
    }

    /// The findings that need the whole graph: circles and references that look forward.
    fn circles(&mut self) {
        let count = self.out.bindings.len();
        // A binding needs what a reference in its own expression means (CYCLE-01).
        let mut own = vec![Vec::new(); count];
        // The graph in which a binding also needs what stands anywhere in its expression.
        let mut all = vec![Vec::new(); count];
        // The graph without what a `prev` computes, apart from the bare name it looks back at.
        let mut direct = vec![Vec::new(); count];
        for used in self.out.uses.iter().filter(|used| !used.in_prev) {
            if let Some(owner) = used.owner {
                own[owner].push(used.binding);
                if !used.under_prev {
                    direct[owner].push(used.binding);
                }
            }
            if let Some(enclosing) = used.enclosing {
                all[enclosing].push(used.binding);
            }
        }
        for (binding, of) in self.out.bindings.iter().enumerate() {
            if let Some(outer) = of.outer {
                all[outer].push(binding);
            }
        }
        let circle = circles(&own);
        if circle != circles(&all) {
            self.unstated(CIRCLE);
        } else if circle != circles(&direct) {
            self.unstated(CIRCLE_THROUGH_PREV);
        }
        self.out.on_circle = circle.iter().map(Option::is_some).collect();

        // Each circle with its first binding by line and what runs through it.
        let mut found: HashMap<usize, Circle> = HashMap::new();
        for (binding, group) in circle.iter().enumerate() {
            let Some(group) = *group else { continue };
            let entry = found.entry(group).or_insert_with(|| Circle {
                first: binding,
                members: 0,
                references: HashSet::new(),
            });
            if self.line(self.out.bindings[binding].name)
                < self.line(self.out.bindings[entry.first].name)
            {
                entry.first = binding;
            }
            entry.members += 1;
            for &needed in &own[binding] {
                if circle[needed] == Some(group) {
                    entry.references.insert((binding, needed));
                }
            }
        }
        let mut found: Vec<Circle> = found.into_values().collect();
        found.sort_unstable_by_key(|circle| circle.first);
        for circle in found {
            // More references than bindings: more than one circle runs through them.
            if circle.references.len() > circle.members {
                self.unstated(CIRCLE);
            }
            let binding = &self.out.bindings[circle.first];
            let line = self.line(binding.name);
            if line != self.line(binding.expression) {
                self.unstated(LINE_OF_A_FINDING);
            }
            self.out.findings.push(finding("E-KAUSAL-01", line));
        }

        // A reference that looks forward is an error (LET-03), unless it lies on a circle, which
        // is reported instead (CYCLE-02).
        let mut forward = Vec::new();
        let mut between = false;
        for used in self
            .out
            .uses
            .iter()
            .filter(|used| used.forward && !used.in_prev)
        {
            let from = used.owner.and_then(|owner| circle[owner]);
            let to = circle[used.binding];
            if from.is_some() && from == to {
                continue;
            }
            between |= from.is_some() && to.is_some();
            forward.push(finding("E-NAME-01", self.tree.nodes()[used.node].line));
        }
        if between {
            self.unstated(CIRCLE);
        }
        self.out.findings.append(&mut forward);
    }
}

/// For each expression of a binding, whether state runs with it (INCR-01, INCR-27): a `prev`
/// looks back at its name, or state arises in it: a cell at a `prev` over an expression or at one
/// over a name bound in it, the run of an `every-when`, the count of a `pulse-every`, or the bit
/// of a branch in which `(entered?)` stands.
///
/// A `reset-when` with `(entered?)` in its body counts too. No rule says that state runs there; the
/// model computes such a binding, and computing it can only stop where the model stops.
fn eager(tree: &Tree<'_>, scoped: &Scoped) -> Vec<bool> {
    let nodes = tree.nodes();
    let mut watched = vec![false; nodes.len()];
    for role in &scoped.roles {
        match *role {
            Role::Entered {
                branch: Some(branch),
                ..
            } => watched[branch] = true,
            Role::Call {
                defop,
                branch: Some(branch),
                ..
            }
            | Role::Bare {
                defop,
                branch: Some(branch),
                ..
            } if scoped.defops[defop].reads => watched[branch] = true,
            _ => {}
        }
    }
    // For each node the cells in it: 0 for none, else one more than the innermost `let` a cell
    // belongs to, or the greatest number for state of the node itself. The nodes are numbered in
    // reading order, so a `let` inside a node has a greater number than the node, and one around
    // it a smaller one.
    // Which recursive operators hold `(entered?)`.
    let with_bits: Vec<bool> = scoped
        .defops
        .iter()
        .map(|d| {
            let body = &scoped.roles[d.node..scoped.ends[d.node]];
            d.circle.is_some() && body.iter().any(|r| matches!(r, Role::Entered { .. }))
        })
        .collect();
    let mut cells = vec![0usize; nodes.len()];
    let mut entered = vec![false; nodes.len()];
    for id in (0..nodes.len()).rev() {
        let mut most = match scoped.roles[id] {
            Role::Prev {
                target: Target::Expression(_),
                ..
            }
            | Role::EveryWhen { .. }
            | Role::Pulse(_) => usize::MAX,
            Role::Prev {
                target: Target::Name(used),
                ..
            } => scoped.bindings[scoped.uses[used].binding].form + 1,
            Role::If {
                then, otherwise, ..
            } if watched[then] || watched[otherwise] => usize::MAX,
            _ => 0,
        };
        entered[id] = matches!(scoped.roles[id], Role::Entered { .. });
        if let Role::Bare { defop, .. } = scoped.roles[id] {
            entered[id] = scoped.defops[defop].reads;
        }
        if let Role::Call { defop, .. } = scoped.roles[id] {
            entered[id] = scoped.defops[defop].reads;
            // The state of the operator runs with its call (INCR-27).
            if scoped.defops[defop].stateful {
                most = usize::MAX;
            }
        }
        if let Item::Seq { children, .. } = &nodes[id].item {
            most = children.iter().fold(most, |most, &k| most.max(cells[k]));
            entered[id] |= children.iter().any(|&k| entered[k]);
        }
        // The model computes a binding that writes a bit, needed or not (#377). Where it holds a
        // call of a recursive operator with a bit, the model then stops at its depth (PURE-30),
        // so the engine computes it, too, and stops there.
        if let Role::Call { defop, .. } = scoped.roles[id]
            && with_bits[defop]
        {
            most = usize::MAX;
        }
        // A `fn` reads the bit where it stands, also where it is called elsewhere (FN-04): the
        // bit of its branch is written whenever the `if` is computed. The branch is before the
        // `fn` in reading order, so it is seen later here.
        if let Role::Fn {
            branch: Some(branch),
            ..
        } = scoped.roles[id]
            && entered[id]
        {
            watched[branch] = true;
        }
        if let Role::ResetWhen { body, .. } = &scoped.roles[id]
            && body.iter().any(|&k| entered[k])
        {
            most = usize::MAX;
        }
        cells[id] = most;
    }
    let mut eager = vec![false; nodes.len()];
    for role in &scoped.roles {
        if let Role::Body { bound, .. } = role {
            for &expression in bound {
                eager[expression] = cells[expression] > expression;
            }
        }
    }
    for binding in &scoped.bindings {
        eager[binding.expression] |= binding.looked;
    }
    eager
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

/// For each node of a graph the circle it lies on, named by one of its members; none for a node
/// on no circle. Tarjan's way through the strongly connected parts, with a stack of its own.
fn circles(edges: &[Vec<usize>]) -> Vec<Option<usize>> {
    let count = edges.len();
    let (mut number, mut low) = (vec![usize::MAX; count], vec![0; count]);
    let (mut open, mut is_open) = (Vec::new(), vec![false; count]);
    let mut out = vec![None; count];
    let mut next = 0;
    for start in 0..count {
        if number[start] != usize::MAX {
            continue;
        }
        let mut path = vec![(start, 0)];
        while let Some(&(node, edge)) = path.last() {
            if edge == 0 {
                (number[node], low[node]) = (next, next);
                next += 1;
                open.push(node);
                is_open[node] = true;
            }
            if let Some(&to) = edges[node].get(edge) {
                path.last_mut().expect("the node").1 += 1;
                if number[to] == usize::MAX {
                    path.push((to, 0));
                } else if is_open[to] {
                    low[node] = low[node].min(number[to]);
                }
                continue;
            }
            path.pop();
            if let Some(&(from, _)) = path.last() {
                low[from] = low[from].min(low[node]);
            }
            if low[node] == number[node] {
                let at = open.iter().rposition(|&o| o == node).expect("it is open");
                let part = open.split_off(at);
                let circle = part.len() > 1 || edges[node].contains(&node);
                let name = part.iter().copied().min();
                for member in part {
                    is_open[member] = false;
                    if circle {
                        out[member] = name;
                    }
                }
            }
        }
    }
    out
}

/// Resolves the names of a program the engine has read, or names the part of the first node, in
/// reading order, that it lacks. A program with no node has an empty `main` (TICK-04).
pub(crate) fn resolve(tree: &Tree<'_>) -> Result<Scoped, &'static str> {
    let count = tree.nodes().len();
    let mut walk = Walk {
        tree,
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
            ends: Vec::new(),
            cell_names: Vec::new(),
            defops: Vec::new(),
            unread: HashSet::new(),
        },
        frames: Vec::new(),
        sight: HashMap::new(),
        steps: tree
            .tops()
            .iter()
            .rev()
            .map(|&top| Step::Enter(top, Context::default()))
            .collect(),
        starts: Vec::new(),
        in_starts: 0,
        defined: HashMap::new(),
        unread: HashMap::new(),
        fns: Vec::new(),
        in_fns: 0,
        named: Vec::new(),
    };
    walk.out.ends = ends(tree);
    walk.define();
    walk.walk()?;
    walk.unread_parts();
    walk.circles();
    walk.purity()?;
    let called = walk.out.roles.iter().any(|role| {
        matches!(
            role,
            Role::Call { .. } | Role::Fn { .. } | Role::Bare { .. } | Role::Apply(_)
        )
    });
    if called {
        calls::add(tree, &mut walk.out);
    } else {
        hints::add(tree, &mut walk.out);
    }
    hints::add_elsewhere(tree, &mut walk.out);
    walk.out.eager = eager(tree, &walk.out);
    walk.out.cell_names = vec![None; count];
    for binding in walk.out.bindings.iter().filter(|binding| binding.looked) {
        walk.out.cell_names[binding.expression] = Some(binding.name);
    }
    Ok(walk.out)
}
