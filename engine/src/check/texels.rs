//! Rasters with their types (`67-rasters`). The rules give the forms of rasters no signature, and what the
//! checker finds rests on none ([`super::raster`]). But a tick must know before it computes that a size is a
//! size and that each texel is a number or a `Bool`. So the engine types a program without an error once more,
//! and here a raster has its dimensions and the type of its texels, a place that of its raster, and what is
//! lifted over rasters gives one (RASTER-30, RASTER-31, RASTER-35). Where something does not fit then, the
//! engine stops, as the model does once it comes there (box `raster-signatures`).
//!
//! A value on the GPU without a dimension has the type of its texel here; on which side it lies says
//! [`super::sides`].

use super::raster::SIGNATURES;
use super::types::{ANY, BOOL, FLOAT, INT, Left, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::library::Vector;
use crate::op::Op;
use crate::part::LIBRARY;
use crate::reading::Filter;
use crate::scope::{Dimensions, Role};

/// Values with their types, each with the expression that gives it.
type Given = Vec<(Type, usize)>;

impl Checker<'_, '_> {
    /// Whether this way through the program gives rasters their types.
    pub(super) fn types_rasters(&self) -> bool {
        self.known.is_some_and(|known| known.rasters)
    }

    /// A form of rasters: it waits until the type of what it computes over is known.
    pub(super) fn typed_raster(&mut self, id: usize) -> Type {
        let out = self.types.left(self.line(id), Left::Waits);
        self.soon(Later::Raster { node: id, out });
        out
    }

    /// What must be known before the form at this node has its type.
    pub(super) fn needed_of_a_raster(&self, node: usize) -> Vec<Type> {
        match &self.scoped.roles[node] {
            Role::SizeOf(raster) | Role::Texel { raster, .. } => vec![self.typ(*raster)],
            Role::Generate { size, .. } => vec![self.typ(*size)],
            Role::Select(args) => args.iter().map(|&arg| self.typ(arg)).collect(),
            _ => Vec::new(),
        }
    }

    /// The type of a form of rasters.
    pub(super) fn raster_form(&mut self, node: usize) -> Type {
        match self.scoped.roles[node] {
            Role::Rel(k) => {
                self.expect(FLOAT, self.typ(k), k, MISFIT);
                self.types.atom(Name::Size(Dimensions::Two))
            }
            Role::Sides(ref sides) => {
                for &side in sides {
                    self.expect(INT, self.typ(side), side, MISFIT);
                }
                self.types.atom(Name::Size(dimensions(sides.len())))
            }
            Role::SizeOf(raster) => match self.types.name(self.typ(raster)) {
                Some(Name::Raster(of)) => self.types.atom(Name::Size(of)),
                _ => self.no_raster(raster),
            },
            Role::Generate { size, delegate } => self.generated(size, delegate),
            Role::Select([condition, a, b]) => {
                let args = [condition, a, b].map(|arg| (self.typ(arg), arg));
                let (over, texels) = self.lifting(&args);
                self.expect(BOOL, texels[0].0, condition, MISFIT);
                self.expect(texels[1].0, texels[2].0, b, MISFIT);
                self.soon(Later::Texel { of: texels[1].0 });
                self.lifted(over, texels[1].0)
            }
            Role::Texel { raster, place, how } => {
                let Some(Name::Raster(over)) = self.types.name(self.typ(raster)) else {
                    return self.no_raster(raster);
                };
                let texel = self.types.args(self.typ(raster))[0];
                let place_of = self.types.atom(Name::Vector(Vector {
                    of_int: how.filter == Filter::None,
                    count: count(over),
                }));
                self.expect(place_of, self.typ(place), place, MISFIT);
                if how.filter == Filter::Linear {
                    self.expect(FLOAT, texel, raster, MISFIT); // GPU-40
                }
                texel
            }
            _ => unreachable!("a form of rasters"),
        }
    }

    /// What stands here is not of the type that the form needs.
    fn no_raster(&mut self, node: usize) -> Type {
        self.report(MISFIT, self.line(node));
        ANY
    }

    /// A raster of the texels that the delegate gives from their places (RASTER-09).
    fn generated(&mut self, size: usize, delegate: usize) -> Type {
        let Some(Name::Size(over)) = self.types.name(self.typ(size)) else {
            return self.no_raster(size);
        };
        let place = self.types.atom(Name::Place(over));
        let texel = self.types.var(self.line(delegate));
        let wanted = self.types.function(&[place], texel);
        self.expect(wanted, self.typ(delegate), delegate, MISFIT);
        self.soon(Later::Texel { of: texel });
        self.types.made(Name::Raster(over), &[texel])
    }

    /// The dimensions of the rasters among these values, where one is a raster, and the values with the texels
    /// of each raster in its place.
    fn lifting(&mut self, args: &[(Type, usize)]) -> (Option<Dimensions>, Given) {
        let (mut over, mut texels) = (None, Vec::new());
        for &(of, node) in args {
            let Some(Name::Raster(dimensions)) = self.types.name(of) else {
                texels.push((of, node));
                continue;
            };
            if *over.get_or_insert(dimensions) != dimensions {
                self.report(MISFIT, self.line(node)); // RASTER-22
            }
            texels.push((self.types.args(of)[0], node));
        }
        if over.is_some() {
            for &(of, _) in &texels {
                self.soon(Later::Texel { of });
            }
        }
        (over, texels)
    }

    /// What is lifted over rasters of these dimensions gives one of them.
    fn lifted(&mut self, over: Option<Dimensions>, texel: Type) -> Type {
        match over {
            Some(over) => self.types.made(Name::Raster(over), &[texel]),
            None => texel,
        }
    }

    /// Whether one of these values is a raster with dimensions.
    pub(super) fn has_a_raster(&self, args: &[(Type, usize)]) -> bool {
        args.iter()
            .any(|&(of, _)| matches!(self.types.name(of), Some(Name::Raster(_))))
    }

    /// `<`, `=`, `not` and `mod`, each over texels as over values (RASTER-30).
    pub(super) fn over_texels(&mut self, node: usize, op: Op, args: &[(Type, usize)]) -> Type {
        let (over, texels) = self.lifting(args);
        let of = self.of_the_eight(node, op, &texels);
        self.lifted(over, of)
    }

    /// The same of a call that computes from the left.
    pub(super) fn lifted_call(&mut self, call: &super::operators::Call) -> Type {
        let (over, args) = self.lifting(&call.args);
        let call = super::operators::Call {
            args,
            ..call.clone()
        };
        let of = self.typed_call(&call);
        self.lifted(over, of)
    }

    /// The arguments that a call of a definition writes, each with its type and that of its parameter.
    fn written_args(&mut self, node: usize) -> (Given, Vec<Type>) {
        let Role::Call { defop, args, .. } = &self.scoped.roles[node] else {
            unreachable!("a call of a definition")
        };
        let types = &self.scoped.defops[*defop].types;
        let (mut given, mut wanted) = (Vec::new(), Vec::new());
        for (&arg, declared) in args.iter().zip(types) {
            if !self.scoped.is_default(arg) {
                given.push((self.typ(arg), arg));
                wanted.push(self.declared(declared));
            }
        }
        (given, wanted)
    }

    /// The types that must be known before a call that may be lifted has its own.
    pub(super) fn args_of_a_call(&mut self, node: usize) -> Vec<Type> {
        let (given, _) = self.written_args(node);
        given.into_iter().map(|(of, _)| of).collect()
    }

    /// A call of a definition whose parameters and result are texels: lifted where an argument is a raster
    /// (RASTER-31).
    pub(super) fn may_be_lifted(&mut self, node: usize) -> Type {
        let Role::Call { defop, .. } = self.scoped.roles[node] else {
            unreachable!("a call of a definition")
        };
        let (given, wanted) = self.written_args(node);
        let (over, texels) = self.lifting(&given);
        for (want, (got, arg)) in wanted.into_iter().zip(texels) {
            self.expect(want, got, arg, MISFIT);
        }
        let result = self.declared(&self.scoped.defops[defop].result);
        self.lifted(over, result)
    }

    /// What a raster holds for each texel is a number or a `Bool` (RASTER-09).
    pub(super) fn is_a_texel(&mut self, of: Type) {
        if self.types.vector(of).is_some() {
            self.leave_open(LIBRARY);
        } else if !(self.types.is_number(of) || self.types.now(of) == BOOL) {
            self.leave_open(SIGNATURES);
        }
    }

    /// A `readback` reads the texel of a value on the GPU, whose type its start value has (GPU-51, GPU-58),
    /// or the elements of a pool (GPU-71). What it gives of a raster, the library says.
    pub(super) fn read_there(&mut self, read: Type, cell: Type) {
        let read = match self.types.name(read) {
            Some(Name::Raster(_)) => return self.leave_open(LIBRARY),
            Some(Name::Pool) => {
                let element = self.types.args(read)[0];
                self.types.list(element)
            }
            _ => read,
        };
        if !self.types.unify(cell, read) {
            self.leave_open(SIGNATURES);
        }
    }

    /// The field of a place (RASTER-10, RASTER-11).
    pub(super) fn field_of_a_place(&mut self, over: Dimensions, field: &str) -> Option<Type> {
        let of_int = match (field, over) {
            ("px" | "size", _) => true,
            ("uv", Dimensions::Two) | ("uvw", Dimensions::Three) => false,
            _ => return None,
        };
        let count = count(over);
        Some(self.types.atom(Name::Vector(Vector { of_int, count })))
    }
}

/// The dimensions of a size with so many sides.
fn dimensions(sides: usize) -> Dimensions {
    match sides {
        3 => Dimensions::Three,
        _ => Dimensions::Two,
    }
}

/// How many sides a size of these has.
fn count(of: Dimensions) -> usize {
    match of {
        Dimensions::Zero => 0,
        Dimensions::Two => 2,
        Dimensions::Three => 3,
    }
}
