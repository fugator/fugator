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
            }
        }
    }

    /// Whether the texels of a raster can have the type (RASTER-90): in the body of a definition, a type variable
    /// too that its signature puts behind that of a raster (RASTER-88). What is open is no other type yet.
    pub(super) fn is_a_texel_type(&mut self, of: Type) -> bool {
        match self.types.name(of) {
            None => true,
            Some(Name::Rigid(variable)) => self.scoped.variables[variable].of_texels,
            Some(_) => self.is_held(Holder::Raster, of),
        }
    }

    /// Whether this holds values of the type.
    pub(super) fn is_held(&mut self, by: Holder, of: Type) -> bool {
        let written = self.types.written(of);
        // A type that the program does not name yet may be held everywhere (TYPE-35).
        let is_open = self.types.is_any(of) || self.types.name(of) == Some(Name::New);
        if is_open {
            return true;
        }
        written.is_some_and(|of| self.scoped.is_held(by, &of))
    }

    /// What stands as the texels of a raster at this node has a texel type (GPU-84). What the delegate of a
    /// `generate` gives as a `String` or a list, is looked at once all types are known.
    pub(super) fn only_texels(&mut self, of: Type, node: usize) {
        let waits = matches!(self.scoped.roles[node], Role::Generate { .. })
            && (self.types.now(of) == STRING || self.types.name(of) == Some(Name::List));
        if !waits && !self.is_a_texel_type(of) {
            self.report(MISFIT, self.line(node));
        }
    }

    /// The type a use in a GPU body wants of a name: there a `T` is a `(GpuValue T)` too, and what another use
    /// on the top level or a call may still fix is which of the two it is (GPU-79). Where the type of the use is
    /// open, it is not known yet whether it is a texture or a volume, which the name then takes as it is.
    pub(super) fn on_either_side(&mut self, want: Type, node: usize) -> Type {
        self.on_either_side_in(want, node, 0)
    }

    fn on_either_side_in(&mut self, of: Type, node: usize, depth: usize) -> Type {
        let (want, line) = (self.types.now(of), self.line(node));
        let args = self.types.args(want).to_vec();
        match (want, self.types.shape(want)) {
            _ if want == ANY => of,
            (_, Shape::Raster(over)) if over.has_sides() => of,
            (_, Shape::Raster(_)) => self.types.one_or_raster(line, args[0], true),
            (Type::Var(_), Shape::One) => of,
            (Type::Var(_), _) => {
                let texel = self.types.texel_view(want);
                let either = self.types.one_or_raster(line, texel, false);
                self.soon(Later::Images { want, either, node });
                self.at_end.push(Later::AsTheName { want, either, node });
                either
            }
            // The place that fixed it stays known.
            _ if args.is_empty() => self.types.one_or_raster(line, of, true),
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
        if self.types.is_any(either) || self.has_an_image(&[want, either]) {
            self.expect(either, want, node, MISFIT);
        }
    }

    /// No other use has said what this one in a GPU body takes of the name: the name does; or what stands in a hole says it,
    /// and then it is one value (TYPE-35).
    pub(super) fn no_other_says_it(&mut self, want: Type, either: Type, node: usize) {
        if self.hangs_on_a_hole(want) {
            self.soon(Later::OneSays { want, either, node });
        } else if self.types.has_open(want) {
            self.expect(either, want, node, MISFIT);
        }
    }

    /// Something has said it now, for the use or for the name. What the name of a parameter is that nobody gives anything may
    /// lie on either side (GPU-79).
    pub(super) fn one_says_it(&mut self, want: Type, either: Type, node: usize) {
        let mut uses = self.scoped.uses.iter();
        let binding = uses.find(|of| of.node == node).map(|of| of.binding);
        let is_alone = binding.is_some_and(|binding| self.only_unused()[binding]);
        let want = match self.types.root(want).is_none() && is_alone {
            true => self.on_either_side(want, node),
            false => want,
        };
        self.expect(either, want, node, MISFIT);
    }

    /// What nothing has shown to be a raster is one value of the CPU, first in the names in use: their uses say what they are
    /// (TYPE-02). A parameter of a `fn` that nobody uses stays either: no call says what it is, and nothing more follows
    /// from it. What a wrong use left open, nothing else fixes (TYPE-20).
    pub(super) fn one_value(&mut self) {
        let spoiled = std::mem::take(&mut self.spoiled);
        if !self.types.has_texels() {
            let open = spoiled.iter().flat_map(|&of| self.types.open(of));
            let open = open.collect::<Vec<u32>>().into_iter().map(Type::Var);
            let mut open: Vec<Type> = open.collect();
            open.retain(|&of| matches!(self.types.shape(of), Shape::Open));
            return self.give_up(&open);
        }
        let spoiled = spoiled.into_iter().flat_map(|of| self.types.open(of));
        let spoiled: Vec<u32> = spoiled.collect();
        let texels = spoiled.iter().map(|&v| self.types.open_texel(Type::Var(v)));
        let texels: Vec<Option<Type>> = texels.collect();
        self.spoiled = spoiled.iter().copied().map(Type::Var).collect();
        let in_use = self.said_in_use();
        self.spoiled.clear();
        self.are_values(&in_use);
        if !self.of_nobody().is_empty() {
            // What stays open there takes no number from them (NUM-08).
            let numbers: Vec<Type> = in_use.into_iter().map(Type::Var).collect();
            self.are_ints(&numbers, None);
        }
        for v in self.never_said() {
            self.types.bind(v, ANY);
        }
        self.run_waiting();
        for (v, texel) in spoiled.into_iter().zip(texels) {
            let of = Type::Var(v);
            let one = self.types.open_texel(of).or(texel).unwrap_or(of);
            if matches!(self.types.shape(one), Shape::Open) {
                self.give_up(&[of]);
            }
        }
        let open = self.open_rasters_seen();
        self.are_values(&open);
    }

    /// Every type that a name or a field has at all its uses, with the binding of that name.
    fn own_types(&self) -> Vec<(usize, Type)> {
        let own = self.own.iter().enumerate();
        let own = own.filter_map(|(binding, own)| Some((binding, (*own)?)));
        let of_fields = self.own_of_fields.iter().map(|of| (of.binding, of.own));
        own.chain(of_fields).collect()
    }

    /// What the names in use leave open, but for what lies in the type of a name that already has a finding.
    pub(super) fn said_in_use(&mut self) -> Vec<u32> {
        let spoiled = self.open_in(&self.spoiled.clone());
        let is_alone = self.only_unused();
        let mut in_use = Vec::new();
        for (binding, own) in self.own_types() {
            if !is_alone[binding] {
                in_use.extend(self.types.open(own));
            }
        }
        in_use.retain(|v| !spoiled.contains(v));
        in_use
    }

    /// The forms `fn` that nobody uses (FN-08).
    pub(super) fn of_nobody(&self) -> HashSet<usize> {
        let is_exempt = |&(_, owner): &(usize, usize)| self.wanted[owner].is_none();
        let exempt = self.scoped.functions.iter().filter(|of| is_exempt(of));
        let exempt = exempt.map(|&(form, _)| form);
        let of_nobody = self.scoped.functions_of_nobody.iter().copied();
        exempt.chain(of_nobody).collect()
    }

    /// What the parameters of a `fn` that nobody uses leave open, and what else in it has no type for its texel.
    pub(super) fn never_said(&mut self) -> Vec<u32> {
        let exempt = self.of_nobody();
        let mut either = Vec::new();
        for (binding, own) in self.own_types() {
            let form = self.scoped.bindings[binding].form();
            if self.is_unused(form) {
                let mut open = self.types.open_rasters(own);
                open.retain(|&v| {
                    let texel = self.types.open_texel(Type::Var(v));
                    exempt.contains(&form) || texel.is_some_and(|of| self.types.is_open(of))
                });
                either.extend(open);
            }
        }
        either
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
