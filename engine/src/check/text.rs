//! What the functions over text and `format` take and give (`82-text`).

use super::types::{ANY, BOOL, FLOAT, INT, KEYWORD, Name, STRING, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::scope::Parts;
use crate::text::{self, Part, Place, Text};

impl Checker<'_, '_> {
    pub(super) fn text(&mut self, id: usize, of: Text) -> Type {
        let nodes = self.args(id);
        let gives = self.declared(&of.declared());
        if !of.takes(nodes.len()) {
            self.miscalled(id, nodes);
        } else if of == Text::Str {
            for &node in nodes {
                self.needs_a_text(node);
            }
        } else {
            for (k, &node) in nodes.iter().enumerate() {
                let want = match (of, k) {
                    (Text::Join, 0) => self.types.list(STRING),
                    _ => STRING,
                };
                self.expect(want, self.typ(node), node, MISFIT);
            }
        }
        // What the name means for a value of a type that nobody knows, nobody knows either.
        let is_any = |&node: &usize| self.types.is_any(self.typ(node));
        match of != Text::Str && nodes.iter().any(is_any) {
            true => ANY,
            false => gives,
        }
    }

    /// `(format pattern a …)`: as many arguments as the pattern has places (TEXT-15), a `Float` at `{:.n}`
    /// (TEXT-16) and an `Int` at `{:0n}` (TEXT-37).
    pub(super) fn format(&mut self, id: usize, parts: &[Part]) -> Type {
        let nodes = self.args(id);
        let args = nodes.get(1..).unwrap_or_default();
        let places: Vec<Place> = text::places(parts).collect();
        if nodes.is_empty() || args.len() != places.len() {
            self.miscalled(id, nodes);
            return STRING;
        }
        for (&node, place) in args.iter().zip(places) {
            let want = match place {
                Place::Text => {
                    self.needs_a_text(node);
                    continue;
                }
                Place::Rounded(_) => FLOAT,
                Place::Filled(_) => INT,
            };
            self.expect(want, self.typ(node), node, MISFIT);
        }
        STRING
    }

    fn needs_a_text(&mut self, node: usize) {
        self.soon(Later::Shown {
            of: self.typ(node),
            node,
        });
    }

    /// An argument of `str` or `format` has a type with a text (TEXT-07).
    pub(super) fn has_a_text(&mut self, of: Type, node: usize) {
        let has_one = match self.types.name(of) {
            Some(Name::Defined(number)) => match &self.scoped.types[number].parts {
                Parts::Enum(cases) => cases.iter().all(Vec::is_empty),
                Parts::Record(_) => false,
            },
            _ => {
                self.types.is_number(of)
                    || matches!(
                        self.types.now(of),
                        STRING | INT | FLOAT | BOOL | KEYWORD | ANY
                    )
            }
        };
        if !has_one {
            let (line, _) = self.blamed(node, MISFIT);
            self.report(MISFIT, line);
            self.give_up(&[of]);
        }
    }
}
