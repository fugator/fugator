//! `Stored`, `stored` and `Save` (`65-stored`): their types (STORE-14, STORE-15).
//!
//! The model types the bodies of the operators before it knows the types of the `Stored`: what they
//! read or save there has none for it, and it finds nothing where such a value stands wrong. That is
//! a fault of the model ([`FAULT`]), so the engine stops where these types make a difference
//! ([`compare`]).

use std::collections::HashSet;

use super::port::same_instances;
use super::types::Type;
use super::{Checked, Checker, Given, Node, UNSEEN, check_with, within};
use crate::part::FAULT;
use crate::read::Tree;
use crate::scope::{Declared, Role, Scoped};

/// Checks the program again without the types of the `Stored` in the bodies of its operators, if
/// there are any, and notes where that gives something else than this first check.
pub(super) fn compare(tree: &Tree<'_>, scoped: &Scoped, first: &mut Checked) {
    let within = |id: usize| {
        let mut defops = scoped.defops.iter();
        defops.any(|defop| defop.node <= id && id < scoped.ends[defop.node])
    };
    let roles = scoped.roles.iter().enumerate();
    let unread: HashSet<usize> = roles
        .filter(|(_, role)| matches!(role, Role::Content { .. } | Role::Save { .. }))
        .map(|(id, _)| id)
        .filter(|&id| within(id))
        .collect();
    if unread.is_empty() {
        return;
    }
    let without = check_with(tree, scoped, None, &unread);
    if without.unstated != first.unstated || without.findings != first.findings {
        first.unstated.get_or_insert(FAULT);
    } else if without.open != first.open
        || without.hides
        || without.typed.floats != first.typed.floats
        || !same_instances(scoped, &without, first)
    {
        first.open.get_or_insert(FAULT);
    }
}

impl Checker<'_, '_> {
    /// What stands after `:else` has the type of the `Stored` (STORE-14). In which of two lines a
    /// finding on it stands, no rule says.
    pub(super) fn check_stored(&mut self, id: usize, stored: usize) -> Node {
        let stored = &self.scoped.outside.stored.all[stored];
        if let Some(start) = stored.start {
            self.of_the_stored(id, &stored.of, start);
        }
        UNSEEN
    }

    fn of_the_stored(&mut self, id: usize, of: &Declared, value: usize) {
        let (line, given) = (self.line(id), self.known[value]);
        let wanted = self.declared(of);
        let same_line = self.line(value) == line && within(given.names, line);
        self.expected(line, given, wanted, same_line);
    }

    /// `(stored x)` has the type of the `Stored`; none is known of one that is not there.
    pub(super) fn check_content(&mut self, id: usize, stored: Option<usize>) -> Node {
        if self.is_unread(id) {
            return Node {
                given: Given::Spoiled(None),
                ..UNSEEN
            };
        }
        let of = stored.map(|stored| &self.scoped.outside.stored.all[stored].of);
        self.declared(of.unwrap_or(&Declared::Untyped))
    }

    /// `(Save x value)` is a `Unit` (STORE-15), and its value has the type of the `Stored`.
    pub(super) fn check_save(&mut self, id: usize, stored: Option<usize>, value: usize) -> Node {
        let of = stored.map(|stored| &self.scoped.outside.stored.all[stored].of);
        if !self.is_unread(id) {
            self.of_the_stored(id, of.unwrap_or(&Declared::Untyped), value);
        }
        let mut node = Node {
            given: Given::Typed(Type::Unit),
            ..UNSEEN
        };
        node.take(self.known[value]);
        node
    }
}
