//! Names, `let` and `do` (`30-names`): a use has the type of the expression (TYPE-02), and each
//! expression of a body before the last has the type `Unit` (LET-12).

use std::collections::HashSet;

use super::later::Later;
use super::types::Type;
use super::{
    Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node, UNSEEN, code_of_a, within,
};
use crate::leaf::{self, Kind};
use crate::read::Item;
use crate::scope::{FN_FINDINGS, NAMES, RASTER_TYPES, Role};

impl Checker<'_, '_> {
    /// A name, or a field path that begins with one (LET-07).
    pub(super) fn check_name(&mut self, id: usize, used: usize) -> Node {
        let line = self.line(id);
        let node = self.name(used, line);
        match self.tree.nodes()[id].item {
            Item::Leaf(text) if leaf::kind(text) == Kind::FieldPath => self.check_path(id, node),
            _ => node,
        }
    }

    /// What a use of a name is: what its expression is (TYPE-02), except where the reference looks
    /// forward or means a binding on a circle.
    pub(super) fn name(&self, used: usize, line: u32) -> Node {
        let scoped = self.scoped;
        let used = &scoped.uses[used];
        let of = self.known[scoped.bindings[used.binding].expression];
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
            node.given = Given::Spoiled(of.given.any_type());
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

    /// A `let` or a `do`: the value of its last expression (LET-12).
    pub(super) fn check_body(&mut self, id: usize, bound: &[usize], body: &[usize]) -> Node {
        let nodes = self.tree.nodes();
        let (last, before_last) = body.split_last().expect("a body has an expression");
        self.unit_before_last(before_last);
        let mut node = self.known[*last];
        for &k in bound.iter().chain(body) {
            node.take(self.known[k]);
        }
        // A name bound here is no name from outside: the body is as bare as what it binds.
        node.bare &= bound.iter().all(|&k| self.known[k].bare);
        // `do` stands for a `let` (LET-14), which may give a function (FN-29); the model says
        // `E-FUNKTION-01` there.
        if matches!(&nodes[id].item, Item::Seq { children, .. }
            if matches!(nodes[children[0]].item, Item::Leaf("do")))
            && let Some(of) = node.given.any_type()
        {
            self.later.push(Later::Do { of });
        }
        node
    }

    /// Each expression of a body before the last has the type `Unit` (LET-12), and no value the engine
    /// has is of that type.
    pub(super) fn unit_before_last(&mut self, before: &[usize]) {
        let scoped = self.scoped;
        let tree = self.tree;
        for &k in before {
            let line = tree.nodes()[k].line;
            match self.now(self.known[k].given) {
                Given::Typed(of) if self.of_rasters(of) => self.unstated(RASTER_TYPES),
                Given::Typed(of @ Type::Var(_)) if !self.known[k].tainted => {
                    self.unify(of, Type::Unit);
                    self.units.push(k);
                }
                Given::Typed(Type::Unit | Type::Unknown) => {}
                Given::Typed(of) if !self.known[k].tainted => {
                    self.types.give_up(of);
                    // Where an `if` or a `prev` takes its type from a name, or a name from another
                    // one, the model gives the finding at the name's uses, with another code, and
                    // no rule does.
                    if self.known[k].chosen || self.known[k].deep {
                        self.unstated(code_of_a(self.known[k]));
                    }
                    // Over the call of a name, the model may carry `Unit` into the `fn` and give the
                    // finding there, with another code.
                    if self.functions.holds_a_call(scoped, k) {
                        self.unstated(FN_FINDINGS);
                    }
                    // The line of a chain (DEFOP-31): that of the `|>` or of the call it writes
                    // last, no rule says.
                    let chain = tree.nodes()[k].chain();
                    if chain.is_some_and(|begins| begins != line || !self.in_one_line(k)) {
                        self.unstated(LINE_OF_A_FINDING);
                    }
                    // Whether a `with` over a number is a finding of its own there, no rule says.
                    let mut withs = self.with_a_number.range(k..scoped.ends[k]);
                    if withs.next().is_some() {
                        self.unstated(NUMBER_OF_FINDINGS);
                    }
                    // Nor whether a number that a `fn` gives, and that stands where a list is
                    // expected, is one beside this one.
                    let gives = match (&scoped.roles[k], &tree.nodes()[k].item) {
                        (Role::Fn { .. }, Item::Seq { children, .. }) => children
                            .last()
                            .and_then(|&k| self.known[k].given.any_type()),
                        _ => None,
                    };
                    let number = matches!(gives.map(|t| self.types.now(t)),
                        Some(Type::Number(group)) if self.numbers.kind(group).is_none());
                    if number && self.faults.iter().any(|f| f.code == "E-TYP-07") {
                        self.unstated(NUMBER_OF_FINDINGS);
                    }
                    self.fault("E-TYP-08", line);
                    self.apart += usize::from(self.known[k].names.is_none());
                    if !within(self.known[k].names, line) {
                        self.unstated(LINE_OF_A_FINDING);
                    }
                }
                _ => self.unstated(NUMBER_OF_FINDINGS),
            }
        }
    }

    /// Whether an expression in this `fn` is `Unit` only because it is not the last of a body.
    /// What the `fn` is given then differs from that, or the expression from `Unit` (LET-12): no
    /// rule says which of the two is found.
    pub(super) fn holds_a_unit(&self, id: usize) -> bool {
        let inside = id..self.scoped.ends[id];
        self.units.iter().any(|k| inside.contains(k))
    }

    /// A name bound twice has one kind of value, whichever binding a use means; no rule says
    /// which.
    pub(super) fn bound_twice(&mut self) {
        let scoped = self.scoped;
        for used in &scoped.uses {
            let binding = &scoped.bindings[used.binding];
            if let Some(other) = binding.twice {
                let (a, b) = (
                    self.known[binding.expression],
                    self.known[scoped.bindings[other].expression],
                );
                let alike = a.anchor == b.anchor
                    && match (self.now(a.given), self.now(b.given)) {
                        (Given::Typed(Type::Number(_)), Given::Typed(Type::Number(_))) => true,
                        // One that is unknown only in the end may give a finding before that, and
                        // whether a `fn` beside an unknown part is used hangs on the name (TYPE-13).
                        (Given::Typed(Type::Unknown), Given::Typed(Type::Unknown)) => {
                            [binding.expression, scoped.bindings[other].expression]
                                .into_iter()
                                .all(|id| {
                                    matches!(self.known[id].given, Given::Typed(Type::Unknown))
                                        && !scoped.roles[id..scoped.ends[id]]
                                            .iter()
                                            .any(|role| matches!(role, Role::Fn { .. }))
                                })
                        }
                        (Given::Typed(a), Given::Typed(b)) if a == b => true,
                        // Of two functions a call fixes the one it means, and an unknown type hides
                        // the finding that the other one gives.
                        (Given::Typed(a), Given::Typed(b)) => {
                            let mut sure = |t| {
                                t != Type::Unknown
                                    && !self.types.is_open(t)
                                    && !self.types.is_function(t)
                            };
                            sure(a) && sure(b) && self.can_be_one(a, b)
                        }
                        _ => false,
                    };
                if !alike {
                    self.unstated(NAMES);
                }
            }
        }
    }

    /// Which of two bindings a reference means that is ambiguous (LET-04), no rule says.
    pub(super) fn ambiguous_names(&mut self) {
        if !self.faults.is_empty() && self.scoped.uses.iter().any(|used| used.ambiguous) {
            self.unstated(NAMES);
        }
    }

    /// Where one of two clashing types of number is one that the uses of a name fix, no rule says
    /// whether those uses need two types too.
    pub(super) fn clashes_with_names(&mut self) {
        let scoped = self.scoped;
        let (numbers, types) = (&mut self.numbers, &mut self.types);
        // The types of the names whose expressions fix none by themselves.
        let of_uses: HashSet<usize> = scoped
            .uses
            .iter()
            .filter_map(|used| {
                let of = &self.known[scoped.bindings[used.binding].expression];
                match (of.anchor, of.given.any_type().map(|t| types.innermost(t))) {
                    (None, Some(Type::Number(group))) => Some(numbers.root(group)),
                    _ => None,
                }
            })
            .collect();
        let met = self.clashed.iter().any(|&(a, b)| {
            of_uses.contains(&numbers.root(a)) || of_uses.contains(&numbers.root(b))
        });
        if met {
            self.unstated(NUMBER_OF_FINDINGS);
        }
    }

    /// Two uses of a name that need two types are `E-TYP-10` (TYPE-03). The engine gives it where it
    /// is sure what is found: the only finding, of one name, in a program of one line.
    pub(super) fn two_types(&mut self) {
        let scoped = self.scoped;
        if self.torn.is_empty() {
            return;
        }
        let [(a, b)] = self.torn[..] else {
            self.unstated(NUMBER_OF_FINDINGS);
            return;
        };
        let (a, b) = (self.numbers.root(a), self.numbers.root(b));
        // The names of the two types.
        let names = scoped
            .bindings
            .iter()
            .filter(|binding| {
                let of = self.known[binding.expression].given.any_type();
                matches!(of.map(|t| self.types.innermost(t)), Some(Type::Number(g))
                    if [a, b].contains(&self.numbers.root(g)))
            })
            .count();
        // Whether an operator over the call with the conflict has a finding of its own, no rule says.
        // Through a `fn`, or a call of the value of a name, a type reaches names it does not show
        // at, and which of them needs two, no rule says.
        let through = |role: &Role| matches!(role, Role::Fn { .. } | Role::Apply(_));
        let through_fn = scoped.roles.iter().any(through);
        let others = !self.findings.is_empty();
        if others || through_fn || !self.faults.is_empty() || self.passed_over || names != 1 {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        match self.one_line {
            Some(line) => self.fault("E-TYP-10", line),
            None => self.unstated(LINE_OF_A_FINDING),
        }
    }
}
