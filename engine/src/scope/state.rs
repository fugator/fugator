//! `prev` (`40-state`) and `readback` (`66-gpu`): what they look back at and their start value (PREV-01,
//! PREV-02, PREV-05, GPU-49 to GPU-57).

use std::collections::HashMap;

use super::{Context, RASTER_SIGNATURES, Role, Step, Target, Walk, name_before};
use crate::leaf::{self, Kind};
use crate::library::constant;
use crate::module;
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
    /// `(prev e start)` (PREV-01). With more than these, it is a rewrite (`40-state`).
    pub(super) fn state_form(&mut self, node: usize, children: &[usize], context: Context) {
        let (target, start) = match *children {
            [_, target] => (target, None),
            [_, target, start] => (target, Some(start)),
            // RASTER-70.
            [_, target, start, word, how] if self.leaf(word) == Some(":resize") => {
                self.out.resizes.insert(node, how);
                (target, Some(start))
            }
            [_] => return self.broken(node, "E-FORM-03", &[], context),
            _ => return self.nobody_knows(node, part::REWRITES),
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
        let how = self.out.resizes.get(&node).copied();
        if let Some(how) = how.filter(|&how| self.keyword(how).is_none()) {
            self.steps.push(Step::Enter(how, context));
        }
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

    /// Whether two expressions are the same but for blanks, line breaks and comments.
    fn is_written_alike(&self, one: usize, other: usize) -> bool {
        let nodes = |of: usize| &self.tree.nodes()[of..self.out.ends[of]];
        let (one, other) = (nodes(one), nodes(other));
        one.len() == other.len()
            && one
                .iter()
                .zip(other)
                .all(|(a, b)| match (&a.item, &b.item) {
                    (Item::Leaf(a), Item::Leaf(b)) => a == b,
                    (
                        Item::Seq { bracket, children },
                        Item::Seq {
                            bracket: as_there,
                            children: of_that,
                        },
                    ) => bracket == as_there && children.len() == of_that.len(),
                    _ => false,
                })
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
                self.open(match constant(name) {
                    Some(_) => part::FAULT,
                    None => TIME_VALUES,
                });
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
                self.open(RASTER_SIGNATURES);
                return 1;
            }
        }
        if latest && delay.is_some() {
            self.open(RASTER_SIGNATURES);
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
        let text = self.leaf(node)?;
        let is_whole = leaf::kind(text) == Kind::Number && !text.contains(['.', '-']);
        let is_none = text.bytes().all(|digit| digit == b'0');
        (is_whole && !is_none).then(|| text.parse().unwrap_or(usize::MAX))
    }
}
