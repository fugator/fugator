//! `readback` (`66-gpu`): its start value alone gives it its type, as that of a `prev` does (GPU-58,
//! PREV-07). What it reads is a value of no dimension on the GPU, and comes back as a value
//! (GPU-51); of anything else, no rule says what comes, and the engine stops where it computes one.

use std::collections::HashSet;

use super::types::{Number, Type};
use super::{Checker, Given, Node};
use crate::scope::{Dimensions, RASTER_TYPES, Role, Scoped, Target};

impl Checker<'_, '_> {
    /// A `readback`. What is open in the type of its start value, nothing else fixes: the value of the
    /// GPU could, and the model does not know the type of that.
    pub(super) fn check_readback(&mut self, target: Target, start: Option<usize>) -> Node {
        let node = self.node_of_a_target(target);
        let Some(start) = start else {
            return node;
        };
        let node = self.node_of_a_start(node, start);
        if let Some(of) = node.given.any_type() {
            self.types.give_up(of);
        }
        node
    }

    /// What is open in the type of what a `readback` reads, nothing else fixes either.
    pub(super) fn read_back(&mut self) {
        let scoped = self.scoped;
        for role in &scoped.roles {
            if let Role::Prev {
                target,
                delay: Some(_),
                ..
            } = *role
                && let Some(of) = self.known[read_by(scoped, target)].given.any_type()
            {
                self.types.give_up(of);
            }
        }
    }

    /// Every `readback` that reads a value of no dimension on the GPU whose type is that of its start
    /// value.
    pub(super) fn readbacks_of_values(&mut self) -> HashSet<usize> {
        let scoped = self.scoped;
        let mut found = HashSet::new();
        for (id, role) in scoped.roles.iter().enumerate() {
            let Role::Prev {
                target,
                start: Some(start),
                delay: Some(_),
            } = *role
            else {
                continue;
            };
            let read = self.now(self.known[read_by(scoped, target)].given);
            let given = self.now(self.known[start].given);
            // The model asks for the type of the start value before that of an element of a `for-each`
            // in it is fixed, and takes it for an `Int` (against PREV-07 and GPU-58).
            if let Given::Typed(Type::Number(of)) = given
                && self.numbers.kind(of) == Some(Number::Float)
                && self.has_a_for_each(start)
            {
                self.unstated(RASTER_TYPES);
            }
            let (Given::Typed(read), Given::Typed(start)) = (read, given) else {
                continue;
            };
            let Some((Dimensions::Zero, texel)) = self.types.as_raster(read) else {
                continue;
            };
            if self.is_one_type(texel, start) {
                found.insert(id);
            }
        }
        found
    }

    fn has_a_for_each(&self, node: usize) -> bool {
        self.scoped.roles[node..self.scoped.ends[node]]
            .iter()
            .any(|role| matches!(role, Role::ForEach { .. }))
    }

    /// Whether these are two numbers of one type, or two `Bool`.
    fn is_one_type(&mut self, a: Type, b: Type) -> bool {
        match (self.types.now(a), self.types.now(b)) {
            // A number that nothing has fixed is an `Int` (NUM-08).
            (Type::Number(a), Type::Number(b)) => {
                let mut is_float = |group| self.numbers.kind(group) == Some(Number::Float);
                is_float(a) == is_float(b)
            }
            (Type::Bool, Type::Bool) => true,
            _ => false,
        }
    }
}

/// The expression whose value a `readback` reads.
fn read_by(scoped: &Scoped, target: Target) -> usize {
    match target {
        Target::Name(used) => scoped.bindings[scoped.uses[used].binding].expression,
        Target::Expression(k) | Target::Given(k) => k,
    }
}
