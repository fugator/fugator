//! What can only be told once every type that is fixed is known: `+ - * /` over arguments whose
//! type nothing had fixed, the elements of a collection whose type nothing had fixed, which values
//! are functions, and the values whose type stays open (TYPE-13).

use std::collections::HashSet;

use super::raster::Wanted;
use super::renew::RESET_CONDITION;
use super::types::{LARGE_TYPES, MOST_VISITED, Number, ShapeKind, Type};
use super::unknown::BESIDE_UNKNOWN;
use super::{CODE_OF_A_FINDING, Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS};
use crate::Finding;
use crate::identity::Maker;
use crate::library::{Head, Vector};
use crate::op::Op;
use crate::part::LIBRARY;
use crate::read::Item;
use crate::scope::{
    COLLECTION_FINDINGS, Declared, FN_FINDINGS, Parts, RASTER_TYPES, RECORD_FINDINGS, Role, Texel,
};
use crate::time::Timed;

/// The box of the model for a type of which no rule says whether a pool carries it.
pub(super) const TEXELS: &str = "texel-types";

/// The reason to stop at `=` or `<` over values of a type variable: the question NR-95 asks what
/// that is.
const AT_A_VARIABLE: &str = "NR-95";

/// What keeps a pool from carrying values of a type.
enum Pooled {
    /// They have no fixed size (COLL-15).
    OfNoFixedSize,
    /// No rule says whether it carries them.
    Unknown,
    /// They lie on the GPU by themselves; as elements the model wraps them once more, against GPU-05.
    OnTheGpu,
    /// The model does not know their type (box `raster-signatures` of `67-rasters`).
    Untyped,
}

/// A call that waits for the types of its arguments.
#[derive(Clone, Copy, Debug)]
pub(super) enum Waiting {
    Operator(Op),
    /// `abs`, which takes numbers and no times.
    Magnitude,
    Timed(Timed),
}

/// What waits until the types are known.
#[derive(Debug)]
pub(super) enum Later {
    /// `+ - * /` over an argument whose type nothing had fixed: the arguments and the result are
    /// numbers or times, where they are fixed at all; and `seconds` or `cycle` over one.
    Arithmetic {
        call: Waiting,
        args: Vec<Type>,
        result: Type,
        line: u32,
    },
    /// The arguments of what builds this vector, where a parameter is among them; `wanted` is the
    /// type of its components.
    Components {
        parts: Vec<Type>,
        of: Vector,
        wanted: usize,
        line: u32,
    },
    /// The elements of a collection whose type nothing had fixed have this type.
    Element {
        collection: Type,
        element: Type,
        line: u32,
    },
    /// A `for-each` over a collection whose type nothing had fixed: what its body gives, and what
    /// it gives itself (EACH-03).
    Each {
        collection: Type,
        element: Type,
        result: Type,
        line: u32,
    },
    /// What a pool carries, a value of a fixed size (COLL-15).
    Fixed { of: Type, line: u32 },
    /// The value after `:key` (EACH-22).
    Key { of: Type, line: u32 },
    /// A field path that goes on from a value of this type, by its last `left` fields, to one of
    /// the type `result`.
    Field {
        of: Type,
        id: usize,
        left: usize,
        result: Type,
    },
    /// `with` over a value of this type.
    With {
        of: Type,
        id: usize,
        record: usize,
        values: Vec<(Option<usize>, usize)>,
        paired: bool,
    },
    /// A single word in a pattern over a value of this type.
    Word { of: Type, leaf: usize },
    /// The `match` or the `xfade` over a value of this type.
    Matched { of: Type, id: usize },
    /// The type variables of an operator stand for these types at its use at `id`, whose arguments
    /// `fit`.
    Stands {
        id: usize,
        defop: usize,
        types: Vec<Type>,
        fit: bool,
    },
    /// `=` or `<` over two values of this type.
    Compared { of: Type, less: bool, line: u32 },
    /// A form that yields no function (FN-29), or a cell or a list that holds none (FN-27).
    NoFunction {
        of: Type,
        /// Its type comes from a name.
        named: bool,
        code: &'static str,
        line: u32,
    },
    /// The same where the value has a finding already.
    LostFunction { of: Type },
    /// An argument of a function of `75-identity`.
    Made { of: Type, maker: Maker, line: u32 },
    /// A call of a name of the library over an argument whose type nothing had fixed.
    Library {
        head: Head,
        arg: Type,
        result: Type,
        line: u32,
    },
    /// The type `mix` or an `xfade` asks for `Lerp`, and whether a parameter of a `fn` stands for one of its
    /// values.
    Lerp {
        of: Type,
        of_a_parameter: bool,
        line: u32,
    },
    /// The condition of a `reset-when`.
    Reset { of: Type },
    /// The value of a `do`, at which the model and LET-14 differ where it is a function.
    Do { of: Type },
    /// What a `mean`, `min-of` or `max-of` without `:else` goes over (COLL-49), and whether the text
    /// shows that it is a raster (RASTER-56).
    Else { of: Type, shown: bool, line: u32 },
    /// What stands after the collection of an aggregate (COLL-46).
    Delegate { of: Type, line: u32 },
    /// The stages of an `iterate-all`.
    Stages { of: Type },
    /// What `rel` or `vox` takes: a number of this kind.
    Side { of: Type, kind: Number },
    /// What the delegate of a `generate` gives.
    Texel { of: Type },
    /// What meets where something is computed for each texel of a raster.
    Texels { of: Vec<Type>, wanted: Wanted },
    /// The place at which a `texel` or a `sample` reads a raster, a vector of this type.
    Place { of: Type, wanted: Vector },
    /// The texels of a raster that `sample` reads with a filter, and what the text shows of them.
    Sampled {
        of: Type,
        shown: Option<Texel>,
        line: u32,
    },
    /// Two expressions that give one value, or, where `cell` holds, go into one cell.
    Beside { a: usize, b: usize, cell: bool },
}

impl Checker<'_, '_> {
    /// Whether the type is not known yet and something waits for it that may then find something, or
    /// gives it once it knows others.
    pub(super) fn is_waited_for(&mut self, of: Type) -> bool {
        let of = self.types.now(of);
        if !matches!(of, Type::Var(_)) {
            return false;
        }
        let waits = |later: &Later| match later {
            Later::Arithmetic { args, result, .. } => [&args[..], &[*result]].concat(),
            Later::Stands { types, .. } => types.clone(),
            Later::Components { parts, .. } => parts.clone(),
            Later::Element {
                collection,
                element,
                ..
            } => vec![*collection, *element],
            Later::Each {
                collection,
                element,
                result,
                ..
            } => vec![*collection, *element, *result],
            Later::Library { arg, result, .. } => vec![*arg, *result],
            Later::Texels { of, .. } => of.clone(),
            Later::Field { of, result, .. } => vec![*of, *result],
            Later::Key { of, .. }
            | Later::With { of, .. }
            | Later::Word { of, .. }
            | Later::Matched { of, .. }
            | Later::Compared { of, .. }
            | Later::NoFunction { of, .. }
            | Later::Made { of, .. }
            | Later::Lerp { of, .. }
            | Later::Else { of, .. }
            | Later::Delegate { of, .. }
            | Later::Side { of, .. }
            | Later::Place { of, .. }
            | Later::Sampled { of, .. }
            | Later::Texel { of } => vec![*of],
            Later::Fixed { .. }
            | Later::Beside { .. }
            | Later::LostFunction { .. }
            | Later::Reset { .. }
            | Later::Do { .. }
            | Later::Stages { .. } => Vec::new(),
        };
        let waiting: Vec<Type> = self.later.iter().flat_map(waits).collect();
        waiting.into_iter().any(|t| self.types.innermost(t) == of)
    }

    /// The value of a form, a cell or a list, which is no function (FN-27, FN-29).
    /// Whether its type comes from a name counts where it met an unknown one.
    pub(super) fn no_function(&mut self, given: Given, named: bool, code: &'static str, line: u32) {
        match given {
            Given::Typed(of) => self.later.push(Later::NoFunction {
                of,
                named,
                code,
                line,
            }),
            Given::Spoiled(Some(of)) => self.later.push(Later::LostFunction { of }),
            _ => {}
        }
    }

    /// What waited for the types.
    pub(super) fn solve(&mut self) {
        let before = self.faults.len();
        let waiting = self.settle();
        let waiting = self.fixed_from_outside(waiting);
        self.beside_an_open_type(&waiting);
        self.library_in_vain(&waiting);
        for later in waiting {
            self.known_at_last(later);
            if self.types.visited > MOST_VISITED {
                self.unstated(LARGE_TYPES);
                break;
            }
        }
        if self.faults.len() > before && self.functions.any_shared() {
            self.unstated(NUMBER_OF_FINDINGS);
        }
    }

    /// What gives a type once those before it are known, until none of it gets further. What
    /// still waits then.
    fn settle(&mut self) -> Vec<Later> {
        let mut waiting = std::mem::take(&mut self.later);
        loop {
            let count = waiting.len();
            let mut still = Vec::new();
            for later in waiting {
                let before = self.faults.len();
                let settled = match &later {
                    Later::Arithmetic {
                        call,
                        args,
                        result,
                        line,
                    } => self.arithmetic(*call, args, *result, *line),
                    Later::Library {
                        head,
                        arg,
                        result,
                        line,
                    } => self.library_solve(*head, *arg, *result, *line),
                    Later::Components {
                        parts,
                        of,
                        wanted,
                        line,
                    } => self.components_at_last(parts, *of, *wanted, *line),
                    Later::Field {
                        of,
                        id,
                        left,
                        result,
                    } => self.rest_of_a_path(*id, *of, *left, *result),
                    Later::With {
                        of,
                        id,
                        record,
                        values,
                        paired,
                    } => self.with(*id, *of, *record, values, *paired),
                    Later::Word { of, leaf } => self.word(*leaf, *of),
                    &Later::Element {
                        collection,
                        element,
                        line,
                    } => self.elements(collection, element, line),
                    &Later::Each {
                        collection,
                        element,
                        result,
                        line,
                    } => {
                        let known = !matches!(self.types.now(element), Type::Var(_));
                        known && self.result_of_each(collection, element, result, line)
                    }
                    _ => false,
                };
                if !settled {
                    still.push(later);
                } else if self.faults.len() > before
                    && self.one_line.is_none()
                    && !matches!(later, Later::Word { .. })
                {
                    self.unstated(LINE_OF_A_FINDING);
                }
            }
            let further = still.len() < count;
            // A path that got further may wait anew.
            still.append(&mut self.later);
            waiting = still;
            if !further && !self.left_unknown() {
                return waiting;
            }
        }
    }

    /// `+ - * /`, `abs`, `seconds` or `cycle` over arguments of these types, once they are known;
    /// whether they are.
    fn arithmetic(&mut self, call: Waiting, args: &[Type], result: Type, line: u32) -> bool {
        let types: Vec<Type> = args.iter().map(|&t| self.seen(t)).collect();
        let operator = matches!(call, Waiting::Operator(_));
        let unknown = types.contains(&Type::Unknown)
            || operator && args.iter().any(|&of| self.brought_to_unknown(of, result));
        let cycle = matches!(call, Waiting::Timed(Timed::Cycle));
        if unknown && !cycle {
            self.turned_out_unknown(&types, result, line);
            return true;
        }
        if types.iter().any(|t| matches!(t, Type::Var(_))) {
            return false;
        }
        if unknown && self.cycle_is_unknown() {
            self.turned_out_unknown(&types, result, line);
            return true;
        }
        let before = (self.faults.len(), self.torn.len());
        let given = match call {
            Waiting::Timed(timed) => self.timed_at_last(timed, line, &types).any_type(),
            Waiting::Operator(op) if types.iter().any(|t| t.is_time()) => {
                self.over_times(op, line, &types).any_type()
            }
            Waiting::Operator(_) | Waiting::Magnitude => {
                let mut group = None;
                for &t in &types {
                    match (t, group) {
                        (Type::Number(g), None) => group = Some(g),
                        (Type::Number(g), Some(first)) => {
                            self.join(line, first, g, false);
                        }
                        // Over a collection that a parameter brings the model gives the finding at
                        // the call, with another code.
                        _ if self.types.is_collection(t) => self.unstated(COLLECTION_FINDINGS),
                        _ => {
                            self.vector_for_the_library(&[t]);
                            self.stranger(&[t]);
                            self.fault("E-TYP-09", line);
                        }
                    }
                }
                group.map(Type::Number)
            }
        };
        if let Some(given) = given
            && !self.unify(result, given)
        {
            // What fixed the result by now is no number: whether the finding stands there or here,
            // and with which code, no rule says.
            self.unstated(CODE_OF_A_FINDING);
            self.fault("E-TYP-09", line);
        }
        if (self.faults.len(), self.torn.len()) != before {
            for &t in &types {
                self.types.spoil(t);
            }
            self.types.spoil(result);
            if self.one_line.is_none() {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
        true
    }

    /// The elements of a collection, once its type is known; whether it is.
    fn elements(&mut self, collection: Type, element: Type, line: u32) -> bool {
        let collection = self.seen(collection);
        if matches!(collection, Type::Var(_)) {
            return false;
        }
        if collection == Type::Unknown {
            return self.unify(collection, element);
        }
        let Some((_, of)) = self.types.as_collection(collection) else {
            // COLL-61.
            self.over_a_raster(collection);
            self.fault_on(&[collection], "E-TYP-07", line);
            self.types.give_up(element);
            return true;
        };
        // Where the elements are of another type than what is done with them, the model says
        // nothing (#434); the rules do, but in which line and how often they do not say.
        if !self.unify(of, element) {
            self.unstated(COLLECTION_FINDINGS);
        }
        true
    }

    /// Each `for-each` whose body still has an open type gives a list of that type (EACH-03). Where
    /// only what is done with the list fixes it, the model finds none and says `E-TYP-01`, which no
    /// rule does.
    fn fixed_from_outside(&mut self, waiting: Vec<Later>) -> Vec<Later> {
        let mut open = Vec::new();
        for later in waiting {
            match later {
                Later::Each {
                    collection,
                    element,
                    result,
                    line,
                } if self.result_of_each(collection, element, result, line) => open.push(element),
                _ => self.later.push(later),
            }
        }
        if open.is_empty() {
            return std::mem::take(&mut self.later);
        }
        let waiting = self.settle();
        let fixed = |&of: &Type| !matches!(self.types.now(of), Type::Var(_));
        if open.iter().any(fixed) {
            self.unstated(COLLECTION_FINDINGS);
        }
        waiting
    }

    /// What a `for-each` gives, once its collection is known; whether it is.
    fn result_of_each(&mut self, collection: Type, element: Type, result: Type, line: u32) -> bool {
        let collection = self.seen(collection);
        if matches!(collection, Type::Var(_)) {
            return false;
        }
        let kind = self.types.as_collection(collection);
        let kind = kind.map_or(ShapeKind::List, |(kind, _)| kind);
        if kind == ShapeKind::Pool {
            self.later.push(Later::Fixed { of: element, line });
        }
        let given = match self.types.now(element) {
            Type::Unit => Type::Unit,
            element => {
                let all = self.types.collection(kind, element);
                self.list_or_pool(Some(collection), all);
                all
            }
        };
        // Which finding it is where what is done with it needs another type, no rule says.
        if !self.unify(result, given) {
            self.unstated(COLLECTION_FINDINGS);
        }
        true
    }

    /// `+ - * /` beside a number fix nothing (LIB-34); the arguments that are numbers are of one
    /// type.
    fn beside_an_open_type(&mut self, waiting: &[Later]) {
        for later in waiting {
            let Later::Arithmetic {
                args, result, line, ..
            } = later
            else {
                continue;
            };
            let mut group = None;
            for &t in args {
                if let Type::Number(g) = self.types.now(t) {
                    match group {
                        None => group = Some(g),
                        Some(first) => {
                            self.join(*line, first, g, false);
                        }
                    }
                }
            }
            // What the result is where an argument stays open, no rule says once something else
            // fixes it.
            if !matches!(self.types.now(*result), Type::Var(_)) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
    }

    /// What keeps a pool from carrying values of this type (COLL-14, COLL-15), whatever lies in it:
    /// no rule says it of a time, a text or an enum with a payload, and of a record it is so where
    /// it is of a field.
    fn in_a_pool(&mut self, of: Type) -> Option<Pooled> {
        let types = &self.scoped.types;
        let of = self.types.now(of);
        let mut todo = match of {
            // The model does not look into an element of a `retain`.
            Type::Made(_) if self.types.as_retained(of).is_some() => return Some(Pooled::Unknown),
            Type::Made(_) if self.is_raster(of) => return Some(Pooled::OnTheGpu),
            Type::Size(_) | Type::Place(_) => return Some(Pooled::Untyped),
            Type::Made(_) => return Some(Pooled::OfNoFixedSize),
            Type::Events(_) => return Some(Pooled::OfNoFixedSize),
            Type::Number(_) | Type::Bool | Type::Unit | Type::Id => return None,
            Type::Var(_) | Type::Unknown => return None,
            Type::Defined(of) => vec![of],
            _ => return Some(Pooled::Unknown),
        };
        let mut seen: HashSet<usize> = todo.iter().copied().collect();
        let mut unknown = false;
        while let Some(of) = todo.pop() {
            unknown |= matches!(&types[of].parts, Parts::Enum(cases) if !cases.concat().is_empty());
            for part in types[of].held() {
                match part {
                    Declared::List(_) | Declared::Function(_) => {
                        return Some(Pooled::OfNoFixedSize);
                    }
                    Declared::Named(of) if seen.insert(*of) => todo.push(*of),
                    Declared::Named(_)
                    | Declared::Int
                    | Declared::Float
                    | Declared::Bool
                    | Declared::Unit
                    | Declared::Id => {}
                    _ => unknown = true,
                }
            }
        }
        unknown.then_some(Pooled::Unknown)
    }

    /// What asks only which type a value has in the end.
    fn known_at_last(&mut self, later: Later) {
        let before = self.faults.len();
        let of = match later {
            Later::Arithmetic { args, .. } => {
                // Only a `cycle` waits beside an unknown argument for the type of the other one.
                if args.iter().any(|&of| self.seen(of) == Type::Unknown) {
                    self.unstated(BESIDE_UNKNOWN);
                }
                return;
            }
            Later::Word { .. } | Later::Element { .. } | Later::Each { .. } => return,
            Later::Fixed { of, line } => {
                match self.in_a_pool(of) {
                    Some(Pooled::OfNoFixedSize) => self.fault("E-TYP-09", line),
                    Some(Pooled::Unknown) => self.open = Some(TEXELS),
                    Some(Pooled::OnTheGpu) => self.unstated(RASTER_TYPES),
                    Some(Pooled::Untyped) => self.stops_later(RASTER_TYPES),
                    None => {}
                }
                of
            }
            Later::Key { of, line } => {
                if !self.is_a_key(of) {
                    self.stranger(&[of]);
                    self.fault("E-TYP-02", line);
                }
                of
            }
            Later::Library {
                head, arg, result, ..
            } => return self.library_open(head, arg, result),
            Later::Lerp {
                of,
                of_a_parameter,
                line,
            } => {
                if let Type::Rigid(variable) = self.types.now(of) {
                    self.lacks(variable, None);
                    return;
                }
                self.library_lerp(of, of_a_parameter, line);
                of
            }
            Later::Matched { of, id } => {
                self.matched(id, of);
                return;
            }
            Later::Stands {
                id,
                defop,
                types,
                fit,
            } => {
                self.stands(id, defop, &types, fit);
                return;
            }
            // Its type stays open, which has its finding, unless no one uses it (TYPE-13).
            Later::Field { id, .. } | Later::With { id, .. } => {
                self.unsettled.push(id);
                return;
            }
            Later::Compared { of, less, line } => {
                self.compared(of, less, line);
                of
            }
            Later::NoFunction {
                of,
                named,
                code,
                line,
            } => {
                let of = self.types.now(of);
                let function = match code {
                    "E-FUNKTION-02" => self.types.has_function(of),
                    _ => self.types.is_function(of),
                };
                if function && !self.types.has_function_outside_rasters(of) {
                    self.unstated(RASTER_TYPES);
                }
                if function && !(named && self.lost_behind_a_name(of)) {
                    self.fault(code, line);
                }
                of
            }
            Later::Made { of, maker, line } => {
                let of = self.types.now(of);
                self.made_of(of, maker, line);
                of
            }
            Later::Components { .. } => return self.unstated(LIBRARY),
            Later::LostFunction { of } => {
                // Whether a function is a finding beside another one, no rule says.
                if self.types.has_function(of) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                return;
            }
            Later::Else { of, shown, line } => {
                let of = self.seen(of);
                // Beside another finding on what it goes over, the model does not give this one; and
                // over what is unknown it gives one where the text shows a collection.
                if of == Type::Unknown {
                    self.unstated(BESIDE_UNKNOWN);
                } else if self.types.is_collection(of) || shown {
                    self.findings.push(Finding {
                        code: "E-SAMMLUNG-01".to_string(),
                        line,
                    });
                } else {
                    self.unstated(COLLECTION_FINDINGS);
                }
                of
            }
            Later::Delegate { of, line } => {
                let of = self.seen(of);
                match of {
                    Type::Var(_) => self.unstated(COLLECTION_FINDINGS),
                    // Whether it is a function or one argument too many, nobody knows.
                    Type::Unknown => self.unstated(BESIDE_UNKNOWN),
                    _ if self.types.is_function(of) => self.fault("E-SAMMLUNG-07", line),
                    _ => self.fault("E-AUFRUF-01", line),
                }
                of
            }
            Later::Stages { of } => {
                // FN-27 says that a function is no element; the model gives no finding here.
                if self.types.has_function(of) {
                    self.unstated(COLLECTION_FINDINGS);
                }
                return;
            }
            Later::Do { of } => {
                let of = self.types.now(of);
                if self.types.is_function(of) {
                    self.unstated(FN_FINDINGS);
                }
                return;
            }
            Later::Side { of, kind } => return self.side(of, kind),
            Later::Texel { of } => return self.texel(of),
            Later::Texels { of, wanted } => return self.texels(&of, wanted),
            Later::Place { of, wanted } => return self.place_of_a_texel(of, wanted),
            Later::Sampled { of, shown, line } => return self.sampled(of, shown, line),
            Later::Beside { a, b, cell } => return self.beside_a_raster(a, b, cell),
            Later::Reset { of } => {
                // Where it turned out unknown, a use beside it that takes no `Bool` may be a finding.
                if self.seen(of) != Type::Bool {
                    self.unstated(RESET_CONDITION);
                }
                return;
            }
        };
        if self.faults.len() != before {
            self.types.spoil(of);
            if self.one_line.is_none() {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
    }

    /// `=` or `<` over two values of this type: two functions do not compare (FN-27).
    fn compared(&mut self, of: Type, less: bool, line: u32) {
        match self.types.now(of) {
            Type::Number(_) | Type::Var(_) | Type::ShowTime | Type::Duration | Type::Unknown => {}
            Type::Bool | Type::String | Type::Keyword | Type::Id if !less => {}
            // With an `Id` there is nothing to compute (ID-01).
            Type::Id => self.fault("E-TYP-09", line),
            // What `<` does at another type than a number, only the library says.
            Type::Bool | Type::String | Type::Keyword => self.open = Some(LIBRARY),
            Type::Size(_) | Type::Place(_) => self.unstated(RASTER_TYPES),
            // Two vectors have `=` (LIB-35) and no `<`.
            Type::Vector { .. } if !less => {}
            Type::Vector { lent: true, .. } => self.unstated(RASTER_TYPES),
            Type::Vector { .. } => self.fault("E-TYP-09", line),
            Type::Unit | Type::Events(_) if !less => self.fault("E-TYP-12", line),
            Type::Unit | Type::Events(_) => self.open = Some(LIBRARY),
            Type::Defined(of) => self.compared_values(of, less, line),
            Type::Rigid(of) => {
                let needs = self.scoped.variables[of].needs.iter();
                let mut needs = needs.map(|&interface| &self.scoped.interfaces[interface]);
                if needs.any(|interface| interface.hides) {
                    self.unstated(RECORD_FINDINGS);
                }
                self.stops_later(AT_A_VARIABLE);
            }
            Type::Made(shape) => match self.types.shapes[shape].kind {
                ShapeKind::Function => self.fault("E-FUNKTION-04", line),
                ShapeKind::Raster(_) => self.unstated(RASTER_TYPES),
                // What two collections are to each other, only the library says.
                ShapeKind::Retained if !less => self.fault("E-TYP-12", line),
                ShapeKind::List | ShapeKind::Pool | ShapeKind::Retained => {
                    self.open = Some(LIBRARY);
                }
            },
        }
    }

    /// A value whose type nothing fixes is `E-TYP-01`, except in a `fn` that no one uses
    /// (TYPE-13, FN-08).
    pub(super) fn open_types(&mut self) {
        let scoped = self.scoped;
        let tree = self.tree;
        if self.types.vars.is_empty() && !self.numbers.any_unsettled() {
            return;
        }
        let nodes = tree.nodes();
        let mut used = vec![false; scoped.bindings.len()];
        let mut early = vec![false; scoped.bindings.len()];
        for of in &scoped.uses {
            if of.forward {
                early[of.binding] = true;
            } else {
                used[of.binding] = true;
            }
        }
        let mut exempt = vec![false; nodes.len()];
        // What a `readback` says of its delay is a number in the text and has no type (GPU-56).
        for (id, role) in scoped.roles.iter().enumerate() {
            if let Role::Prev {
                start,
                delay: Some(_),
                ..
            } = role
                && let Item::Seq { children, .. } = &nodes[id].item
            {
                for &k in &children[2 + usize::from(start.is_some())..] {
                    exempt[k..scoped.ends[k]].fill(true);
                }
            }
        }
        // A `fn` before the last expression of a body: nobody uses it (TYPE-13).
        let bodies = scoped.roles.iter().filter_map(|role| match role {
            Role::Body { body, .. }
            | Role::Fn { body, .. }
            | Role::ResetWhen { body, .. }
            | Role::EveryWhen { body, .. }
            | Role::ForEach { body, .. } => Some(&body[..]),
            Role::Defop(defop) => Some(&scoped.defops[*defop].body[..]),
            _ => None,
        });
        let main = scoped.main(tree);
        for body in bodies.chain([&main[..]]) {
            let before_last = body.split_last().map_or(&[][..], |(_, before)| before);
            for &id in before_last {
                if matches!(scoped.roles[id], Role::Fn { .. }) {
                    exempt[id..scoped.ends[id]].fill(true);
                }
            }
        }
        for (binding, of) in scoped.bindings.iter().enumerate() {
            if !used[binding] && matches!(scoped.roles[of.expression], Role::Fn { .. }) {
                exempt[of.expression..scoped.ends[of.expression]].fill(true);
            }
        }
        // What a field path or a `with` over a value without a type has beside its finding, no
        // rule says.
        if self.unsettled.iter().any(|&id| !exempt[id]) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let (mut open, mut seen) = (Open::default(), [HashSet::new(), HashSet::new()]);
        for &id in &scoped.order {
            if !exempt[id]
                && !matches!(scoped.roles[id], Role::Defop(_))
                && let Some(t) = self.known[id].given.any_type()
            {
                self.open_in(t, &mut seen, &mut open);
            }
            // Types can be large; the walk over them is bounded.
            if open.types.len() + open.numbers.len() > 8 {
                break;
            }
        }
        // A function no one uses inside the expression of a name no one uses: whether it is one
        // of those that TYPE-13 leaves open, the rules do not say.
        let unread = scoped.bindings.iter().enumerate().any(|(binding, of)| {
            // A name that only a use before its binding reads: whether that is a use, no
            // rule says.
            !used[binding]
                && (early[binding] || !exempt[of.expression])
                && (of.expression..scoped.ends[of.expression])
                    .any(|k| matches!(scoped.roles[k], Role::Fn { .. }))
        });
        if open.is_empty() {
            return;
        }
        if open.types.iter().any(|&v| self.types.vars[v].beside) {
            self.unstated(BESIDE_UNKNOWN);
            return;
        }
        self.library_unfixed(&open.types);
        let spoiled = open.types.iter().any(|&v| self.types.vars[v].spoiled)
            || !open.numbers.is_empty() && !self.faults.is_empty()
            || self.passed_over;
        if unread || spoiled {
            self.unstated(NUMBER_OF_FINDINGS);
            return;
        }
        // One finding for one value: two that are open apart from each other may be two.
        let mut groups: Vec<Open> = Vec::new();
        for (id, role) in scoped.roles.iter().enumerate() {
            let source = match role {
                Role::Arg => true,
                Role::List(items) => items.is_empty(),
                _ => false,
            };
            if !source || exempt[id] {
                continue;
            }
            let mut mine = Open::default();
            if let Some(t) = self.known[id].given.any_type() {
                self.open_in(t, &mut [HashSet::new(), HashSet::new()], &mut mine);
            }
            if mine.is_empty() {
                continue;
            }
            let (meet, apart): (Vec<_>, Vec<_>) =
                groups.into_iter().partition(|group| group.meets(&mine));
            for group in meet {
                mine.types.extend(group.types);
                mine.numbers.extend(group.numbers);
            }
            groups = apart;
            groups.push(mine);
            if groups.len() > 8 {
                break;
            }
        }
        if groups.len() > 1 || groups.is_empty() && open.types.len() + open.numbers.len() > 1 {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let line = match open.types[..] {
            [first, ..] => self.types.vars[first].line,
            // The line of a number is told only where all stand in one.
            [] => self.one_line.unwrap_or(nodes[0].line),
        };
        if self.one_line.is_none() {
            self.unstated(LINE_OF_A_FINDING);
        }
        self.fault("E-TYP-01", line);
    }

    /// What nothing has fixed in this type, except where it has a finding already.
    fn open_in(&mut self, t: Type, seen: &mut [HashSet<usize>; 2], open: &mut Open) {
        self.types.open(t, &mut seen[0], &mut open.types);
        open.types.retain(|&v| !self.types.is_given_up(v));
        if self.numbers.any_unsettled() {
            self.types
                .unsettled(&mut self.numbers, t, &mut seen[1], &mut open.numbers);
        }
    }
}

/// What nothing has fixed: types, and groups of numbers that may be an `Int` or a `Float`.
#[derive(Default)]
struct Open {
    types: Vec<usize>,
    numbers: Vec<usize>,
}

impl Open {
    fn is_empty(&self) -> bool {
        self.types.is_empty() && self.numbers.is_empty()
    }

    fn meets(&self, other: &Open) -> bool {
        self.types.iter().any(|v| other.types.contains(v))
            || self.numbers.iter().any(|g| other.numbers.contains(g))
    }
}
