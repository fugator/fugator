//! Values on the GPU and vectors, as far as a raster needs them (`67-rasters`): what `texel` and
//! `sample` read of one (RASTER-42 to RASTER-49) and what an aggregate gives over one
//! (RASTER-33, RASTER-54, RASTER-56), the vectors that are places in one (LIB-30 to LIB-32), and the
//! finding on a `sample` with a filter (GPU-40).
//!
//! A value on the GPU is a raster of no dimension: of its own type here, so that it is lifted as every
//! raster (RASTER-26, RASTER-29). The model gives the forms of rasters no type (box
//! `raster-signatures` of `67-rasters`), nor `p.px` and the other vectors of a place; where one of them
//! stands beside a type that it does not fit, the engine stops for [`RASTER_TYPES`].

use std::collections::HashSet;

use super::later::Later;
use super::raster::{IN_A_LIST, Wanted};
use super::types::{Number, Type};
use super::{Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node, within};
use crate::collection::Operation;
use crate::library::Vector;
use crate::part::LIBRARY;
use crate::reading::{Filter, Reading};
use crate::scope::{Dimensions, RASTER_TYPES, Role, Texel};

impl Checker<'_, '_> {
    /// `(texel r place)` and `(sample r place)`: a value on the GPU of the type of the texels.
    pub(super) fn check_texel(
        &mut self,
        id: usize,
        raster: usize,
        place: usize,
        how: Reading,
    ) -> Node {
        let line = self.line(id);
        let shown = self.scoped.shown_to_a_reading(raster);
        let of_whole_numbers =
            how.filter == Filter::Linear && matches!(shown, Some(Texel::Int | Texel::Bool));
        let (dimensions, texel) = match self.now(self.known[raster].given) {
            Given::Typed(of) => match self.types.as_raster(of) {
                Some((dimensions, texel)) if dimensions.has_sides() => (dimensions, Some(texel)),
                _ => {
                    // The model gives the finding on a filter over a number that is no raster too.
                    if of_whole_numbers {
                        self.unstated(RASTER_TYPES);
                    }
                    self.no_signature(of);
                    (Dimensions::Unknown, None)
                }
            },
            // It has no type, such as a name on a circle, but the text may show that it is a raster.
            _ => {
                self.passed_over = true;
                if of_whole_numbers {
                    match self.scoped.shown_raster(raster) {
                        Some(_) => self.found("E-GPU-14", line),
                        None => self.unstated(RASTER_TYPES),
                    }
                }
                (Dimensions::Unknown, None)
            }
        };
        match self.now(self.known[place].given) {
            Given::Typed(of) => {
                let wanted = Vector {
                    of_int: how.filter == Filter::None,
                    count: if dimensions == Dimensions::Three {
                        3
                    } else {
                        2
                    },
                };
                self.later.push(Later::Place { of, wanted });
            }
            _ => self.passed_over = true,
        }
        // Which directions a place in it has, the engine does not know then.
        if dimensions == Dimensions::Unknown {
            self.open.get_or_insert(RASTER_TYPES);
        }
        let texel = match texel {
            Some(of) => {
                if how.filter == Filter::Linear {
                    self.later.push(Later::Sampled { of, shown, line });
                }
                of
            }
            None => {
                let open = self.types.var(line);
                self.types.spoil(open);
                self.types.give_up(open);
                open
            }
        };
        let value = self.types.raster(Dimensions::Zero, texel);
        Node {
            given: Given::Typed(value),
            ..self.over(&[raster, place])
        }
    }

    /// The place at which a raster is read, once its type is known: a vector of `Int` for `texel` and
    /// of `Float` for `sample`, with as many directions as the raster.
    pub(super) fn place_of_a_texel(&mut self, of: Type, wanted: Vector) {
        match self.types.now(of) {
            Type::Vector { of, .. } if of == wanted => {}
            of => self.no_signature(of),
        }
    }

    /// GPU-40: a filter over texels that do not mix. Where the text does not show that they are of
    /// `Int` or `Bool`, the model stops when it computes.
    pub(super) fn sampled(&mut self, of: Type, shown: Option<Texel>, line: u32) {
        let mixes = match self.types.now(of) {
            Type::Number(group) => self.numbers.kind(group) == Some(Number::Float),
            Type::Bool => false,
            of => {
                // The model gives the finding by the text alone.
                if matches!(shown, Some(Texel::Int | Texel::Bool)) {
                    self.unstated(RASTER_TYPES);
                }
                return self.no_signature(of);
            }
        };
        match (mixes, shown) {
            (false, Some(Texel::Int | Texel::Bool)) => self.found("E-GPU-14", line),
            (false, _) => {
                self.open.get_or_insert(RASTER_TYPES);
            }
            // The first literal in it says `Int`, and something beside it `Float`.
            (true, Some(Texel::Int | Texel::Bool)) => self.unstated(RASTER_TYPES),
            (true, _) => {}
        }
    }

    /// An aggregate over a raster gives a value on the GPU (RASTER-33). None where it goes over
    /// something else.
    pub(super) fn check_aggregate(
        &mut self,
        id: usize,
        of: Operation,
        args: &[usize],
        options: &[(usize, usize)],
    ) -> Option<Node> {
        let line = self.line(id);
        let &raster = args.first()?;
        let Given::Typed(given) = self.now(self.known[raster].given) else {
            return None;
        };
        let (dimensions, texel) = self.types.as_raster(given)?;
        // The model finds that this is no collection.
        if self.scoped.comes_from_a_defop(self.tree, raster) {
            self.unstated(RASTER_TYPES);
        }
        let is_known = |word| of.options().contains(&word);
        let known = |&&(word, _): &&(usize, usize)| self.leaf(word).is_some_and(is_known);
        let option = options.iter().find(known).map(|&(_, value)| value);
        let unknown = options.len() > usize::from(option.is_some());
        // Over a value on the GPU the types say what comes out; whether it lacks an `:else` is a
        // question then too.
        if !dimensions.has_sides() {
            self.open.get_or_insert(RASTER_TYPES);
            if of.needs_else() && option.is_none() {
                self.unstated(RASTER_TYPES);
            }
        }
        if of.needs_else() && option.is_none() {
            let shown = self.scoped.shown_raster(raster).is_some();
            let of = given;
            self.later.push(Later::Else { of, shown, line });
        }
        if unknown || args.len() > 1 {
            return Some(self.not_an_aggregate(line, of, args, options, unknown));
        }
        // As the value of `main` it meets no other type.
        if matches!(of, Operation::Count | Operation::Any | Operation::All)
            && !self.scoped.main(self.tree).contains(&id)
        {
            self.gives_a_type = true;
        }
        let gives = match of {
            Operation::Count => Type::Number(self.numbers.group(Some(Number::Int))),
            Operation::Any | Operation::All => {
                let (of, wanted) = (vec![texel], Wanted::Bool);
                self.later.push(Later::Texels { of, wanted });
                Type::Bool
            }
            _ => {
                let other = option.map(|k| self.known[k].given);
                self.passed_over |= other.is_some_and(|of| !matches!(of, Given::Typed(_)));
                let other = other.and_then(Given::any_type);
                let literal = option.is_some_and(|k| matches!(self.scoped.roles[k], Role::Literal));
                let mut of = vec![texel];
                match (self.types.now(texel), other) {
                    // A literal without a point is of the type of the texels (NUM-08). The model does
                    // not know that of a field of a place, and a raster is never empty.
                    (Type::Number(group), Some(Type::Number(other)))
                        if literal
                            && self.numbers.is_lent(group)
                            && self.numbers.kind(other).is_none() => {}
                    (_, Some(other)) if literal && self.unify(texel, other) => {}
                    (_, other) => of.extend(other),
                }
                let wanted = Wanted::Numbers;
                self.later.push(Later::Texels { of, wanted });
                texel
            }
        };
        let value = self.types.raster(Dimensions::Zero, gives);
        let parts: Vec<usize> = [raster].into_iter().chain(option).collect();
        Some(Node {
            given: Given::Typed(value),
            ..self.over(&parts)
        })
    }

    /// An aggregate over a raster with more or other arguments than it takes: a function after the
    /// raster is `E-SAMMLUNG-07` (COLL-46), and else the call does not fit its parameters (DEFOP-34).
    fn not_an_aggregate(
        &mut self,
        line: u32,
        of: Operation,
        args: &[usize],
        options: &[(usize, usize)],
        unknown: bool,
    ) -> Node {
        let options = options.iter().map(|&(_, value)| value);
        let parts: Vec<usize> = args.iter().copied().chain(options).collect();
        let sound = |k: &usize| {
            let node = self.known[*k];
            !node.flawed && matches!(node.given, Given::Typed(_))
        };
        if !parts.iter().all(sound) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        if args.len() == 2 {
            self.with_a_delegate(line, args, unknown);
        } else {
            self.fault("E-AUFRUF-01", line);
        }
        let gives = match of {
            Operation::Count => Some(Type::Number(self.numbers.group(Some(Number::Int)))),
            Operation::Any | Operation::All => Some(Type::Bool),
            _ => None,
        };
        let node = Node {
            given: Given::Spoiled(gives),
            ..self.over(&parts)
        };
        self.one_line(node, line, &parts)
    }

    /// `(vec2 …)`, `(vec3 …)`, `(ivec2 …)` and `(ivec3 …)`: numbers and vectors of its kind whose
    /// components are together as many as it has, or one number for all of them (LIB-31).
    pub(super) fn check_vector(&mut self, id: usize, of: Vector, parts: &[usize]) -> Node {
        let line = self.line(id);
        let before = (self.faults.len(), self.torn.len());
        let node = self.over(parts);
        let vector = Type::Vector { of, lent: false };
        let sound = self.components(line, of, parts);
        if (self.faults.len(), self.torn.len()) != before {
            let same_line = parts.iter().all(|&k| self.line(k) == line) && within(node.names, line);
            if !same_line {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
        Node {
            given: match sound {
                true => Given::Typed(vector),
                false => Given::Spoiled(Some(vector)),
            },
            ..node
        }
    }

    /// Whether the arguments of what builds a vector are its components.
    fn components(&mut self, line: u32, of: Vector, parts: &[usize]) -> bool {
        let kind = match of.of_int {
            true => Number::Int,
            false => Number::Float,
        };
        let wanted = self.numbers.group(Some(kind));
        let mut types = Vec::new();
        for &part in parts {
            types.push(match self.now(self.known[part].given) {
                Given::Typed(t) => Some(t),
                given => {
                    self.passed_over = true;
                    if given.any_type().is_some() {
                        self.unstated(NUMBER_OF_FINDINGS);
                    }
                    None
                }
            });
        }
        let known = types.iter().all(Option::is_some);
        // How many components there are, and how many the model counts: a vector whose type it does
        // not know is one for it.
        let (mut count, mut counted) = (0, 0);
        let fits = |count| count == of.count || parts.len() == 1 && count == 1;
        let whole: usize = types
            .iter()
            .map(|t| match t {
                Some(Type::Vector { of: v, .. }) if v.of_int == of.of_int => v.count,
                _ => 1,
            })
            .sum();
        let waits = types.iter().any(|t| matches!(t, Some(Type::Var(_))));
        let of_rasters = types.iter().flatten().any(|&t| {
            let raster = self.types.as_raster(t).is_some();
            raster || matches!(t, Type::Size(_))
        });
        for (&part, t) in parts.iter().zip(types) {
            let before = (self.faults.len(), self.torn.len());
            match t {
                None => {}
                Some(Type::Number(group)) => {
                    let by_itself = self.known[part].anchor.is_some();
                    self.join(line, wanted, group, by_itself);
                    count += 1;
                    counted += 1;
                }
                Some(Type::Vector { of: v, lent }) if v.of_int == of.of_int => {
                    count += v.count;
                    counted += if lent { 1 } else { v.count };
                }
                // A parameter of a `fn` may stand for a component or for a vector (FN-09).
                Some(Type::Var(_)) => {
                    self.unstated(LIBRARY);
                    return true;
                }
                Some(t) => {
                    self.stranger(&[t]);
                    // Beside a parameter the model waits, and has another code for a collection then.
                    if waits && self.types.is_collection(t) {
                        self.unstated(NUMBER_OF_FINDINGS);
                    }
                    self.fault(self.element_code(t), line);
                }
            }
            // The first one that is none is the finding. Beside a name the model may find a wrong
            // number of them as well.
            if (self.faults.len(), self.torn.len()) != before {
                if !known || self.known[part].names.is_some() && !fits(whole) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                // Beside one of a type that it does not know the model finds nothing.
                if of_rasters {
                    self.unstated(RASTER_TYPES);
                }
                return true;
            }
        }
        if !known {
            return false;
        }
        match (fits(count), fits(counted)) {
            (true, true) => {}
            (false, false) if count == counted => self.fault("E-AUFRUF-01", line),
            _ => self.unstated(RASTER_TYPES),
        }
        !parts.is_empty()
    }

    /// Stops where a name of the library or an operator gets a vector: what they give per component
    /// (LIB-33), the engine does not compute yet.
    pub(super) fn vector_for_the_library(&mut self, types: &[Type]) {
        for &of in types {
            if matches!(self.types.now(of), Type::Vector { .. }) {
                self.unstated(LIBRARY);
            }
        }
    }

    /// The branches of an `if` in a GPU body, where one of them is a value on the GPU: there every
    /// value is one, and the two are of the type of that branch.
    pub(super) fn branches_on_the_gpu(&mut self, id: usize, a: Node, b: Node) -> (Node, Node) {
        let (Given::Typed(x), Given::Typed(y)) = (self.now(a.given), self.now(b.given)) else {
            return (a, b);
        };
        let texel = |of: Type| match self.types.as_raster(of) {
            Some((Dimensions::Zero, texel)) => Some(texel),
            _ => None,
        };
        let on_the_gpu = [texel(x), texel(y)];
        if on_the_gpu == [None, None] || self.scoped.is_on_top(id) {
            return (a, b);
        }
        let of = match (on_the_gpu, x, y) {
            ([Some(x), Some(y)], _, _) => vec![x, y],
            ([Some(x), None], _, y @ (Type::Number(_) | Type::Bool)) => vec![x, y],
            ([None, Some(y)], x @ (Type::Number(_) | Type::Bool), _) => vec![x, y],
            _ => return (a, b),
        };
        let both = if on_the_gpu[0].is_some() { a } else { b };
        let given = both.given;
        let wanted = Wanted::Alike;
        self.later.push(Later::Texels { of, wanted });
        (Node { given, ..a }, Node { given, ..b })
    }

    /// Stops where a list or a pool of values on the GPU stands: the engine has none yet.
    pub(super) fn values_on_the_gpu(&mut self) {
        for id in 0..self.known.len() {
            if let Some(of) = self.known[id].given.any_type()
                && let of = self.types.now(of)
                && self.types.is_collection(of)
                && let innermost = self.types.innermost(of)
                && let Some((Dimensions::Zero, _)) = self.types.as_raster(innermost)
            {
                return self.unstated(IN_A_LIST);
            }
        }
    }

    /// The expressions whose value the program gives out, as the value of `main` or as an effect,
    /// and that is one on the GPU.
    pub(super) fn given_from_the_gpu(&mut self) -> HashSet<usize> {
        let last = self.scoped.main(self.tree).last().copied();
        let last = last.filter(|&last| self.is_on_the_gpu(self.known[last].given));
        last.into_iter().chain(self.sent_from_the_gpu()).collect()
    }

    /// Whether what has this type is a value on the GPU (RASTER-33).
    pub(super) fn is_on_the_gpu(&mut self, of: Given) -> bool {
        let Given::Typed(of) = self.now(of) else {
            return false;
        };
        matches!(self.types.as_raster(of), Some((Dimensions::Zero, _)))
    }
}
