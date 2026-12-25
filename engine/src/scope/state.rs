//! `prev` (`40-state`) and `readback` (`66-gpu`): what they look back at and their start value (PREV-01,
//! PREV-02, PREV-05, GPU-49 to GPU-57); and the edges written by hand with one (STATE-17, STATE-18).

use std::collections::HashMap;

use super::effect::top_of;
use super::{Context, RASTER_SIGNATURES, Role, Step, Target, Walk, name_before, rates};
use crate::leaf::{self, Kind};
use crate::library::{Head, constant};
use crate::module;
use crate::op::Op;
use crate::part;
use crate::read::Item;

/// The box of the model at a `prev` over a name that the language gives a value: where its cell is, the
/// model does not know (`60-islands`).
const TIME_VALUES: &str = "time-values";

/// A name of the program that a `prev` can look back at.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Named<'a> {
    Binding(usize),
    Definition(&'a str),
}

impl<'t, 'a> Walk<'t, 'a> {
    /// `(prev e start)` (PREV-01), also with a `:resize` (RASTER-70) or a `:reset` (PREV-15) behind it.
    pub(super) fn state_form(&mut self, node: usize, children: &[usize], context: Context) {
        let (target, start) = match *children {
            [] | [_] => return self.broken(node, "E-FORM-03", &[], context),
            [_, target] => (target, None),
            [_, target, start] => (target, Some(start)),
            [_, target, start, word, how] if self.leaf(word) == Some(":resize") => {
                self.out.resizes.insert(node, how);
                (target, Some(start))
            }
            _ if self.tree.is_a_rewrite(node) => return self.rewrite(node, children, context),
            // PREV-16: it is like a hole, but what stands in it is read.
            [_, target, start, ..] => {
                self.found("E-FORM-03", self.line(node));
                self.out.miswritten.insert(node);
                (target, Some(start))
            }
        };
        if start.is_none() {
            // It is like a hole, but what it looks back at is read (FIND-12).
            self.found("E-ZUSTAND-02", self.line(node));
        }
        let looked = self.looks_back_at(target, context);
        if matches!(looked, Target::Expression(_)) {
            self.found("W-ZUSTAND-03", self.line(node));
        }
        if let Target::Unsaid(leaf) = looked
            && self.leaf(leaf).and_then(name_before).is_some()
        {
            self.out.unbound.insert(node);
        }
        self.out.roles[node] = Role::Prev {
            target: looked,
            start,
            delay: None,
        };
        self.site(node, context);
        self.steps.push(Step::Leave(node));
        self.start_value(start, context);
        self.enter_target(looked, context);
        if self.out.miswritten.contains(&node) {
            let behind = children[3..].iter().rev();
            self.steps
                .extend(behind.map(|&part| Step::Enter(part, context)));
        }
        let how = self.out.resizes.get(&node).copied();
        if let Some(how) = how.filter(|&how| self.keyword(how).is_none()) {
            self.steps.push(Step::Enter(how, context));
        }
    }

    /// `(hold-when c k :init start)` (REWRITE-03); written otherwise its parts are read for themselves (REWRITE-04).
    pub(super) fn hold_form(&mut self, node: usize, children: &[usize], context: Context) {
        match self.tree.is_a_rewrite(node) {
            true => self.rewrite(node, children, context),
            false => self.broken(node, "E-FORM-03", &children[1..], context),
        }
    }

    /// Notes a form that stands for another tree, which takes its place before the walk begins anew. What stands in
    /// it can hold another one.
    fn rewrite(&mut self, node: usize, children: &[usize], context: Context) {
        self.out.rewrites.insert(node);
        self.children(node, &children[1..], context);
    }

    /// Notes those that stand where no expression does: each stands for its tree wherever the checker looks and no
    /// binding has the name of its head.
    pub(super) fn rewrites_beside_expressions(&mut self) {
        let nodes = 0..self.tree.size();
        let beside: Vec<usize> = nodes
            .filter(|&node| self.tree.is_a_rewrite(node) && !self.out.rewrites.contains(&node))
            .collect();
        if beside.is_empty() {
            return;
        }
        let hidden = self.hidden(false);
        let is_read = |node: usize| {
            !hidden[node] && !self.has_an_option_nobody_knows(top_of(self.tree, node))
        };
        let (in_patterns, others): (Vec<usize>, Vec<usize>) = beside
            .iter()
            .copied()
            .filter(|&node| is_read(node))
            .partition(|&node| self.is_in_a_pattern(node));
        // An expression has a role: such a one means what a binding or a definition has.
        let others = others.into_iter();
        let others = others.filter(|&node| matches!(self.out.roles[node], Role::Other));
        let others: Vec<usize> = others.collect();
        let is_a_hold = |node: usize| self.tree.head(node) == Some("hold-when");
        let is_a_case = |node: usize| {
            (self.tree.parent(node)).is_some_and(|of| self.tree.head(of) == Some("defenum"))
        };
        let is_a_call = |node: usize| !matches!(self.out.roles[node], Role::Other | Role::Apply(_));
        self.out.is_a_rewrite_called = (others.iter())
            .any(|&node| is_a_hold(node) && is_a_case(node))
            && (beside.iter()).any(|&node| is_a_hold(node) && is_a_call(node));
        self.out
            .rewrites
            .extend(in_patterns.into_iter().chain(others));
    }

    pub(super) fn is_in_a_pattern(&self, node: usize) -> bool {
        let mut around = std::iter::successors(Some(node), |&node| self.tree.parent(node));
        around.any(|node| {
            let form = self
                .tree
                .parent(node)
                .filter(|&form| self.tree.is_a_branch(form));
            form.is_some_and(|form| self.tree.children(form).first() == Some(&node))
        })
    }

    /// `(readback g start)` and what it says of its delay after that (GPU-49, GPU-50). To what it
    /// reads it looks back like a `prev`; for the rules on state it is one over an expression without a
    /// name (GPU-54, GPU-58).
    pub(super) fn readback_form(&mut self, node: usize, children: &[usize], context: Context) {
        let Some((&target, rest)) = children[1..].split_first() else {
            return self.broken(node, "E-FORM-03", &[], context);
        };
        let is_a_word = |&k: &usize| self.keyword(k).is_some();
        let (start, options) = match rest {
            [start, options @ ..] if !is_a_word(start) => (Some(*start), options),
            _ => (None, rest),
        };
        let values = options.iter().copied().filter(|k| !is_a_word(k));
        let values: Vec<usize> = values.collect();
        let delay = self.delay_of(node, options);
        let looked = self.looks_back_at(target, context);
        self.out.roles[node] = Role::Prev {
            target: looked,
            start,
            delay: Some(delay),
        };
        self.site(node, context);
        self.steps.push(Step::Leave(node));
        for &value in values.iter().rev() {
            self.steps.push(Step::Enter(value, context));
        }
        self.start_value(start, context);
        self.enter_target(looked, context);
    }

    /// No state of its own arises in a start value (PREV-06), also in that of a reader (PORT-31).
    pub(super) fn start_value(&mut self, start: Option<usize>, context: Context) {
        if let Some(start) = start {
            self.steps.push(Step::Started);
            self.steps.push(Step::Enter(start, context));
            self.steps.push(Step::Start(start));
        }
    }

    /// W-HINWEIS-02 at each `prev` whose start value is written in another way than that of the first one that
    /// looks back at the same name (PREV-04, PREV-14), which may be that of a definition.
    pub(super) fn start_values(&mut self) {
        let mut first: HashMap<Named<'a>, usize> = HashMap::new();
        for node in 0..self.out.roles.len() {
            let Role::Prev {
                target,
                start: Some(start),
                delay: None,
            } = self.out.roles[node]
            else {
                continue;
            };
            let Some(named) = self.named(target) else {
                continue;
            };
            let earlier = *first.entry(named).or_insert(start);
            if !self.is_written_alike(earlier, start) {
                self.found("W-HINWEIS-02", self.line(node));
            }
        }
    }

    /// W-HINWEIS-21 at each `and` over an edge that is written by hand (STATE-17), and at each `(not (= a b))` over
    /// a change (STATE-18).
    pub(super) fn edges_by_hand(&mut self) {
        // Where a type or a pattern stands, or in a form that is like a hole, no edge is computed, but the model
        // reports it there, too.
        let mut others = rates::misread(self.tree, &self.out, |head| matches!(head, "and" | "not"));
        others.retain(|&node| {
            rates::is_looked_at_by_the_model(self.tree, &self.out, node)
                && match self.tree.head(node) {
                    Some("not") => self.is_a_change_by_hand(node),
                    _ => self.is_an_edge_by_hand(node, |arg| self.tree.head(arg) == Some("not")),
                }
        });
        if let Some(&node) = others.first() {
            self.unstated_at(node, part::FAULT);
        }
        for node in 0..self.out.roles.len() {
            let is_one = match self.out.roles[node] {
                Role::Operator(Op::Not) => self.is_a_change_by_hand(node),
                Role::Operator(Op::Library(Head::And)) => self.is_an_edge_by_hand(node, |arg| {
                    matches!(self.out.roles[arg], Role::Operator(Op::Not))
                }),
                _ => false,
            };
            if !is_one {
                continue;
            }
            // DEFOP-31: a chain is the call that it writes, which the model does not see here.
            let mut inside = node + 1..self.out.ends[node];
            match inside.any(|k| self.tree.is_a_chain(k)) {
                true => self.unstated_at(node, part::FAULT),
                false => self.found("W-HINWEIS-21", self.line(node)),
            }
        }
    }

    /// Whether this is a `(not (= a b))` over a change (STATE-18).
    fn is_a_change_by_hand(&self, node: usize) -> bool {
        let &[_, compared] = self.tree.children(node) else {
            return false;
        };
        let parts = self.tree.children(compared);
        // A program that defines `=` has an error (E-NAME-04).
        self.tree.head(compared) == Some("=")
            && matches!(*parts, [_, one, other] if self.is_an_edge(one, other))
    }

    /// Whether this is an `and` over an edge, of which one part is a `not` (STATE-17).
    fn is_an_edge_by_hand(&self, node: usize, is_a_not: impl Fn(usize) -> bool) -> bool {
        let args = &self.tree.children(node)[1..];
        let negations = args.iter().filter(|&&arg| is_a_not(arg));
        let mut negated = negations.filter_map(|&arg| match *self.tree.children(arg) {
            [_, of] => Some(of),
            _ => None,
        });
        negated.any(|of| args.iter().any(|&arg| self.is_an_edge(arg, of)))
    }

    /// Whether one of the two becomes the other where names `x` become `(prev x s)`.
    fn is_an_edge(&self, one: usize, other: usize) -> bool {
        self.looks_back(one, other) || self.looks_back(other, one)
    }

    /// Whether the second is the first but for names `x` for which it has `(prev x s)`, at least one, each with an
    /// `s` that is not `x`.
    fn looks_back(&self, one: usize, other: usize) -> bool {
        let (mut now, mut then) = (one, other);
        let mut is_back = false;
        while now < self.out.ends[one] {
            if let Some(name) = self.leaf(now)
                && leaf::kind(name) == Kind::Name
                && self.leaf(then) != Some(name)
            {
                let &[_, target, start] = self.tree.children(then) else {
                    return false;
                };
                let is_of_it = self.tree.head(then) == Some("prev")
                    && self.leaf(target) == Some(name)
                    && self.leaf(start) != Some(name);
                if !is_of_it {
                    return false;
                }
                is_back = true;
                then = self.out.ends[then];
            } else if self.is_alike_there(now, then) {
                then += 1;
            } else {
                return false;
            }
            now += 1;
        }
        is_back
    }

    /// The name that a `prev` looks back at, where the program binds or defines it.
    fn named(&self, target: Target) -> Option<Named<'a>> {
        match target {
            Target::Name(used) => Some(Named::Binding(self.out.uses[used].binding)),
            Target::Unsaid(leaf) => {
                let name = self.leaf(leaf).and_then(name_before)?;
                let is_defined = self.definitions.meanings.contains_key(name);
                is_defined.then_some(Named::Definition(name))
            }
            Target::Expression(_) => None,
        }
    }

    /// Whether two expressions are the same but for blanks, line breaks and comments. A chain is written in another way
    /// than the calls that it stands for.
    fn is_written_alike(&self, one: usize, other: usize) -> bool {
        let nodes = |of: usize| of..self.out.ends[of];
        let (one, other) = (nodes(one), nodes(other));
        one.len() == other.len() && one.zip(other).all(|(a, b)| self.is_alike_there(a, b))
    }

    /// Whether two nodes are the same leaf, or the same bracket around as many parts, in a chain or not.
    fn is_alike_there(&self, one: usize, other: usize) -> bool {
        let nodes = self.tree.nodes();
        let in_a_chain = |node: usize| (nodes[node].chain().is_some(), self.tree.is_a_chain(node));
        if in_a_chain(one) != in_a_chain(other) {
            return false;
        }
        match (&nodes[one].item, &nodes[other].item) {
            (Item::Leaf(a), Item::Leaf(b)) => a == b,
            (
                Item::Seq { bracket, children },
                Item::Seq {
                    bracket: as_there,
                    children: of_that,
                },
            ) => bracket == as_there && children.len() == of_that.len(),
            _ => false,
        }
    }

    fn enter_target(&mut self, looked: Target, context: Context) {
        if let Target::Expression(target) | Target::Unsaid(target) = looked {
            self.steps.push(Step::Enter(target, context));
        }
    }

    /// What a `prev` or a `readback` looks back at: a name, as a bare one or as that of a field path, also a
    /// later one (LET-03); or an expression without a name (PREV-02).
    fn looks_back_at(&mut self, target: usize, context: Context) -> Target {
        let Some(text) = self.leaf(target) else {
            return Target::Expression(target);
        };
        let name = match leaf::kind(text) {
            Kind::Name | Kind::FieldPath => name_before(text),
            Kind::Blank => None,
            _ => return Target::Expression(target),
        };
        let Some(name) = name else {
            return Target::Unsaid(target);
        };
        let Some(used) = self.resolve(target, name, context, true) else {
            if !self.definitions.meanings.contains_key(name) && !module::is_prefixed(name) {
                // Nothing binds `pi` or `tau`, so no rule says which form holds the cell (PREV-06). In a
                // `for-each` the checker of the model takes it for no state of an element, and its run does.
                let reason = match constant(name) {
                    Some(_) => part::FAULT,
                    None => TIME_VALUES,
                };
                self.open_at(target, reason);
            }
            return Target::Unsaid(target);
        };
        self.out.roles[target] = Role::Name(used);
        self.out.bindings[self.out.uses[used].binding].looked = true;
        Target::Name(used)
    }

    /// How many ticks a `readback` looks back: `k` with `:delay k`, else 1 (GPU-55, GPU-57); 0 where
    /// `k` is no `Int` of at least 1 in the text (GPU-56). With other options, or with both, the model
    /// stops where the program has no error.
    fn delay_of(&mut self, node: usize, options: &[usize]) -> usize {
        let mut delay = None;
        let (mut latest, mut scale) = (false, None);
        let mut rest = options.iter();
        while let Some(&word) = rest.next() {
            let fits = match self.leaf(word) {
                Some(":latest") => !std::mem::replace(&mut latest, true),
                Some(":delay") => rest
                    .next()
                    .is_some_and(|&value| delay.replace(value).is_none()),
                Some(":scale") => rest
                    .next()
                    .is_some_and(|&value| scale.replace(value).is_none()),
                _ => false,
            };
            if !fits {
                self.open_at(node, RASTER_SIGNATURES);
                return 1;
            }
        }
        if latest && delay.is_some() {
            self.open_at(node, RASTER_SIGNATURES);
            return 1;
        }
        if let Some(scale) = scale {
            self.out.scales.insert(node, scale);
        }
        delay.map_or(1, |value| self.counted(value).unwrap_or(0))
    }

    /// An `Int` of at least 1 in the text: what a `pulse-every` and the `:delay` of a `readback` count to
    /// (EVERY-21, GPU-56). More than a program can have ticks is as much as that.
    pub(super) fn counted(&self, node: usize) -> Option<usize> {
        self.whole(node).filter(|&n| n > 0)
    }

    /// The same, where 0 is one too.
    pub(super) fn whole(&self, node: usize) -> Option<usize> {
        let text = self.leaf(node)?;
        let is_whole = leaf::kind(text) == Kind::Number && !text.contains(['.', '-']);
        is_whole.then(|| text.parse().unwrap_or(usize::MAX))
    }
}
