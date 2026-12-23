//! Leaves that are values, and which number literals are a `Float` (NUM-08 to NUM-12, READ-20).

use super::types::{Number, Type};
use super::{Checker, Given, Node, UNSEEN};
use crate::Finding;
use crate::effect::SIGNATURES;
use crate::leaf::{self, Kind};
use crate::part::FAULT;
use crate::read::Item;
use crate::scope::RASTER_TYPES;

/// The reason to stop where a number is not finite (box `non-finite` of `20-expressions`).
pub(crate) const NON_FINITE: &str = "non-finite";

/// The reason to stop at a `Float` literal without a point that rounds to infinity. NUM-10 makes
/// the program undetermined there; the model gives values, as its check looks only at literals
/// with a point (#363).
const LITERAL_BEYOND: &str = "literal beyond Float";

/// The reason to stop at a literal of type `Int` outside its range: it is an error (NUM-12), and
/// the question NR-92 asks with which code.
const INT_RANGE: &str = "NR-92";

impl Checker<'_, '_> {
    /// A leaf that is no name.
    pub(super) fn check_literal(&mut self, id: usize) -> Node {
        let Item::Leaf(text) = self.tree.nodes()[id].item else {
            unreachable!("a literal is a leaf")
        };
        let (given, anchor) = self.literal(text, self.line(id));
        let pointed = anchor == Some(Number::Float);
        if let Given::Typed(Type::Number(group)) = given {
            if pointed {
                self.floats[id] = true;
            } else {
                self.pointless.push((id, text, group));
            }
        }
        Node {
            given,
            anchor,
            pointed,
            ..UNSEEN
        }
    }

    /// What a leaf is by its text, and the type of number that the text gives it.
    fn literal(&mut self, text: &str, line: u32) -> (Given, Option<Number>) {
        match leaf::kind(text) {
            Kind::Number if text.contains('.') => {
                // binary32, rounded to nearest, ties to even (NUM-10).
                if !text.parse::<f32>().is_ok_and(f32::is_finite) {
                    self.open = Some(NON_FINITE);
                }
                let group = self.numbers.group(Some(Number::Float));
                (Given::Typed(Type::Number(group)), Some(Number::Float))
            }
            Kind::Number => (Given::Typed(Type::Number(self.numbers.group(None))), None),
            Kind::NoNumber => {
                // READ-20.
                self.findings.push(Finding {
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

    /// The literals without a point whose type the program makes a `Float` (NUM-08), and those of
    /// type `Int` outside its range.
    pub(super) fn pointless_literals(&mut self, wrong: bool) {
        for (id, text, group) in std::mem::take(&mut self.pointless) {
            if self.numbers.kind(group) == Some(Number::Float) {
                self.floats[id] = true;
                // That it is a `Float` may rest on a type of rasters.
                if self.numbers.is_lent(group) {
                    self.open.get_or_insert(RASTER_TYPES);
                }
                if !wrong && self.scoped.is_in_a_head(id) {
                    self.open.get_or_insert(SIGNATURES);
                }
                // Beyond the finite numbers it is as a literal with a point (NUM-10).
                if !text.parse::<f32>().is_ok_and(f32::is_finite) {
                    self.open.get_or_insert(LITERAL_BEYOND);
                }
            } else if !wrong && text.parse::<i32>().is_err() {
                // In the head of an island the model does not look at the range of a literal, and
                // the start value it stands for is no `Int`.
                self.open = Some(if self.scoped.is_in_a_head(id) {
                    FAULT
                } else if self.given_up[id] {
                    RASTER_TYPES
                } else {
                    INT_RANGE
                });
            }
        }
    }
}
