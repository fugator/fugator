//! Interfaces (`59-interfaces`) and the type variables of a signature (TYPE-08, TYPE-18): what each
//! stands for at one use, and whether that type has the interfaces it needs (IFACE-03, IFACE-11,
//! FN-27).
//!
//! The reason to stop here is [`RECORD_FINDINGS`]: which instance a use takes where the type
//! parameter stands in no parameter and not in the result, or where an interface of the program is
//! named like one of the library, and what a method of an instance says of a type variable of its
//! own (#456). The first is an error of the definition by IFACE-19, which the model of
//! `spec-commit` does not have yet.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::later::Later;
use super::types::{Number, ShapeKind, Type};
use super::unknown::BESIDE_UNKNOWN;
use super::{Checker, FromOutside, NUMBER_OF_FINDINGS, Node};
use crate::Finding;
use crate::port::TYPE_AT_A_PORT;
use crate::scope::{Declared, RECORD_FINDINGS, Role};

/// What the type variables of a signature stand for at one use of it.
#[derive(Default)]
pub(super) struct Fresh {
    /// The first of the variables, which stand in a row.
    first: usize,
    pub(super) types: Vec<Type>,
    /// What is known of the first argument that has the type of the variable, with what holds of
    /// the others too.
    from: Vec<Option<Node>>,
}

impl Fresh {
    fn number(&self, variable: usize) -> Option<usize> {
        let number = variable.checked_sub(self.first)?;
        (number < self.types.len()).then_some(number)
    }

    /// The type that the variable stands for here; none in the definition itself, where it stands
    /// for itself.
    pub(super) fn of(&self, variable: usize) -> Option<(Type, Option<Node>)> {
        let number = self.number(variable)?;
        Some((self.types[number], self.from[number]))
    }

    /// An argument has the type of this parameter.
    pub(super) fn take(&mut self, declared: &Declared, arg: Node) {
        let Declared::Variable(variable) = declared.innermost() else {
            return;
        };
        let number = self.number(*variable).expect("a variable of the signature");
        let from = self.from[number].get_or_insert(arg);
        from.anchor = from.anchor.or(arg.anchor);
        from.pointed |= arg.pointed;
        from.named |= arg.named;
        from.applied |= arg.applied;
        from.renewed |= arg.renewed;
    }
}

impl Checker<'_, '_> {
    /// Types of their own for the type variables of a signature, at one use of it (TYPE-18).
    pub(super) fn fresh(&mut self, id: usize, defop: usize) -> Fresh {
        let line = self.line(id);
        let variables = self.scoped.defops[defop].variables.clone();
        Fresh {
            first: variables.start,
            types: variables.clone().map(|_| self.types.var(line)).collect(),
            from: vec![None; variables.len()],
        }
    }

    /// Asks at last what the type variables stand for at this use, and whether the arguments
    /// `fit`.
    pub(super) fn ask_at_last(&mut self, id: usize, defop: usize, fresh: Fresh, fit: bool) {
        let types = fresh.types;
        if !fit {
            types.iter().for_each(|&t| self.types.spoil(t));
        }
        if !types.is_empty() {
            self.later.push(Later::Stands {
                id,
                defop,
                types,
                fit,
            });
        }
    }

    /// What the type variables stand for at the use at `id`: no function (FN-27), and a type with
    /// each interface they need (IFACE-03, IFACE-11).
    pub(super) fn stands(&mut self, id: usize, defop: usize, types: &[Type], fit: bool) {
        let scoped = self.scoped;
        let of = &scoped.defops[defop];
        let line = self.line(id);
        let before = self.faults.len();
        let mut fixed = Vec::new();
        let mut asked = false;
        let mut hidden = self.is_unseen(id);
        for (variable, &t) in of.variables.clone().zip(types) {
            let t = self.types.now(t);
            let is_function = self.types.is_function(t);
            if is_function && !self.lost_behind_a_name(t) {
                self.fault("E-FUNKTION-03", line);
            }
            let needs = &scoped.variables[variable].needs;
            asked |= of.result.holds(variable) && (is_function || !needs.is_empty());
            let named = of.types.iter().chain([&of.result]);
            if matches!(t, Type::Var(_)) && !named.into_iter().any(|of| of.holds(variable)) {
                self.unstated(RECORD_FINDINGS);
            }
            hidden |= !needs.is_empty() && self.is_a_literal_beside_a_reader(id, t);
            for &interface in needs {
                self.needed(line, interface, t);
            }
            let of = self.as_declared(t).filter(|_| !hidden || needs.is_empty());
            fixed.push(of.unwrap_or(Declared::Untyped));
        }
        // The model misses no instance for a type that it does not see.
        if hidden && self.faults.len() > before {
            self.unstated(TYPE_AT_A_PORT);
        }
        // What follows from a call whose arguments do not fit, no rule says.
        if !fit && self.faults.len() > before {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        // Where the result has the type of the variable and something beside it another one, the
        // variable may stand for either.
        if asked {
            let tops = self.tree.tops();
            let top = tops[tops.partition_point(|&top| top <= id) - 1];
            let lines = self.line(top)..=self.line(scoped.ends[top] - 1);
            let another = |of: &Finding| {
                let codes = [
                    "E-TYP-05",
                    "E-TYP-06",
                    "E-TYP-07",
                    "E-TYP-08",
                    "E-TYP-09",
                    "E-MUSTER-02",
                ];
                codes.contains(&&of.code[..]) && lines.contains(&of.line)
            };
            if self.faults.iter().any(another) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
        self.fixed.insert(id, fixed);
    }

    /// Whether a type has an instance of an interface that a use needs: else `E-TYP-12` at the use,
    /// or for a type variable of the definition around the use `E-TYP-13` at that definition,
    /// once for all its uses.
    fn needed(&mut self, line: u32, interface: usize, t: Type) {
        let scoped = self.scoped;
        let of = &scoped.interfaces[interface];
        // Which type a number has whose uses need two, no rule says.
        if !self.torn.is_empty() {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        // The model does not know which instance it is (RASTER-32).
        self.stranger(&[t]);
        // Whether a start value that has a finding for its open type has one here too, no rule says.
        if self.types.is_collection(t) && self.faults.iter().any(|f| f.code == "E-TYP-01") {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        match t {
            Type::Var(_) => {}
            // It fits here, too (TYPE-06).
            Type::Unknown => {}
            // Whether an instance is one for the part that is unknown, no rule says.
            _ if self.holds_unknown(t) => self.unstated(BESIDE_UNKNOWN),
            Type::Rigid(variable) => {
                self.lacks(
                    variable,
                    (scoped.lerp != Some(interface)).then_some(interface),
                );
            }
            Type::Made(_) if self.types.has_function(t) || self.as_declared(t).is_none() => {
                let mut open = Vec::new();
                self.types.open(t, &mut HashSet::new(), &mut open);
                // A function has no instance, whatever stands in the program (FN-27); the model
                // takes one that is written.
                let functions = |of: &Declared| matches!(of, Declared::Function(_));
                if of.instances.keys().any(functions) {
                    self.unstated(RECORD_FINDINGS);
                } else if open.is_empty() {
                    self.fault("E-TYP-12", line);
                } else if self.types.is_collection(t) {
                    // A list whose elements have a finding: whether it is one more that no list has
                    // an instance, no rule says.
                    self.unstated(NUMBER_OF_FINDINGS);
                }
            }
            _ => {
                let t = self.as_declared(t);
                if t.is_some_and(|t| of.instances.contains_key(&t)) {
                    return;
                }
                if of.hides || of.instances.contains_key(&Declared::Untyped) {
                    self.unstated(RECORD_FINDINGS);
                }
                self.fault("E-TYP-12", line);
            }
        }
    }

    /// This type variable needs an interface of the program or, where that is none, `Lerp`: where
    /// its definition does not name it, `E-TYP-13` there, once.
    pub(super) fn lacks(&mut self, variable: usize, interface: Option<usize>) {
        let own = &self.scoped.variables[variable];
        let needed = interface.or(self.scoped.lerp);
        if needed.is_some_and(|needed| own.needs.contains(&needed)) {
            return;
        }
        // What a `:where` lacks that is written wrong, its own finding says (IFACE-06).
        if own.bounded && self.missing.insert((variable, interface)) {
            self.fault("E-TYP-13", self.line(own.definition));
        }
    }

    /// The types of what kernels can get from outside ([`super::Typed::outside`]).
    pub(super) fn types_outside(&mut self) -> HashMap<usize, FromOutside> {
        if self.scoped.gpu_bodies.is_empty() {
            return HashMap::new();
        }
        let named = self
            .scoped
            .bindings
            .iter()
            .map(|binding| binding.expression);
        let cells = self.scoped.roles.iter().enumerate();
        let cells = cells.filter(|(_, role)| matches!(role, Role::Prev { .. } | Role::Read(_)));
        let all: Vec<usize> = named.chain(cells.map(|(id, _)| id)).collect();
        let mut types = HashMap::new();
        for id in all {
            let of = self.known[id].given.any_type().map(|of| self.types.now(of));
            let Some(of @ (Type::Defined(_) | Type::Made(_))) = of else {
                continue;
            };
            let element = self.types.as_collection(of);
            let element = element.map(|(_, element)| self.types.now(element));
            let of = match element {
                Some(Type::Vector { of, .. }) => Some(FromOutside::Vectors(of)),
                // A kernel reads a pool as the list of what stands in it.
                Some(element) => {
                    let element = self.as_declared(element);
                    element.map(|of| FromOutside::Of(Declared::List(Rc::new(of))))
                }
                None => self.as_declared(of).map(FromOutside::Of),
            };
            types.extend(of.map(|of| (id, of)));
        }
        types
    }

    /// The type as a definition would write it; none for a function, which a type variable never
    /// stands for, and where the type is not known. A number that nothing fixes is an `Int`
    /// (NUM-08).
    pub(super) fn as_declared(&mut self, t: Type) -> Option<Declared> {
        Some(match t {
            Type::Number(group) => match self.numbers.kind(group) {
                Some(Number::Float) => Declared::Float,
                _ => Declared::Int,
            },
            Type::Bool => Declared::Bool,
            Type::String => Declared::String,
            Type::Keyword => Declared::Keyword,
            Type::Unit => Declared::Unit,
            Type::ShowTime => Declared::ShowTime,
            Type::Duration => Declared::Duration,
            Type::Id => Declared::Id,
            Type::Defined(of) => Declared::Named(of),
            Type::Rigid(variable) => Declared::Variable(variable),
            Type::Made(_) => match self.types.as_collection(t) {
                Some((ShapeKind::List, element)) => {
                    let element = self.types.now(element);
                    Declared::List(Rc::new(self.as_declared(element)?))
                }
                _ => return None,
            },
            // The engine reads no signature that names events, sizes or places.
            Type::Events(_) | Type::Size(_) | Type::Place(_) | Type::Vector { .. } => return None,
            Type::Var(_) | Type::Unknown => return None,
        })
    }
}
