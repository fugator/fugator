//! Readers of ports and `count` over events (`61-ports`): their types (PORT-17).
//!
//! What a reader reads has the type of the port, but the model does not know that when it checks a
//! program (box `signatures` of `20-expressions`): it finds nothing where such a value stands wrong,
//! and its number literals stay as they are beside it. So the engine checks such a program twice
//! ([`check`]): once as the model does, and that gives the findings; then with the types of the
//! ports. Where the second one finds more or another type for a number, the model is not
//! determined, and the engine stops. So it does beside a `send` alone where the first check leaves
//! out the type of a call (`hidden.rs`).

use std::collections::{HashMap, HashSet};

use super::source::add_findings;
use super::types::{Number, Type};
use super::{Checked, Checker, Given, Node, UNSEEN, check_with, stored};
use crate::Finding;
use crate::effect::Goal;
use crate::part::FAULT;
use crate::port::{Element, Owner, TYPE_AT_A_PORT};
use crate::read::Tree;
use crate::scope::{COLLECTION_FINDINGS, Declared, MATCH_ENTRY, RECORD_FINDINGS, Role, Scoped};

/// How often the checker looks for the types of the outputs of `main`: one of them can have the type
/// of what `main` reads from another.
const ROUNDS: usize = 4;

/// Checks a program of which the engine lacks no part.
pub(crate) fn check(tree: &Tree<'_>, scoped: &Scoped) -> Checked {
    let mut checked = check_twice(tree, scoped);
    // Without an error it still has no value where nobody knows a part of it (ADR-0010).
    if let Some(unknown) = scoped.unknown
        && !checked.findings.iter().any(Finding::is_error)
    {
        // The model overlooks a name that nothing binds under `:init` in the head of an island.
        let mut roles = scoped.roles.iter().enumerate();
        let overlooked = roles.any(|(id, role)| {
            matches!(role, Role::Unknown) && tree.leaf(id).is_some() && scoped.is_in_a_head(id)
        });
        let open = if overlooked { FAULT } else { unknown };
        checked.open.get_or_insert(open);
    }
    checked
}

/// Checks it as the model does, which does not know what a reader reads, and then with the types of
/// the ports.
fn check_twice(tree: &Tree<'_>, scoped: &Scoped) -> Checked {
    let outside = &scoped.outside;
    let mut first = check_with(tree, scoped, None, &HashSet::new());
    stored::compare(tree, scoped, &mut first);
    add_findings(tree, scoped, &mut first);
    // A box of the model at which a program without an error stops: which findings the model has
    // given by then, no rule says.
    if let Some(boxed) = scoped.boxed {
        if !first.findings.iter().any(Finding::is_error) {
            first.withheld = !first.findings.is_empty();
            first.findings.clear();
            first.open = Some(boxed);
        } else if boxed == MATCH_ENTRY {
            // Beside an error, the rules on the bit of a branch in a start value or a `fn` may
            // speak of a branch of a `match`, too; the model reads only those of an `if`.
            first.unstated.get_or_insert(RECORD_FINDINGS);
        }
    }
    let mut elements: Vec<(Element, bool)> = outside
        .outputs
        .iter()
        .map(|output| (output.element, true))
        .collect();
    let of_main = |checked: &Checked, elements: &mut Vec<(Element, bool)>| {
        let mut changed = false;
        for (element, output) in elements.iter_mut().zip(&outside.outputs) {
            if let Some(value) = output.first.filter(|_| element.0 == Element::Other) {
                let of = checked.sent.get(&value).copied();
                let (of, seen) = of.unwrap_or((Element::Other, false));
                let of = match output.owner {
                    Owner::Main if !of.is_of_a_port() => Element::Other,
                    _ => of,
                };
                changed |= of != Element::Other;
                // The model takes any start value at a Control without a `:default`.
                let seen = match output.owner {
                    Owner::Show => of != Element::Other,
                    _ => element.1 && seen,
                };
                *element = (of, seen);
            }
        }
        changed
    };
    of_main(&first, &mut elements);
    // Beside a message whose type the model does not know it sees only what a literal says by itself.
    for role in &scoped.roles {
        let &Role::Send {
            value,
            goal: Goal::Main(output),
        } = role
        else {
            continue;
        };
        let known = first
            .sent
            .get(&value)
            .is_none_or(|of| of.0 != Element::Other);
        let of = outside.outputs[output].first.expect("an output of main");
        let literal = matches!(scoped.roles[of], Role::Literal);
        elements[output].1 &= known || literal && elements[output].0 != Element::Int;
    }
    let found = first.findings.iter().any(Finding::is_error);
    let stops = first.unstated.is_some() || first.open.is_some() && !found;
    // Beside a finding the types of the ports say only which bodies go over a pool.
    if outside.reads.is_empty() && !first.hides || stops || found && first.untyped.is_empty() {
        first.elements = elements;
        return first;
    }
    let mut second = check_with(tree, scoped, Some(&elements), &HashSet::new());
    for _ in 0..ROUNDS {
        if !of_main(&second, &mut elements) {
            break;
        }
        second = check_with(tree, scoped, Some(&elements), &HashSet::new());
    }
    // The model carries a pool only where it sees the type of its elements.
    let unseen = !first.untyped.is_disjoint(&second.over_pools);
    if found {
        first.unstated = unseen.then_some(TYPE_AT_A_PORT);
        first.elements = elements;
        return first;
    }
    first.open = if second.unstated.is_some()
        || second.findings != first.findings
        || second.typed.floats != first.typed.floats
        || !same_instances(scoped, &first, &second)
        || unseen
        || outside
            .reads
            .iter()
            .any(|read| read.differs(outside, &elements))
    {
        Some(TYPE_AT_A_PORT)
    } else {
        second.open
    };
    first.elements = elements;
    first.seen = Some(std::mem::replace(&mut first.held, second.held));
    // Of a type that no interface needs, it does not matter whether the model sees it.
    first.typed = second.typed;
    first.variables = second.variables;
    first.held_on_the_gpu = second.held_on_the_gpu;
    first
}

/// Whether the model sees which instances the calls take, without the types of the ports.
pub(super) fn same_instances(scoped: &Scoped, first: &Checked, second: &Checked) -> bool {
    let needs = |id: usize, number: usize| match scoped.roles[id] {
        Role::Call { defop, .. } | Role::Bare { defop, .. } => {
            let variable = scoped.defops[defop].variables.start + number;
            !scoped.variables[variable].needs.is_empty()
        }
        _ => true,
    };
    second.typed.fixed.iter().all(|(id, types)| {
        let seen = first.typed.fixed.get(id);
        let mut types = types.iter().enumerate();
        types.all(|(k, of)| !needs(*id, k) || seen.is_some_and(|seen| seen[k] == *of))
    })
}

impl Checker<'_, '_> {
    /// What a reader is: with the types of the ports it has that of its port, or events of it
    /// (PORT-17), and without them none that is known.
    pub(super) fn check_read(&mut self, id: usize, read: usize) -> Node {
        let read = &self.scoped.outside.reads[read];
        let element = self.ports.zip(read.output).map(|(of, k)| of[k].0);
        let mut node = Node {
            given: Given::Spoiled(None),
            ..UNSEEN
        };
        match element {
            Some(of) if read.events => node.given = Given::Typed(Type::Events(of)),
            Some(of) => {
                if let Some(declared) = of.declared() {
                    node = self.declared(&declared);
                }
            }
            None => {}
        }
        if read.input.is_some() {
            // As a parameter it is the expression of the name that this leaf binds.
            let line = self.line(id);
            node.bare = true;
            node.outer = id;
            node.names = Some((line, line));
        } else if let Some(init) = read.init {
            let of = self.known[init];
            node.names = of.names;
            node.outer = of.outer;
            node.flawed = of.flawed;
        }
        node
    }

    /// `(count e)` over events is how many there are (LIB-31); over anything else it is of the
    /// part that brings the collections.
    pub(super) fn check_count(&mut self, of: usize) -> Node {
        let of = self.known[of];
        match self.now(of.given) {
            Given::Typed(Type::Events(_)) => {}
            Given::Spoiled(None) if self.ports.is_none() => {}
            _ => self.unstated(COLLECTION_FINDINGS),
        }
        let mut node = self.declared(&Declared::Int);
        node.take(of);
        node
    }

    /// For what each `send` sends, and for what gives a Control its type, that type, as a port has
    /// one, and whether the model sees it.
    pub(super) fn elements_sent(&mut self) -> HashMap<usize, (Element, bool)> {
        let mut beside = HashSet::new();
        for t in std::mem::take(&mut self.beside) {
            if let Type::Number(group) = self.types.now(t) {
                beside.insert(self.numbers.root(group));
            }
        }
        let scoped = self.scoped;
        let sends = scoped.roles.iter().filter_map(|role| match role {
            Role::Send { value, .. } => Some(*value),
            _ => None,
        });
        let outputs = scoped.outside.outputs.iter();
        sends
            .chain(outputs.filter_map(|output| output.first))
            .map(|value| (value, self.element_sent(value, &beside)))
            .collect()
    }

    /// The type of a message. Of a number written without a point the model does not see it where
    /// that meets a type it does not know (NUM-08): the groups `beside`. It does see what a
    /// definition or `count` names, whatever a call gets.
    fn element_sent(&mut self, value: usize, beside: &HashSet<usize>) -> (Element, bool) {
        let of = self.known[value];
        let given = match (self.now(of.given), &self.scoped.roles[value]) {
            (Given::Spoiled(Some(named)), Role::Call { .. }) => Given::Typed(named),
            (given, _) => given,
        };
        let element = match given {
            Given::Typed(Type::Number(group)) => {
                let float = self.numbers.kind(group) == Some(Number::Float);
                let said = float && of.pointed || of.anchor.is_some();
                let seen = said || !beside.contains(&self.numbers.root(group));
                return (if float { Element::Float } else { Element::Int }, seen);
            }
            Given::Typed(Type::Bool) => Element::Bool,
            Given::Typed(Type::String) => Element::String,
            Given::Typed(Type::Unit) => Element::Unit,
            Given::Typed(Type::Keyword) => Element::Keyword,
            Given::Typed(Type::ShowTime) => Element::ShowTime,
            Given::Typed(Type::Duration) => Element::Duration,
            Given::Typed(Type::Id) => Element::Id,
            Given::Typed(Type::Defined(of)) => Element::Defined(of),
            _ => Element::Other,
        };
        (element, element != Element::Other)
    }

    /// What stands under `:init` in the head of an island the model does not type: it gives no
    /// finding of a type in it, and what it computes there is not determined. Takes the findings
    /// after the first `before` away again.
    pub(super) fn in_a_head(&mut self, id: usize, before: usize) {
        if self.scoped.is_in_a_head(id) && self.faults.len() > before {
            self.faults.truncate(before);
            self.open.get_or_insert(TYPE_AT_A_PORT);
        }
    }

    /// The same for the findings that come only after the walk, of which the line is known: the
    /// engine stops where one stands in the line of such an expression.
    pub(super) fn late_in_a_head(&mut self, before: usize) {
        if self.faults.len() == before {
            return;
        }
        let mut nodes = 0..self.tree.nodes().len();
        let is_late = |line: u32| self.faults[before..].iter().any(|f| f.line == line);
        if nodes.any(|id| self.scoped.is_in_a_head(id) && is_late(self.line(id))) {
            self.unstated(TYPE_AT_A_PORT);
        }
    }
}
