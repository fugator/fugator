//! What computes over texels as over values (RASTER-30, RASTER-31, LIB-59): it sees of a raster the type of
//! its texels, and gives a raster where it takes one. Where a type is open, the value may still be either, and
//! what the type of its texels is, is known before that ([`super::types::Types::texel_view`]).
//!
//! A value on the GPU without a dimension stands where a value of the CPU does only in a GPU body (GPU-79).
//! That the two have met at a place, the checker notes there; whether that is wrong, the GPU bodies say once
//! all types are known ([`super::places`]).

use std::collections::HashSet;

use super::types::{ANY, Name, STRING, Shape, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::part::FAULT;
use crate::scope::{Dimensions, Holder, Role};

/// How deep a type may be of which one use in a GPU body takes each part from either side.
const DEEPEST: usize = 256;

impl Checker<'_, '_> {
    /// Values as something sees them that computes over texels: each with the type of one texel.
    pub(super) fn seen_as_texels(&mut self, args: &[(Type, usize)]) -> Vec<(Type, usize)> {
        let seen = |&(of, node): &(Type, usize)| (self.types.texel_view(of), node);
        args.iter().map(seen).collect()
    }

    /// The type of this call, whose value for one texel each has the type `texel`: a raster where an argument
    /// is one, and of its dimensions, for another raster beside it has as many or none (RASTER-26).
    pub(super) fn per_texel(&mut self, texel: Type, args: &[(Type, usize)], node: usize) -> Type {
        let mut shapes = args.iter().map(|&(of, _)| self.types.shape(of));
        if shapes.all(|of| of == Shape::One) {
            return texel;
        }
        self.lifts.insert(node);
        let out = self.types.maybe_lifted(self.line(node), texel);
        self.soon(Later::PerTexel {
            texel,
            args: args.iter().map(|&(of, _)| of).collect(),
            node,
            out,
        });
        out
    }

    /// Whether a texture or a volume is among these.
    pub(super) fn has_an_image(&self, args: &[Type]) -> bool {
        args.iter().any(|&of| self.types.has_sides(of))
    }

    /// Those of which it is open whether they are rasters.
    pub(super) fn open_shapes(&self, args: &[Type]) -> Vec<u32> {
        let open = args
            .iter()
            .filter(|&&of| self.types.shape(of) == Shape::Open);
        open.filter_map(|&of| self.types.root(of)).collect()
    }

    /// Whether the arguments hold a raster is known, or that one is a texture or a volume.
    pub(super) fn lifted(&mut self, texel: Type, args: &[Type], node: usize, out: Type) {
        let rasters = args.iter().filter_map(|&of| match self.types.shape(of) {
            Shape::Raster(of) => Some(of),
            _ => None,
        });
        // Of two with different dimensions the finding is another one (RASTER-26).
        let widest = rasters.max();
        let is_known = widest.is_some_and(Dimensions::has_sides)
            || !args.iter().any(|&of| self.types.is_any(of));
        if is_known {
            let of = widest.map_or(texel, |over| self.types.raster(over, texel));
            self.becomes(of, out, node);
        } else if let Some(v) = self.types.root(out) {
            // A hole may be a raster; what is known of the texels stays.
            self.types.bind(v, ANY);
        }
    }

    /// A call is lifted only where it takes and gives texel types alone (RASTER-31): a raster beside a value of
    /// another type is wrong.
    pub(super) fn only_beside_texels(&mut self, args: &[(Type, usize)], values: Vec<Type>) {
        let mut shapes = args.iter().map(|&(of, _)| self.types.shape(of));
        if !shapes.all(|of| of == Shape::One) {
            let args = args.to_vec();
            self.soon(Later::BesideTexels { args, values });
        }
    }

    pub(super) fn beside_texels(&mut self, args: &[(Type, usize)], values: &[Type]) {
        let mut is_beside_another = false;
        for &of in values {
            let texel = self.types.texel_view(of);
            is_beside_another |= !self.is_a_texel_type(texel);
        }
        for &(of, node) in args {
            if is_beside_another && matches!(self.types.shape(of), Shape::Raster(_)) {
                self.report(MISFIT, self.line(node));
                if args
                    .iter()
                    .any(|&(_, arg)| self.tree.keyword(arg).is_some())
                {
                    // The model takes the keyword for the name of an argument and does not find the raster.
                    self.unstated.get_or_insert(FAULT);
                }
            }
        }
    }

    /// Whether the texels of a raster can have the type (RASTER-90): in the body of a definition, a type variable
    /// too that its signature puts behind that of a raster (RASTER-88). What is open is no other type yet.
    pub(super) fn is_a_texel_type(&self, of: Type) -> bool {
        match self.types.name(of) {
            None => true,
            Some(Name::Rigid(variable)) => self.scoped.variables[variable].of_texels,
            Some(_) => self.is_held(Holder::Raster, of),
        }
    }

    /// Whether this holds values of the type.
    pub(super) fn is_held(&self, by: Holder, of: Type) -> bool {
        let written = self.types.written(of);
        self.types.is_any(of) || written.is_some_and(|of| self.scoped.is_held(by, &of))
    }

    /// What stands as the texels of a raster at this node has a texel type (GPU-84). What the delegate of a
    /// `generate` gives as a `String` or a list, is looked at once all types are known.
    pub(super) fn only_texels(&mut self, of: Type, node: usize) {
        let waits = matches!(self.scoped.roles[node], Role::Generate { .. })
            && (self.types.now(of) == STRING || self.types.name(of) == Some(Name::List));
        if !waits && !self.is_a_texel_type(of) {
            self.unfit(of, MISFIT, self.line(node));
        }
    }

    /// The type a use in a GPU body wants of a name: there a `T` is a `(GpuValue T)` too, and what another use
    /// on the top level may still fix is which of the two it is (GPU-79). Where the type of the use is open, it
    /// is not known yet whether it is a texture or a volume, which the name then takes as it is.
    pub(super) fn on_either_side(&mut self, want: Type, node: usize) -> Type {
        self.on_either_side_in(want, node, 0)
    }

    fn on_either_side_in(&mut self, want: Type, node: usize, depth: usize) -> Type {
        let (want, line) = (self.types.now(want), self.line(node));
        let args = self.types.args(want).to_vec();
        match (want, self.types.shape(want)) {
            _ if want == ANY => want,
            (_, Shape::Raster(of)) if of.has_sides() => want,
            (_, Shape::Raster(_)) => self.types.one_or_raster(line, args[0], true),
            (Type::Var(_), Shape::One) => want,
            (Type::Var(_), _) => {
                let texel = self.types.texel_view(want);
                let either = self.types.one_or_raster(line, texel, false);
                self.soon(Later::Images { want, either, node });
                either
            }
            _ if args.is_empty() => self.types.one_or_raster(line, want, true),
            _ if depth > DEEPEST => want,
            _ => {
                let args: Vec<Type> = args
                    .into_iter()
                    .map(|of| self.on_either_side_in(of, node, depth + 1))
                    .collect();
                let name = self.types.name(want).expect("it has arguments");
                self.types.made(name, &args)
            }
        }
    }

    pub(super) fn is_an_image(&mut self, want: Type, either: Type, node: usize) {
        if self.has_an_image(&[want, either]) {
            self.expect(either, want, node, MISFIT);
        }
    }

    /// What nothing has shown to be a raster is one value of the CPU. In a `fn` that nobody uses it stays
    /// either: no call says what a parameter is, and nothing more follows from it.
    pub(super) fn one_value(&mut self) {
        if !self.types.has_texels() {
            return;
        }
        // Of what a name that nobody uses is, the second look knows what may run.
        let never_run = self
            .keeps_what_is_shared
            .then(|| self.in_unused_functions());
        let (mut unused, mut used) = (Vec::new(), HashSet::new());
        for binding in 0..self.own.len() {
            let Some(own) = self.own[binding] else {
                continue;
            };
            let open = self.types.open_rasters(own);
            let form = self.scoped.bindings[binding].form();
            let is_unused = match &never_run {
                Some(never_run) => never_run[form],
                None => self.is_unused(form),
            };
            match is_unused {
                true => unused.extend(open),
                false => used.extend(open),
            }
        }
        self.shares_an_open_type |= unused.iter().any(|v| used.contains(v));
        if self.keeps_what_is_shared {
            unused.retain(|v| !used.contains(v));
        }
        for v in unused {
            self.types.bind(v, ANY);
        }
        self.run_waiting();
        // What a check that waits is about to say comes last, where the types of a tick are looked for.
        let mut before = Vec::new();
        while self.meets_again {
            let given: HashSet<u32> = self.given_later();
            let mut open = self.open_rasters_seen();
            open.retain(|v| !given.contains(v));
            if open.is_empty() || open == before {
                break;
            }
            self.are_values(&open);
            self.meet_again();
            before = open;
        }
        let open = self.open_rasters_seen();
        self.are_values(&open);
    }

    fn open_rasters_seen(&mut self) -> Vec<u32> {
        let mut open = Vec::new();
        for &node in &self.seen {
            open.extend(self.types.open_rasters(self.typ(node)));
        }
        open
    }

    fn are_values(&mut self, open: &[u32]) {
        for &v in open {
            if let Some(texel) = self.types.open_texel(Type::Var(v))
                && self.types.root(Type::Var(v)) == Some(v)
            {
                self.types.unify(Type::Var(v), texel);
                self.run_waiting();
            }
        }
    }
}
