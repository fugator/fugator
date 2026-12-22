//! The checker for the parts the engine computes: values, calls of the eight operators, `let`,
//! `do` and names. It gives each expression its type and collects the findings. A name has one
//! type for all its uses, which its expression and every use fix together (TYPE-02).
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
//! A name brings more such places. A call with a finding and a name in it that stands in another
//! line has no sure line. Where two uses of a name need two types (TYPE-03), the engine gives
//! `E-TYP-10` only for a program of one line with one name of the two types and nothing else to
//! report, and not at a call of more than two arguments. And in a program that uses names, a
//! finding of a type leaves open what follows from it for them: the engine gives it only where it
//! is the only one, no call was passed over because an argument of it has no type, no value of a
//! name with such a finding goes on into another call, and neither of two clashing types of
//! number is one that the uses of a name fix.
//!
//! Issue #342 asks the two reasons.

use std::collections::HashSet;

use crate::Finding;
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::read::{Item, Tree};
use crate::scope::{self, Role, Scoped};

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
    /// A finding of a type is in it, or in the expression of a name in it.
    flawed: bool,
    /// Its value is that of a name whose expression has such a finding.
    tainted: bool,
}

const UNSEEN: Node = Node {
    given: Given::NoValue,
    anchor: None,
    names: None,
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

    fn kind(&mut self, group: usize) -> Option<Number> {
        let root = self.root(group);
        self.fixed[root]
    }
}

struct Checker {
    numbers: Numbers,
    /// The findings of the types, as often as they come.
    faults: Vec<Finding>,
    /// The groups of numbers in which two uses need two types (TYPE-03).
    torn: Vec<(usize, usize)>,
    /// The groups of numbers of two types that each side has by itself.
    clashed: Vec<(usize, usize)>,
    /// Whether an operator was passed over because an argument has no type.
    passed_over: bool,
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

    fn unstated(&mut self, reason: &'static str) {
        self.unstated.get_or_insert(reason);
    }

    /// What a call of an operator over these arguments is.
    fn call(&mut self, op: Op, line: u32, args: &[Node], same_line: bool) -> Given {
        let givens: Vec<Given> = args.iter().map(|arg| arg.given).collect();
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
        let given = self.typed(op, line, &known, &anchors);
        if (self.faults.len(), self.torn.len()) != before && !same_line {
            self.unstated(LINE_OF_A_FINDING);
        }
        given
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
                    let Some(Type::Number(group)) = arg.shape() else {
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
        numbers: Numbers::default(),
        faults: Vec::new(),
        torn: Vec::new(),
        clashed: Vec::new(),
        passed_over: false,
        unstated: scoped.unstated,
        open: None,
    };
    let mut known = vec![UNSEEN; nodes.len()];
    let mut findings = scoped.findings.clone();
    // The number literals without a point: each may become a `Float` (NUM-08).
    let mut pointless = Vec::new();
    let mut floats = vec![false; nodes.len()];
    for &id in &scoped.order {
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
                    // No type the engine has holds a field (REC-04).
                    node.given = match node.given {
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
                node.given = Given::Spoiled(None);
                node.flawed = children[1..].iter().any(|&k| known[k].flawed);
                if head.tainted {
                    checker.unstated(NUMBER_OF_FINDINGS);
                }
                match head.given {
                    // No value the engine has is a function (TYPE-04).
                    Given::Typed(_) => {
                        checker.fault("E-TYP-09", line);
                        if !within(node.names, line)
                            || children.iter().any(|&k| nodes[k].line != line)
                        {
                            checker.unstated(LINE_OF_A_FINDING);
                        }
                    }
                    Given::Spoiled(shape) => {
                        if shape.is_some() {
                            checker.unstated(NUMBER_OF_FINDINGS);
                        }
                    }
                    Given::NoValue => checker.unstated(NUMBER_OF_FINDINGS),
                }
            }
            Role::Body { bound, body } => {
                let (last, before_last) = body.split_last().expect("a body has an expression");
                unit_before_last(&mut checker, tree, &known, before_last);
                node = known[*last];
                for &k in bound.iter().chain(body) {
                    node.names = span(node.names, known[k].names);
                    node.flawed |= known[k].flawed;
                }
            }
            Role::Broken => node.given = Given::Spoiled(None),
        }
        node.flawed |= checker.faults.len() > before;
        known[id] = node;
    }
    // Several expressions of `main` are a body (TICK-06).
    if let Some((_, before_last)) = tree.tops().split_last() {
        unit_before_last(&mut checker, tree, &known, before_last);
    }
    // A name bound twice has one kind of value, whichever binding a use means; no rule says which.
    for used in &scoped.uses {
        let binding = &scoped.bindings[used.binding];
        if let Some(other) = binding.twice {
            let (a, b) = (
                known[binding.expression],
                known[scoped.bindings[other].expression],
            );
            let alike = a.anchor == b.anchor
                && match (a.given, b.given) {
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
    if !checker.clashed.is_empty() {
        clashes_with_names(&mut checker, scoped, &known);
    }
    if !checker.torn.is_empty() {
        two_types(&mut checker, tree, scoped, &known, !findings.is_empty());
    }
    let mut once = HashSet::new();
    findings.append(&mut checker.faults);
    // Two of one code in one line: no rule says whether they are one. A leaf that is no number is
    // a finding for each leaf (READ-20).
    if !findings
        .iter()
        .filter(|f| f.code != "E-BLATT-01")
        .all(|f| once.insert(f))
    {
        checker.unstated(NUMBER_OF_FINDINGS);
    }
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

/// What a use of a name is: what its expression is (TYPE-02), except where the reference looks
/// forward or means a binding on a circle.
fn name(scoped: &Scoped, known: &[Node], used: usize, line: u32) -> Node {
    let used = &scoped.uses[used];
    let of = known[scoped.bindings[used.binding].expression];
    let mut node = Node {
        names: Some((line, line)),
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
        node.flawed = of.flawed;
        node.tainted = of.flawed;
    }
    node
}

/// Each expression of a body before the last has the type `Unit` (LET-12), and no value the engine
/// has is of that type.
fn unit_before_last(checker: &mut Checker, tree: &Tree<'_>, known: &[Node], before: &[usize]) {
    for &k in before {
        let line = tree.nodes()[k].line;
        match known[k].given {
            Given::Typed(_) if !known[k].tainted => {
                checker.fault("E-TYP-08", line);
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
    if others || !checker.faults.is_empty() || checker.passed_over || names != 1 {
        checker.unstated(NUMBER_OF_FINDINGS);
    }
    let line = tree.nodes()[0].line;
    if tree.nodes().iter().any(|node| node.line != line) {
        checker.unstated(LINE_OF_A_FINDING);
    }
    checker.fault("E-TYP-10", line);
}
