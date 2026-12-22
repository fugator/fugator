//! The checker for the parts the engine computes: values and calls of the eight operators. It
//! gives each expression its type and collects the findings.
//!
//! Where no rule says what the checker reports, it names that as a reason to stop instead
//! (ADR-0054 sentence 5, `AGENTS.md` rule 26). That is so in two places:
//!
//! - [`NUMBER_OF_FINDINGS`]: whether two findings of one code in one line are two or one, and
//!   whether a finding follows from another, at a call over a call with a finding or at an
//!   argument of a call with the wrong number of arguments. `54-types` and ADR-0063 record what
//!   the model does there as a reading that no sentence says.
//! - [`LINE_OF_A_FINDING`]: in which line a finding at a call stands, where the call and its
//!   arguments begin in different lines.
//!
//! Issue #342 asks both.

use std::collections::HashSet;

use crate::Finding;
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::read::{Item, Tree};

/// The reason to stop where no rule says how many findings there are.
pub(crate) const NUMBER_OF_FINDINGS: &str = "number of findings";

/// The reason to stop where no rule says in which line a finding stands.
pub(crate) const LINE_OF_A_FINDING: &str = "line of a finding";

/// The reason to stop at a literal of type `Int` outside its range: it is an error (NUM-12), and
/// the question NR-92 asks with which code.
const INT_RANGE: &str = "NR-92";

/// The reason to stop where a number is not finite (box `non-finite` of `20-expressions`).
pub(crate) const NON_FINITE: &str = "non-finite";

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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Type {
    /// `Int` or `Float`; which of the two, its group of numbers says.
    Number(usize),
    Bool,
    String,
    Keyword,
}

/// What the checker knows of an expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Given {
    /// It has this type.
    Typed(Type),
    /// It is a call with a finding, which no rule gives a type; the operator would give a value of
    /// this one.
    Spoiled(Type),
    /// It is no value: a leaf that is no number (`E-BLATT-01`), or the name at the head of a call.
    NoValue,
}

impl Given {
    fn shape(self) -> Option<Type> {
        match self {
            Given::Typed(t) | Given::Spoiled(t) => Some(t),
            Given::NoValue => None,
        }
    }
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

    fn kind(&mut self, group: usize) -> Option<Number> {
        let root = self.root(group);
        self.fixed[root]
    }
}

struct Checker {
    numbers: Numbers,
    /// What it knows of each node it has passed.
    given: Vec<Given>,
    /// The findings of the types, as often as they come.
    faults: Vec<Finding>,
    unstated: Option<&'static str>,
    open: Option<&'static str>,
}

impl Checker {
    fn fault(&mut self, code: &str, line: u32) {
        self.faults.push(Finding {
            code: code.to_string(),
            line,
        });
    }

    /// What a call of an operator over these arguments is.
    fn call(&mut self, op: Op, line: u32, args: &[Given], same_line: bool) -> Given {
        if !op.takes(args.len()) {
            self.fault("E-AUFRUF-01", line);
            // Whether an argument of the wrong type is a finding here too, no rule says.
            if !self.fits(op, args) {
                self.unstated = Some(NUMBER_OF_FINDINGS);
            }
            if !same_line {
                self.unstated = Some(LINE_OF_A_FINDING);
            }
            return Given::Spoiled(self.result(op, args));
        }
        let known: Option<Vec<Type>> = args
            .iter()
            .map(|&arg| match arg {
                Given::Typed(t) => Some(t),
                _ => None,
            })
            .collect();
        let Some(known) = known else {
            // Beside an argument with a finding the call gives none of its own; where it would
            // have one on any reading of that argument, no rule says whether it is given.
            if !self.fits(op, args) {
                self.unstated = Some(NUMBER_OF_FINDINGS);
            }
            return Given::Spoiled(self.result(op, args));
        };
        let before = self.faults.len();
        let given = self.typed(op, line, &known);
        if self.faults.len() > before && !same_line {
            self.unstated = Some(LINE_OF_A_FINDING);
        }
        given
    }

    /// The type a call of this operator gives: `mod` an `Int`, the comparisons and `not` a `Bool`,
    /// the others a number of the type of their arguments.
    fn result(&mut self, op: Op, args: &[Given]) -> Type {
        match op {
            Op::Modulo => Type::Number(self.numbers.group(Some(Number::Int))),
            Op::Less | Op::Equal | Op::Not => Type::Bool,
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide => {
                let number = args.iter().find_map(|arg| match arg.shape() {
                    Some(Type::Number(group)) => Some(group),
                    _ => None,
                });
                Type::Number(number.unwrap_or_else(|| self.numbers.group(None)))
            }
        }
    }

    /// Whether every argument is one the operator can take beside the others, whatever their
    /// number.
    fn fits(&mut self, op: Op, args: &[Given]) -> bool {
        let mut first = match op {
            Op::Modulo => Some(Type::Number(self.numbers.group(Some(Number::Int)))),
            _ => None,
        };
        args.iter().filter_map(|arg| arg.shape()).all(|arg| {
            if op == Op::Not {
                return arg == Type::Bool;
            }
            if op != Op::Equal && !matches!(arg, Type::Number(_)) {
                return false;
            }
            match (*first.get_or_insert(arg), arg) {
                (Type::Number(a), Type::Number(b)) => self.numbers.join(a, b),
                (a, b) => a == b,
            }
        })
    }

    /// A call with the right number of arguments, each with a type.
    fn typed(&mut self, op: Op, line: u32, args: &[Type]) -> Given {
        match op {
            // Two numbers of one type (NUM-05, NUM-06, NUM-07), more of them from the left
            // (LIB-04), one for the negation (LIB-08).
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide => {
                let mut group = None;
                let mut fitting = true;
                for &arg in args {
                    let fits = match (arg, group) {
                        (Type::Number(g), None) => {
                            group = Some(g);
                            true
                        }
                        (Type::Number(g), Some(first)) => self.numbers.join(first, g),
                        _ => false,
                    };
                    if !fits {
                        fitting = false;
                        self.fault("E-TYP-09", line);
                    }
                }
                let group = group.unwrap_or_else(|| self.numbers.group(None));
                if fitting {
                    Given::Typed(Type::Number(group))
                } else {
                    Given::Spoiled(Type::Number(group))
                }
            }
            // Two `Int` (NUM-13, NUM-14).
            Op::Modulo => {
                let int = self.numbers.group(Some(Number::Int));
                for &arg in args {
                    if !matches!(arg, Type::Number(g) if self.numbers.join(int, g)) {
                        self.fault("E-TYP-09", line);
                    }
                }
                Given::Typed(Type::Number(int))
            }
            // Two values of one type (TYPE-04, NUM-07).
            Op::Equal | Op::Less => {
                let fitting = match (args[0], args[1]) {
                    (Type::Number(a), Type::Number(b)) => self.numbers.join(a, b),
                    (a, b) if a == b => {
                        // What `<` does at another type than a number, only the library says.
                        if op == Op::Less {
                            self.open = Some(crate::part::LIBRARY);
                        }
                        true
                    }
                    _ => false,
                };
                if !fitting {
                    self.fault("E-TYP-09", line);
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

/// Checks a program of which the engine lacks no part (`part::lacked`).
pub(crate) fn check(tree: &Tree<'_>) -> Checked {
    let nodes = tree.nodes();
    let mut checker = Checker {
        numbers: Numbers::default(),
        given: vec![Given::NoValue; nodes.len()],
        faults: Vec::new(),
        unstated: None,
        open: None,
    };
    let mut findings = Vec::new();
    // The number literals without a point: each may become a `Float` (NUM-08).
    let mut pointless = Vec::new();
    let mut floats = vec![false; nodes.len()];
    // Backwards through the reading order: what stands in a bracket comes before the bracket.
    for (id, node) in nodes.iter().enumerate().rev() {
        checker.given[id] = match &node.item {
            Item::Leaf(text) => match leaf::kind(text) {
                Kind::Number if text.contains('.') => {
                    floats[id] = true;
                    // binary32, rounded to nearest, ties to even (NUM-10).
                    if !text.parse::<f32>().is_ok_and(f32::is_finite) {
                        checker.open = Some(NON_FINITE);
                    }
                    Given::Typed(Type::Number(checker.numbers.group(Some(Number::Float))))
                }
                Kind::Number => {
                    let group = checker.numbers.group(None);
                    pointless.push((id, *text, group));
                    Given::Typed(Type::Number(group))
                }
                Kind::NoNumber => {
                    // READ-20: no declaration is among the parts the engine has.
                    findings.push(Finding {
                        code: "E-BLATT-01".to_string(),
                        line: node.line,
                    });
                    Given::NoValue
                }
                Kind::Bool => Given::Typed(Type::Bool),
                Kind::String => Given::Typed(Type::String),
                Kind::Keyword => Given::Typed(Type::Keyword),
                // The name at the head of a call; it is no argument.
                _ => Given::NoValue,
            },
            Item::Seq { children, .. } => {
                let head = children.first().map(|&k| &nodes[k].item);
                let op = match head {
                    Some(Item::Leaf(head)) => Op::of(head),
                    _ => None,
                };
                match op {
                    Some(op) => {
                        let args: Vec<Given> =
                            children[1..].iter().map(|&k| checker.given[k]).collect();
                        let same_line = children[1..].iter().all(|&k| nodes[k].line == node.line);
                        checker.call(op, node.line, &args, same_line)
                    }
                    None => Given::NoValue,
                }
            }
        };
    }
    // Several expressions of `main` are a body (TICK-06): each before the last is `Unit` (LET-12),
    // and no value the engine has is.
    if let Some((_, before)) = tree.tops().split_last() {
        for &top in before {
            if let Given::Typed(_) = checker.given[top] {
                checker.fault("E-TYP-08", nodes[top].line);
            } else {
                checker.unstated = Some(NUMBER_OF_FINDINGS);
            }
        }
    }
    let mut once = HashSet::new();
    if !checker.faults.iter().all(|f| once.insert(f)) {
        checker.unstated = Some(NUMBER_OF_FINDINGS);
    }
    findings.append(&mut checker.faults);
    findings.sort_by(|a, b| (a.line, &a.code).cmp(&(b.line, &b.code)));
    let wrong = findings.iter().any(Finding::is_error);
    for (id, text, group) in pointless {
        if checker.numbers.kind(group) == Some(Number::Float) {
            floats[id] = true;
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
