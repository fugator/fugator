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
        let is_a_hole = |&arg: &usize| self.types.is_any(self.typ(arg));
        let on_a_hole = nodes.iter().any(is_a_hole);
        if maker == Maker::EventId && nodes.len() == 1 {
            self.leave_open(EVENT_IDS);
        }
        if !maker.takes(nodes.len()) {
            self.miscalled(id, nodes);
        } else {
            self.over_a_raster_there(nodes);
            if !on_a_hole {
                self.wait_for_parts(maker, nodes);
            }
        }
        match maker {
            Maker::Random | Maker::Hash | Maker::HashFloat => gives,
            _ if on_a_hole => ANY,
            _ => gives,
        }
    }

    /// Over a raster only the library knows these names.
    fn over_a_raster_there(&mut self, nodes: &[usize]) {
        let is_one = |&arg: &usize| self.types.is_raster(self.typ(arg));
        if nodes.iter().any(is_one) {
            self.leave_open(LIBRARY);
        }
    }

    fn wait_for_parts(&mut self, maker: Maker, nodes: &[usize]) {
        for &node in nodes {
            let of = self.typ(node);
            self.soon(match maker {
                Maker::Random | Maker::Hash | Maker::HashFloat => Later::Mixed { of, node },
                _ => Later::PartOfAnId { of },
            });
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
            let (wrong, _) = self.blamed(node, MISFIT);
            self.report(MISFIT, self.line(wrong));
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
