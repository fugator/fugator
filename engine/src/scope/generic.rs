//! What the library gives for values of any type (`73-library`, `85-data`): the cases of `Option`, `or-else`, the
//! functions over lists, those of a curve, and pairs and maps.

use super::{Context, Given, Role, Walk};
use crate::leaf::{self, Kind};
use crate::library::Generic;
use crate::part;
use crate::read::{Bracket, Item};
use crate::reading::Edge;

impl Walk<'_, '_> {
    /// A call of one of these names. The parts of a case stand by position like those of every case, so the checker
    /// says where they do not fit (ENUM-05).
    pub(super) fn generic(&mut self, node: usize, of: Generic, given: &[usize], context: Context) {
        if let Generic::At(_) = of {
            return self.element_at(node, given, context);
        }
        if of.case().is_none() && given.len() != of.takes() {
            return self.called_wrong(node, given, Given::Generic(of), false, context);
        }
        self.out.roles[node] = Role::Generic {
            of,
            args: given.to_vec(),
        };
        self.children(node, given, context);
    }

    /// `(at xs i)`, and with `:edge` and one of the two rules that it has (DATA-26 to DATA-29).
    fn element_at(&mut self, node: usize, given: &[usize], context: Context) {
        let parts = self.tree.options_apart(given);
        if parts.is_none() && given.iter().any(|&k| self.may_have_a_finding(k)) {
            // The model of `engine/spec-commit` looks at nothing in such a call, that of `main` does (FIND-16).
            self.unstated_at(node, part::FAULT);
        }
        let (mut args, options) = parts.unwrap_or_default();
        let rule = match options[..] {
            _ if args.len() != 2 => None,
            [] => Some(None),
            [(word, rule)] => (self.leaf(word) == Some(":edge")).then_some(Some(rule)),
            _ => None,
        };
        let Some(rule) = rule else {
            // Of a call with other arguments nobody knows what it gives.
            return self.called_wrong(node, given, Given::Hole, false, context);
        };
        let edge = rule.and_then(|rule| Edge::of(self.leaf(rule)?));
        let edge = edge.filter(|edge| matches!(edge, Edge::Clamp | Edge::Wrap));
        if edge.is_none() {
            args.extend(rule);
        }
        self.out.roles[node] = Role::Generic {
            of: Generic::At(edge),
            args: args.clone(),
        };
        self.children(node, &args, context);
    }

    /// Whether more stands there than literals and lists of them. A leaf as `1a` is an error (READ-21).
    fn may_have_a_finding(&self, node: usize) -> bool {
        let is_more = |k: usize| match &self.tree.nodes()[k].item {
            Item::Leaf(text) => {
                matches!(
                    leaf::kind(text),
                    Kind::Name | Kind::FieldPath | Kind::NoNumber
                )
            }
            Item::Seq { bracket, .. } => *bracket != Bracket::Square,
        };
        (node..self.out.ends[node]).any(is_more)
    }
}
