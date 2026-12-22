//! Rasters (`67-rasters`, `66-gpu`): the types of `rel`, `vox`, `size-of` and `generate`, of the place
//! `p` a delegate gets, and the findings that need them: a raster as a condition (GPU-30, RASTER-41)
//! and a `String` in a GPU body (GPU-41).
//!
//! No rule gives the forms of rasters a signature, and the model lets their values stand beside
//! every type (box `raster-signatures` of `67-rasters`, which the package #361 asks). The engine
//! gives them the types that the values have which the rules name: a size of two or three
//! dimensions (RASTER-04), a raster with one type of texel, a place with its fields (RASTER-10,
//! RASTER-11). Where such a type does not fit it reports nothing and stops for
//! [`RASTER_TYPES`], and for [`LIFTED`] where an operator meets a raster (RASTER-29).

use std::collections::{BTreeSet, HashSet};

use super::later::Later;
use super::types::{Number, ShapeKind, Type};
use super::{Checker, Given, Node, UNSEEN};
use crate::Finding;
use crate::part::LIBRARY;
use crate::scope::{Dimensions, RASTER_TYPES, Role};

/// The reason to stop where an operator computes for each texel of a raster (RASTER-29).
pub(super) const LIFTED: &str = "lifting";

impl Checker<'_, '_> {
    /// `(rel k)` and `(vox x y z)`: a size of two or of three dimensions (RASTER-04), from a
    /// `Float` (RASTER-18) or from three `Int` (RASTER-20).
    pub(super) fn check_size(
        &mut self,
        sides: &[usize],
        kind: Number,
        dimensions: Dimensions,
    ) -> Node {
        for &side in sides {
            if let Given::Typed(of) = self.known[side].given {
                self.later.push(Later::Side { of, kind });
            }
        }
        self.over(sides, Type::Size(dimensions))
    }

    /// `(size-of r)`: the size of a raster.
    pub(super) fn check_size_of(&mut self, raster: usize) -> Node {
        let dimensions = match self.now(self.known[raster].given) {
            Given::Typed(of) => match self.types.as_raster(of) {
                Some((dimensions, _)) => dimensions,
                None => {
                    self.no_signature(of);
                    0
                }
            },
            _ => 0,
        };
        self.over(&[raster], Type::Size(dimensions))
    }

    /// `(generate size delegate)`: a raster of what the delegate gives for each place (RASTER-09).
    pub(super) fn check_generate(&mut self, id: usize, size: usize, delegate: usize) -> Node {
        let line = self.line(id);
        let of_size = match self.now(self.known[size].given) {
            Given::Typed(Type::Size(dimensions)) => dimensions,
            Given::Typed(of) => {
                self.no_signature(of);
                0
            }
            _ => 0,
        };
        if of_size == 0 {
            self.open.get_or_insert(RASTER_TYPES);
        }
        let mut texel = None;
        if let Given::Typed(of) = self.now(self.known[delegate].given) {
            let function = self.types.as_function(of);
            match function.map(|(params, result)| (params.to_vec(), result)) {
                Some((params, result)) => {
                    if params.len() != 1 {
                        self.open.get_or_insert(RASTER_TYPES);
                    }
                    if let Some(&place) = params.first() {
                        self.unify(place, Type::Place(of_size));
                    }
                    self.later.push(Later::Texel { of: result });
                    texel = Some(result);
                }
                None => self.unstated(RASTER_TYPES),
            }
        }
        let texel = texel.unwrap_or_else(|| {
            let open = self.types.var(line);
            self.types.spoil(open);
            open
        });
        let raster = self.types.raster(of_size, texel);
        self.over(&[size, delegate], raster)
    }

    /// A form over these arguments, whose value has this type.
    fn over(&mut self, args: &[usize], of: Type) -> Node {
        let mut node = Node {
            given: Given::Typed(of),
            ..UNSEEN
        };
        for &k in args {
            node.take(self.known[k]);
        }
        node
    }

    /// An argument of a form of rasters that is of another type than its values have there. Where
    /// nothing has fixed a part of it, no rule says whether that is a finding (TYPE-13). A type that
    /// a finding has touched says nothing more.
    fn no_signature(&mut self, of: Type) {
        if let Type::Var(v) = self.types.now(of)
            && self.types.vars[v].spoiled
        {
            return;
        }
        let mut open = Vec::new();
        self.types.open(of, &mut HashSet::new(), &mut open);
        if open.is_empty() {
            self.open.get_or_insert(RASTER_TYPES);
        } else {
            self.unstated(RASTER_TYPES);
        }
    }

    /// The type of a parameter of the `fn` that a `generate` computes with: the place of a texel
    /// (RASTER-09), none for another `fn`.
    pub(super) fn place(&self, param: usize) -> Option<Type> {
        self.places.get(&param).map(|&d| Type::Place(d))
    }

    /// What a field path gives on a value of this type, where it is one of rasters: `p.px` and
    /// `p.size` have an `Int` for each direction (RASTER-10), `p.uv` in a texture and `p.uvw` in a
    /// volume a `Float` (RASTER-11). None for every other type.
    pub(super) fn field_of_a_raster(&mut self, of: Type, path: &str) -> Option<Given> {
        let dimensions = match of {
            Type::Place(dimensions) => dimensions,
            // The field of a parameter: whether it is one of a place, the type tells too late.
            Type::Var(_) if !self.places.is_empty() => {
                self.unstated(RASTER_TYPES);
                return Some(Given::Spoiled(None));
            }
            _ if self.of_rasters(of) => {
                self.open.get_or_insert(RASTER_TYPES);
                return Some(Given::Spoiled(None));
            }
            _ => return None,
        };
        let mut fields = path.split('.').skip(1);
        let kind = match (fields.next(), dimensions) {
            (Some("px" | "size"), _) => Some(Number::Int),
            (Some("uv"), 0 | 2) | (Some("uvw"), 0 | 3) => Some(Number::Float),
            _ => None,
        };
        let direction = fields.next();
        let known = matches!(
            (direction, dimensions),
            (Some("x" | "y"), _) | (Some("z"), 0 | 3)
        );
        match kind {
            // The vector as a whole is one of the library (LIB-30).
            Some(_) if direction.is_none() => self.open.get_or_insert(LIBRARY),
            Some(kind) if known && fields.next().is_none() => {
                let group = self.numbers.lent(kind);
                return Some(Given::Typed(Type::Number(group)));
            }
            _ => self.open.get_or_insert(RASTER_TYPES),
        };
        Some(Given::Spoiled(None))
    }

    /// Whether the type is one that the model does not know: a size, a raster, a place, or the
    /// number in a field of a place.
    pub(super) fn of_rasters(&mut self, of: Type) -> bool {
        match self.types.now(of) {
            Type::Size(_) | Type::Place(_) => true,
            Type::Number(group) => self.numbers.is_lent(group),
            Type::Made(shape) => matches!(self.types.shapes[shape].kind, ShapeKind::Raster(_)),
            _ => false,
        }
    }

    /// Stops where one of these types does not fit and is one of rasters: what the checker
    /// reports there, no rule says.
    pub(super) fn stranger(&mut self, types: &[Type]) {
        for &of in types {
            if self.of_rasters(of) {
                self.unstated(RASTER_TYPES);
            }
        }
    }

    pub(super) fn is_raster(&mut self, of: Type) -> bool {
        let of = self.types.now(of);
        self.types.as_raster(of).is_some()
    }

    /// Stops where one of these arguments of a call is a raster: an operator computes for each texel
    /// then, a `fn` does not (RASTER-31).
    pub(super) fn raster_among(&mut self, args: &[Given], reason: &'static str) {
        for arg in args {
            if let Given::Typed(of) = *arg
                && self.is_raster(of)
            {
                self.unstated(reason);
            }
        }
    }

    /// A raster as the condition of a form (GPU-30, RASTER-41). Whether it is one.
    pub(super) fn lifted_condition(
        &mut self,
        condition: usize,
        line: u32,
        same_line: bool,
    ) -> bool {
        let Given::Typed(of) = self.now(self.known[condition].given) else {
            return false;
        };
        if !self.is_raster(of) {
            return false;
        }
        // The model sees a raster only where the text shows it.
        if !same_line || !self.scoped.shows_raster(self.tree, condition) {
            self.unstated(RASTER_TYPES);
        }
        self.findings.push(Finding {
            code: "E-LIFT-01".to_string(),
            line,
        });
        true
    }

    /// Two expressions whose types must fit together: where one is a raster, the model computes on
    /// only where the text shows two of the same dimensions with texels alike.
    pub(super) fn beside(&mut self, a: usize, b: usize) {
        if !self.places.is_empty() {
            self.later.push(Later::Beside { a, b });
        }
    }

    pub(super) fn beside_a_raster(&mut self, a: usize, b: usize) {
        let mut rasters = [a, b]
            .into_iter()
            .filter_map(|k| self.known[k].given.any_type());
        let types: Vec<Type> = rasters.by_ref().collect();
        if !types.into_iter().any(|t| self.is_raster(t)) {
            return;
        }
        let shown = [a, b].map(|k| {
            let shown = self.scoped.shows_raster(self.tree, k);
            shown
                .then(|| self.scoped.shown_texel(self.tree, k))
                .flatten()
        });
        if shown[0].is_none() || shown[0] != shown[1] {
            self.open.get_or_insert(RASTER_TYPES);
        }
    }

    /// A side of a size, once its type is known.
    pub(super) fn side(&mut self, of: Type, wanted: Number) {
        match self.types.now(of) {
            Type::Number(group) if self.numbers.kind(group).unwrap_or(Number::Int) == wanted => {}
            of => self.no_signature(of),
        }
    }

    /// A texel is a number or a `Bool`.
    pub(super) fn texel(&mut self, of: Type) {
        match self.types.now(of) {
            Type::Number(_) | Type::Bool => {}
            of => self.no_signature(of),
        }
    }

    /// GPU-41: a `String` in a GPU body, once for each line that has it: the line of the
    /// expression, or that of the call in the GPU body through which it is reached.
    pub(super) fn strings_on_the_gpu(&mut self) {
        let bodies = &self.scoped.gpu_bodies;
        if bodies.is_empty() {
            return;
        }
        let mut strings = Vec::new();
        for &id in &self.scoped.order {
            let given = self.now(self.known[id].given);
            let bound = matches!(self.scoped.roles[id], Role::Arg | Role::Param(_));
            if !bound && given == Given::Typed(Type::String) {
                strings.push(id);
            }
        }
        strings.sort_unstable();
        let mut lines = BTreeSet::new();
        for body in bodies {
            let first = strings.partition_point(|&id| id < body.node);
            let inside = strings[first..].iter();
            let mut inside = inside.take_while(|&&id| id < self.scoped.ends[body.node]);
            match body.line {
                Some(line) if inside.next().is_some() => {
                    lines.insert(line);
                }
                Some(_) => {}
                None => lines.extend(inside.map(|&id| self.line(id))),
            }
        }
        for line in lines {
            self.findings.push(Finding {
                code: "E-GPU-04".to_string(),
                line,
            });
        }
    }
}
