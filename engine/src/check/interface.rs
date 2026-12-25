//! What the text asks of a type (`59-interfaces`, `54-types`): `=`, `<`, an instance of an interface, and
//! that it can be a key.

use super::types::{ANY, FLOAT, ID, INT, Left, Name, STRING, Type};
use super::waiting::Later;
use super::{Checker, MISFIT, Met};
use crate::part::{FAULT, LIBRARY};
use crate::scope::{Common, Declared, Dimensions, Role};
use std::rc::Rc;

impl Checker<'_, '_> {
    /// `<` needs a type with `Ord`, never two functions (FN-27); of two vectors or two ids no table of the
    /// library has it (LIB-35, ID-01), and any other type lacks it (IFACE-22).
    pub(super) fn ordering(&mut self, of: Type, node: usize) {
        let line = self.line(node);
        if self.types.is_function(of) {
            return self.report("E-FUNKTION-04", line);
        }
        if !self.has(Common::Ord, of, node) {
            let code = match self.types.name(of) {
                Some(Name::Id | Name::Vector(_)) => MISFIT,
                _ => "E-TYP-12",
            };
            self.report(code, line);
        }
    }

    /// `=` needs a type that has it (IFACE-01, IFACE-12, IFACE-15).
    pub(super) fn equality(&mut self, of: Type, node: usize) {
        let line = self.line(node);
        if self.types.is_function(of) {
            return self.report("E-FUNKTION-04", line);
        }
        if !self.has(Common::Eq, of, node) {
            self.unfit(of, "E-TYP-12", line);
        }
    }

    /// Whether a type has this interface of the library, asked at this expression. A type variable has it where
    /// the `:where` of its definition names it; where it does not, the finding is there (IFACE-15, IFACE-16),
    /// and nothing more is wrong here.
    pub(super) fn has(&mut self, interface: Common, of: Type, node: usize) -> bool {
        let is_known = interface == Common::Eq && self.is_an_enum(of);
        if !is_known && self.is_named_like_a_variable(of, node) {
            return true;
        }
        let has_it = self.has_inside(interface, of);
        if !has_it && !is_known && self.is_a_list_of_such(of) {
            self.unstated.get_or_insert(FAULT);
        }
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
                    is_unsure: false,
                });
            } else if self.types.name(of) == Some(Name::Pair) {
                for part in self.types.args(of).to_vec() {
                    todo.push((part, self.has_inside(interface, part)));
                }
            }
        }
    }

    /// Whether it is a type that the program defines with a small letter first (`E-NAME-04`). To the model that is a
    /// type variable (TYPE-08), which has each interface: no rule says whether more is wrong. In a `defop` it
    /// finds that the `:where` lacks it, against IFACE-03.
    fn is_named_like_a_variable(&mut self, of: Type, node: usize) -> bool {
        let is_one = matches!(self.types.name(of), Some(Name::Defined(of))
            if self.scoped.types[of].begins_small());
        if is_one && self.scoped.defop_around(node).is_some() {
            self.unstated.get_or_insert(FAULT);
        }
        is_one
    }

    /// Whether it is a list or an `Option`, also one of others, a pair or a map that holds values of such a type.
    fn is_a_list_of_such(&self, of: Type) -> bool {
        let mut todo = vec![of];
        while let Some(of) = todo.pop() {
            match self.types.name(of) {
                Some(Name::List | Name::Option | Name::Pair) => todo.extend(self.types.args(of)),
                Some(Name::Map) => todo.push(self.types.args(of)[1]),
                Some(Name::Defined(of)) if self.scoped.types[of].begins_small() => return true,
                _ => {}
            }
        }
        false
    }

    fn has_inside(&mut self, interface: Common, of: Type) -> bool {
        // One that nothing has fixed is an `Int` or a `Float`.
        let is_a_number = self.types.is_number(of) && interface != Common::Lerp;
        self.types.visited += 1;
        if is_a_number || self.types.is_any(of) || self.types.is_large() {
            return true;
        }
        let name = self.types.name(of);
        if let Some(Name::Rigid(variable)) = name {
            let needs = &self.scoped.variables[variable].needs;
            if !needs.contains(&self.scoped.common(interface)) {
                self.lacks_an_interface(variable);
            }
            return true;
        }
        let written = self.types.written(of);
        match (name, written) {
            // DATA-38, and of an enum that holds one value (LIB-44); a pair has what both of its parts have
            // (DATA-07).
            (Some(name @ (Name::List | Name::Option | Name::Map | Name::Pair)), written)
                if interface == Common::Eq || name == Name::Pair =>
            {
                let named =
                    written.map_or(interface.name().to_string(), |of| self.scoped.written(&of));
                let mut parts = match name {
                    Name::Map => self.types.args(of)[1..].to_vec(),
                    _ => self.types.args(of).to_vec(),
                };
                // One that nothing has fixed yet counts as having it ([`Checker::parts_of_a_mix`]).
                if name == Name::Pair {
                    parts.retain(|&part| !self.types.is_open(part));
                }
                self.scoped.is_maybe_given(interface.name(), &named)
                    || self.each_has(interface, &parts)
            }
            // Whether two curves or two meshes compare, only the library says.
            (Some(Name::Geometry(_)), _) if interface == Common::Eq => {
                self.leave_open(LIBRARY);
                true
            }
            (_, Some(of)) => {
                let has_it = self.scoped.has(interface, &of);
                // The same of an enum that holds one.
                if has_it && interface == Common::Eq && self.scoped.asks_the_library(&of) {
                    self.leave_open(LIBRARY);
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
                self.leave_open(LIBRARY);
                true
            }
            _ => false,
        }
    }

    /// What a part of a pair is that was not known when `hash`, `random` or an `Id` asked whether the pair has
    /// `Hash` (DATA-07). The model asks only once and takes such a part for one that has it; it has a fault where
    /// that is not so.
    pub(super) fn parts_of_a_mix(&mut self, of: Type) {
        let hash = self.scoped.common(Common::Hash);
        let mut todo = vec![of];
        while let Some(of) = todo.pop() {
            self.types.visited += 1;
            if self.types.is_large() {
                return;
            }
            let has_it = match self.types.name(of) {
                Some(Name::Pair) => {
                    todo.extend(self.types.args(of));
                    continue;
                }
                Some(Name::Rigid(variable)) => {
                    self.scoped.variables[variable].needs.contains(&hash)
                }
                _ => self.has_inside(Common::Hash, of),
            };
            if !has_it {
                self.unstated.get_or_insert(FAULT);
            }
        }
    }

    fn each_has(&mut self, interface: Common, parts: &[Type]) -> bool {
        // Each is asked, as each may be a variable whose definition lacks the interface.
        let has_it: Vec<bool> = (parts.iter().map(|&of| self.has_inside(interface, of))).collect();
        has_it.into_iter().all(|has_it| has_it)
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
        if interface == self.scoped.common(Common::Lerp) {
            // To mix rasters it asks a second time, for their texels.
            self.mixed.entry(node).or_insert(of);
        }
        if self.is_named_like_a_variable(of, node) {
            return;
        }
        let variable = match self.types.name(of) {
            Some(Name::Rigid(variable)) => Some(variable),
            _ => None,
        };
        let has_it = match variable {
            Some(variable) => self.scoped.variables[variable].needs.contains(&interface),
            None => self.has_an_instance(interface, of, node),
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
            Some(of) if interface == self.scoped.common(Common::Lerp) => self.soon(Later::Needs {
                interface,
                of,
                node,
            }),
            Some(texel)
                if !self.types.has_sides(of) && self.has_an_instance(interface, texel, node) =>
            {
                self.sides.push((node, "E-TYP-12"));
                if self.types.is_any(texel) {
                    self.holes_there.insert(node);
                }
            }
            _ => self.unfit(of, "E-TYP-12", self.line(node)),
        }
    }

    /// Whether a type has an interface: one of the program where there is an instance for it, also for a value of
    /// it on the GPU, or may be one.
    fn has_an_instance(&mut self, number: usize, whole: Type, node: usize) -> bool {
        let (interface, of) = (&self.scoped.interfaces[number], whole);
        if let Some(common) = interface.common {
            let before = self.interfaces_met.len();
            let has_it = self.has(common, of, node);
            let name = common.name();
            let written = self.types.written(of);
            let written = written.map_or(name.to_string(), |of| self.scoped.written(&of));
            let is_unsure = self.scoped.is_maybe_given(name, &written);
            for met in &mut self.interfaces_met[before..] {
                met.is_unsure = is_unsure;
            }
            // An `=` finds that an enum lacks it all the same.
            return has_it || is_unsure;
        }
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
        if self.both_hold_a_hole(number, whole) {
            self.unstated.get_or_insert(FAULT);
        }
        is_maybe_given(written.as_deref())
            || of.is_some_and(|of| {
                is_there(&of) || is_there(&Declared::Raster(Dimensions::Zero, Rc::new(of)))
            })
    }

    /// Whether this is a texture of what nobody knows, and the interface has an instance for one. The model takes the
    /// two for one type, though what is like a hole fits any type, also the texel of another instance (TYPE-06).
    pub(super) fn both_hold_a_hole(&self, interface: usize, of: Type) -> bool {
        let mut instances = self.scoped.interfaces[interface].instances.keys();
        let texel = self.types.texel_of(of);
        texel.is_some_and(|texel| self.types.now(texel) == ANY)
            && instances
                .any(|of| matches!(of, Declared::Raster(_, texel) if **texel == Declared::Untyped))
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

    /// Any other type at `:key` is `E-TYP-02` (EACH-22). An `Option` is a key where what it holds is one
    /// (EACH-24); of one in another the model does not wait until that is known, and says it is none.
    pub(super) fn key(&mut self, of: Type, node: usize) {
        let held = self.types.behind_options(of);
        if self.types.is_open(held) {
            self.unstated.get_or_insert(FAULT);
        } else if !self.is_a_key(held) {
            let (line, _) = self.blamed(node, MISFIT);
            self.report("E-TYP-02", line);
        } else {
            return;
        }
        // Also after what only the model finds: a later round would not come here again.
        self.give_up(&[of]);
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
