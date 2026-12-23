//! `random`, `new-id`, `id-of`, `event-id`, `hash` and `hash-float` (`75-identity`): what they take
//! (RAND-05) and give.

use super::later::Later;
use super::types::Type;
use super::{Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node};
use crate::identity::Maker;
use crate::part::LIBRARY;
use crate::scope::Parts;

/// The box of the model at `event-id`: what an event is, it does not know.
const EVENT_IDS: &str = "event-ids";

impl Checker<'_, '_> {
    /// Whether `hash` mixes values of this type (RAND-05).
    fn mixes(&self, of: Type) -> bool {
        match of {
            Type::Number(_) | Type::Bool | Type::String | Type::Keyword => true,
            Type::ShowTime | Type::Duration => true,
            Type::Defined(of) => match &self.scoped.types[of].parts {
                Parts::Enum(cases) => cases.iter().all(Vec::is_empty),
                Parts::Record(_) => false,
            },
            Type::Id | Type::Unit | Type::Events(_) | Type::Made(_) => false,
            Type::Size(_) | Type::Place(_) | Type::Vector { .. } => false,
            Type::Rigid(_) | Type::Var(_) | Type::Unknown => false,
        }
    }

    /// A call of one of these functions, with what its arguments bring into it.
    pub(super) fn check_made(&mut self, id: usize, maker: Maker) -> Node {
        let line = self.line(id);
        let (args, all, same_line) = self.parts_of(id);
        let mut node = Node {
            names: all.names,
            outer: all.outer,
            chained: all.chained,
            flawed: all.flawed,
            ..self.declared(&maker.declared())
        };
        let (faults, waiting) = (self.faults.len(), self.later.len());
        let mut fits = maker.takes(args.len());
        if !fits {
            self.fault("E-AUFRUF-01", line);
        } else if maker == Maker::EventId {
            self.open.get_or_insert(EVENT_IDS);
        } else {
            let types: Vec<Type> = args.iter().filter_map(|arg| arg.given.any_type()).collect();
            for &of in &types {
                if self.seen(of) == Type::Unknown {
                    return Node {
                        given: self.over_unknown(&types),
                        ..all
                    };
                }
            }
            for arg in &args {
                match self.now(arg.given) {
                    Given::Typed(of @ Type::Var(_)) => {
                        self.later.push(Later::Made { of, maker, line });
                    }
                    Given::Typed(of) => self.made_of(of, maker, line),
                    given => {
                        self.passed_over = true;
                        fits = false;
                        // Whether a value of a type that it does not take is a second finding, no
                        // rule says.
                        let of = given.any_type().map(|t| self.types.now(t));
                        if of.is_some_and(|t| !matches!(t, Type::Var(_)) && !self.mixes(t)) {
                            self.unstated(NUMBER_OF_FINDINGS);
                        }
                    }
                }
            }
            // Beside an argument without a type the call gives no finding of its own.
            if !fits && (self.faults.len() > faults || self.later.len() > waiting) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
        if self.faults.len() > faults {
            fits = false;
            if !same_line {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
        if !fits {
            node.given = Given::Spoiled(node.given.any_type());
        }
        node
    }

    /// An argument of this type: of another than `hash` mixes, `hash` and `random` make nothing
    /// (RAND-05), and only the library knows an `Id`. What nobody knows fits (TYPE-06), also where a
    /// parameter brings it.
    pub(super) fn made_of(&mut self, of: Type, maker: Maker, line: u32) {
        if self.mixes(of) || matches!(of, Type::Var(_) | Type::Unknown) {
            return;
        }
        self.stranger(&[of]);
        // `hash` mixes a vector as well, but the engine does not know yet how.
        self.vector_for_the_library(&[of]);
        match maker {
            Maker::NewId | Maker::IdOf | Maker::EventId => {
                self.open.get_or_insert(LIBRARY);
            }
            Maker::Random | Maker::Hash | Maker::HashFloat => {
                self.no_collection(&[of]);
                self.fault("E-TYP-09", line);
            }
        }
    }
}
