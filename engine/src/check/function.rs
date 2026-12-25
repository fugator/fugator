//! `fn`, definitions, methods and their calls (`50-fn`, `52-defop`, `59-interfaces`).
//!
//! A signature says the types of a definition (TYPE-05); each call and each bare name puts types of its
//! own for the type variables in it (TYPE-08). What such a type needs, `:where` says (IFACE-03), and
//! none is a function (FN-27).

use std::collections::HashMap;

use super::types::{ANY, Left, Name, Shape, Type, Types};
use super::waiting::Later;
use super::{Checker, MISFIT, Step};
use crate::scope::{Declared, Role};

impl Checker<'_, '_> {
    /// The parameters of a `fn` have the types that its body and its use give them (FN-05).
    pub(super) fn parameters(&mut self, params: &[usize]) {
        for &param in params {
            let of = self.of_a_binder(param, Left::Parameter);
            self.of[param] = Some(of);
            self.bind(param, of);
        }
    }

    pub(super) fn leave_fn(&mut self, params: &[usize], body: &[usize]) -> Type {
        let result = self.body(body);
        let params: Vec<Type> = params.iter().map(|&param| self.typ(param)).collect();
        self.types.function(&params, result)
    }

    /// The parameters of a definition, or of a method of an instance, have the types that its signature
    /// says, and so do the defaults (TYPE-05, DEFOP-30, IFACE-09).
    pub(super) fn begin(&mut self, defop: usize) {
        let of = &self.scoped.defops[defop];
        if !of.is_typed {
            return;
        }
        let types: Vec<Type> = of
            .types
            .iter()
            .map(|declared| self.declared(declared))
            .collect();
        self.steps.push(Step::End(defop));
        let body = of.body.iter().rev();
        self.steps.extend(body.map(|&k| Step::Enter(k)));
        if of.fits_anything {
            return; // nobody knows what the parameters are: each use of them is on its own
        }
        for ((&param, &want), &default) in of.params.iter().zip(&types).zip(&of.defaults).rev() {
            let want = match of.holes.contains(&param) {
                true => self.hole(param),
                false => want,
            };
            self.bind(param, want);
            if let Some(default) = default {
                self.steps.push(Step::Expect(want, default));
                self.steps.push(Step::Enter(default));
            }
        }
    }

    pub(super) fn end(&mut self, defop: usize) {
        let of = &self.scoped.defops[defop];
        let given = self.body(&of.body);
        if of.fits_anything || of.gives_anything {
            return;
        }
        let result = self.declared(&of.result);
        let &last = of.body.last().expect("a body has an expression");
        self.expect(result, given, last, MISFIT);
    }

    /// Types for the type variables of a definition at one use of it.
    fn instantiate(&mut self, id: usize, defop: usize) -> HashMap<usize, Type> {
        let line = self.line(id);
        let variables = self.scoped.defops[defop].variables.clone();
        let fresh = variables.map(|k| (k, self.types.left(line, Left::Call)));
        let fresh: HashMap<usize, Type> = fresh.collect();
        if !fresh.is_empty() {
            self.instantiated.insert(id, fresh.clone());
        }
        fresh
    }

    /// What a use asks of the types its type variables stand for.
    fn answer_for(&mut self, id: usize, defop: usize, fresh: &HashMap<usize, Type>) {
        let variables = self.scoped.defops[defop].variables.clone();
        for variable in variables.clone() {
            let of = fresh[&variable];
            self.soon(Later::NoFunction { of, node: id });
        }
        for variable in variables.clone() {
            let of = fresh[&variable];
            for &interface in &self.scoped.variables[variable].needs {
                self.soon(Later::Needs {
                    interface,
                    of,
                    node: id,
                });
            }
        }
        for variable in variables {
            if self.scoped.variables[variable].of_texels {
                let of = fresh[&variable];
                self.soon(Later::Texel { of, node: id });
            }
        }
    }

    /// A call of a definition or of a method, whose arguments fit in number (DEFOP-02, IFACE-11).
    pub(super) fn call(&mut self, id: usize, defop: usize, args: &[usize]) -> Type {
        let of = &self.scoped.defops[defop];
        let Some((interface, _)) = of.method.filter(|_| of.is_lifted) else {
            return self.call_as(id, defop, args, of.is_lifted);
        };
        let given: Vec<(Type, &Declared)> = args
            .iter()
            .zip(&of.types)
            .filter(|&(&arg, _)| !self.scoped.is_default(arg))
            .map(|(&arg, of)| (self.typ(arg), of))
            .collect();
        let of_the_instance = Declared::Variable(of.variables.start);
        let values = given.iter().filter(|&&(_, of)| *of == of_the_instance);
        let values = values.map(|&(of, _)| of).collect();
        let nodes = args.iter().copied();
        let nodes = nodes.filter(|&arg| !self.scoped.is_default(arg));
        let given = given.iter().map(|&(of, _)| of).zip(nodes).collect();
        self.call_of_a_method(id, interface, given, values)
    }

    /// A call of a method that takes and gives texel types alone, where the type of the instance is one: over a
    /// raster without an instance of its own it is lifted, where there is one, that comes first (IFACE-36,
    /// RASTER-32). The `values` are those whose type says which instance it is.
    pub(super) fn call_of_a_method(
        &mut self,
        id: usize,
        interface: usize,
        args: Vec<(Type, usize)>,
        values: Vec<Type>,
    ) -> Type {
        self.only_beside_texels(&args, values.clone());
        let of = &self.scoped.interfaces[interface];
        let mut instances = of.instances.keys();
        if !of.is_like_a_hole && !instances.any(|of| matches!(of, Declared::Raster(..))) {
            return self.method_as(id, true);
        }
        let out = self.types.left(self.line(id), Left::Waits);
        self.soon(Later::Method {
            interface,
            values,
            node: id,
            out,
        });
        out
    }

    pub(super) fn which_method(
        &mut self,
        interface: usize,
        values: &[Type],
        node: usize,
        out: Type,
    ) {
        let values: Vec<(Type, bool)> = (values.iter())
            .map(|&value| (value, self.types.has_any(value)))
            .collect();
        let of = &self.scoped.interfaces[interface];
        let mut rasters = of.instances.keys().filter_map(|of| match of {
            Declared::Raster(of, _) => Some(Name::Raster(*of)),
            _ => None,
        });
        let has_one = |&(value, is_open): &(Type, bool)| match self.types.written(value) {
            Some(value) => {
                matches!(value, Declared::Raster(..)) && of.instances.contains_key(&value)
                    || (self.scoped).is_maybe_given(&of.name, &self.scoped.written(&value))
            }
            // What stands for a hole in it may be the one of an instance (TYPE-07).
            None => {
                is_open && rasters.any(|of| self.types.name(value) == Some(of))
                    || self.scoped.is_maybe_given(&of.name, &of.name)
            }
        };
        let lifts = !values.iter().any(has_one);
        let of = self.method_as(node, lifts);
        self.becomes(of, out, node);
    }

    fn method_as(&mut self, id: usize, lifts: bool) -> Type {
        match &self.scoped.roles[id] {
            Role::Call { defop, args, .. } => self.call_as(id, *defop, args, lifts),
            _ => self.mixed(id, lifts),
        }
    }

    /// Each argument has the type of its parameter, or its texel has where the call `lifts`. A type variable at
    /// an argument that does not fit stands for nothing the call may be asked for.
    fn call_as(&mut self, id: usize, defop: usize, args: &[usize], lifts: bool) -> Type {
        let of = &self.scoped.defops[defop];
        let fresh = self.instantiate(id, defop);
        let (mut known, mut given) = (fresh.clone(), Vec::new());
        let mut wanted = Vec::new();
        for (&arg, declared) in args.iter().zip(&of.types) {
            if !self.scoped.is_default(arg) {
                given.push((self.typ(arg), arg));
                wanted.push(declared);
            }
        }
        for (&(mut got, arg), declared) in given.iter().zip(wanted) {
            let signed = self.declared(declared);
            let want = self.types.substituted(signed, &fresh);
            if lifts {
                got = self.types.texel_view(got);
            }
            if !self.expect(want, got, arg, MISFIT) {
                let variables = of.variables.clone();
                known.extend(variables.filter(|&v| declared.holds(v)).map(|v| (v, ANY)));
            }
        }
        self.answer_for(id, defop, &known);
        let is_a_value = |&(of, _): &(Type, usize)| self.types.shape(of) == Shape::One;
        let all_are_values = given.iter().all(is_a_value);
        let mut signature = of.types.iter().chain([&of.result]);
        let mut is_untyped = |of: &Declared| {
            let of = self.declared(of);
            self.carries(of, Types::is_any)
        };
        if lifts && !all_are_values && signature.any(&mut is_untyped) {
            // Whether a type that only the library knows is one of texels, the checker does not know (FIND-03).
            return ANY;
        }
        let result = self.declared(&of.result);
        let result = self.types.substituted(result, &known);
        match lifts {
            true => self.per_texel(result, &given, id),
            false => result,
        }
    }

    /// A call whose arguments do not fit (DEFOP-34): each is looked at for itself (FIND-16), and the result
    /// is what the signature says, but any where a type variable stands.
    pub(super) fn call_that_misses(&mut self, id: usize, defop: usize, args: &[usize]) -> Type {
        self.miscalled(id, args);
        // What its type variables stand for stays open.
        self.instantiate(id, defop);
        let of = &self.scoped.defops[defop];
        let result = self.declared(&of.result);
        let unknown = of.variables.clone().map(|variable| (variable, ANY));
        self.types.substituted(result, &unknown.collect())
    }

    /// The bare name of a definition is a function of its positional parameters (FN-16); with a named one
    /// that has no default it fits no type of a function (FN-20).
    pub(super) fn bare(&mut self, id: usize, defop: usize) -> Type {
        let of = &self.scoped.defops[defop];
        let positional = of.positional();
        if of.defaults[positional..].contains(&None) {
            self.report(MISFIT, self.line(id));
            return ANY;
        }
        let fresh = self.instantiate(id, defop);
        self.answer_for(id, defop, &fresh);
        let mut types = |of: &Declared| {
            let signed = self.declared(of);
            self.types.substituted(signed, &fresh)
        };
        let params: Vec<Type> = of.types[..positional].iter().map(&mut types).collect();
        let result = types(&of.result);
        self.types.function(&params, result)
    }
}
