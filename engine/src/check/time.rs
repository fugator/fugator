//! Times (`74-time`), ids and random numbers (`75-identity`): the types of `now`, `tick-dt` and
//! `tick-rate`, and what `random`, `new-id`, `id-of`, `event-id`, `hash` and `hash-float` take (RAND-05)
//! and give.

use super::types::{ANY, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::identity::Maker;
use crate::part::LIBRARY;
use crate::scope::Parts;
use crate::time::Moment;

/// The box of the model at `event-id`: what an event is, it does not know.
const EVENT_IDS: &str = "event-ids";

impl Checker<'_, '_> {
    /// One of the names the language gives a value, or a field path on it: no time holds a field.
    pub(super) fn moment(&mut self, id: usize, moment: Moment) -> Type {
        let of = self.declared(&moment.declared());
        match self.tree.leaf(id) {
            Some(_) => self.fields(id, of),
            None => of,
        }
    }

    /// A call of one of the functions that make ids and random numbers. Its type rests on no argument.
    pub(super) fn make(&mut self, id: usize, maker: Maker) -> Type {
        let nodes = self.args(id);
        let gives = self.declared(&maker.declared());
        let whole = self.given(nodes);
        // Numbers it makes for each texel (LIB-59), ids it does not.
        let is_lifted = matches!(maker, Maker::Random | Maker::Hash | Maker::HashFloat);
        let args = match is_lifted {
            true => self.seen_as_texels(&whole),
            false => whole.clone(),
        };
        let on_a_hole = self.has_a_hole(&args);
        if maker == Maker::EventId && nodes.len() == 1 {
            self.leave_open_at(id, EVENT_IDS);
        }
        if !maker.takes(nodes.len()) {
            self.miscalled(id, nodes);
        } else if !on_a_hole {
            for (of, node) in args {
                self.soon(match is_lifted {
                    true => Later::Mixed { of, node },
                    false => Later::PartOfAnId { of },
                });
            }
        }
        match is_lifted {
            true => self.of_the_library_per_texel(gives, &whole, id),
            false if on_a_hole => ANY,
            false => gives,
        }
    }

    /// Whether `hash` mixes values of this type (RAND-05).
    fn is_mixed(&self, of: Type) -> bool {
        match self.types.name(of) {
            None => self.types.is_number(of),
            Some(Name::Int | Name::Float | Name::Bool | Name::String | Name::Keyword) => true,
            Some(Name::ShowTime | Name::Duration | Name::Vector(_)) => true,
            Some(Name::Defined(of)) => match &self.scoped.types[of].parts {
                Parts::Enum(cases) => cases.iter().all(Vec::is_empty),
                Parts::Record(_) => false,
            },
            _ => false,
        }
    }

    /// Of another type `hash` and `random` make nothing.
    pub(super) fn mixes(&mut self, of: Type, node: usize) {
        if !self.is_mixed(of) && !self.types.is_any(of) {
            let (line, _) = self.blamed(node, MISFIT);
            self.report(MISFIT, line);
            self.give_up(&[of]);
        }
    }

    /// Only the library knows the `Id` of a value that `hash` does not mix.
    pub(super) fn part_of_an_id(&mut self, of: Type) {
        if !self.is_mixed(of) && !self.types.is_any(of) {
            self.leave_open(LIBRARY);
        }
    }
}
