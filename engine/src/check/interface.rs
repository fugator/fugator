//! What the text asks of a type (`59-interfaces`, `54-types`): `=`, `<`, an instance of an interface, and
//! that it can be a key.

use super::types::{ANY, FLOAT, ID, INT, Left, Name, STRING, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::part::{FAULT, LIBRARY};
use crate::scope::{Declared, Dimensions, Equality, Parts, Role};
use std::rc::Rc;

impl Checker<'_, '_> {
    /// `<` compares two numbers (NUM-07) or two times (TIME-06), never two functions (FN-27) nor two
    /// vectors; at another type the library says what it does.
    pub(super) fn ordering(&mut self, of: Type, node: usize) {
        let line = self.line(node);
        match self.types.name(of) {
            Some(Name::Function) => self.report("E-FUNKTION-04", line),
            Some(Name::Id | Name::Vector(_)) => self.report(MISFIT, line),
            Some(Name::Rigid(variable)) => self.wants_where(variable, "Ord"),
            Some(Name::Int | Name::Float | Name::ShowTime | Name::Duration) | None => {}
            _ if self.types.is_any(of) => {}
            _ => self.leave_open(LIBRARY),
        }
    }

    /// `=` needs a type that has it (IFACE-01, IFACE-12, IFACE-15).
    pub(super) fn equality(&mut self, of: Type, node: usize) {
        let line = self.line(node);
        let has = match self.types.name(of) {
            Some(Name::Function) => {
                self.report("E-FUNKTION-04", line);
                return;
            }
            Some(Name::Rigid(variable)) => {
                self.wants_where(variable, "Eq");
                return;
            }
            Some(Name::Defined(number)) => {
                let of = Declared::Named(number);
                match self.scoped.is_maybe_given("Eq", &self.scoped.written(&of)) {
                    true => Equality::Unknown,
                    false => self.scoped.has_equality(&of),
                }
            }
            Some(Name::List | Name::Pool | Name::Geometry(_)) => Equality::OfTheLibrary,
            Some(
                Name::Unit
                | Name::Events
                | Name::Retained
                | Name::Camera
                | Name::StrokePoint
                | Name::Layers(_)
                | Name::Size(_)
                | Name::Place(_),
            ) => Equality::Lacks,
            _ => Equality::Has,
        };
        match has {
            Equality::Has | Equality::Unknown => {}
            Equality::OfTheLibrary => self.leave_open(LIBRARY),
            Equality::Lacks => self.unfit(of, "E-TYP-12", line),
        }
    }

    /// The definition whose signature has this type variable needs this interface of the library in its
    /// `:where` (IFACE-15, IFACE-16); where it names it, the program stops elsewhere.
    fn wants_where(&mut self, variable: usize, interface: &str) {
        let named = &self.scoped.variables[variable].of_the_library;
        if !named.iter().any(|of| of == interface) {
            self.lacks_an_interface(variable);
        }
    }

    /// The definition lacks an interface in its `:where` (IFACE-03); one that is not written as such has
    /// its finding already (IFACE-06).
    fn lacks_an_interface(&mut self, variable: usize) {
        let of = &self.scoped.variables[variable];
        if of.bounded {
            self.report("E-TYP-13", self.line(of.definition));
        }
    }

    /// The type that a type variable stands for needs an instance of an interface (IFACE-03): a type of its
    /// own has one, else `E-TYP-12`; a type variable of the definition around needs it in its `:where`. To mix
    /// rasters the instance for their texels is enough (FADE-52), and in a GPU body a value there is one of
    /// that type (GPU-79).
    pub(super) fn needs(&mut self, interface: usize, of: Type, node: usize) {
        let variable = match self.types.name(of) {
            Some(Name::Rigid(variable)) => Some(variable),
            _ => None,
        };
        let has_it = match variable {
            Some(variable) => self.scoped.variables[variable].needs.contains(&interface),
            None => self.has_an_instance(interface, of),
        };
        if has_it {
            return;
        }
        // The bare name of a method needs it too (IFACE-10), but the model has no finding there.
        if let Role::Bare { defop, .. } = self.scoped.roles[node]
            && self.scoped.defops[defop].method.is_some()
        {
            self.unstated.get_or_insert(FAULT);
            return;
        }
        if let Some(variable) = variable {
            self.lacks_an_interface(variable);
            return;
        }
        match self.types.texel_of(of) {
            Some(of) if interface == self.scoped.lerp => self.soon(Later::Needs {
                interface,
                of,
                node,
            }),
            Some(texel) if !self.types.has_sides(of) && self.has_an_instance(interface, texel) => {
                self.sides.push((node, "E-TYP-12"));
                if self.types.is_any(texel) {
                    self.holes_there.insert(node);
                }
            }
            _ => self.unfit(of, "E-TYP-12", self.line(node)),
        }
    }

    /// Whether there is an instance of the interface for a type, also for a value of it on the GPU, or may be one
    /// that only the library knows.
    fn has_an_instance(&self, interface: usize, of: Type) -> bool {
        let interface = &self.scoped.interfaces[interface];
        let is_there = |of: &Declared| interface.instances.contains_key(of);
        let of = match self.types.is_any(of) {
            true => return true,
            false => self.types.written(of),
        };
        let written = of.as_ref().map(|of| self.scoped.written(of));
        let is_maybe_given = |written: Option<&str>| {
            let interface = &interface.name;
            self.scoped
                .is_maybe_given(interface, written.unwrap_or(interface))
        };
        is_maybe_given(written.as_deref())
            || of.is_some_and(|of| {
                is_there(&of) || is_there(&Declared::Raster(Dimensions::Zero, Rc::new(of)))
            })
    }

    /// Whether a type is a key: `Int`, `String`, `Id`, and an enum whose payloads are keys (EACH-20,
    /// EACH-21, EACH-24).
    fn is_a_key(&self, of: Type) -> bool {
        match self.types.name(of) {
            Some(Name::Defined(of)) => self.scoped.types[of].is_a_key(&self.scoped.types),
            _ => self.types.is_any(of) || [INT, STRING, ID].contains(&self.types.now(of)),
        }
    }

    /// Any other type at `:key` is `E-TYP-02` (EACH-22).
    pub(super) fn key(&mut self, of: Type, node: usize) {
        if !self.is_a_key(of) {
            let (line, _) = self.blamed(node, MISFIT);
            self.report("E-TYP-02", line);
            self.give_up(&[of]);
        }
    }

    /// `(mix a b w)`, `(lerp a b w)`: two values of one type that has `Lerp`, and a `Float` (LIB-29), or
    /// one texel of each where the call `lifts`.
    pub(super) fn mixed(&mut self, id: usize, lifts: bool) -> Type {
        let whole = self.given(self.args(id));
        let args = match lifts {
            true => self.seen_as_texels(&whole),
            false => whole.clone(),
        };
        let fresh = self.types.left(self.line(id), Left::Call);
        let mut known = fresh;
        for (&want, (got, arg)) in [fresh, fresh, FLOAT].iter().zip(args) {
            if !self.expect(want, got, arg, MISFIT) && want != FLOAT {
                known = ANY;
            }
        }
        self.soon(Later::NoFunction {
            of: known,
            node: id,
        });
        self.soon(Later::Needs {
            interface: self.scoped.lerp,
            of: known,
            node: id,
        });
        match lifts {
            true => self.per_texel(known, &whole, id),
            false => known,
        }
    }

    /// The types that a value of this one holds, where it is a record or an enum.
    pub(super) fn parts_of(&mut self, of: Type) -> Option<Vec<Type>> {
        let Some(Name::Defined(of)) = self.types.name(of) else {
            return None;
        };
        let scoped = self.scoped;
        let held: Vec<Type> = scoped.types[of]
            .held()
            .map(|held| self.declared(held))
            .collect();
        Some(held)
    }

    pub(super) fn is_an_enum(&self, of: Type) -> bool {
        matches!(self.types.name(of), Some(Name::Defined(of))
            if matches!(self.scoped.types[of].parts, Parts::Enum(_)))
    }
}
