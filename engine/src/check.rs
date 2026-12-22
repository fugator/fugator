//! The checker for the parts the engine computes: values, calls of the eight operators, `let`,
//! `do`, names, `if`, `prev`, `reset-when`, `every-when`, `pulse-every`, `(entered?)` and `defop`
//! with its calls (DEFOP-01, DEFOP-34, TYPE-04, TYPE-05). It gives each expression its type and
//! collects the findings. A name has one type for all its uses,
//! which its expression and every use fix together
//! (TYPE-02). The two branches of an `if` have one type (IF-01, TYPE-04), its condition is a
//! `Bool` (IF-04). The start value alone gives a cell its type (PREV-07, PREV-11), and what is
//! written into the cell is expected to have it (PREV-12).
//!
//! Where no rule says what the checker reports, it names a reason to stop instead (ADR-0054
//! sentence 5, `AGENTS.md` rule 26):
//!
//! - [`NUMBER_OF_FINDINGS`]: whether two findings of one type code in one line are two or one, and
//!   whether a finding of a type follows from another, at a call over a call with a finding, at an
//!   argument of a call with the wrong number of arguments, or where a value that is written into
//!   a cell does not have its type beside an expression without one. `54-types` and ADR-0063
//!   record what the model does there as a reading that no sentence says (issue #342).
//! - [`FN_FINDINGS`]: what a finding over a `fn`, a `defop` or a function value is, such as one
//!   on a type where `Unit` or a parameter reaches into a `fn` (#434).
//! - [`LINE_OF_A_FINDING`]: in which line a finding of a type stands, where a call and its
//!   arguments, or a name, begin in different lines (#342, #357).
//! - [`FINDINGS_ON_PREV_AND_IF`]: what the checker reports on a `prev` or an `if`: how many hints
//!   more than two `prev` of one name give, whether two start values that are the same expression
//!   in another text are written alike (PREV-04), in which line a finding stands where the form
//!   spans two, and what is found beside a `prev` without a start value (#362).
//! - [`TYPE_OF_A_START`]: which type a start value gives its cell, where that is a `Float` that
//!   no literal with a point or bare name in it makes, where two `prev` of one name have start
//!   values of two types, or where the type expected around the cell may reach into a name in
//!   the start value. No rule says whether what is done with a cell may reach into the name
//!   (PREV-07 against TYPE-02), and the model decides it by the order in which its code looks
//!   (#362).
//! - [`CODE_OF_A_FINDING`]: what is written into a cell has another type, is no bare name, and
//!   takes its type from a name; or an `if` or a `prev` that takes its type from a name stands in
//!   a body before the last expression. Here a rule does speak (PREV-12, LET-12) and the model
//!   gives the finding at the uses of the name, with another code; the engine stops because the
//!   model judges it (#362). And three places where no rule says which of two findings it is:
//!   arithmetic over a parameter whose use needs another type than a number, as in
//!   `(not (+ x x))`; a `fn` with a `prev` in it that does not have the type a signature names;
//!   and any finding where a cell gives its type to what a call of the value of a name brings
//!   (#362).
//! - [`RESET_CONDITION`]: a condition of a `reset-when` that is no `Bool`: no rule says it must
//!   be one, as IF-04 does for `if` and an example of EVERY-02 shows for `every-when` (#373).
//! - [`RENEWED`]: in which line a finding stands where an `every-when` and its condition begin in
//!   two lines (#373).
//! - [`RENEWED_CODE`]: as [`CODE_OF_A_FINDING`], where the value of a `reset-when` or
//!   `every-when` takes its type from a name (#373).
//!
//! A name brings more places of the first two. A call with a finding and a name in it that stands
//! in another line has no sure line. Where two uses of a name need two types (TYPE-03), the engine
//! gives `E-TYP-10` only for a program of one line with one name of the two types and nothing else
//! to report, and not at a call of more than two arguments. And in a program that uses names, a
//! finding of a type leaves open what follows from it for them: the engine gives it only where it
//! is the only one, no call was passed over because an argument of it has no type, no value of a
//! name with such a finding goes on into another call, and neither of two clashing types of number
//! is one that the uses of a name fix.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use crate::Finding;
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::read::{Item, Tree};
use crate::scope::{self, Declared, FN_FINDINGS, Role, Scoped, Target};

/// The reason to stop where no rule says how many findings there are.
pub(crate) const NUMBER_OF_FINDINGS: &str = "number of findings";

/// The reason to stop where no rule says in which line a finding stands.
pub(crate) const LINE_OF_A_FINDING: &str = "line of a finding";

/// The reason to stop where no rule says which code a finding has.
pub(crate) const CODE_OF_A_FINDING: &str = "code of a finding";

/// The reason to stop where no rule says what the checker reports on a `prev` or an `if`.
pub(crate) const FINDINGS_ON_PREV_AND_IF: &str = "findings on prev and if";

/// The reason to stop where no rule says what the checker reports on a `reset-when`, an
/// `every-when` or `(entered?)`.
pub(crate) const RENEWED: &str = "findings on reset-when, every-when and entered?";

/// The reason to stop where the condition of a `reset-when` is no `Bool`.
const RESET_CONDITION: &str = "condition of reset-when";

/// The reason to stop where the model gives another code than a rule at the value of a
/// `reset-when` or `every-when`.
const RENEWED_CODE: &str = "code of a finding at reset-when or every-when";

/// The reason to stop where no rule says which type a start value gives its cell.
pub(crate) const TYPE_OF_A_START: &str = "type of a start value";

/// The reason to stop at a `Float` literal without a point that rounds to infinity. NUM-10 makes
/// the program undetermined there; the model gives values, as its check looks only at literals
/// with a point (#363).
const LITERAL_BEYOND: &str = "literal beyond Float";

/// The reason to stop at a literal of type `Int` outside its range: it is an error (NUM-12), and
/// the question NR-92 asks with which code.
const INT_RANGE: &str = "NR-92";

/// The reason to stop where the value of `main` is a function.
const MAIN_FUNCTION: &str = "NR-93";

/// The reason to stop where a number is not finite (box `non-finite` of `20-expressions`).
pub(crate) const NON_FINITE: &str = "non-finite";

/// A type that is not known yet.
#[derive(Clone, Copy)]
struct Variable {
    /// What it stands for, once that is known.
    bound: Option<Type>,
    /// The line of the value it is the type of.
    line: u32,
    /// A finding touches it: whether another follows where nothing else fixes it, no rule says.
    spoiled: bool,
}

/// The types of variables and functions. A function type is kept once and named by its number, so
/// that no walk over types is deeper than its own stack.
#[derive(Default)]
struct Types {
    vars: Vec<Variable>,
    /// The types of the parameters and that of the result.
    functions: Vec<(Vec<Type>, Type)>,
    /// How many types the walks have visited, to bound them.
    visited: usize,
}

/// How many types the checker visits for one program before the engine stops: types that share
/// their parts can be exponentially large written out.
const MOST_VISITED: usize = 1 << 22;

/// The reason to stop at more.
pub(crate) const LARGE_TYPES: &str = "larger types than the engine counts";

/// What waits until the types are known.
#[derive(Debug)]
enum Later {
    /// `+ - * /` over an argument whose type nothing had fixed: the arguments and the result are
    /// numbers, where they are fixed at all.
    Arithmetic {
        args: Vec<Type>,
        result: Type,
        line: u32,
    },
    /// `=` or `<` over two values of this type.
    Compared { of: Type, less: bool, line: u32 },
    /// A form that yields no function (FN-29), or a cell that holds none (FN-27).
    NoFunction {
        of: Type,
        code: &'static str,
        line: u32,
    },
    /// The condition of a `reset-when`.
    Reset { of: Type },
    /// The value of a `do`, at which the model and LET-14 differ where it is a function.
    Do { of: Type },
}

impl Types {
    fn var(&mut self, line: u32) -> Type {
        self.vars.push(Variable {
            bound: None,
            line,
            spoiled: false,
        });
        Type::Var(self.vars.len() - 1)
    }

    fn function(&mut self, params: Vec<Type>, result: Type) -> Type {
        self.functions.push((params, result));
        Type::Function(self.functions.len() - 1)
    }

    /// What a type stands for, as far as it is known: no variable that stands for another.
    fn now(&mut self, t: Type) -> Type {
        let mut at = t;
        while let Type::Var(v) = at {
            let Some(next) = self.vars[v].bound else {
                break;
            };
            // Shortens the way for the next time.
            if let Type::Var(w) = next
                && let Some(after) = self.vars[w].bound
            {
                self.vars[v].bound = Some(after);
            }
            at = next;
        }
        at
    }

    /// The variables that nothing has fixed and that lie in the type.
    fn open(&mut self, t: Type, seen: &mut HashSet<usize>, out: &mut Vec<usize>) {
        let mut todo = vec![t];
        while let Some(t) = todo.pop() {
            self.visited += 1;
            match self.now(t) {
                Type::Var(v) if !out.contains(&v) => out.push(v),
                Type::Function(f) if seen.insert(f) => {
                    let (params, result) = &self.functions[f];
                    todo.push(*result);
                    todo.extend(params.iter().copied());
                }
                _ => {}
            }
        }
    }

    /// Marks every open variable of the type as touched by a finding.
    fn spoil(&mut self, t: Type) {
        let mut open = Vec::new();
        self.open(t, &mut HashSet::new(), &mut open);
        for v in open {
            self.vars[v].spoiled = true;
        }
    }

    /// Whether the variable lies in the type.
    fn holds(&mut self, t: Type, variable: usize) -> bool {
        let mut open = Vec::new();
        self.open(t, &mut HashSet::new(), &mut open);
        open.contains(&variable)
    }

    /// The same type with variables and numbers of its own.
    fn copy(&mut self, numbers: &mut Numbers, t: Type, made: &mut HashMap<Type, Type>) -> Type {
        // Each type after its parts.
        let mut todo = vec![(t, false)];
        while let Some((t, ready)) = todo.pop() {
            self.visited += 1;
            let at = self.now(t);
            if made.contains_key(&at) || self.visited > MOST_VISITED {
                continue;
            }
            let new = match at {
                Type::Var(v) => self.var(self.vars[v].line),
                Type::Number(group) => Type::Number(numbers.group(numbers.peek(group))),
                Type::Function(f) => {
                    let (params, result) = self.functions[f].clone();
                    if !ready {
                        todo.push((at, true));
                        todo.push((result, false));
                        todo.extend(params.iter().map(|&p| (p, false)));
                        continue;
                    }
                    let of = |types: &mut Types, t: Type| made.get(&types.now(t)).copied();
                    let params = params.iter().map(|&p| of(self, p).unwrap_or(p)).collect();
                    let result = of(self, result).unwrap_or(result);
                    self.function(params, result)
                }
                plain => plain,
            };
            made.insert(at, new);
        }
        let at = self.now(t);
        made.get(&at).copied().unwrap_or(at)
    }
}

/// What the checker says to a program.
pub(crate) struct Checked {
    /// Every finding.
    pub(crate) findings: Vec<Finding>,
    /// Why the findings cannot be given: no rule says what they are.
    pub(crate) unstated: Option<&'static str>,
    /// Why the program cannot be computed although it has no error.
    pub(crate) open: Option<&'static str>,
    /// For each node, whether it is a number literal of type `Float` (NUM-08, NUM-09).
    pub(crate) floats: Vec<bool>,
}

/// The type of an expression with a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Type {
    /// `Int` or `Float`; which of the two, its group of numbers says.
    Number(usize),
    Bool,
    String,
    Keyword,
    /// The type of an expression before the last of a body (LET-12).
    Unit,
    /// A function: this one of [`Types::functions`].
    Function(usize),
    /// A type that is not known yet, or that another stands for: this one of [`Types::vars`].
    Var(usize),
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
    fn shape(self) -> Option<Type> {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Number {
    Int,
    Float,
}

/// Groups of numbers that must have one type (NUM-07, TYPE-01). A group that nothing fixes is of
/// type `Int` in the end (NUM-08).
#[derive(Default)]
struct Numbers {
    parent: Vec<usize>,
    fixed: Vec<Option<Number>>,
}

impl Numbers {
    fn group(&mut self, fixed: Option<Number>) -> usize {
        self.parent.push(self.parent.len());
        self.fixed.push(fixed);
        self.parent.len() - 1
    }

    fn root(&mut self, mut group: usize) -> usize {
        while self.parent[group] != group {
            self.parent[group] = self.parent[self.parent[group]];
            group = self.parent[group];
        }
        group
    }

    /// Makes two groups one, unless one is `Int` and the other `Float`.
    fn join(&mut self, a: usize, b: usize) -> bool {
        let (a, b) = (self.root(a), self.root(b));
        match (self.fixed[a], self.fixed[b]) {
            (Some(x), Some(y)) if x != y => false,
            (x, y) => {
                self.parent[b] = a;
                self.fixed[a] = x.or(y);
                true
            }
        }
    }

    /// Makes a group that nothing fixes `Int`.
    fn fix_int(&mut self, group: usize) {
        let root = self.root(group);
        self.fixed[root].get_or_insert(Number::Int);
    }

    /// As [`Numbers::kind`], without shortening any way.
    fn peek(&self, mut group: usize) -> Option<Number> {
        while self.parent[group] != group {
            group = self.parent[group];
        }
        self.fixed[group]
    }

    fn kind(&mut self, group: usize) -> Option<Number> {
        let root = self.root(group);
        self.fixed[root]
    }
}

struct Checker {
    types: Types,
    /// What can only be told once every type that is fixed is known.
    later: Vec<Later>,
    numbers: Numbers,
    /// The findings of the types, as often as they come.
    faults: Vec<Finding>,
    /// The groups of numbers in which two uses need two types (TYPE-03).
    torn: Vec<(usize, usize)>,
    /// The groups of numbers of two types that each side has by itself.
    clashed: Vec<(usize, usize)>,
    /// The type of the result of each `fn` whose last expression has a finding, and the type that
    /// expression has by itself.
    lost: Vec<(Type, Type)>,
    /// Whether a cell gave its type to what a call of the value of a name brings.
    fixed_by_a_cell: bool,
    /// Whether an operator was passed over because an argument has no type.
    passed_over: bool,
    /// How many of the faults cannot reach a name or a cell: those of calling the value of a
    /// name, and those in an expression with no name and no `prev` in it.
    apart: usize,
    unstated: Option<&'static str>,
    open: Option<&'static str>,
}

impl Checker {
    /// Where a function is expected and a finding stands in the one given, the model may find
    /// its type to differ, too: what follows from a finding, no rule says.
    fn follows(&mut self, given: Node, declared: &Declared) {
        if given.flawed && matches!(declared, Declared::Function(_)) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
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
            Given::Typed(t) => Given::Typed(self.types.now(t)),
            Given::Spoiled(t) => Given::Spoiled(t.map(|t| self.types.now(t))),
            Given::NoValue => Given::NoValue,
        }
    }

    /// Makes two types one. Whether they could be one; where not, the finding is the caller's.
    fn unify(&mut self, a: Type, b: Type) -> bool {
        let mut todo = vec![(a, b)];
        let mut met = HashSet::new();
        while let Some((a, b)) = todo.pop() {
            self.types.visited += 1;
            if self.types.visited > MOST_VISITED {
                self.unstated(LARGE_TYPES);
                return true;
            }
            let (a, b) = (self.types.now(a), self.types.now(b));
            match (a, b) {
                _ if a == b => {}
                (Type::Var(v), t) | (t, Type::Var(v)) => {
                    // No type holds itself.
                    if self.types.holds(t, v) {
                        return false;
                    }
                    if self.types.vars[v].spoiled {
                        self.types.spoil(t);
                    }
                    self.types.vars[v].bound = Some(t);
                }
                (Type::Number(g), Type::Number(h)) => {
                    if !self.numbers.join(g, h) {
                        return false;
                    }
                }
                (Type::Function(f), Type::Function(g)) => {
                    if !met.insert((f, g)) {
                        continue;
                    }
                    let (in_f, to_f) = &self.types.functions[f];
                    let (in_g, to_g) = &self.types.functions[g];
                    if in_f.len() != in_g.len() {
                        return false;
                    }
                    todo.push((*to_f, *to_g));
                    todo.extend(in_f.iter().copied().zip(in_g.iter().copied()));
                }
                _ => return false,
            }
        }
        true
    }

    /// The type that a signature names, with numbers of its own.
    fn of_signature(&mut self, declared: &Declared) -> Type {
        match declared {
            Declared::Int => Type::Number(self.numbers.group(Some(Number::Int))),
            Declared::Float => Type::Number(self.numbers.group(Some(Number::Float))),
            Declared::Bool => Type::Bool,
            Declared::String => Type::String,
            Declared::Keyword => Type::Keyword,
            // At most `DEEPEST_TYPE` in one another.
            Declared::Function(of) => {
                let params = of.0.iter().map(|p| self.of_signature(p)).collect();
                let result = self.of_signature(&of.1);
                self.types.function(params, result)
            }
        }
    }

    /// What a call of an operator over these arguments is.
    fn call(&mut self, op: Op, line: u32, args: &[Node], same_line: bool) -> Given {
        let givens: Vec<Given> = args.iter().map(|arg| self.now(arg.given)).collect();
        if !op.takes(args.len()) {
            self.fault("E-AUFRUF-01", line);
            // Whether an argument of the wrong type is a finding here too, no rule says.
            if !self.fits(op, &givens) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            if !same_line {
                self.unstated(LINE_OF_A_FINDING);
            }
            return Given::Spoiled(self.result(op, &givens));
        }
        let known: Option<Vec<Type>> = givens
            .iter()
            .map(|&arg| match arg {
                Given::Typed(t) => Some(t),
                _ => None,
            })
            .collect();
        let Some(known) = known else {
            self.passed_over = true;
            // Beside an argument without a type the call gives no finding of its own; where it
            // would have one on any reading of that argument, no rule says whether it is given.
            if !self.fits(op, &givens) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            return Given::Spoiled(self.result(op, &givens));
        };
        let before = (self.faults.len(), self.torn.len());
        let anchors: Vec<Option<Number>> = args.iter().map(|arg| arg.anchor).collect();
        let given = self.typed_or_later(op, line, known, &anchors);
        if (self.faults.len(), self.torn.len()) != before && !same_line {
            self.unstated(LINE_OF_A_FINDING);
        }
        given
    }

    /// What an `if` over a condition and two branches is: a `Bool` as condition (IF-04), one
    /// type for both branches (IF-01, TYPE-04).
    fn condition(&mut self, line: u32, c: Node, a: Node, b: Node, same_line: bool) -> Given {
        let before = (self.faults.len(), self.torn.len());
        match self.now(c.given) {
            Given::Typed(Type::Bool) => {}
            Given::Typed(t @ Type::Var(_)) => {
                self.unify(t, Type::Bool);
            }
            Given::Typed(_) => self.fault("E-TYP-09", line),
            _ => {
                self.passed_over = true;
                if c.given.shape().is_some_and(|t| t != Type::Bool) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
            }
        }
        let given = match (self.now(a.given), self.now(b.given)) {
            (Given::Typed(x), Given::Typed(y)) => {
                let fits = match (x, y) {
                    (Type::Number(g), Type::Number(h)) => {
                        self.join(line, g, h, a.anchor.is_some() && b.anchor.is_some())
                    }
                    (x, y) if x == y => true,
                    (Type::Var(_), _)
                    | (_, Type::Var(_))
                    | (Type::Function(_), Type::Function(_))
                        if self.unify(x, y) =>
                    {
                        true
                    }
                    // Whether the branches and FN-29 give a finding each, no rule says.
                    (Type::Function(_), _) | (_, Type::Function(_)) => {
                        self.unstated(NUMBER_OF_FINDINGS);
                        false
                    }
                    _ => {
                        self.fault("E-TYP-09", line);
                        false
                    }
                };
                if fits {
                    Given::Typed(x)
                } else {
                    Given::Spoiled(Some(x))
                }
            }
            (x, y) => {
                self.passed_over = true;
                // Whether FN-29 gives a finding for a function beside a branch without a type, no
                // rule says.
                let function = |t: Option<Type>| matches!(t, Some(Type::Function(_)));
                if !self.alike(x.shape(), y.shape()) || function(x.shape()) || function(y.shape()) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                Given::Spoiled(x.shape().or(y.shape()))
            }
        };
        if (self.faults.len(), self.torn.len()) != before && !same_line {
            self.unstated(FINDINGS_ON_PREV_AND_IF);
        }
        given
    }

    /// The condition of a `reset-when` or an `every-when`. That it is a `Bool`, an example of
    /// EVERY-02 shows for `every-when`; no rule says it of `reset-when`.
    fn renewing(&mut self, every: bool, line: u32, c: Node, same_line: bool) {
        match self.now(c.given) {
            Given::Typed(Type::Bool) => {}
            Given::Typed(t @ Type::Var(_)) if every => {
                self.unify(t, Type::Bool);
            }
            Given::Typed(of @ Type::Var(_)) => self.later.push(Later::Reset { of }),
            Given::Typed(_) if every => {
                self.fault("E-TYP-09", line);
                if !same_line {
                    self.unstated(RENEWED);
                }
            }
            Given::Typed(_) => self.unstated(RESET_CONDITION),
            _ => {
                self.passed_over = true;
                if c.given.shape().is_some_and(|t| t != Type::Bool) {
                    self.unstated(if every {
                        NUMBER_OF_FINDINGS
                    } else {
                        RESET_CONDITION
                    });
                }
            }
        }
    }

    /// Whether two types, as far as the engine knows them, can be one.
    fn alike(&mut self, a: Option<Type>, b: Option<Type>) -> bool {
        match (a.map(|t| self.types.now(t)), b.map(|t| self.types.now(t))) {
            (Some(Type::Var(_)), _) | (_, Some(Type::Var(_))) => true,
            (Some(Type::Number(g)), Some(Type::Number(h))) => {
                match (self.numbers.kind(g), self.numbers.kind(h)) {
                    (Some(x), Some(y)) => x == y,
                    _ => true,
                }
            }
            (Some(a), Some(b)) => a == b,
            _ => true,
        }
    }

    /// The type a call of this operator gives: `mod` an `Int`, the comparisons and `not` a `Bool`,
    /// the others a number of the type of their arguments: of the first one whose type is fixed
    /// already, so that a call over this one meets what its arguments say (NUM-07).
    fn result(&mut self, op: Op, args: &[Given]) -> Option<Type> {
        Some(match op {
            Op::Modulo => Type::Number(self.numbers.group(Some(Number::Int))),
            Op::Less | Op::Equal | Op::Not => Type::Bool,
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide => {
                let mut number = None;
                for arg in args {
                    let Some(Type::Number(group)) = arg.shape().map(|t| self.types.now(t)) else {
                        continue;
                    };
                    if self.numbers.kind(group).is_some() {
                        number = Some(group);
                        break;
                    }
                    number.get_or_insert(group);
                }
                Type::Number(number.unwrap_or_else(|| self.numbers.group(None)))
            }
        })
    }

    /// Whether every argument whose type the engine knows is one the operator can take beside the
    /// others, whatever their number. It fixes no type.
    fn fits(&mut self, op: Op, args: &[Given]) -> bool {
        let mut first = None;
        let mut fixed = (op == Op::Modulo).then_some(Number::Int);
        args.iter().filter_map(|arg| arg.shape()).all(|arg| {
            let arg = self.types.now(arg);
            if matches!(arg, Type::Var(_)) {
                return true;
            }
            if op == Op::Not {
                return arg == Type::Bool;
            }
            if op != Op::Equal && !matches!(arg, Type::Number(_)) {
                return false;
            }
            match (*first.get_or_insert(arg), arg) {
                (Type::Number(_), Type::Number(b)) => match self.numbers.kind(b) {
                    Some(kind) => *fixed.get_or_insert(kind) == kind,
                    None => true,
                },
                (a, b) => a == b,
            }
        })
    }

    /// Makes two groups of numbers one. Where they are of two types, that is `E-TYP-09` if each
    /// side has its type by itself; else two uses of a name need two types.
    fn join(&mut self, line: u32, a: usize, b: usize, by_themselves: bool) -> bool {
        let joined = self.numbers.join(a, b);
        if !joined {
            if by_themselves {
                self.clashed.push((a, b));
                self.fault("E-TYP-09", line);
            } else {
                self.torn.push((a, b));
            }
        }
        joined
    }

    /// A call with the right number of arguments, each with a type, some of which nothing may
    /// have fixed yet. `not` takes a `Bool`, `mod` two `Int`, `=` and `<` two values of one type;
    /// `+ - * /` wait, as more than the numbers have them.
    fn typed_or_later(
        &mut self,
        op: Op,
        line: u32,
        mut args: Vec<Type>,
        anchors: &[Option<Number>],
    ) -> Given {
        let open = args.iter().any(|t| matches!(t, Type::Var(_)));
        match op {
            Op::Not if open => {
                self.unify(args[0], Type::Bool);
                args[0] = Type::Bool;
            }
            Op::Modulo if open => {
                for arg in &mut args {
                    if matches!(arg, Type::Var(_)) {
                        let int = Type::Number(self.numbers.group(Some(Number::Int)));
                        self.unify(*arg, int);
                        *arg = int;
                    }
                }
            }
            Op::Equal | Op::Less if open || args.iter().any(|t| matches!(t, Type::Function(_))) => {
                if self.unify(args[0], args[1]) {
                    self.later.push(Later::Compared {
                        of: args[0],
                        less: op == Op::Less,
                        line,
                    });
                } else {
                    // Whether a function beside another value is two findings, that of the
                    // comparison (FN-27) and that of the types (TYPE-04), or one, no rule says.
                    if args.iter().any(|t| matches!(t, Type::Function(_))) {
                        self.unstated(NUMBER_OF_FINDINGS);
                    }
                    self.fault("E-TYP-09", line);
                }
                return Given::Typed(Type::Bool);
            }
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide if open => {
                if args
                    .iter()
                    .any(|t| !matches!(t, Type::Var(_) | Type::Number(_)))
                {
                    self.fault("E-TYP-09", line);
                    return Given::Spoiled(None);
                }
                let result = self.types.var(line);
                self.later.push(Later::Arithmetic { args, result, line });
                return Given::Typed(result);
            }
            _ => {}
        }
        self.typed(op, line, &args, anchors)
    }

    /// A call with the right number of arguments, each with a type.
    fn typed(&mut self, op: Op, line: u32, args: &[Type], anchors: &[Option<Number>]) -> Given {
        match op {
            // Two numbers of one type (NUM-05, NUM-06, NUM-07), more of them from the left
            // (LIB-04), one for the negation (LIB-08).
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide => {
                let mut group = None;
                let mut anchored = false;
                let mut fitting = true;
                let torn = self.torn.len();
                for (&arg, &anchor) in args.iter().zip(anchors) {
                    match (arg, group) {
                        (Type::Number(g), None) => group = Some(g),
                        (Type::Number(g), Some(first)) => {
                            fitting &= self.join(line, first, g, anchored && anchor.is_some());
                        }
                        _ => {
                            fitting = false;
                            self.fault("E-TYP-09", line);
                        }
                    }
                    anchored |= anchor.is_some();
                }
                // Each argument is joined with the first one only. Where one of more than two does
                // not join for the uses of a name, what else the others break among themselves is
                // not looked at, and no rule says how many findings that makes.
                if args.len() > 2 && self.torn.len() > torn {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                let group = group.unwrap_or_else(|| self.numbers.group(None));
                if fitting {
                    Given::Typed(Type::Number(group))
                } else {
                    Given::Spoiled(Some(Type::Number(group)))
                }
            }
            // Two `Int` (NUM-13, NUM-14).
            Op::Modulo => {
                let int = self.numbers.group(Some(Number::Int));
                for (&arg, &anchor) in args.iter().zip(anchors) {
                    match arg {
                        Type::Number(g) => {
                            self.join(line, int, g, anchor.is_some());
                        }
                        _ => self.fault("E-TYP-09", line),
                    }
                }
                Given::Typed(Type::Number(int))
            }
            // Two values of one type (TYPE-04, NUM-07).
            Op::Equal | Op::Less => {
                match (args[0], args[1]) {
                    (Type::Number(a), Type::Number(b)) => {
                        self.join(line, a, b, anchors.iter().all(Option::is_some));
                    }
                    (a, b) if a == b => {
                        // What `<` does at another type than a number, only the library says.
                        if op == Op::Less {
                            self.open = Some(crate::part::LIBRARY);
                        }
                    }
                    _ => self.fault("E-TYP-09", line),
                }
                Given::Typed(Type::Bool)
            }
            Op::Not => {
                if args[0] != Type::Bool {
                    self.fault("E-TYP-09", line);
                }
                Given::Typed(Type::Bool)
            }
        }
    }
}

impl Checker {
    /// What an expression of the type that a signature names is, as far as it is its own.
    fn declared(&mut self, declared: &Declared) -> Node {
        let kind = match declared {
            Declared::Int => Some(Number::Int),
            Declared::Float => Some(Number::Float),
            _ => None,
        };
        Node {
            given: Given::Typed(self.of_signature(declared)),
            anchor: kind,
            pointed: *declared == Declared::Float,
            ..UNSEEN
        }
    }

    /// An expression where a signature names its type: an argument at its parameter, the body of
    /// a `defop` at its result (TYPE-05). Another type is `E-TYP-09` (TYPE-04). Whether it fits.
    fn expected(&mut self, line: u32, of: Node, declared: &Declared, same_line: bool) -> bool {
        let wanted = self.declared(declared);
        let before = (self.faults.len(), self.torn.len());
        let fits = match (self.now(of.given), wanted.given) {
            (Given::Typed(Type::Number(a)), Given::Typed(Type::Number(b))) => {
                self.join(line, a, b, of.anchor.is_some())
            }
            (Given::Typed(a), Given::Typed(b)) => {
                let fits = self.unify(a, b);
                if !fits {
                    self.fault("E-TYP-09", line);
                }
                fits
            }
            (given, wanted) => {
                self.passed_over = true;
                if !self.alike(given.shape(), wanted.shape()) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                false
            }
        };
        if (self.faults.len(), self.torn.len()) != before && !same_line {
            self.unstated(LINE_OF_A_FINDING);
        }
        fits
    }
}

impl Checker {
    /// A call of the value of a name (20-expressions, FN-05): the value is a function of as many
    /// parameters as there are arguments, and they have its types. `own` is the type of the
    /// name's expression before any use, where that is a function.
    fn apply(
        &mut self,
        line: u32,
        head: Given,
        args: &[Given],
        own: Option<Type>,
        same_line: bool,
    ) -> Given {
        let head = self.now(head);
        let Given::Typed(of) = head else {
            // No rule says what a call of what has no type brings.
            if head.shape().is_some() {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            self.passed_over = true;
            for arg in args {
                if let Some(t) = arg.shape() {
                    self.types.spoil(t);
                }
            }
            return Given::Spoiled(None);
        };
        let mut types = Vec::new();
        for &arg in args {
            types.push(match arg {
                Given::Typed(t) => t,
                _ => {
                    self.passed_over = true;
                    let open = self.types.var(line);
                    self.types.spoil(open);
                    open
                }
            });
        }
        let before = (self.faults.len(), self.torn.len());
        let given = match of {
            Type::Function(f) => {
                let (params, result) = self.types.functions[f].clone();
                if params.len() != types.len() {
                    // DEFOP-34. Where another use fixed the number, the finding could be that of
                    // two uses (TYPE-03).
                    if own.is_none() {
                        self.unstated(NUMBER_OF_FINDINGS);
                    }
                    self.fault("E-AUFRUF-01", line);
                    Given::Spoiled(None)
                } else {
                    let fits = params
                        .iter()
                        .zip(&types)
                        .fold(true, |fits, (&p, &a)| fits && self.unify(p, a));
                    if fits {
                        Given::Typed(result)
                    } else {
                        self.misfit(line, &types, own);
                        Given::Spoiled(None)
                    }
                }
            }
            Type::Var(_) => {
                let result = self.types.var(line);
                let wanted = self.types.function(types.clone(), result);
                if self.unify(of, wanted) {
                    Given::Typed(result)
                } else {
                    self.unstated(NUMBER_OF_FINDINGS);
                    Given::Spoiled(None)
                }
            }
            // A value that is no function (TYPE-04).
            _ => {
                self.fault("E-TYP-09", line);
                Given::Spoiled(None)
            }
        };
        if (self.faults.len(), self.torn.len()) != before {
            for &t in &types {
                self.types.spoil(t);
            }
            self.types.spoil(of);
            if !same_line {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
        given
    }

    /// Arguments that do not have the types of the parameters. Where the expression of the name
    /// takes them by itself, another use needs other types: `E-TYP-10` (FN-10, TYPE-03). Else
    /// `E-TYP-09` (TYPE-04).
    fn misfit(&mut self, line: u32, args: &[Type], own: Option<Type>) {
        let Some(own) = own else {
            // A parameter, or a name whose expression is another name: which of the uses the
            // finding names, no rule says.
            self.unstated(NUMBER_OF_FINDINGS);
            return;
        };
        let mut made = HashMap::new();
        let own = self.types.copy(&mut self.numbers, own, &mut made);
        let args: Vec<Type> = args
            .iter()
            .map(|&a| self.types.copy(&mut self.numbers, a, &mut made))
            .collect();
        let result = self.types.var(line);
        let wanted = self.types.function(args, result);
        if self.unify(own, wanted) {
            self.fault("E-TYP-10", line);
        } else {
            self.fault("E-TYP-09", line);
        }
    }

    /// Marks the types at this node and at what stands in it as touched by a finding.
    fn spoil_at(&mut self, tree: &Tree<'_>, scoped: &Scoped, known: &[Node], id: usize) {
        let mut at = vec![id];
        if let Item::Seq { children, .. } = &tree.nodes()[id].item {
            at.extend(children);
        }
        if let Role::Apply(used) = scoped.roles[id] {
            at.push(scoped.bindings[scoped.uses[used].binding].expression);
        }
        for k in at {
            if let Some(t) = known[k].given.shape() {
                self.types.spoil(t);
            }
        }
    }

    /// What waited for the types, until none of it gets further.
    fn solve(&mut self, tree: &Tree<'_>) {
        let one_line = tree.nodes().iter().all(|n| n.line == tree.nodes()[0].line);
        let mut waiting = std::mem::take(&mut self.later);
        loop {
            let count = waiting.len();
            let mut still = Vec::new();
            for later in waiting {
                let Later::Arithmetic { args, result, line } = later else {
                    still.push(later);
                    continue;
                };
                let types: Vec<Type> = args.iter().map(|&t| self.types.now(t)).collect();
                if types.iter().any(|t| matches!(t, Type::Var(_))) {
                    still.push(Later::Arithmetic { args, result, line });
                    continue;
                }
                let before = (self.faults.len(), self.torn.len());
                let mut group = None;
                for &t in &types {
                    match (t, group) {
                        (Type::Number(g), None) => group = Some(g),
                        (Type::Number(g), Some(first)) => {
                            self.join(line, first, g, false);
                        }
                        _ => self.fault("E-TYP-09", line),
                    }
                }
                if let Some(group) = group
                    && !self.unify(result, Type::Number(group))
                {
                    // What fixed the result by now is no number: whether the finding stands there
                    // or here, and with which code, no rule says.
                    self.unstated(CODE_OF_A_FINDING);
                    self.fault("E-TYP-09", line);
                }
                if (self.faults.len(), self.torn.len()) != before {
                    for &t in &types {
                        self.types.spoil(t);
                    }
                    self.types.spoil(result);
                    if !one_line {
                        self.unstated(LINE_OF_A_FINDING);
                    }
                }
            }
            waiting = still;
            if waiting.len() == count {
                break;
            }
        }
        // `+ - * /` beside a number fix nothing (LIB-34); the arguments that are numbers are of
        // one type.
        for later in &waiting {
            if let Later::Arithmetic { args, result, line } = later {
                let mut group = None;
                for &t in args {
                    if let Type::Number(g) = self.types.now(t) {
                        match group {
                            None => group = Some(g),
                            Some(first) => {
                                self.join(*line, first, g, false);
                            }
                        }
                    }
                }
                // What the result is where an argument stays open, no rule says once something
                // else fixes it.
                match self.types.now(*result) {
                    Type::Var(_) => {}
                    _ => self.unstated(NUMBER_OF_FINDINGS),
                }
            }
        }
        for later in waiting {
            let before = self.faults.len();
            let (of, line) = match later {
                Later::Arithmetic { .. } => continue,
                Later::Compared { of, less, line } => {
                    match self.types.now(of) {
                        Type::Function(_) => self.fault("E-FUNKTION-04", line),
                        Type::Number(_) | Type::Var(_) => {}
                        Type::Bool | Type::String | Type::Keyword if !less => {}
                        Type::Bool | Type::String | Type::Keyword => {
                            self.open = Some(crate::part::LIBRARY);
                        }
                        Type::Unit => self.unstated(NUMBER_OF_FINDINGS),
                    }
                    (of, line)
                }
                Later::NoFunction { of, code, line } => {
                    if matches!(self.types.now(of), Type::Function(_)) {
                        self.fault(code, line);
                    }
                    (of, line)
                }
                Later::Do { of } => {
                    if matches!(self.types.now(of), Type::Function(_)) {
                        self.unstated(FN_FINDINGS);
                    }
                    continue;
                }
                Later::Reset { of } => {
                    if self.types.now(of) != Type::Bool {
                        self.unstated(RESET_CONDITION);
                    }
                    continue;
                }
            };
            if self.faults.len() != before {
                self.types.spoil(of);
                let spans = tree.nodes().iter().any(|n| n.line != line && !one_line);
                if spans {
                    self.unstated(LINE_OF_A_FINDING);
                }
            }
        }
    }

    /// A value whose type nothing fixes is `E-TYP-01`, except in a `fn` that no one uses
    /// (TYPE-13, FN-08).
    fn open_types(&mut self, tree: &Tree<'_>, scoped: &Scoped, known: &[Node]) {
        if self.types.vars.is_empty() {
            return;
        }
        let nodes = tree.nodes();
        let mut used = vec![false; scoped.bindings.len()];
        let mut early = vec![false; scoped.bindings.len()];
        for of in &scoped.uses {
            if of.forward {
                early[of.binding] = true;
            } else {
                used[of.binding] = true;
            }
        }
        let mut exempt = vec![false; nodes.len()];
        // A `fn` before the last expression of a body: nobody uses it (TYPE-13).
        let bodies = scoped.roles.iter().filter_map(|role| match role {
            Role::Body { body, .. }
            | Role::Fn { body, .. }
            | Role::ResetWhen { body, .. }
            | Role::EveryWhen { body, .. } => Some(&body[..]),
            Role::Defop(defop) => Some(&scoped.defops[*defop].body[..]),
            _ => None,
        });
        let main = scoped.main(tree);
        for body in bodies.chain([&main[..]]) {
            let before_last = body.split_last().map_or(&[][..], |(_, before)| before);
            for &id in before_last {
                if matches!(scoped.roles[id], Role::Fn { .. }) {
                    exempt[id..scoped.ends[id]].fill(true);
                }
            }
        }
        for (binding, of) in scoped.bindings.iter().enumerate() {
            if !used[binding] && matches!(scoped.roles[of.expression], Role::Fn { .. }) {
                exempt[of.expression..scoped.ends[of.expression]].fill(true);
            }
        }
        let (mut open, mut seen) = (Vec::new(), HashSet::new());
        for &id in &scoped.order {
            if !exempt[id]
                && !matches!(scoped.roles[id], Role::Defop(_))
                && let Some(t) = known[id].given.shape()
            {
                self.types.open(t, &mut seen, &mut open);
            }
            // Types can be large; the walk over them is bounded.
            if open.len() > 8 {
                break;
            }
        }
        // A function no one uses inside the expression of a name no one uses: whether it is one
        // of those that TYPE-13 leaves open, the rules do not say.
        let unread = scoped.bindings.iter().enumerate().any(|(binding, of)| {
            // A name that only a use before its binding reads: whether that is a use, no
            // rule says.
            !used[binding]
                && (early[binding] || !exempt[of.expression])
                && (of.expression..scoped.ends[of.expression])
                    .any(|k| matches!(scoped.roles[k], Role::Fn { .. }))
        });
        if open.is_empty() {
            return;
        }
        if unread || open.iter().any(|&v| self.types.vars[v].spoiled) {
            self.unstated(NUMBER_OF_FINDINGS);
            return;
        }
        // One finding for one value: two that are open apart from each other may be two.
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for (id, role) in scoped.roles.iter().enumerate() {
            if !matches!(role, Role::Arg) || exempt[id] {
                continue;
            }
            let mut mine = Vec::new();
            if let Some(t) = known[id].given.shape() {
                self.types.open(t, &mut HashSet::new(), &mut mine);
            }
            if mine.is_empty() {
                continue;
            }
            let (meet, apart): (Vec<_>, Vec<_>) = groups
                .into_iter()
                .partition(|group| group.iter().any(|v| mine.contains(v)));
            mine.extend(meet.into_iter().flatten());
            groups = apart;
            groups.push(mine);
            if groups.len() > 8 {
                break;
            }
        }
        if groups.len() > 1 || groups.is_empty() && open.len() > 1 {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let line = self.types.vars[open[0]].line;
        if nodes.iter().any(|node| node.line != line) {
            self.unstated(LINE_OF_A_FINDING);
        }
        self.fault("E-TYP-01", line);
    }
}

/// A leaf that is no name.
fn literal(
    checker: &mut Checker,
    text: &str,
    line: u32,
    findings: &mut Vec<Finding>,
) -> (Given, Option<Number>) {
    match leaf::kind(text) {
        Kind::Number if text.contains('.') => {
            // binary32, rounded to nearest, ties to even (NUM-10).
            if !text.parse::<f32>().is_ok_and(f32::is_finite) {
                checker.open = Some(NON_FINITE);
            }
            let group = checker.numbers.group(Some(Number::Float));
            (Given::Typed(Type::Number(group)), Some(Number::Float))
        }
        Kind::Number => (
            Given::Typed(Type::Number(checker.numbers.group(None))),
            None,
        ),
        Kind::NoNumber => {
            // READ-20: no declaration is among the parts the engine has.
            findings.push(Finding {
                code: "E-BLATT-01".to_string(),
                line,
            });
            (Given::NoValue, None)
        }
        Kind::Bool => (Given::Typed(Type::Bool), None),
        Kind::String => (Given::Typed(Type::String), None),
        Kind::Keyword => (Given::Typed(Type::Keyword), None),
        _ => (Given::NoValue, None),
    }
}

/// Checks a program of which the engine lacks no part (`scope::resolve`).
pub(crate) fn check(tree: &Tree<'_>, scoped: &Scoped) -> Checked {
    let nodes = tree.nodes();
    let mut checker = Checker {
        types: Types::default(),
        later: Vec::new(),
        numbers: Numbers::default(),
        faults: Vec::new(),
        torn: Vec::new(),
        clashed: Vec::new(),
        passed_over: false,
        apart: 0,
        lost: Vec::new(),
        fixed_by_a_cell: false,
        unstated: scoped.unstated,
        open: None,
    };
    let mut known = vec![UNSEEN; nodes.len()];
    let mut findings = scoped.findings.clone();
    // The number literals without a point: each may become a `Float` (NUM-08).
    let mut pointless = Vec::new();
    let mut floats = vec![false; nodes.len()];
    // The `prev` with a start value, in the order they are checked.
    let mut cells = Vec::new();
    // For the expression of a binding that is a function, its type before any use.
    let mut own: HashMap<usize, Type> = HashMap::new();
    let mut expressions = vec![false; nodes.len()];
    for binding in &scoped.bindings {
        expressions[binding.expression] = true;
    }
    // For each binding, whether a call of its value is given something with a name or a call in it.
    let mut named_argument = vec![false; scoped.bindings.len()];
    for (id, role) in scoped.roles.iter().enumerate() {
        if let (Role::Apply(used), Item::Seq { children, .. }) = (role, &nodes[id].item) {
            let bare = |&k: &usize| {
                scoped.roles[k..scoped.ends[k]].iter().any(|r| {
                    matches!(
                        r,
                        Role::Name(_) | Role::Apply(_) | Role::Call { .. } | Role::Bare { .. }
                    )
                })
            };
            named_argument[scoped.uses[*used].binding] |= children[1..].iter().any(bare);
        }
    }
    // Which nodes stand in a `fn`, and which are uses of a parameter of a `fn` that is used
    // more than once.
    let mut in_fn = vec![false; nodes.len()];
    for (id, role) in scoped.roles.iter().enumerate() {
        if matches!(role, Role::Fn { .. }) {
            in_fn[id..scoped.ends[id]].fill(true);
        }
    }
    // For each binding the leaves of its uses, in reading order.
    let mut uses_of: Vec<Vec<usize>> = vec![Vec::new(); scoped.bindings.len()];
    for used in &scoped.uses {
        uses_of[used.binding].push(used.node);
    }
    for uses in &mut uses_of {
        uses.sort_unstable();
    }
    // For each node, how many uses of a parameter used more than once come before it.
    let mut shared = vec![0usize; nodes.len() + 1];
    for used in &scoped.uses {
        let binding = &scoped.bindings[used.binding];
        if uses_of[used.binding].len() > 1 && matches!(scoped.roles[binding.expression], Role::Arg)
        {
            shared[used.node + 1] += 1;
        }
    }
    for k in 1..shared.len() {
        shared[k] += shared[k - 1];
    }
    let shares = |id: usize| shared[scoped.ends[id]] > shared[id];
    let prevs = before_each(nodes.len(), |id| {
        matches!(scoped.roles[id], Role::Prev { .. })
    });
    let counts = Before {
        applies: before_each(nodes.len(), |id| matches!(scoped.roles[id], Role::Apply(_))),
        breaks: before_each(nodes.len(), |id| {
            id > 0 && nodes[id].line != nodes[id - 1].line
        }),
    };
    let called_twice = calls_one_twice(scoped, 0..nodes.len());
    // A default is a literal of the definition, and a call may stand before that (DEFOP-07,
    // DEFOP-30).
    let mut default = vec![false; nodes.len()];
    for &id in scoped.defops.iter().flat_map(|of| &of.defaults).flatten() {
        default[id] = true;
    }
    let defaults = (0..nodes.len()).filter(|&id| default[id]);
    let others = scoped.order.iter().copied().filter(|&id| !default[id]);
    for id in defaults.chain(others) {
        let line = nodes[id].line;
        let before = checker.faults.len();
        let mut node = UNSEEN;
        match &scoped.roles[id] {
            Role::Other => {}
            Role::Literal => {
                let Item::Leaf(text) = nodes[id].item else {
                    unreachable!("a literal is a leaf")
                };
                (node.given, node.anchor) = literal(&mut checker, text, line, &mut findings);
                node.pointed = node.anchor == Some(Number::Float);
                if let Given::Typed(Type::Number(group)) = node.given {
                    if node.anchor == Some(Number::Float) {
                        floats[id] = true;
                    } else {
                        pointless.push((id, text, group));
                    }
                }
            }
            Role::Name(used) => {
                node = name(scoped, &known, *used, line);
                if let Item::Leaf(text) = nodes[id].item
                    && leaf::kind(text) == Kind::FieldPath
                {
                    // No type the engine has holds a field (REC-04). Whether a parameter that
                    // nothing has fixed yet has one, no rule says.
                    node.given = match checker.now(node.given) {
                        Given::Typed(Type::Var(_)) => {
                            checker.unstated(FN_FINDINGS);
                            Given::Spoiled(None)
                        }
                        Given::Typed(_) => {
                            checker.fault("E-TYP-11", line);
                            Given::Spoiled(None)
                        }
                        Given::Spoiled(shape) => {
                            if shape.is_some() {
                                checker.unstated(NUMBER_OF_FINDINGS);
                            }
                            Given::Spoiled(None)
                        }
                        Given::NoValue => Given::Spoiled(None),
                    };
                    node.anchor = None;
                    node.tainted = false;
                }
            }
            Role::Operator(op) => {
                let Item::Seq { children, .. } = &nodes[id].item else {
                    unreachable!("a call is a bracket")
                };
                let args: Vec<Node> = children[1..].iter().map(|&k| known[k]).collect();
                if args.iter().any(|arg| arg.tainted) {
                    checker.unstated(NUMBER_OF_FINDINGS);
                }
                node.flawed = args.iter().any(|arg| arg.flawed);
                node.names = args.iter().fold(None, |all, arg| span(all, arg.names));
                node.outer = args.iter().fold(usize::MAX, |all, arg| all.min(arg.outer));
                node.pointed = *op != Op::Modulo && args.iter().any(|arg| arg.pointed);
                let arithmetic = matches!(op, Op::Add | Op::Subtract | Op::Multiply | Op::Divide);
                node.named = arithmetic && !node.pointed && args.iter().any(|arg| arg.named);
                node.applied = arithmetic && args.iter().any(|arg| arg.applied);
                node.deep = args.iter().any(|arg| arg.deep);
                node.chained = args.iter().any(|arg| arg.deep || arg.chained);
                let same_line = children[1..].iter().all(|&k| nodes[k].line == line)
                    && within(node.names, line);
                node.given = checker.call(*op, line, &args, same_line);
                node.anchor = match op {
                    Op::Modulo => Some(Number::Int),
                    Op::Add | Op::Subtract | Op::Multiply | Op::Divide => {
                        args.iter().find_map(|arg| arg.anchor)
                    }
                    Op::Less | Op::Equal | Op::Not => None,
                };
            }
            Role::Apply(used) => {
                let Item::Seq { children, .. } = &nodes[id].item else {
                    unreachable!("a call is a bracket")
                };
                let head = name(scoped, &known, *used, nodes[children[0]].line);
                node.names = children[1..]
                    .iter()
                    .fold(head.names, |all, &k| span(all, known[k].names));
                node.flawed = children[1..].iter().any(|&k| known[k].flawed);
                if head.tainted || children[1..].iter().any(|&k| known[k].tainted) {
                    checker.unstated(NUMBER_OF_FINDINGS);
                }
                let same_line =
                    within(node.names, line) && children.iter().all(|&k| nodes[k].line == line);
                let args: Vec<Given> = children[1..]
                    .iter()
                    .map(|&k| checker.now(known[k].given))
                    .collect();
                let binding = scoped.uses[*used].binding;
                let expression = scoped.bindings[binding].expression;
                let own = own.get(&expression).copied();
                // A `fn` given to itself: which of its uses a finding names, no rule says.
                let own_argument = children[1..].iter().any(|&k| {
                    let uses = &uses_of[binding];
                    let first = uses.partition_point(|&use_at| use_at < k);
                    uses.get(first)
                        .is_some_and(|&use_at| use_at < scoped.ends[k])
                });
                let faults = checker.faults.len();
                node.given = checker.apply(line, head.given, &args, own, same_line);
                // Where only its uses fix the type of a name in an argument, this call may be one
                // of two uses that need two types (TYPE-03).
                let by_uses = |k: &usize| {
                    known[*k].names.is_some()
                        && known[*k].anchor.is_none()
                        && matches!(known[*k].given.shape(), Some(Type::Number(_)))
                };
                if checker.faults.len() > faults
                    && (own_argument || children[1..].iter().any(by_uses))
                {
                    checker.unstated(NUMBER_OF_FINDINGS);
                }
                // Where a call of this name is given something with a name in it, the model may
                // name that name with `E-TYP-09` where FN-10 speaks of two uses: no rule says which
                // it is.
                let two = checker.faults[faults..]
                    .iter()
                    .any(|f| f.code == "E-TYP-10");
                if two && named_argument[binding] {
                    checker.unstated(FN_FINDINGS);
                }
                node.named = true;
                node.applied = true;
                node.outer = children[1..]
                    .iter()
                    .fold(head.outer, |all, &k| all.min(known[k].outer));
            }
            Role::Fn { params, body, .. } => {
                let (&last, before_last) = body.split_last().expect("a body has an expression");
                unit_before_last(&mut checker, tree, scoped, &known, &counts, before_last);
                let of = known[last];
                for &k in body {
                    node.names = span(node.names, known[k].names);
                    node.outer = node.outer.min(known[k].outer);
                    node.flawed |= known[k].flawed;
                    node.deep |= known[k].deep;
                    node.chained |= known[k].chained;
                }
                let params: Vec<Type> = params
                    .iter()
                    .map(|&p| known[p].given.shape().expect("a parameter has a variable"))
                    .collect();
                let result = match checker.now(of.given) {
                    Given::Typed(t) => t,
                    other => {
                        let result = checker.types.var(line);
                        checker.types.spoil(result);
                        if let Some(t) = other.shape() {
                            checker.types.spoil(t);
                            checker.lost.push((result, t));
                        }
                        result
                    }
                };
                node.given = Given::Typed(checker.types.function(params, result));
            }
            Role::Bare { defop, .. } => {
                let of = &scoped.defops[*defop];
                let mut params = Vec::new();
                for &param in &of.params {
                    let Role::Param(declared) = &scoped.roles[param] else {
                        unreachable!("a parameter of a defop")
                    };
                    params.push(checker.of_signature(declared));
                }
                let result = checker.of_signature(&of.result);
                node.given = Given::Typed(checker.types.function(params, result));
            }
            Role::Body { bound, body } => {
                let (last, before_last) = body.split_last().expect("a body has an expression");
                unit_before_last(&mut checker, tree, scoped, &known, &counts, before_last);
                node = known[*last];
                for &k in bound.iter().chain(body) {
                    node.names = span(node.names, known[k].names);
                    node.outer = node.outer.min(known[k].outer);
                    node.deep |= known[k].deep;
                    node.chained |= known[k].chained;
                    node.flawed |= known[k].flawed;
                }
                // A name bound here is no name from outside: the body is as bare as what it
                // binds.
                node.bare &= bound.iter().all(|&k| known[k].bare);
                // `do` stands for a `let` (LET-14), which may give a function (FN-29); the
                // model says `E-FUNKTION-01` there.
                if matches!(&nodes[id].item, Item::Seq { children, .. }
                    if matches!(nodes[children[0]].item, Item::Leaf("do")))
                    && let Given::Typed(of) = node.given
                {
                    checker.later.push(Later::Do { of });
                }
            }
            Role::If {
                condition,
                then,
                otherwise,
            } => {
                let parts = [*condition, *then, *otherwise];
                let [c, a, b] = parts.map(|k| known[k]);
                node.names = span(c.names, span(a.names, b.names));
                let same_line =
                    parts.iter().all(|&k| nodes[k].line == line) && within(node.names, line);
                node.flawed = c.flawed || a.flawed || b.flawed;
                if c.tainted || a.tainted || b.tainted {
                    checker.unstated(NUMBER_OF_FINDINGS);
                }
                node.given = checker.condition(line, c, a, b, same_line);
                if let Given::Typed(of) = node.given {
                    let code = "E-FUNKTION-01";
                    checker.later.push(Later::NoFunction { of, code, line });
                }
                node.anchor = a.anchor.or(b.anchor);
                node.outer = a.outer.min(b.outer);
                node.pointed = a.pointed || b.pointed;
                node.bare = a.bare && b.bare;
                node.named = a.named || b.named;
                node.applied = a.applied || b.applied;
                node.chosen = node.named;
                node.renewed = a.renewed || b.renewed;
                node.deep = c.deep || a.deep || b.deep;
                node.chained = c.chained || a.chained || b.chained;
            }
            Role::Prev { target, start } => {
                // What it looks back at may be checked later; it is compared with the type of
                // the cell once every expression has its type.
                let target_node = match target {
                    Target::Name(used) => scoped.uses[*used].node,
                    Target::Expression(k) => *k,
                };
                node.names = Some((nodes[target_node].line, nodes[target_node].line));
                if let Target::Expression(k) = target {
                    node.names = span(node.names, known[*k].names);
                    node.flawed = known[*k].flawed;
                }
                node.given = Given::Spoiled(None);
                if let Some(start) = *start {
                    let of = known[start];
                    node.given = match of.given {
                        Given::NoValue => Given::Spoiled(None),
                        given => given,
                    };
                    node.anchor = of.anchor;
                    node.outer = of.outer;
                    node.pointed = of.pointed;
                    node.named = of.named;
                    node.applied = of.applied || of.bare && of.outer < start;
                    node.chosen = of.named;
                    node.renewed = of.renewed;
                    node.deep = of.deep;
                    node.chained = of.chained;
                    node.names = span(node.names, of.names);
                    node.flawed |= of.flawed;
                    node.tainted = of.tainted;
                    // A number that neither it nor a name from outside makes a `Float` is an
                    // `Int` (PREV-08, NUM-08).
                    if let Some(Type::Number(group)) = of.given.shape()
                        && of.anchor.is_none()
                        && of.outer >= start
                    {
                        checker.numbers.fix_int(group);
                        node.anchor = checker.numbers.kind(group);
                    }
                    cells.push(id);
                    if let Given::Typed(of) = node.given {
                        let code = "E-FUNKTION-02";
                        checker.later.push(Later::NoFunction { of, code, line });
                    }
                }
            }
            Role::ResetWhen { condition, body }
            | Role::EveryWhen {
                condition, body, ..
            } => {
                let every = matches!(scoped.roles[id], Role::EveryWhen { .. });
                let (last, before_last) = body.split_last().expect("a body has an expression");
                unit_before_last(&mut checker, tree, scoped, &known, &counts, before_last);
                let c = known[*condition];
                node = known[*last];
                for &k in before_last.iter().chain([condition]) {
                    node.names = span(node.names, known[k].names);
                    node.outer = node.outer.min(known[k].outer);
                    node.deep |= known[k].deep;
                    node.chained |= known[k].chained;
                    node.flawed |= known[k].flawed;
                }
                if c.tainted {
                    checker.unstated(NUMBER_OF_FINDINGS);
                }
                let same_line = nodes[*condition].line == line && within(c.names, line);
                checker.renewing(every, line, c, same_line);
                node.bare = false;
                node.chosen = node.named;
                node.renewed = true;
                if let Given::Typed(of) = node.given {
                    // How many findings an `every` and its forms give where its body is a
                    // function, no rule says beyond one.
                    let code = "E-FUNKTION-01";
                    checker.later.push(Later::NoFunction { of, code, line });
                }
            }
            Role::Pulse(_) | Role::Entered { .. } => node.given = Given::Typed(Type::Bool),
            Role::Arg => {
                node.given = Given::Typed(checker.types.var(line));
                node.bare = true;
                node.outer = id;
                node.names = Some((line, line));
            }
            Role::Param(declared) => {
                node = checker.declared(declared);
                node.bare = true;
                node.outer = id;
                node.names = Some((line, line));
            }
            Role::Call { defop, args, .. } => {
                let of = &scoped.defops[*defop];
                // A default is checked at the definition (DEFOP-30).
                let defaulted = |k: usize| default[k];
                let given: Vec<Node> = args
                    .iter()
                    .map(|&k| match defaulted(k) {
                        true => Node {
                            flawed: false,
                            tainted: false,
                            names: None,
                            outer: usize::MAX,
                            deep: false,
                            chained: false,
                            ..known[k]
                        },
                        false => known[k],
                    })
                    .collect();
                if given.iter().any(|arg| arg.tainted) {
                    checker.unstated(NUMBER_OF_FINDINGS);
                }
                node = checker.declared(&of.result);
                node.flawed = given.iter().any(|arg| arg.flawed);
                node.names = given.iter().fold(None, |all, arg| span(all, arg.names));
                node.outer = given.iter().fold(usize::MAX, |all, arg| all.min(arg.outer));
                node.chained = given.iter().any(|arg| arg.deep || arg.chained);
                let same_line = args.iter().all(|&k| defaulted(k) || nodes[k].line == line)
                    && within(node.names, line);
                let mut fits = args.len() == of.params.len();
                if fits {
                    for ((&arg, &k), &param) in given.iter().zip(args).zip(&of.params) {
                        let Role::Param(declared) = &scoped.roles[param] else {
                            unreachable!("a parameter of a defop")
                        };
                        if defaulted(k) {
                            continue;
                        }
                        checker.follows(arg, declared);
                        let fitted = checker.expected(line, arg, declared, same_line);
                        fits &= fitted;
                        if !fitted && used_again(scoped, &uses_of, k) {
                            checker.unstated(FN_FINDINGS);
                        }
                        // Whether a form that a function is expected of is a finding of its own
                        // too (FN-29), no rule says.
                        let form = !matches!(
                            scoped.roles[k],
                            Role::Literal
                                | Role::Name(_)
                                | Role::Operator(_)
                                | Role::Apply(_)
                                | Role::Call { .. }
                                | Role::Bare { .. }
                                | Role::Fn { .. }
                        );
                        if !fitted && form && matches!(declared, Declared::Function(_)) {
                            checker.unstated(NUMBER_OF_FINDINGS);
                        }
                        // Whether the types of the signature hold in the `fn` before what a `prev`
                        // in it writes, no rule says, and the code hangs on it (PREV-12).
                        if !fitted
                            && matches!(scoped.roles[k], Role::Fn { .. })
                            && prevs[scoped.ends[k]] > prevs[k]
                        {
                            checker.unstated(CODE_OF_A_FINDING);
                        }
                        // A name from outside that the `fn` gives: whether the parameter of the
                        // signature is one of two uses of it that need two types (TYPE-03), no
                        // rule says.
                        if !fitted && matches!(scoped.roles[k], Role::Fn { .. }) && arg.outer < k {
                            checker.unstated(FN_FINDINGS);
                        }
                    }
                } else {
                    // DEFOP-34, also where the call never runs. Whether an argument of the wrong
                    // type is a finding here too, no rule says.
                    checker.fault("E-AUFRUF-01", line);
                    for (&arg, &param) in given.iter().zip(&of.params) {
                        let Role::Param(declared) = &scoped.roles[param] else {
                            unreachable!("a parameter of a defop")
                        };
                        let wanted = checker.declared(declared).given.shape();
                        let open = matches!(checker.now(arg.given), Given::Typed(Type::Var(_)));
                        if open || !checker.alike(arg.given.shape(), wanted) {
                            checker.unstated(NUMBER_OF_FINDINGS);
                        }
                    }
                    if given.len() > of.params.len() {
                        checker.unstated(NUMBER_OF_FINDINGS);
                    }
                    if !same_line {
                        checker.unstated(LINE_OF_A_FINDING);
                    }
                }
                if !fits {
                    node.given = Given::Spoiled(node.given.shape());
                }
            }
            Role::Defop(defop) => {
                let of = &scoped.defops[*defop];
                let (&last, before_last) = of.body.split_last().expect("a body has an expression");
                unit_before_last(&mut checker, tree, scoped, &known, &counts, before_last);
                let one_line = nodes[id..scoped.ends[id]].iter().all(|n| n.line == line);
                if known[last].tainted {
                    checker.unstated(NUMBER_OF_FINDINGS);
                }
                checker.follows(known[last], &of.result);
                if !checker.expected(line, known[last], &of.result, one_line) {
                    if used_again(scoped, &uses_of, last) {
                        checker.unstated(FN_FINDINGS);
                    }
                    // As at an argument: whether the types of the signature hold in a `fn` before
                    // what a `prev` in it writes, no rule says (PREV-12).
                    if matches!(scoped.roles[last], Role::Fn { .. })
                        && prevs[scoped.ends[last]] > prevs[last]
                    {
                        checker.unstated(CODE_OF_A_FINDING);
                    }
                }
                for (&param, default) in of.params.iter().zip(&of.defaults) {
                    let Role::Param(declared) = &scoped.roles[param] else {
                        unreachable!("a parameter of a defop")
                    };
                    if let &Some(default) = default {
                        let at = nodes[default].line;
                        checker.expected(at, known[default], declared, at == line);
                    }
                }
                node.names = known[last].names;
                node.named = known[last].named;
                node.flawed = known[last].flawed;
            }
            Role::Misused => node.given = Given::Spoiled(Some(Type::Bool)),
            Role::Broken => node.given = Given::Spoiled(None),
        }
        // A body counts those of its own in `unit_before_last`.
        let apart = match scoped.roles[id] {
            // The type of a parameter may reach the start value of a `prev` that is given to it.
            Role::Apply(_) => prevs[scoped.ends[id]] == prevs[id],
            Role::Param(_) | Role::Defop(_) => false,
            Role::Body { .. } | Role::ResetWhen { .. } | Role::EveryWhen { .. } => false,
            _ => node.names.is_none(),
        };
        if apart {
            checker.apart += checker.faults.len() - before;
        }
        node.flawed |= checker.faults.len() > before;
        known[id] = node;
        // In a `fn` what a `prev` writes is expected where it stands, before the uses of the
        // `fn` fix more.
        if let Role::Prev {
            target,
            start: Some(_),
        } = scoped.roles[id]
            && in_fn[id]
            && !matches!(target, Target::Name(used) if scoped.uses[used].forward)
        {
            cells.pop();
            written(&mut checker, tree, scoped, &known, id);
        }
        if checker.faults.len() > before || !checker.torn.is_empty() {
            // Where two uses of a parameter meet in a finding, it may be the one of two uses
            // that need two types (TYPE-03), which no rule says.
            if checker.faults.len() > before && shares(id) {
                checker.unstated(NUMBER_OF_FINDINGS);
            }
            if before == 0
                && checker.faults.len() > before
                && meets_another_call(tree, scoped, &known, called_twice, id)
            {
                checker.unstated(FN_FINDINGS);
            }
            // Whether the `fn` has a finding of its own in its line where what its call gives does
            // not fit, no rule says; in one line the two are one (#342).
            let several_lines = counts.breaks[nodes.len()] > 0;
            if several_lines && checker.faults.len() > before && over_a_call(tree, &known, id) {
                checker.unstated(LINE_OF_A_FINDING);
            }
            checker.spoil_at(tree, scoped, &known, id);
        }
        if expressions[id]
            && let Given::Typed(of) = checker.now(node.given)
            && matches!(of, Type::Function(_))
        {
            let copied = checker
                .types
                .copy(&mut checker.numbers, of, &mut HashMap::new());
            own.insert(id, copied);
        }
        if checker.types.visited > MOST_VISITED {
            checker.unstated(LARGE_TYPES);
            break;
        }
    }
    // Several expressions of `main` are a body (TICK-06), and a definition is none of them
    // (TICK-03).
    if let Some((_, before_last)) = scoped.main(tree).split_last() {
        unit_before_last(&mut checker, tree, scoped, &known, &counts, before_last);
    }
    two_starts(&mut checker, scoped, &known);
    calls_in_starts(&mut checker, scoped, &known);
    // What is written into each cell (PREV-12).
    let before_cells = checker.faults.len();
    for &id in &cells {
        written(&mut checker, tree, scoped, &known, id);
    }
    if before_cells != checker.faults.len() && before_cells > 0 {
        checker.unstated(NUMBER_OF_FINDINGS);
    }
    let before_later = checker.faults.len();
    checker.solve(tree);
    if checker.faults.len() > before_later && shared[nodes.len()] > 0 {
        checker.unstated(NUMBER_OF_FINDINGS);
    }
    // Whether the result of a `fn` whose last expression has a finding is checked where the `fn`
    // goes, no rule says.
    for (result, own) in std::mem::take(&mut checker.lost) {
        if !matches!(checker.types.now(result), Type::Var(_))
            && !checker.alike(Some(result), Some(own))
        {
            checker.unstated(NUMBER_OF_FINDINGS);
        }
    }
    checker.open_types(tree, scoped, &known);
    starts(&mut checker, scoped, &known);
    // A name bound twice has one kind of value, whichever binding a use means; no rule says which.
    for used in &scoped.uses {
        let binding = &scoped.bindings[used.binding];
        if let Some(other) = binding.twice {
            let (a, b) = (
                known[binding.expression],
                known[scoped.bindings[other].expression],
            );
            let alike = a.anchor == b.anchor
                && match (checker.now(a.given), checker.now(b.given)) {
                    (Given::Typed(Type::Number(_)), Given::Typed(Type::Number(_))) => true,
                    (Given::Typed(a), Given::Typed(b)) => a == b,
                    _ => false,
                };
            if !alike {
                checker.unstated(scope::NAMES);
            }
        }
    }
    // Where a program uses names and has a finding of a type, no rule says what follows from it
    // for their other uses: neither a second finding, nor what a call over the first one fixes.
    if !scoped.uses.is_empty()
        && (checker.faults.len() > 1 || !checker.faults.is_empty() && checker.passed_over)
    {
        checker.unstated(NUMBER_OF_FINDINGS);
    }
    // Which of two bindings a reference means that is ambiguous (LET-04), no rule says.
    if !checker.faults.is_empty() && scoped.uses.iter().any(|used| used.ambiguous) {
        checker.unstated(scope::NAMES);
    }
    // What a `prev` without a start value looks back at has no cell and no type that a rule names.
    // `E-AUFRUF-01` of a call that the walk found is one of those of the types.
    let arity = findings.iter().any(|f| f.code == "E-AUFRUF-01");
    if (arity || !checker.faults.is_empty())
        && scoped
            .roles
            .iter()
            .any(|role| matches!(role, Role::Prev { start: None, .. }))
    {
        checker.unstated(FINDINGS_ON_PREV_AND_IF);
    }
    if !checker.clashed.is_empty() {
        clashes_with_names(&mut checker, scoped, &known);
    }
    if !checker.torn.is_empty() {
        two_types(&mut checker, tree, scoped, &known, !findings.is_empty());
    }
    // In a `fn` with parameters that nothing calls by a name, no rule says what the result of a
    // call in its body has to do with them.
    if checker.faults.iter().any(|f| f.code != "E-TYP-01") && uncalled_with_a_call(scoped, &known) {
        checker.unstated(FN_FINDINGS);
    }
    // Where a cell gives such a call its type, a finding in the call may be one of the cell
    // (PREV-12), which no rule says.
    if checker.fixed_by_a_cell && !checker.faults.is_empty() {
        checker.unstated(CODE_OF_A_FINDING);
    }
    // Where the value of a call goes back into the same `fn`, or a call is given what comes through
    // another one, a finding around it may be the one of two uses that need two types (TYPE-03),
    // which no rule says.
    if checker.faults.iter().any(|f| f.code == "E-TYP-09")
        && (calls_into_itself(scoped, &uses_of) || calls_over_a_call(tree, scoped, &known))
    {
        checker.unstated(FN_FINDINGS);
    }
    let mut once = HashSet::new();
    findings.append(&mut checker.faults);
    // Two of one code in one line: no rule says whether they are one. A leaf that is no number is
    // a finding for each leaf (READ-20).
    let second = findings
        .iter()
        .filter(|f| f.code != "E-BLATT-01")
        .find(|&f| !once.insert(f));
    if let Some(second) = second {
        checker.unstated(of_a_second(tree, scoped, second));
    }
    findings.extend(scoped.repeated.iter().cloned());
    two_starts(&mut checker, scoped, &known);
    hints(&mut checker, tree, scoped, &mut findings);
    findings.sort_by(|a, b| (a.line, &a.code).cmp(&(b.line, &b.code)));
    let wrong = findings.iter().any(Finding::is_error);
    // Whether `main` may give a function, the question NR-93 asks.
    if !wrong
        && let Some(&last) = scoped.main(tree).last()
        && let Given::Typed(Type::Function(_)) = checker.now(known[last].given)
    {
        checker.open = Some(MAIN_FUNCTION);
    }
    // A box of the model at which a program without an error stops: which findings the model has
    // given by then, no rule says.
    if !wrong && let Some(boxed) = scoped.boxed {
        findings.clear();
        checker.open = Some(boxed);
    }
    for (id, text, group) in pointless {
        if checker.numbers.kind(group) == Some(Number::Float) {
            floats[id] = true;
            // Beyond the finite numbers it is as a literal with a point (NUM-10).
            if !text.parse::<f32>().is_ok_and(f32::is_finite) {
                checker.open.get_or_insert(LITERAL_BEYOND);
            }
        } else if !wrong && text.parse::<i32>().is_err() {
            checker.open = Some(INT_RANGE);
        }
    }
    Checked {
        findings,
        unstated: checker.unstated,
        open: checker.open,
        floats,
    }
}

/// Whether a finding at this node may be one of two uses that need two types (TYPE-03), which no
/// rule says: it holds two calls of the value of one name, or what stands in it comes through a
/// call and some name is `called_twice`.
fn meets_another_call(
    tree: &Tree<'_>,
    scoped: &Scoped,
    known: &[Node],
    called_twice: bool,
    id: usize,
) -> bool {
    called_twice && over_a_call(tree, known, id) || calls_one_twice(scoped, id..scoped.ends[id])
}

/// Whether the type of something that stands in this node comes through a call of the value of a
/// name.
fn over_a_call(tree: &Tree<'_>, known: &[Node], id: usize) -> bool {
    match &tree.nodes()[id].item {
        Item::Seq { children, .. } => children.iter().any(|&k| known[k].applied),
        Item::Leaf(_) => false,
    }
}

/// Whether two calls of the value of one name are among these nodes.
fn calls_one_twice(scoped: &Scoped, nodes: Range<usize>) -> bool {
    let mut called = HashSet::new();
    scoped.roles[nodes]
        .iter()
        .any(|role| matches!(role, Role::Apply(used) if !called.insert(scoped.uses[*used].binding)))
}

/// Whether the node is the name of a `fn` that has another use: whether a finding there is one of
/// two uses that need two types (FN-10), no rule says where the `fn` alone would not fit either.
fn used_again(scoped: &Scoped, uses_of: &[Vec<usize>], node: usize) -> bool {
    let Role::Name(used) = scoped.roles[node] else {
        return false;
    };
    let binding = scoped.uses[used].binding;
    let expression = scoped.bindings[binding].expression;
    matches!(scoped.roles[expression], Role::Fn { .. }) && uses_of[binding].len() > 1
}

/// Whether a call of the value of a name has an argument whose type comes through such a call.
fn calls_over_a_call(tree: &Tree<'_>, scoped: &Scoped, known: &[Node]) -> bool {
    let nodes = tree.nodes().iter().zip(&scoped.roles);
    nodes.into_iter().any(|(node, role)| match &node.item {
        Item::Seq { children, .. } if matches!(role, Role::Apply(_)) => {
            children[1..].iter().any(|&k| known[k].applied)
        }
        _ => false,
    })
}

/// Whether an argument of a call of a name holds that name, as a call or as a value.
fn calls_into_itself(scoped: &Scoped, uses_of: &[Vec<usize>]) -> bool {
    scoped.roles.iter().enumerate().any(|(id, role)| {
        let Role::Apply(used) = role else {
            return false;
        };
        let used = &scoped.uses[*used];
        // The use at the head is the first one in the call.
        let uses = &uses_of[used.binding];
        let next = uses.partition_point(|&at| at <= used.node);
        uses.get(next).is_some_and(|&at| at < scoped.ends[id])
    })
}

/// For each node, and for the end, how many of a kind come before it.
struct Before {
    /// Calls of the value of a name.
    applies: Vec<usize>,
    /// Nodes that begin in another line than the node before them.
    breaks: Vec<usize>,
}

/// For each node, and for the end, how many nodes before it are `wanted`.
fn before_each(nodes: usize, mut wanted: impl FnMut(usize) -> bool) -> Vec<usize> {
    let mut before = vec![0];
    for node in 0..nodes {
        before.push(before[node] + usize::from(wanted(node)));
    }
    before
}

/// Whether a `fn` with parameters that no call by a name calls uses one of them and calls a name
/// whose expression can give a `fn`, or reads a name whose type comes through such a call.
fn uncalled_with_a_call(scoped: &Scoped, known: &[Node]) -> bool {
    let called: HashSet<usize> = scoped
        .roles
        .iter()
        .filter_map(|role| match role {
            Role::Apply(used) => Some(scoped.bindings[scoped.uses[*used].binding].expression),
            _ => None,
        })
        .collect();
    let calls = before_each(scoped.roles.len(), |node| {
        let used = match scoped.roles[node] {
            Role::Apply(used) => used,
            Role::Name(_) => return known[node].applied,
            _ => return false,
        };
        let expression = scoped.bindings[scoped.uses[used].binding].expression;
        matches!(
            scoped.roles[expression],
            Role::Fn { .. }
                | Role::Body { .. }
                | Role::If { .. }
                | Role::Apply(_)
                | Role::Bare { .. }
        )
    });
    // For each parameter of such a `fn`, that `fn`.
    let mut of: HashMap<usize, usize> = HashMap::new();
    for (id, role) in scoped.roles.iter().enumerate() {
        if let Role::Fn { params, .. } = role
            && !called.contains(&id)
            && calls[scoped.ends[id]] > calls[id]
        {
            of.extend(params.iter().map(|&p| (p, id)));
        }
    }
    scoped.uses.iter().any(|used| {
        let fn_of = of.get(&scoped.bindings[used.binding].expression);
        fn_of.is_some_and(|&id| (id..scoped.ends[id]).contains(&used.node))
    })
}

/// The value that goes into the cell of the `prev` at `id` is expected to have the type of the
/// cell (PREV-12).
fn written(checker: &mut Checker, tree: &Tree<'_>, scoped: &Scoped, known: &[Node], id: usize) {
    let nodes = tree.nodes();
    let Role::Prev {
        target,
        start: Some(start),
    } = scoped.roles[id]
    else {
        unreachable!("a prev with a start value")
    };
    let line = nodes[id].line;
    let (mut cell, of) = (known[id], known[start]);
    let (written, target_node) = match target {
        Target::Expression(k) => (known[k], k),
        Target::Name(used) => {
            let used = &scoped.uses[used];
            let expression = scoped.bindings[used.binding].expression;
            (known[expression], used.node)
        }
    };
    let mut written = written;
    cell.given = checker.now(cell.given);
    written.given = checker.now(written.given);
    // An operator over a parameter that nothing has fixed yet: what is written would give the cell
    // its type here, and the start value does (PREV-07).
    if matches!(scoped.roles[start], Role::Operator(_))
        && matches!(cell.given, Given::Typed(Type::Var(_)))
    {
        checker.unstated(TYPE_OF_A_START);
    }
    let same_line = nodes[start].line == line
        && nodes[target_node].line == line
        && within(known[id].names, line)
        && within(of.names, line)
        && within(written.names, line);
    let before = checker.faults.len();
    if let Item::Leaf(text) = nodes[target_node].item
        && leaf::kind(text) == Kind::FieldPath
    {
        // No type the engine has holds a field (REC-04).
        match written.given {
            Given::Typed(Type::Var(_)) => checker.unstated(FN_FINDINGS),
            Given::Typed(_) => checker.fault("E-TYP-11", line),
            _ => checker.unstated(NUMBER_OF_FINDINGS),
        }
    } else {
        match (cell.given, written.given) {
            (Given::Typed(Type::Number(a)), Given::Typed(Type::Number(b))) => {
                if !checker.numbers.join(a, b) {
                    // Where only its uses fix the type of what is written, the finding could be
                    // theirs (TYPE-03).
                    if written.anchor.is_none() {
                        checker.unstated(NUMBER_OF_FINDINGS);
                    }
                    checker.fault("E-TYP-05", line);
                }
            }
            (Given::Typed(a), Given::Typed(b)) => {
                checker.fixed_by_a_cell |= matches!(b, Type::Var(_)) && written.applied;
                if !checker.unify(a, b) {
                    checker.fault("E-TYP-05", line);
                }
            }
            (a, b) => {
                checker.passed_over = true;
                // Whether what stands in a `fn` beside a start value with a finding is looked at,
                // no rule says.
                let function = matches!(b.shape(), Some(Type::Function(_)));
                if function || !checker.alike(a.shape(), b.shape()) {
                    checker.unstated(NUMBER_OF_FINDINGS);
                }
            }
        }
    }
    if checker.faults.len() != before {
        for t in [cell.given.shape(), written.given.shape()]
            .into_iter()
            .flatten()
        {
            checker.types.spoil(t);
        }
        if !same_line {
            checker.unstated(FINDINGS_ON_PREV_AND_IF);
        }
        // PREV-12 gives the code at the expression that is written. Where that is no bare name
        // and its type comes from one, the model gives the finding at the name's uses, with
        // another code, and no rule does.
        if matches!(target, Target::Expression(_)) && (written.named || written.applied) {
            checker.unstated(code_of_a(written));
        }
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
        "E-KAUSAL-01" | "E-NAME-01" => scope::CIRCLE,
        "E-NAME-02" | "E-NAME-04" => scope::NAMES,
        "E-FORM-03" if at_a_renewing() => RENEWED,
        "E-FORM-03" if !at_a_prev() => scope::NAMES,
        "E-FORM-02" | "E-FORM-03" | "E-NAME-03" | "E-REIN-05" | "E-ZUSTAND-02" => {
            FINDINGS_ON_PREV_AND_IF
        }
        _ => NUMBER_OF_FINDINGS,
    }
}

/// Stops where a name from outside a start value makes its cell a `Float` and no rule says that
/// it may, and where a finding may carry the type expected around the cell into such a name.
fn starts(checker: &mut Checker, scoped: &Scoped, known: &[Node]) {
    for role in &scoped.roles {
        let Role::Prev {
            start: Some(start), ..
        } = *role
        else {
            continue;
        };
        let of = known[start];
        if of.outer >= start {
            continue;
        }
        let shape = of.given.shape().map(|t| checker.types.now(t));
        let float = matches!(shape, Some(Type::Number(group))
            if checker.numbers.kind(group) == Some(Number::Float));
        // Over a name whose type comes from another one, the model does not always find the
        // type of an operator in a start value.
        let number = matches!(shape, Some(Type::Number(_)));
        if float && !of.pointed && !(of.bare && of.anchor == Some(Number::Float))
            || number && (of.chained || of.applied && !of.bare)
            || of.named && checker.faults.len() > checker.apart
        {
            checker.unstated(TYPE_OF_A_START);
        }
    }
}

/// For each binding the `prev` that look back at it with a start value, in reading order.
fn prevs_of_names(scoped: &Scoped) -> Vec<Vec<(usize, usize)>> {
    let mut of: Vec<Vec<(usize, usize)>> = vec![Vec::new(); scoped.bindings.len()];
    for (id, role) in scoped.roles.iter().enumerate() {
        if let Role::Prev {
            target: Target::Name(used),
            start: Some(start),
        } = *role
        {
            of[scoped.uses[used].binding].push((id, start));
        }
    }
    of
}

/// The model finds no whole type for a start value that holds a call of the value of a name, also
/// where the signature of that function gives it one: no rule says so. Nor for one whose type
/// nothing fixes, such as in a `fn` that no one calls.
fn calls_in_starts(checker: &mut Checker, scoped: &Scoped, known: &[Node]) {
    let params: HashSet<usize> = scoped
        .roles
        .iter()
        .filter_map(|role| match role {
            Role::Fn { params, .. } => Some(params),
            _ => None,
        })
        .flatten()
        .copied()
        .collect();
    let used: HashSet<usize> = scoped
        .uses
        .iter()
        .filter(|used| params.contains(&scoped.bindings[used.binding].expression))
        .map(|used| used.node)
        .collect();
    let of_params = before_each(scoped.roles.len(), |node| used.contains(&node));
    for role in &scoped.roles {
        if let Role::Prev {
            start: Some(start), ..
        } = *role
        {
            let mut inside = scoped.roles[start..scoped.ends[start]].iter();
            if inside.any(|r| matches!(r, Role::Apply(_))) {
                checker.unstated(TYPE_OF_A_START);
            }
            // In a `fn`, the model may type a start value before anything fixes the parameters.
            let open = known[start].given.shape();
            let through = matches!(scoped.roles[start], Role::Name(_) | Role::Call { .. });
            let number = open.is_some_and(|t| matches!(checker.types.now(t), Type::Number(_)));
            if number && !through && of_params[scoped.ends[start]] > of_params[start] {
                checker.unstated(TYPE_OF_A_START);
            }
            if open.is_some_and(|t| matches!(checker.types.now(t), Type::Var(_))) {
                checker.unstated(TYPE_OF_A_START);
            }
        }
    }
}

/// One cell has one type: where two `prev` of a name have start values of two types, no rule says
/// which one gives it.
fn two_starts(checker: &mut Checker, scoped: &Scoped, known: &[Node]) {
    for prevs in prevs_of_names(scoped) {
        let Some((&(first, _), others)) = prevs.split_first() else {
            continue;
        };
        for &(id, _) in others {
            if !checker.alike(known[first].given.shape(), known[id].given.shape()) {
                checker.unstated(TYPE_OF_A_START);
            }
        }
    }
}

/// Two `prev` of one name whose start values are not written alike are a hint (PREV-04), at the
/// later one.
fn hints(checker: &mut Checker, tree: &Tree<'_>, scoped: &Scoped, findings: &mut Vec<Finding>) {
    for prevs in prevs_of_names(scoped) {
        let Some((&(first, start), others)) = prevs.split_first() else {
            continue;
        };
        let mut differ = false;
        for &(_, other) in others {
            // One difference is enough: two nested start values are alike for a long way.
            // Whether a value that a chain writes out is written like another, no rule says.
            if tree.nodes()[start].written().is_empty() || tree.nodes()[other].written().is_empty()
            {
                checker.unstated(crate::scope::FN_FINDINGS);
            }
            if differ || tree.nodes()[start].written() == tree.nodes()[other].written() {
                continue;
            }
            // The same expression in another text: whether that is written alike, no rule says.
            if same_expression(tree, start, other) {
                checker.unstated(FINDINGS_ON_PREV_AND_IF);
            } else {
                differ = true;
            }
        }
        if !differ {
            continue;
        }
        if others.len() > 1 {
            checker.unstated(FINDINGS_ON_PREV_AND_IF);
        }
        let later = others[0].0;
        let line = tree.nodes()[later].line;
        if tree.nodes()[first].line != line {
            checker.unstated(FINDINGS_ON_PREV_AND_IF);
        }
        findings.push(Finding {
            code: "W-HINWEIS-02".to_string(),
            line,
        });
    }
}

/// Whether the two nodes begin the same expression: the same brackets with the same leaves. A
/// node and what stands in it are numbered in a row.
fn same_expression(tree: &Tree<'_>, a: usize, b: usize) -> bool {
    let nodes = tree.nodes();
    let mut open = 1;
    let (mut a, mut b) = (a, b);
    while open > 0 {
        match (&nodes[a].item, &nodes[b].item) {
            (Item::Leaf(x), Item::Leaf(y)) if x == y => {}
            (
                Item::Seq {
                    bracket: x,
                    children: in_x,
                },
                Item::Seq {
                    bracket: y,
                    children: in_y,
                },
            ) if x == y && in_x.len() == in_y.len() => open += in_x.len(),
            _ => return false,
        }
        open -= 1;
        (a, b) = (a + 1, b + 1);
    }
    true
}

/// What a use of a name is: what its expression is (TYPE-02), except where the reference looks
/// forward or means a binding on a circle.
fn name(scoped: &Scoped, known: &[Node], used: usize, line: u32) -> Node {
    let used = &scoped.uses[used];
    let of = known[scoped.bindings[used.binding].expression];
    let mut node = Node {
        names: Some((line, line)),
        outer: scoped.bindings[used.binding].name,
        bare: true,
        named: true,
        ..UNSEEN
    };
    if used.forward {
        node.given = Given::Spoiled(None);
    } else if scoped.on_circle[used.binding] {
        node.given = Given::Spoiled(of.given.shape());
    } else {
        node.given = match of.given {
            Given::NoValue => Given::Spoiled(None),
            given => given,
        };
        node.anchor = of.anchor;
        node.applied = of.applied;
        node.deep = of.named;
        node.chained = of.chained;
        node.flawed = of.flawed;
        node.tainted = of.flawed;
    }
    node
}

/// Each expression of a body before the last has the type `Unit` (LET-12), and no value the engine
/// has is of that type.
fn unit_before_last(
    checker: &mut Checker,
    tree: &Tree<'_>,
    scoped: &Scoped,
    known: &[Node],
    counts: &Before,
    expressions: &[usize],
) {
    for &k in expressions {
        let line = tree.nodes()[k].line;
        match checker.now(known[k].given) {
            Given::Typed(of @ Type::Var(_)) if !known[k].tainted => {
                checker.unify(of, Type::Unit);
            }
            Given::Typed(Type::Unit) => {}
            Given::Typed(_) if !known[k].tainted => {
                // Where an `if` or a `prev` takes its type from a name, the model gives the
                // finding at the name's uses, with another code, and no rule does.
                if known[k].chosen {
                    checker.unstated(code_of_a(known[k]));
                }
                // Over the call of a name, the model may carry `Unit` into the `fn` and give the
                // finding there, with another code.
                let end = scoped.ends[k];
                if counts.applies[end] > counts.applies[k] {
                    checker.unstated(FN_FINDINGS);
                }
                // The line of a chain (DEFOP-31): that of the `|>` or of the call it writes last,
                // no rule says.
                let chain = tree.nodes()[k].chain();
                if chain.is_some_and(|begins| {
                    begins != line || counts.breaks[end] > counts.breaks[k + 1]
                }) {
                    checker.unstated(LINE_OF_A_FINDING);
                }
                checker.fault("E-TYP-08", line);
                checker.apart += usize::from(known[k].names.is_none());
                if !within(known[k].names, line) {
                    checker.unstated(LINE_OF_A_FINDING);
                }
            }
            _ => checker.unstated(NUMBER_OF_FINDINGS),
        }
    }
}

/// Where one of two clashing types of number is one that the uses of a name fix, no rule says
/// whether those uses need two types too.
fn clashes_with_names(checker: &mut Checker, scoped: &Scoped, known: &[Node]) {
    let numbers = &mut checker.numbers;
    // The types of the names whose expressions fix none by themselves.
    let of_uses: HashSet<usize> = scoped
        .uses
        .iter()
        .filter_map(|used| {
            let of = &known[scoped.bindings[used.binding].expression];
            match (of.anchor, of.given.shape()) {
                (None, Some(Type::Number(group))) => Some(numbers.root(group)),
                _ => None,
            }
        })
        .collect();
    let met = checker
        .clashed
        .iter()
        .any(|&(a, b)| of_uses.contains(&numbers.root(a)) || of_uses.contains(&numbers.root(b)));
    if met {
        checker.unstated(NUMBER_OF_FINDINGS);
    }
}

/// Two uses of a name that need two types are `E-TYP-10` (TYPE-03). The engine gives it where it
/// is sure what is found: the only finding, of one name, in a program of one line.
fn two_types(
    checker: &mut Checker,
    tree: &Tree<'_>,
    scoped: &Scoped,
    known: &[Node],
    others: bool,
) {
    let [(a, b)] = checker.torn[..] else {
        checker.unstated(NUMBER_OF_FINDINGS);
        return;
    };
    let (a, b) = (checker.numbers.root(a), checker.numbers.root(b));
    // The names of the two types.
    let names = scoped
        .bindings
        .iter()
        .filter(|binding| {
            matches!(known[binding.expression].given.shape(), Some(Type::Number(g))
                if [a, b].contains(&checker.numbers.root(g)))
        })
        .count();
    // Whether an operator over the call with the conflict has a finding of its own, no rule says.
    // Through a `fn`, or a call of the value of a name, a type reaches names it does not show at,
    // and which of them needs two, no rule says.
    let through = |role: &Role| matches!(role, Role::Fn { .. } | Role::Apply(_));
    let through_fn = scoped.roles.iter().any(through);
    if others || through_fn || !checker.faults.is_empty() || checker.passed_over || names != 1 {
        checker.unstated(NUMBER_OF_FINDINGS);
    }
    let line = tree.nodes()[0].line;
    if tree.nodes().iter().any(|node| node.line != line) {
        checker.unstated(LINE_OF_A_FINDING);
    }
    checker.fault("E-TYP-10", line);
}
