//! Rasters (`67-rasters`, `66-gpu`): the types of `rel`, `vox`, `size-of`, `generate` and `select`,
//! of the place `p` a delegate gets with its vectors, and of what is lifted over rasters (RASTER-29
//! to RASTER-31), and the findings that need them, such as a raster as a condition (GPU-30, RASTER-41).
//! What is found in a GPU body says [`super::on_the_gpu`].
//!
//! No rule gives the forms of rasters a signature, and the model lets their values stand beside
//! every type (box `raster-signatures` of `67-rasters`, which the package #361 asks). The engine
//! gives them the types that the values have which the rules name: a size of two or three
//! dimensions (RASTER-04), a raster with one type of texel, a place with its fields (RASTER-10,
//! RASTER-11). Where such a type does not fit it reports nothing and stops for [`RASTER_TYPES`].
//!
//! So it is where an operator, a `defop` or a `select` gets a raster: it fixes no type there, and the
//! texels must have the types that computing with them needs, at last.

use std::collections::HashSet;

use super::later::Later;
use super::types::{Number, ShapeKind, Type};
use super::{Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node};
use crate::Finding;
use crate::collection::Operation;
use crate::library::Vector;
use crate::op::Op;
use crate::part::LIBRARY;
use crate::read::Item;
use crate::scope::{Declared, Dimensions, GPU_BODIES, RASTER_TYPES, Role, Target};

/// Which types may stand together where something is computed for each texel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Wanted {
    /// Numbers of this type.
    Number(Number),
    /// Numbers of one type.
    Numbers,
    Bool,
    /// Numbers of one type, or `Bool`.
    Alike,
}

/// Arguments of which one is a raster.
pub(super) struct Lifted {
    /// The dimensions of the rasters among them, as far as their types say; the most, as the text
    /// shows it too, where they differ.
    dimensions: Dimensions,
    /// For each argument the type of its texels, or its own where it is no raster; none where it has
    /// no type.
    of: Vec<Option<Type>>,
    /// The texels of the first raster.
    texel: Type,
    /// Every argument has its type.
    typed: bool,
}

/// Where the type of an expression comes from.
#[derive(Default)]
struct Origin {
    /// Each a node of that type.
    leaves: Vec<(usize, Source)>,
    /// An operator, an `if` or a `prev` makes the types of several of them one, or asks for a number.
    joined: bool,
    /// One of them is a `[]`, of which nothing here says what its elements are.
    loose: bool,
}

/// What a node is that gives an expression its type.
#[derive(Clone, Copy)]
enum Source {
    Literal,
    /// A name that a `let` binds to this expression, or a parameter.
    Name(usize),
    /// A call of a `fn`.
    Call,
}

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
            // A raster that the text shows has its finding (RASTER-28).
            if let Given::Typed(of) = self.known[side].given
                && self.scoped.shown_on_the_gpu(side).is_none()
            {
                self.later.push(Later::Side { of, kind });
            }
        }
        Node {
            given: Given::Typed(Type::Size(dimensions)),
            ..self.over(sides)
        }
    }

    /// `(size-of r)`: the size of a raster.
    pub(super) fn check_size_of(&mut self, raster: usize) -> Node {
        let dimensions = match self.now(self.known[raster].given) {
            Given::Typed(of) => match self.types.as_raster(of) {
                Some((dimensions, _)) if dimensions.has_sides() => dimensions,
                // One texel on the GPU has no size that the model knows.
                _ => {
                    self.no_signature(of);
                    Dimensions::Unknown
                }
            },
            _ => Dimensions::Unknown,
        };
        Node {
            given: Given::Typed(Type::Size(dimensions)),
            ..self.over(&[raster])
        }
    }

    /// `(generate size delegate)`: a raster of what the delegate gives for each place (RASTER-09).
    pub(super) fn check_generate(&mut self, id: usize, size: usize, delegate: usize) -> Node {
        let line = self.line(id);
        let of_size = match self.now(self.known[size].given) {
            Given::Typed(Type::Size(dimensions)) => dimensions,
            Given::Typed(of) => {
                self.no_signature(of);
                Dimensions::Unknown
            }
            _ => Dimensions::Unknown,
        };
        if of_size == Dimensions::Unknown {
            self.stops_later(RASTER_TYPES);
        }
        let mut texel = None;
        if let Given::Typed(of) = self.now(self.known[delegate].given) {
            let function = self.types.as_function(of);
            match function.map(|(params, result)| (params.to_vec(), result)) {
                Some((params, result)) => {
                    if params.len() != 1 {
                        self.stops_later(RASTER_TYPES);
                    }
                    if let Some(&place) = params.first() {
                        self.unify(place, Type::Place(of_size));
                    }
                    // It may compute with what it reads of other rasters: that lies on the GPU, as
                    // everything there.
                    let result = self.types.now(result);
                    let result = match self.types.as_raster(result) {
                        Some((Dimensions::Zero, texel)) => texel,
                        _ => result,
                    };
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
        Node {
            given: Given::Typed(raster),
            ..self.over(&[size, delegate])
        }
    }

    /// Leaves open what the program computes, for this reason. A question that the engine met before
    /// gives way to a reason that is none: the model may have a finding in spite of the question.
    pub(super) fn stops_later(&mut self, reason: &'static str) {
        let is_a_question = |reason: &str| reason.starts_with("NR-");
        if self
            .open
            .is_none_or(|open| is_a_question(open) && !is_a_question(reason))
        {
            self.open = Some(reason);
        }
    }

    /// An argument of a form of rasters that is of another type than its values have there. Where
    /// nothing has fixed a part of it, no rule says whether that is a finding (TYPE-13). A type that
    /// a finding has touched says nothing more.
    pub(super) fn no_signature(&mut self, of: Type) {
        if let Type::Var(v) = self.types.now(of)
            && self.types.vars[v].spoiled
        {
            return;
        }
        let mut open = Vec::new();
        self.types.open(of, &mut HashSet::new(), &mut open);
        // Nor does the model know that a loop gives a parameter a raster, and reports what does not fit
        // the uses of that.
        if open.is_empty() && !self.in_a_loop {
            self.stops_later(RASTER_TYPES);
        } else {
            self.unstated(RASTER_TYPES);
        }
    }

    /// The type of a parameter of the `fn` that a `generate` computes with: the place of a texel
    /// (RASTER-09), none for another `fn`.
    pub(super) fn place(&self, param: usize) -> Option<Type> {
        self.places.get(&param).map(|&d| Type::Place(d))
    }

    /// The type of a parameter of the `fn` that an operation is given, where that gets a raster or a
    /// value on the GPU for it: what is computed in the body is lifted by that type. None for another
    /// parameter, whose type its uses and the operation fix.
    pub(super) fn raster_for(&mut self, param: usize) -> Option<Type> {
        let &(from, element) = self.given_to.get(&param)?;
        let Given::Typed(of) = self.now(self.known[from].given) else {
            return None;
        };
        let of = match element {
            true => self.types.as_collection(of)?.1,
            false => of,
        };
        let of = Some(of).filter(|&of| self.is_raster(of));
        self.in_a_loop |= of.is_some();
        of
    }

    /// What these fields give on a value of this type, where it is one of rasters: `p.px` and
    /// `p.size` have an `Int` for each direction (RASTER-10), `p.uv` in a texture and `p.uvw` in a
    /// volume a `Float` (RASTER-11). None for every other type.
    pub(super) fn field_of_a_raster(&mut self, of: Type, path: &[&str]) -> Option<Given> {
        let dimensions = match of {
            Type::Place(dimensions) => dimensions,
            _ if self.of_rasters(of) => {
                self.stops_later(RASTER_TYPES);
                return Some(Given::Spoiled(None));
            }
            _ => return None,
        };
        let (flat, deep) = (
            dimensions != Dimensions::Three,
            dimensions != Dimensions::Two,
        );
        let kind = match path.first().copied() {
            Some("px" | "size") => Some(Number::Int),
            Some("uv") if flat => Some(Number::Float),
            Some("uvw") if deep => Some(Number::Float),
            _ => None,
        };
        let given = match (kind, &path[1..], dimensions) {
            (Some(kind), ["x" | "y"], _) => Type::Number(self.numbers.lent(kind)),
            (Some(kind), ["z"], _) if deep => Type::Number(self.numbers.lent(kind)),
            // The vector as a whole.
            (Some(kind), [], Dimensions::Two | Dimensions::Three) => Type::Vector {
                of: Vector {
                    of_int: kind == Number::Int,
                    count: if deep { 3 } else { 2 },
                },
                lent: true,
            },
            _ => {
                self.unstated(RASTER_TYPES);
                return Some(Given::Spoiled(None));
            }
        };
        Some(Given::Typed(given))
    }

    /// Whether the type is one that the model does not know: a size, a raster, a place, the number in
    /// a field of a place, or a collection of these.
    pub(super) fn of_rasters(&mut self, of: Type) -> bool {
        match self.types.innermost(of) {
            Type::Size(_) | Type::Place(_) | Type::Vector { lent: true, .. } => true,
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

    /// Stops where an operation over a collection gets a value of this type and it is one of rasters:
    /// only the aggregates go over the texels of one (RASTER-54).
    pub(super) fn over_a_raster(&mut self, of: Type) {
        if self.of_rasters(of) {
            self.unstated(RASTER_TYPES);
        }
    }

    /// Whether nothing says which these numbers are and they are the texels of a raster or an argument
    /// of `rel`, `vox`, `size-of`, `generate`, `texel` or `sample`. Without a signature of the form the
    /// model has no type of number for them, not even that of a literal (NUM-08).
    pub(super) fn is_open_in_rasters(&mut self, group: usize) -> bool {
        if self.numbers.kind(group).is_some() {
            return false;
        }
        let root = self.numbers.root(group);
        let scoped = self.scoped;
        self.types.visited += self.types.shapes.len() + scoped.roles.len();
        let in_a_texel = (0..self.types.shapes.len()).any(|shape| {
            let of = &self.types.shapes[shape];
            let texel = match (of.kind, &of.parts[..]) {
                (ShapeKind::Raster(_), &[texel]) => self.types.now(texel),
                _ => return false,
            };
            matches!(texel, Type::Number(of) if self.numbers.root(of) == root)
        });
        let mut is_one = |&arg: &usize| match self.now(self.known[arg].given) {
            Given::Typed(Type::Number(of)) => self.numbers.root(of) == root,
            _ => false,
        };
        in_a_texel
            || scoped.roles.iter().any(|role| match role {
                Role::Rel(arg) | Role::SizeOf(arg) => is_one(arg),
                Role::Vox(sides) => sides.iter().any(&mut is_one),
                Role::Generate { size: a, .. } => is_one(a),
                Role::Texel { raster, place, .. } => is_one(raster) || is_one(place),
                _ => false,
            })
    }

    pub(super) fn is_raster(&mut self, of: Type) -> bool {
        let of = self.types.now(of);
        self.types.as_raster(of).is_some()
    }

    /// The arguments of what is lifted, where one of them is a raster.
    pub(super) fn lifted(&mut self, args: &[usize]) -> Option<Lifted> {
        let mut lifted: Option<Lifted> = None;
        let mut typed = true;
        let mut elements = Vec::new();
        for &arg in args {
            let given = self.now(self.known[arg].given);
            typed &= matches!(given, Given::Typed(_));
            let of = given.any_type();
            let Some((dimensions, texel)) = of.and_then(|of| self.types.as_raster(of)) else {
                elements.push(of);
                continue;
            };
            elements.push(Some(texel));
            let lifted = lifted.get_or_insert_with(|| Lifted {
                dimensions,
                of: Vec::new(),
                texel,
                typed: true,
            });
            lifted.dimensions = lifted.dimensions.max(dimensions);
        }
        lifted.map(|lifted| Lifted {
            of: elements,
            typed,
            ..lifted
        })
    }

    /// Stops where a name of the library gets a raster: it is none of the operators that are lifted
    /// (RASTER-29), and what it gives there only the library knows.
    pub(super) fn raster_for_the_library(&mut self, args: &[usize]) {
        for &arg in args {
            let raster = match self.known[arg].given {
                Given::Typed(of) => self.is_raster(of),
                // It has no type, such as a name on a circle, but the text may show that it is one.
                _ => self.scoped.shown_on_the_gpu(arg).is_some(),
            };
            if raster {
                self.unstated(LIBRARY);
            }
        }
    }

    /// An operator over arguments of which one is a raster gives one (RASTER-29, RASTER-30).
    pub(super) fn check_lifted(
        &mut self,
        op: Op,
        line: u32,
        args: &[usize],
        lifted: Lifted,
        same_line: bool,
    ) -> Node {
        if !op.takes(args.len()) {
            self.fault("E-AUFRUF-01", line);
            // Whether an argument of the wrong type is a finding here too, no rule says.
            let others = lifted.of.iter().flatten();
            let others: Vec<Given> = others.map(|&of| Given::Typed(of)).collect();
            if !self.fits(op, &others) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            if !same_line {
                self.unstated(LINE_OF_A_FINDING);
            }
            return Node {
                given: Given::Spoiled(None),
                ..self.over(args)
            };
        }
        let (wanted, texel) = match op {
            Op::Not => (Wanted::Bool, Type::Bool),
            Op::Equal => (Wanted::Alike, Type::Bool),
            Op::Less => (Wanted::Numbers, Type::Bool),
            Op::Modulo => {
                let int = self.numbers.group(Some(Number::Int));
                (Wanted::Number(Number::Int), Type::Number(int))
            }
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide => (Wanted::Numbers, lifted.texel),
            Op::Library(_) => unreachable!("only the eight operators are lifted"),
        };
        let raster = self.types.raster(lifted.dimensions, texel);
        let of = lifted.of.into_iter().flatten().collect();
        self.later.push(Later::Texels { of, wanted });
        let given = match lifted.typed {
            true => Given::Typed(raster),
            false => {
                self.passed_over = true;
                Given::Spoiled(Some(raster))
            }
        };
        Node {
            given,
            ..self.over(args)
        }
    }

    /// `(select c a b)`: a raster of texels of `a` and `b` (RASTER-35). The types say nothing where
    /// none of the three is one, and the model has no value there.
    pub(super) fn check_select(&mut self, id: usize, [condition, a, b]: [usize; 3]) -> Node {
        let line = self.line(id);
        let lifted = self.lifted(&[condition, a, b]);
        let (dimensions, of) = match &lifted {
            Some(lifted) => (lifted.dimensions, lifted.of.clone()),
            None => {
                self.stops_later(RASTER_TYPES);
                let of = [condition, a, b].map(|k| self.known[k].given.any_type());
                (Dimensions::Unknown, of.to_vec())
            }
        };
        if let Some(of) = of[0] {
            let (of, wanted) = (vec![of], Wanted::Bool);
            self.later.push(Later::Texels { of, wanted });
        }
        let sides: Vec<Type> = of[1..].iter().copied().flatten().collect();
        let texel = sides.first().copied().unwrap_or_else(|| {
            let open = self.types.var(line);
            self.types.spoil(open);
            open
        });
        let (of, wanted) = (sides, Wanted::Alike);
        self.later.push(Later::Texels { of, wanted });
        let raster = self.types.raster(dimensions, texel);
        Node {
            given: Given::Typed(raster),
            ..self.over(&[condition, a, b])
        }
    }

    /// Stops where the body of a `for-each` lifts something over a raster that the text does not show:
    /// that makes a raster for each element, and the model has no hint for it (GPU-68).
    ///
    /// Stops also where a `for-each` over a pool gives numbers whose type hangs on the place of a texel:
    /// the model does not know what that pool holds.
    pub(super) fn rasters_of_elements(&mut self) {
        let scoped = self.scoped;
        for (id, role) in scoped.roles.iter().enumerate() {
            if let Role::ForEach { pairs, .. } = role
                && self.is_a_pool(pairs[0].1)
                && let Some(of) = self.known[id].given.any_type()
                && self.of_rasters(of)
            {
                self.stops_later(RASTER_TYPES);
            }
        }
        let inside = self.scoped.in_a_for_each();
        for id in (0..inside.len()).filter(|&id| inside[id]) {
            let lifts = matches!(
                self.scoped.roles[id],
                Role::Operator(_) | Role::Select(_) | Role::Call { .. }
            );
            if lifts
                && self.scoped.shown_raster(id).is_none()
                && let Some(of) = self.known[id].given.any_type()
                && let of = self.types.now(of)
                && self
                    .types
                    .as_raster(of)
                    .is_some_and(|(of, _)| of.has_sides())
            {
                return self.unstated(GPU_BODIES);
            }
        }
    }

    /// The argument of a call of a `defop`, where it is a raster (RASTER-31): its texels are what the
    /// parameter gets. Whether it is one.
    pub(super) fn check_lifted_argument(&mut self, arg: Given, declared: &Declared) -> bool {
        let Given::Typed(of) = self.now(arg) else {
            return false;
        };
        let Some((_, texel)) = self.types.as_raster(of) else {
            return false;
        };
        let wanted = match declared {
            Declared::Int => Wanted::Number(Number::Int),
            Declared::Float => Wanted::Number(Number::Float),
            Declared::Bool => Wanted::Bool,
            // Such an operator is not lifted.
            _ => return true,
        };
        let of = vec![texel];
        self.later.push(Later::Texels { of, wanted });
        true
    }

    /// The value of a call of a `defop` with these arguments, whose signature gives this type: a
    /// raster of it (RASTER-31).
    pub(super) fn lifted_call(&mut self, lifted: &Lifted, texel: Type) -> Type {
        self.gives_a_type = true;
        self.types.raster(lifted.dimensions, texel)
    }

    /// What must be of types that fit where something is computed for each texel.
    pub(super) fn texels(&mut self, of: &[Type], wanted: Wanted) {
        let mut number = match wanted {
            Wanted::Number(kind) => Some(kind),
            _ => None,
        };
        let mut first = None;
        for &of in of {
            let of = self.types.now(of);
            let is_bool = of == Type::Bool;
            let fits = match (of, wanted) {
                (Type::Number(_), Wanted::Bool) => false,
                (Type::Number(group), _) => {
                    let kind = self.numbers.kind(group).unwrap_or(Number::Int);
                    *number.get_or_insert(kind) == kind
                }
                (Type::Bool, Wanted::Bool | Wanted::Alike) => true,
                _ => false,
            };
            if fits && *first.get_or_insert(is_bool) == is_bool {
                continue;
            }
            self.no_signature(of);
        }
    }

    /// Where the types of rasters do not fit, the model reports nothing and stops, so other findings
    /// stand. Not so where a `defop` gets a raster, or a `count`, an `any` or an `all` goes over one:
    /// the model takes the type of what comes out from the signature although it lies on the GPU, and
    /// may find that this one does not fit, or that it fixes a number that nothing else does.
    pub(super) fn beside_a_type(&mut self) {
        if self.gives_a_type && self.numbers.any_unsettled() && !self.faults.is_empty() {
            self.unstated(RASTER_TYPES);
        }
        if self.open == Some(RASTER_TYPES) && self.gives_a_type {
            self.unstated(RASTER_TYPES);
        }
    }

    /// Stops at a loop over a raster whose number of steps the text does not say (GPU-46), where only
    /// the type shows the raster: the model has no finding there.
    pub(super) fn loops_over_a_type(&mut self) {
        for id in 0..self.scoped.roles.len() {
            if let Some(start) = self.scoped.start_of_a_loop(self.tree, id)
                && self.scoped.shown_raster(start).is_none()
                && let Some(of) = self.known[start].given.any_type()
                && self.is_raster(of)
            {
                return self.unstated(GPU_BODIES);
            }
        }
    }

    /// Stops where one of these arguments of a call of a `fn` is a raster (RASTER-31).
    pub(super) fn raster_among(&mut self, args: &[Given]) {
        for arg in args {
            if let Given::Typed(of) = *arg
                && self.is_raster(of)
            {
                self.unstated(RASTER_TYPES);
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
        let shown = self.scoped.shown_on_the_gpu(condition);
        let shown = match shown {
            // A value on the GPU decides nothing outside a GPU body; what it does in one, the types
            // would say.
            Some(Dimensions::Zero) if !self.scoped.is_on_top(condition) => false,
            shown => shown.is_some(),
        };
        match self.now(self.known[condition].given) {
            Given::Typed(of)
                if matches!(self.types.as_raster(of), Some((Dimensions::Zero, _)))
                    && !self.scoped.is_on_top(condition) =>
            {
                self.stops_later(RASTER_TYPES);
                return true;
            }
            Given::Typed(of) if self.is_raster(of) => {
                // The model sees a raster only where the text shows it. The result of a `defop` or of
                // a `count` has the type of the signature there although it lies on the GPU, and is
                // found once more where that is no `Bool`; no rule says so.
                let texel = self
                    .types
                    .as_raster(of)
                    .map(|(_, texel)| self.types.now(texel));
                let found_twice = self.gives_a_type && texel != Some(Type::Bool);
                if !same_line || !shown || found_twice {
                    self.unstated(RASTER_TYPES);
                }
                // In a GPU body such a value decides about a texel (GPU-07).
                let of = self.types.as_raster(of);
                if matches!(of, Some((Dimensions::Zero, _)))
                    && self.scoped.is_called_from_the_gpu(condition)
                {
                    self.unstated(GPU_BODIES);
                }
            }
            // It has no type, such as a name on a circle, but the text shows that it is a raster.
            Given::Spoiled(_) if shown => self.passed_over = true,
            _ => return false,
        }
        self.findings.push(Finding {
            code: "E-LIFT-01".to_string(),
            line,
        });
        true
    }

    /// Two expressions whose types must fit together: where one is a raster, the model computes on
    /// only where the text shows two of the same dimensions with texels alike.
    pub(super) fn beside(&mut self, a: usize, b: usize, cell: bool) {
        if !self.places.is_empty() {
            self.later.push(Later::Beside { a, b, cell });
        }
    }

    /// The same once the types are known. Two rasters alike may stand in the branches of an `if` or in a
    /// list, and one may be written into the cell of the other.
    pub(super) fn beside_a_raster(&mut self, a: usize, b: usize, cell: bool) {
        let types = [a, b].map(|k| self.known[k].given.any_type());
        if !types.into_iter().flatten().any(|t| self.is_raster(t)) {
            return;
        }
        let on_the_gpu = types.map(|of| {
            let of = self.types.now(of?);
            Some(self.types.as_raster(of)?.0)
        });
        // Two values on the GPU, as in a GPU body a value on it beside another one.
        if on_the_gpu.contains(&Some(Dimensions::Zero)) {
            if cell && on_the_gpu[0] != on_the_gpu[1] {
                // The model may find that they have two types.
                self.unstated(RASTER_TYPES);
            } else if [a, b].map(|k| self.scoped.comes_from_a_select(self.tree, k)) != [false; 2] {
                self.stops_later(RASTER_TYPES);
            }
            return;
        }
        let [a, b] = [a, b].map(|k| {
            let dimensions = self.scoped.shown_raster(k)?;
            Some((dimensions, self.scoped.shown_texel(k)?))
        });
        if a.is_none() || a != b {
            self.stops_later(RASTER_TYPES);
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
            // What a port gives, the check with the types of the ports knows.
            Type::Unknown if self.leaves_out_ports() => {}
            of => self.no_signature(of),
        }
    }

    /// Stops where the type of an argument of a form of rasters says more to the engine than to the
    /// model. The model gives up what is open in the type of such an argument, as nothing else fixes
    /// it there (box `raster-signatures`): a literal without a point is an `Int` then, whatever stands
    /// beside it, and a name gets nothing from this use, nor this use from the name. By TYPE-02 and
    /// NUM-08 they do; until #361 says so, the engine gives no answer that hangs on it.
    pub(super) fn given_up_in_rasters(&mut self) {
        let scoped = self.scoped;
        // What an `[]` holds, only what stands beside it can say.
        let of_nothing = |role: &Role| matches!(role, Role::List(items) if items.is_empty());
        self.of_nothing = scoped.roles.iter().any(of_nothing);
        for (id, role) in scoped.roles.iter().enumerate() {
            match role {
                &Role::Prev {
                    target,
                    delay: Some(_),
                    ..
                } => {
                    self.lets_go(id);
                    if let Target::Expression(k) | Target::Given(k) = target {
                        self.elements_let_go(k);
                    }
                }
                Role::Rel(k) | Role::SizeOf(k) => self.given_up_at(*k),
                Role::Vox(sides) => sides.iter().for_each(|&k| self.given_up_at(k)),
                Role::Generate { size, delegate } => {
                    self.given_up_at(*size);
                    self.given_up_at(*delegate);
                }
                Role::Select(args) => args.iter().for_each(|&k| self.given_up_at(k)),
                Role::Texel { raster, place, .. } => {
                    self.given_up_at(*raster);
                    self.given_up_at(*place);
                }
                Role::Operation { options, .. } if self.is_over_a_raster(id) => {
                    for &(_, value) in options {
                        self.lets_go(value);
                        self.elements_let_go(value);
                    }
                }
                _ => {}
            }
        }
    }

    /// Stops where the model does not report what a `filter` in this argument has a finding for, nor
    /// that an `append` in it gets a number for its collection.
    fn lets_go(&mut self, arg: usize) {
        let scoped = self.scoped;
        let mut inside = scoped.roles[arg..scoped.ends[arg]].iter();
        let let_go = |role: &Role| match role {
            Role::Operation {
                of: Operation::Filter,
                ..
            } => true,
            Role::Operation {
                of: Operation::Append,
                args,
                ..
            } => {
                let first = args.first().and_then(|&k| self.known[k].given.any_type());
                first.is_some_and(|of| matches!(self.types.now(of), Type::Number(_)))
            }
            _ => false,
        };
        if !self.faults.is_empty() && inside.any(let_go) {
            self.unstated(RASTER_TYPES);
        }
    }

    /// Stops where the type of this argument is that of the elements of a `for-each` over a pool. The
    /// model fixes that one only later, and gives it up here: then it does not know what the pool holds
    /// that the `for-each` gives (EACH-03).
    fn elements_let_go(&mut self, arg: usize) {
        let scoped = self.scoped;
        let mut todo = vec![(arg, false)];
        let mut seen = HashSet::new();
        while let Some((node, elements)) = todo.pop() {
            if self.known[node].pointed || !seen.insert(node) {
                continue;
            }
            match &scoped.roles[node] {
                Role::Body { body, .. }
                | Role::Fn { body, .. }
                | Role::ResetWhen { body, .. }
                | Role::EveryWhen { body, .. } => todo.extend(body.last().map(|&k| (k, elements))),
                Role::If {
                    then, otherwise, ..
                } => todo.extend([(*then, elements), (*otherwise, elements)]),
                Role::Operator(op) if !op.gives_a_bool() && *op != Op::Modulo => {
                    if let Item::Seq { children, .. } = &self.tree.nodes()[node].item {
                        todo.extend(children[1..].iter().map(|&k| (k, false)));
                    }
                }
                Role::Operation {
                    of: Operation::Count | Operation::Any | Operation::All,
                    ..
                } => {}
                Role::Operation {
                    of: Operation::Append,
                    args,
                    ..
                } => todo.extend(args.iter().map(|&k| (k, true))),
                Role::Operation {
                    of: Operation::Fold,
                    args,
                    ..
                } => todo.extend(args.get(1).map(|&k| (k, true))),
                Role::Operation { of, args, .. }
                    if of.is_aggregate() || *of == Operation::Filter =>
                {
                    todo.extend(args.first().map(|&k| (k, true)));
                }
                Role::Name(used) if elements => {
                    todo.push((scoped.bindings[scoped.uses[*used].binding].expression, true));
                }
                Role::ForEach { pairs, .. } if elements && self.is_a_pool(pairs[0].1) => {
                    match self.faults.is_empty() {
                        true => self.stops_later(RASTER_TYPES),
                        false => self.unstated(RASTER_TYPES),
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) fn is_a_pool(&mut self, id: usize) -> bool {
        let of = self.known[id].given.any_type();
        let of = of.map(|of| self.types.now(of));
        let of = of.and_then(|of| self.types.as_collection(of));
        matches!(of, Some((ShapeKind::Pool, _)))
    }

    /// The same at one argument.
    fn given_up_at(&mut self, arg: usize) {
        self.lets_go(arg);
        self.elements_let_go(arg);
        // Nothing has fixed what the argument is, such as `(sum [])`, and the model has no finding.
        if let Given::Typed(Type::Number(group)) = self.now(self.known[arg].given)
            && !self.numbers.settled(group)
        {
            self.unstated(RASTER_TYPES);
        }
        let origin = self.origin(arg);
        // Or it may get its type from something beside it, whose type the model gives up.
        let named = |&(_, source): &(usize, Source)| match source {
            Source::Literal => false,
            Source::Name(of) => !self.places.contains_key(&of),
            Source::Call => true,
        };
        let loose = origin.loose || origin.leaves.iter().any(named);
        let unsettled = self.of_nothing || self.numbers.any_left_unsettled();
        if origin.joined && loose && !origin.leaves.is_empty() && unsettled
            || origin.loose && !self.faults.is_empty()
        {
            self.unstated(RASTER_TYPES);
        }
        // Whether the model may lack a finding that hangs on the type of a name.
        let mut hangs = false;
        let mut lost = None;
        for &(node, source) in &origin.leaves {
            let given = self.now(self.known[node].given).any_type();
            let float = match given {
                Some(Type::Number(group)) if self.numbers.kind(group) == Some(Number::Float) => {
                    Some(self.numbers.root(group))
                }
                _ => None,
            };
            let own = match source {
                Source::Literal => {
                    self.given_up[node] = matches!(given, Some(Type::Number(_)));
                    // That it is a `Float` rests on what stands beside it.
                    if float.is_some() {
                        self.stops_later(RASTER_TYPES);
                    }
                    continue;
                }
                Source::Name(expression) => self.by_itself(expression),
                Source::Call => false,
            };
            let collection = given.is_some_and(|of| self.types.is_collection(of));
            self.given_up[node] = given == Some(Type::String) || collection;
            hangs |= !own || origin.joined;
            if !own {
                lost = lost.or(float);
            }
        }
        // A literal that is a `Float` only as the name is one, or the name as the literal is.
        if let Some(group) = lost
            && (self.numbers.any_left_unsettled()
                || self
                    .pointless
                    .iter()
                    .any(|&(_, _, of)| self.numbers.root(of) == group))
        {
            self.stops_later(RASTER_TYPES);
        }
        if hangs && !self.faults.is_empty() {
            self.unstated(RASTER_TYPES);
        }
    }

    /// Whether the expression of a name has its type whatever the uses of the name say.
    fn by_itself(&mut self, expression: usize) -> bool {
        let of = self.known[expression];
        match (&self.scoped.roles[expression], self.now(of.given)) {
            (Role::Param(_), _) => true,
            (Role::Arg, _) => self.places.contains_key(&expression),
            (_, Given::Typed(Type::Number(_))) => of.anchor.is_some(),
            (_, Given::Typed(Type::Var(_))) => false,
            (_, Given::Typed(_)) => !of.named && !of.applied,
            _ => false,
        }
    }

    /// Where the type of an argument comes from, unless a literal with a point says it.
    fn origin(&mut self, arg: usize) -> Origin {
        let scoped = self.scoped;
        let mut origin = Origin::default();
        let mut todo = vec![arg];
        let mut seen = HashSet::new();
        while let Some(node) = todo.pop() {
            if self.known[node].pointed || !seen.insert(node) {
                continue;
            }
            match &scoped.roles[node] {
                Role::Body { body, .. }
                | Role::Fn { body, .. }
                | Role::ResetWhen { body, .. }
                | Role::EveryWhen { body, .. } => todo.extend(body.last()),
                Role::If {
                    then, otherwise, ..
                } => {
                    origin.joined = true;
                    todo.extend([then, otherwise]);
                }
                Role::Match { branches, .. } => {
                    origin.joined = true;
                    todo.extend(branches.iter().filter_map(|&k| match scoped.roles[k] {
                        Role::Branch { expression, .. } => Some(expression),
                        _ => None,
                    }));
                }
                Role::List(items) => {
                    origin.loose |= items.is_empty();
                    origin.joined = true;
                    todo.extend(items);
                }
                // Each has one type, whatever it is given.
                Role::Operation {
                    of:
                        Operation::Range
                        | Operation::Count
                        | Operation::Any
                        | Operation::All
                        | Operation::Mean,
                    ..
                } => {}
                Role::Operation { args, options, .. } => {
                    origin.joined = true;
                    todo.extend(args.iter().chain(options.iter().map(|(_, value)| value)));
                }
                Role::ForEach { body, .. } => {
                    origin.joined = true;
                    todo.extend(body.last());
                }
                // What is written into the cell has its type too (PREV-12).
                Role::Prev {
                    start: Some(start),
                    delay: Some(_),
                    ..
                } => {
                    origin.joined = true;
                    todo.push(*start);
                }
                Role::Prev {
                    target,
                    start: Some(start),
                    delay: None,
                } => {
                    origin.joined = true;
                    todo.push(*start);
                    match *target {
                        Target::Expression(k) | Target::Given(k) => todo.push(k),
                        Target::Name(used) => {
                            let of = scoped.bindings[scoped.uses[used].binding].expression;
                            origin.leaves.push((of, Source::Name(of)));
                        }
                    }
                }
                // What is lifted fixes no type.
                Role::Operator(_)
                    if self.known[node]
                        .given
                        .any_type()
                        .is_some_and(|of| self.is_raster(of)) => {}
                Role::Operator(op) if !op.gives_a_bool() && *op != Op::Modulo => {
                    origin.joined = true;
                    if let Item::Seq { children, .. } = &self.tree.nodes()[node].item {
                        todo.extend(&children[1..]);
                    }
                }
                Role::Name(used) => {
                    let of = scoped.bindings[scoped.uses[*used].binding].expression;
                    match scoped.roles[of] {
                        Role::Fn { .. } => todo.push(of),
                        _ => origin.leaves.push((node, Source::Name(of))),
                    }
                }
                Role::Literal => origin.leaves.push((node, Source::Literal)),
                Role::Apply(_) => origin.leaves.push((node, Source::Call)),
                // What it takes and what it gives may be of one type (TYPE-18).
                Role::Call { defop, args, .. } if !scoped.defops[*defop].variables.is_empty() => {
                    origin.joined = true;
                    todo.extend(args);
                }
                _ => {}
            }
        }
        origin
    }

    /// Whether this is an aggregate over a raster, which computes in a GPU body too (RASTER-54).
    fn is_over_a_raster(&mut self, id: usize) -> bool {
        let scoped = self.scoped;
        let Role::Operation { of, args, .. } = &scoped.roles[id] else {
            return false;
        };
        let over = args.first().and_then(|&k| self.known[k].given.any_type());
        of.is_aggregate()
            && over.is_some_and(|over| {
                let over = self.types.now(over);
                let raster = self.types.as_raster(over);
                raster.is_some_and(|(dimensions, _)| dimensions.has_sides())
            })
    }
}
