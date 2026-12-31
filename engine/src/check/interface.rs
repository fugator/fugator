//! What the text asks of a type (`59-interfaces`, `54-types`): `=`, `<`, an instance of an interface, and
//! that it can be a key.

use super::places::Side;
use super::types::{ANY, FLOAT, ID, INT, Left, Name, STRING, Type};
use super::waiting::Later;
use super::{Checker, MISFIT, Met};
use crate::part::LIBRARY;
use crate::scope::{Common, Declared, Dimensions};
use std::sync::Arc;

impl Checker<'_, '_> {
    /// `<` needs a type with `Ord`, never two functions (FN-27); of two vectors or two ids no table of the
    /// library has it (LIB-35, ID-01), and any other type lacks it (IFACE-22).
    pub(super) fn ordering(&mut self, of: Type, node: usize) {
        let line = self.line(node);
        if self.types.is_function(of) {
            return self.report("E-FUNKTION-04", line);
        }
        if !self.has(Common::Ord, of, node) {
            match self.types.name(of) {
                Some(Name::Id | Name::Vector(_)) => self.report(MISFIT, line),
                _ => self.lacks(Common::Ord, of, node),
            }
        }
    }

    /// `=` needs a type that has it (IFACE-01, IFACE-12, IFACE-15).
    pub(super) fn equality(&mut self, of: Type, node: usize) {
        let line = self.line(node);
        if self.types.is_function(of) {
            return self.report("E-FUNKTION-04", line);
        }
        if !self.has(Common::Eq, of, node) {
            self.lacks(Common::Eq, of, node);
        }
    }

    /// A type lacks an interface of the library that this expression needs.
    fn lacks(&mut self, interface: Common, of: Type, node: usize) {
        self.lacks_as_it_is(of, node, |checker, inside| {
            checker.has(interface, inside, node)
        });
    }

    /// A type lacks what this expression needs. Where it has this in a GPU body, in which a value on the GPU counts as its
    /// texel, the place says whether that is a finding (GPU-79); so it does where only the library knows what holds there.
    fn lacks_as_it_is(&mut self, of: Type, node: usize, has_it: impl Fn(&mut Self, Type) -> bool) {
        let inside = self.types.in_a_gpu_body(of);
        if self.types.are_same(inside, self.types.now(of)) {
            return self.report("E-TYP-12", self.line(node));
        }
        let (open, placeless, stops) = (self.open.take(), self.placeless, self.stops.len());
        let has_it = has_it(self, inside);
        let only_the_library_knows = self.open.is_some();
        (self.open, self.placeless) = (open, placeless);
        self.stops.truncate(stops);
        if !has_it {
            return self.report("E-TYP-12", self.line(node));
        }
        self.sides.push(Side::new(node, "E-TYP-12"));
        if only_the_library_knows {
            self.sides.push(Side::new(node, LIBRARY));
        }
    }

    /// Whether a type has this interface of the library, asked at this expression. A type variable has it where
    /// the `:where` of its definition names it; where it does not, the finding is there (IFACE-15, IFACE-16),
    /// and nothing more is wrong here.
    pub(super) fn has(&mut self, interface: Common, of: Type, node: usize) -> bool {
        let has_it = self.has_inside(interface, of, node);
        if interface != Common::Lerp {
            self.meets(interface, of, node, has_it);
        }
        has_it
    }

    /// Notes what has this interface where it is asked: the type, or else of a pair, whose parts are both asked
    /// (DATA-07), the parts that have it.
    fn meets(&mut self, interface: Common, of: Type, node: usize, has_it: bool) {
        let mut todo = vec![(of, has_it)];
        while let Some((of, has_it)) = todo.pop() {
            if has_it {
                self.interfaces_met.push(Met {
                    interface,
                    node,
                    of,
                });
            } else if self.types.name(of) == Some(Name::Pair) {
                for part in self.types.args(of).to_vec() {
                    todo.push((part, self.has_inside(interface, part, node)));
                }
            }
        }
    }

    fn has_inside(&mut self, interface: Common, of: Type, node: usize) -> bool {
        // One that nothing has fixed is an `Int` or a `Float`.
        let is_a_number = self.types.is_number(of) && interface != Common::Lerp;
        self.types.visited += 1;
        if is_a_number || self.types.is_any(of) || self.types.is_large() {
            return true;
        }
        let name = self.types.name(of);
        // A type that the program does not name yet may bring every one (TYPE-35).
        if name == Some(Name::New) {
            return true;
        }
        if let Some(Name::Rigid(variable)) = name {
            if !(self.scoped).asks_for(variable, self.scoped.common(interface)) {
                self.lacks_an_interface(variable, node);
            }
            return true;
        }
        let written = self.types.written(of);
        match (name, written) {
            // SCORE-36.
            (Some(Name::Score), _) if interface == Common::Eq => false,
            (Some(Name::Clip | Name::Edit), _) if interface == Common::Eq => {
                let mut parts = self.types.args(of).to_vec();
                parts.retain(|&part| !self.types.is_open(part));
                self.each_has(interface, &parts, node)
            }
            // DATA-38, and of an enum that holds one value (LIB-44) or one of two (FAIL-27); a pair has what both of its
            // parts have (DATA-07).
            (
                Some(name @ (Name::List | Name::Option | Name::Result | Name::Map | Name::Pair)),
                written,
            ) if interface == Common::Eq || name == Name::Pair => {
                let named =
                    written.map_or(interface.name().to_string(), |of| self.scoped.written(&of));
                let mut parts = match name {
                    Name::Map => self.types.args(of)[1..].to_vec(),
                    _ => self.types.args(of).to_vec(),
                };
                // One that nothing has fixed yet counts as having it ([`Checker::parts_of_a_mix`]).
                if matches!(name, Name::Pair | Name::Result) {
                    parts.retain(|&part| !self.types.is_open(part));
                }
                self.scoped.is_maybe_given(interface.name(), &named)
                    || self.each_has(interface, &parts, node)
            }
            // Whether two curves or two meshes compare, only the library says.
            (Some(Name::Geometry(_)), _) if interface == Common::Eq => {
                self.leave_open_at(node, LIBRARY);
                true
            }
            (_, Some(of)) => {
                let has_it = self.scoped.has(interface, &of);
                // The same of an enum that holds one.
                if has_it && interface == Common::Eq && self.scoped.asks_the_library(&of) {
                    self.leave_open_at(node, LIBRARY);
                }
                has_it
            }
            _ if self
                .scoped
                .is_maybe_given(interface.name(), interface.name()) =>
            {
                true
            }
            (Some(Name::Pool), _) if interface == Common::Eq => {
                self.leave_open_at(node, LIBRARY);
                true
            }
            _ => false,
        }
    }

    fn each_has(&mut self, interface: Common, parts: &[Type], node: usize) -> bool {
        // Each is asked, as each may be a variable whose definition lacks the interface.
        let has_it = parts.iter().map(|&of| self.has_inside(interface, of, node));
        let has_it: Vec<bool> = has_it.collect();
        has_it.into_iter().all(|has_it| has_it)
    }

    /// The definition lacks an interface in its `:where` (IFACE-03); one that is not written as such has
    /// its finding already (IFACE-06). An instance has no `:where`: there it is found at the method (IFACE-43).
    fn lacks_an_interface(&mut self, variable: usize, node: usize) {
        let of = &self.scoped.variables[variable];
        if of.bounded {
            // It says something of the head of the definition, not of the form that needs the interface (TYPE-22).
            self.find_in((self.line(of.definition), "E-TYP-13"), None);
        } else if let Some(method) = self.scoped.defop_around(node) {
            let method = self.scoped.defops[method].node;
            self.find_in((self.line(method), "E-TYP-13"), None);
        }
    }

    /// The type that a type variable stands for needs an instance of an interface (IFACE-03): a type of its
    /// own has one, else `E-TYP-12`; a type variable of the definition around needs it in its `:where`. To mix
    /// rasters the instance for their texels is enough (FADE-52), and in a GPU body a value there is one of
    /// that type (GPU-79).
    pub(super) fn needs(&mut self, interface: usize, of: Type, node: usize) {
        if interface == self.scoped.common(Common::Lerp) {
            // To mix rasters it asks a second time, for their texels.
            self.note_mixed(node, of);
        }
        let variable = match self.types.name(of) {
            Some(Name::Rigid(variable)) => Some(variable),
            _ => None,
        };
        let has_it = match variable {
            Some(variable) => self.scoped.asks_for(variable, interface),
            None => self.has_an_instance(interface, of, node),
        };
        if has_it {
            let common = self.scoped.interfaces[interface].common;
            let asked = common.filter(|&of| variable.is_some() && of != Common::Lerp);
            self.interfaces_met.extend(asked.map(|interface| Met {
                interface,
                node,
                of,
            }));
            return;
        }
        if let Some(variable) = variable {
            self.lacks_an_interface(variable, node);
            return;
        }
        match self.types.texel_of(of) {
            Some(of) if interface == self.scoped.common(Common::Lerp) => self.soon(Later::Needs {
                interface,
                of,
                node,
            }),
            _ => self.lacks_as_it_is(of, node, |checker, inside| {
                checker.has_an_instance(interface, inside, node)
            }),
        }
    }

    /// Whether a type has an interface: one of the program where there is an instance for it, also for a value of
    /// it on the GPU, or may be one.
    fn has_an_instance(&mut self, number: usize, whole: Type, node: usize) -> bool {
        if self.types.is_any(whole) || self.may_be_one_with_an_instance(number, whole) {
            return true;
        }
        let (interface, of) = (&self.scoped.interfaces[number], whole);
        if let Some(common) = interface.common {
            let has_it = self.has(common, of, node);
            let name = common.name();
            let written = self.types.written(of);
            let written = written.map_or(name.to_string(), |of| self.scoped.written(&of));
            let is_unsure = self.scoped.is_maybe_given(name, &written);
            // An `=` finds that an enum lacks it all the same.
            return has_it || is_unsure;
        }
        let Some(of) = self.types.written(whole) else {
            return self.scoped.is_maybe_given(&interface.name, &interface.name);
        };
        // An instance for a value on the GPU has its own open question.
        let on_the_gpu = Declared::Raster(Dimensions::Zero, Arc::new(of.clone()));
        [of, on_the_gpu].iter().any(|of| {
            let is_there = interface.instances.contains_key(of);
            is_there || (self.scoped).is_maybe_given(&interface.name, &self.scoped.written(of))
        })
    }

    /// Whether a hole in this type, or in that of an instance, leaves open that the instance is for it (IFACE-40).
    pub(super) fn may_be_one_with_an_instance(&mut self, interface: usize, of: Type) -> bool {
        if !self.types.has_any(of) {
            return false;
        }
        let scoped = self.scoped;
        let interface = &scoped.interfaces[interface];
        interface.has_one_of_a_hole
            || interface.instances.keys().any(|instance| {
                let instance = self.declared(instance);
                self.types.fits(instance, of)
            })
    }

    /// Whether a type is a key: `Int`, `String`, `Id`, and an enum whose payloads are keys (EACH-20,
    /// EACH-21, EACH-24).
    fn is_a_key(&self, of: Type) -> bool {
        match self.types.name(of) {
            Some(Name::Defined(of)) => self.scoped.types[of].is_a_key(&self.scoped.types),
            Some(Name::StrokeId) => true,
            _ => self.types.is_any(of) || [INT, STRING, ID].contains(&self.types.now(of)),
        }
    }

    /// Any other type at `:key` is `E-TYP-02` (EACH-22). An `Option` or a `Result` is a key where what it holds is one
    /// (EACH-24); of one in another the model does not wait until that is known, and says it is none.
    pub(super) fn key(&mut self, of: Type, node: usize) {
        let held = self.types.behind_the_built_in(of);
        if !held.into_iter().all(|of| self.is_a_key(of)) {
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
        for (want, (got, arg)) in [fresh, fresh, FLOAT].into_iter().zip(args) {
            if !self.expect(want, got, arg, MISFIT) && want != FLOAT {
                known = ANY;
            }
        }
        if self.types.is_any(known) {
            // Its method runs here all the same, that for the type of the first one.
            self.note_mixed(id, fresh);
        }
        self.soon(Later::NoFunction {
            of: known,
            node: id,
        });
        self.soon(Later::Needs {
            interface: self.scoped.common(Common::Lerp),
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

    /// Whether it is an enum of the program.
    pub(super) fn is_an_enum(&self, of: Type) -> bool {
        matches!(self.types.name(of), Some(Name::Defined(of)) if self.scoped.types[of].is_an_enum())
    }
}
