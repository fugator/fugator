//! The types of the calls of `library.rs`. What the engine takes from the rules:
//!
//! - `and` and `or` take `Bool` and give one (LIB-05, LIB-06).
//! - `>`, `<=`, `>=`, `min`, `max` and `clamp` say what they do with `<` and `=` (LIB-11 to
//!   LIB-16), so they take two values of one type as those do (NUM-07, LIB-17). `min`, `max` and
//!   `clamp` give one of that type.
//! - `abs` takes a number, as the negation does (LIB-18, LIB-19), and no time.
//! - `sqrt`, `floor`, `ceil`, `round` and `fract` take a `Float` and give one (LIB-20 to LIB-23).
//!   A vector has them too (LIB-33), so a call over an argument whose type nothing has fixed
//!   waits, as `+` does.
//! - `floor-int`, `ceil-int`, `round-int` and `int` give an `Int` for a `Float` (LIB-24), `float`
//!   a `Float` for an `Int` (LIB-28).
//! - `lerp`, and `mix`, which is the same (LIB-29), take two values of one type that has `Lerp`, and
//!   a `Float` (FADE-18, FADE-19). Among the types
//!   the engine has, only `Float` has it (FADE-19); another is `E-TYP-12`.
//!
//! Where no rule says what the checker reports, or the model gives another finding than a rule, the
//! engine stops for [`FINDINGS_ON_THE_LIBRARY`] (#440):
//!
//! - Nothing but the call itself says which type its argument has. `floor-int`, `ceil-int`,
//!   `round-int` and `int` take only a `Float` (LIB-24) and `float` only an `Int` (LIB-28), and
//!   where `sqrt` and its like give a `Float`, they were given one; the model waits until
//!   something else fixes the argument, and finds `E-TYP-01` where nothing does. Nor does it look
//!   whether what the call gives fits what stands beside it (FN-09).
//! - Two uses of a name need two types and one of them is such a call: TYPE-03 says `E-TYP-10`, the
//!   model `E-TYP-09` at the call.
//! - The values of a `mix` have no sure type because of another finding, also where only literals
//!   without a point stand in them: whether a missing `Lerp` is found beside it.
//! - A parameter of a `fn` is one of the values of a `mix`, and nothing but literals without a
//!   point says which type of number it has: the body is right for a `Float` (FN-09), and the
//!   model finds a missing `Lerp`.
//!
//! In which line a finding stands where a call that converts takes a name bound in another line, or
//! where an argument comes through a call of a `fn`, no rule says either; that is
//! [`LINE_OF_A_FINDING`].

use std::collections::HashMap;

use super::later::{Later, Waiting};
use super::types::{Number, ShapeKind, Type};
use super::{Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node};
use crate::Finding;
use crate::library::Head;
use crate::op::Op;
use crate::part::LIBRARY;
use crate::scope::{COLLECTION_FINDINGS, FN_FINDINGS, RASTER_TYPES, RECORD_FINDINGS};

/// The reason to stop where no rule says what the checker reports on a call of the library, or the
/// model says something else than a rule.
const FINDINGS_ON_THE_LIBRARY: &str = "findings on calls of the library";

/// The type a call gives.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Gives {
    Bool,
    Int,
    Float,
    /// That of its arguments; for `mix`, of the first two.
    TheirType,
}

fn gives(head: Head) -> Gives {
    match head {
        Head::And | Head::Or | Head::Greater | Head::AtMost | Head::AtLeast => Gives::Bool,
        Head::FloorInt | Head::CeilInt | Head::RoundInt | Head::Int => Gives::Int,
        Head::Sqrt | Head::Floor | Head::Ceil | Head::Round | Head::Fract | Head::Float => {
            Gives::Float
        }
        Head::Min | Head::Max | Head::Clamp | Head::Abs | Head::Mix | Head::Lerp => {
            Gives::TheirType
        }
    }
}

/// For a call that takes one type of number and gives one, both; none for the others.
fn converts(head: Head) -> Option<(Number, Number)> {
    match (head, gives(head)) {
        (_, Gives::Bool | Gives::TheirType) => None,
        (_, Gives::Int) => Some((Number::Float, Number::Int)),
        (Head::Float, _) => Some((Number::Int, Number::Float)),
        (_, Gives::Float) => Some((Number::Float, Number::Float)),
    }
}

/// What the checker keeps of the calls of the library.
#[derive(Default)]
pub(super) struct Seen {
    /// The types of arguments of which only the call that takes them says something.
    open_arguments: Vec<usize>,
    /// Whether one that converts a number stands over a name.
    converts_names: bool,
    /// Whether a `mix` stands over a name.
    mixes_names: bool,
    /// Whether the values of a `mix` have by themselves only literals without a point.
    mixes_literals: bool,
}

/// The arguments whose type the call gives.
fn typing<T>(head: Head, args: &[T]) -> &[T] {
    match head {
        Head::Mix | Head::Lerp => &args[..args.len().min(2)],
        _ => args,
    }
}

impl Checker<'_, '_> {
    /// Notes at the node of a call where its type comes from, and says which type of number it has by
    /// what stands in it alone.
    pub(super) fn library_note(
        &mut self,
        node: &mut Node,
        head: Head,
        args: &[Node],
    ) -> Option<Number> {
        let complete = head.takes(args.len());
        // Whether what gives one of its arguments has a type without one, no rule says.
        if args.is_empty() && matches!(head, Head::Mix | Head::Lerp) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        // Where a finding stands in another line too, no rule says: a call that converts the value
        // of a name meets what its expression says, and one over what comes through a call of a
        // `fn` meets the `fn`.
        let elsewhere =
            converts(head).is_some() && node.names.is_some() || args.iter().any(|arg| arg.applied);
        let found = complete
            && matches!(node.given, Given::Spoiled(_))
            && args.iter().all(|arg| matches!(arg.given, Given::Typed(_)));
        if elsewhere && found && self.breaks.last() != Some(&0) {
            self.unstated(LINE_OF_A_FINDING);
        }
        let args = typing(head, args);
        if args.iter().any(|arg| arg.names.is_some()) {
            self.library.mixes_names |= matches!(head, Head::Mix | Head::Lerp) && complete;
            self.library.converts_names |= converts(head).is_some();
        }
        node.applied = gives(head) != Gives::Bool && args.iter().any(|arg| arg.applied);
        // While the call waits for its argument, its type comes from there; and so it does where a
        // literal without a point stands beside a name, as in `(floor-int (max 1 x))`.
        let by_a_name = matches!(node.given, Given::Typed(Type::Var(_)))
            || args.iter().any(|arg| arg.named && arg.anchor.is_none());
        match gives(head) {
            Gives::Bool => None,
            Gives::Int => {
                node.pointed = false;
                node.named = by_a_name;
                Some(Number::Int)
            }
            // As a literal with a point, unless it is `applied`.
            Gives::Float => {
                node.pointed = !by_a_name;
                node.named = by_a_name;
                Some(Number::Float)
            }
            Gives::TheirType => {
                node.pointed = args.iter().any(|arg| arg.pointed);
                node.named = !node.pointed && args.iter().any(|arg| arg.named);
                // They give one of their arguments, as a branch of an `if` gives its value.
                node.chosen = node.named;
                node.renewed = args.iter().any(|arg| arg.renewed);
                args.iter().find_map(|arg| arg.anchor)
            }
        }
    }

    fn number(&mut self, kind: Number) -> Type {
        Type::Number(self.numbers.group(Some(kind)))
    }

    pub(super) fn is_float(&mut self, of: Type) -> bool {
        matches!(self.types.now(of), Type::Number(g) if self.numbers.kind(g) == Some(Number::Float))
    }

    /// As [`Checker::result`]: the type a call gives, whatever its arguments are.
    pub(super) fn library_result(&mut self, head: Head, args: &[Given]) -> Option<Type> {
        match gives(head) {
            Gives::Bool => Some(Type::Bool),
            Gives::Int => Some(self.number(Number::Int)),
            Gives::Float => Some(self.number(Number::Float)),
            Gives::TheirType => {
                let mut of = None;
                for shape in typing(head, args).iter().filter_map(|arg| arg.any_type()) {
                    let shape = self.types.now(shape);
                    if matches!(shape, Type::Number(g) if self.numbers.kind(g).is_some()) {
                        return Some(shape);
                    }
                    of.get_or_insert(shape);
                }
                of
            }
        }
    }

    /// As [`Checker::fits`]: whether every argument whose type the engine knows is one the call
    /// can take beside the others. It fixes no type.
    pub(super) fn library_fits(&mut self, head: Head, args: &[Given]) -> bool {
        match head {
            Head::And | Head::Or => self.fits_each(args, Type::Bool),
            Head::Greater | Head::AtMost | Head::AtLeast | Head::Min | Head::Max | Head::Clamp => {
                self.fits(Op::Less, args)
            }
            Head::Abs => !self.has_times(args) && self.fits(Op::Subtract, args),
            Head::Sqrt
            | Head::Floor
            | Head::Ceil
            | Head::Round
            | Head::Fract
            | Head::FloorInt
            | Head::CeilInt
            | Head::RoundInt
            | Head::Int => {
                let float = self.number(Number::Float);
                self.fits_each(args, float)
            }
            Head::Float => {
                let int = self.number(Number::Int);
                self.fits_each(args, int)
            }
            // Whether the two values have `Lerp`, too, is told only where one is a `Float` by now,
            // or nothing is known of either.
            Head::Mix | Head::Lerp => {
                let float = self.number(Number::Float);
                let (values, weight) = args.split_at(args.len().min(2));
                let known: Vec<Type> = values.iter().filter_map(|arg| arg.any_type()).collect();
                let has_lerp = known.is_empty() || known.iter().any(|&t| self.is_float(t));
                let open = |t: &Type| matches!(t, Type::Var(_));
                has_lerp
                    && !known.iter().any(open)
                    && self.fits_each(values, float)
                    && self.fits_each(weight, float)
            }
        }
    }

    fn fits_each(&mut self, args: &[Given], wanted: Type) -> bool {
        args.iter()
            .all(|arg| self.alike(arg.any_type(), Some(wanted)))
    }

    /// As [`Checker::typed_or_later`]: a call with the right number of arguments, each with a type,
    /// some of which nothing may have fixed yet.
    pub(super) fn library_call(
        &mut self,
        head: Head,
        line: u32,
        args: Vec<Type>,
        anchors: &[Option<Number>],
        nodes: &[Node],
    ) -> Given {
        match head {
            Head::And | Head::Or => {
                for (&arg, node) in args.iter().zip(nodes) {
                    if !self.unify(arg, Type::Bool) {
                        let arg = self.types.now(arg);
                        self.no_element(arg, *node, line);
                    }
                }
                Given::Typed(Type::Bool)
            }
            Head::Greater => {
                self.ordered(line, &args, (anchors, nodes), &[true]);
                Given::Typed(Type::Bool)
            }
            // `<` and `=` each ask for their type (LIB-12, LIB-13).
            Head::AtMost | Head::AtLeast => {
                self.ordered(line, &args, (anchors, nodes), &[true, false]);
                Given::Typed(Type::Bool)
            }
            Head::Min | Head::Max => match self.ordered(line, &args, (anchors, nodes), &[true]) {
                true => Given::Typed(args[0]),
                false => Given::Spoiled(Some(args[0])),
            },
            // `min` over `max` (LIB-16).
            Head::Clamp => match self.ordered(line, &args, (anchors, nodes), &[true, true]) {
                true => Given::Typed(args[0]),
                false => Given::Spoiled(Some(args[0])),
            },
            // A `Duration` has a negation (TIME-05), but no `abs`.
            Head::Abs if args[0].is_time() => {
                self.fault("E-TYP-09", line);
                Given::Spoiled(None)
            }
            Head::Abs if matches!(args[0], Type::Var(_)) => {
                let result = self.types.var(line);
                self.later.push(Later::Arithmetic {
                    call: Waiting::Magnitude,
                    args,
                    result,
                    line,
                });
                Given::Typed(result)
            }
            Head::Abs => self.typed_or_later(Op::Subtract, line, args, anchors, nodes),
            Head::Sqrt
            | Head::Floor
            | Head::Ceil
            | Head::Round
            | Head::Fract
            | Head::FloorInt
            | Head::CeilInt
            | Head::RoundInt
            | Head::Int
            | Head::Float => {
                if let Type::Var(_) = args[0] {
                    let result = self.types.var(line);
                    self.later.push(Later::Library {
                        head,
                        arg: args[0],
                        result,
                        line,
                    });
                    return Given::Typed(result);
                }
                let (fits, result) = self.converted(head, line, args[0], anchors[0].is_some());
                match fits {
                    true => Given::Typed(result),
                    false => Given::Spoiled(Some(result)),
                }
            }
            Head::Mix | Head::Lerp => self.mixed(line, &args, anchors, nodes),
        }
    }

    /// Values of one type on which `<` or, where `less` says no, `=` is asked, each as often as it
    /// says. Whether they are of one type.
    fn ordered(
        &mut self,
        line: u32,
        args: &[Type],
        known: (&[Option<Number>], &[Node]),
        less: &[bool],
    ) -> bool {
        let fits = self.of_one_type(line, args, known);
        if fits && !matches!(self.types.now(args[0]), Type::Number(_)) {
            for &less in less {
                let of = args[0];
                self.later.push(Later::Compared { of, less, line });
            }
        }
        // As for `=`: whether a value that does not compare, beside one of another type, is two
        // findings, no rule says.
        if !fits && known.1.iter().any(|arg| arg.named || arg.applied) {
            let mut lacks = |t: Type, less: bool| {
                matches!(self.types.now(t), Type::Unit | Type::Events(_)) || !self.compares(t, less)
            };
            if less.contains(&false) && args.iter().any(|&t| lacks(t, false)) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
        fits
    }

    /// Makes the types of the arguments one; whether they could be.
    fn of_one_type(
        &mut self,
        line: u32,
        args: &[Type],
        (anchors, nodes): (&[Option<Number>], &[Node]),
    ) -> bool {
        let torn = self.torn.len();
        let mut anchored = anchors[0].is_some();
        // `clamp` is `min` over `max` (LIB-16): what an argument is fixed to beside a call with a
        // finding, and whether its type is a finding with another code, no rule says.
        let mut found = None;
        for (&arg, &anchor) in args.iter().zip(anchors).skip(1) {
            if found.is_some() && matches!(self.types.now(arg), Type::Var(_)) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            let by_themselves = anchored && anchor.is_some();
            let code = match self.types.peeled(args[0], arg) {
                (Type::Number(a), Type::Number(b)) => {
                    (!self.join(line, a, b, by_themselves)).then_some("E-TYP-09")
                }
                (a, b) => self.clash(a, b).map(|parts| {
                    // As for `<`: whether a function beside another value is two findings, no rule
                    // says.
                    if [a, b].iter().any(|&t| self.types.is_function(t)) {
                        self.unstated(NUMBER_OF_FINDINGS);
                    }
                    let code = self.misfit_code(args[0], arg);
                    self.fault_on(&[a, b], code, line);
                    // As for `<`: which of the two is the one expected, and what is found where it
                    // comes from a name.
                    let sure = code == "E-TYP-06" && !nodes.iter().any(|k| k.named || k.applied);
                    let both = [args[0], arg].map(|t| self.types.now(t));
                    if both.iter().any(|&t| self.types.is_collection(t)) && !sure {
                        self.unstated(COLLECTION_FINDINGS);
                    }
                    self.inside(a, b, parts, by_themselves);
                    code
                }),
            };
            if code.is_some() && found.is_some_and(|first| Some(first) != code) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            found = found.or(code);
            anchored |= anchor.is_some();
        }
        // As for `+` over more than two.
        if args.len() > 2 && self.torn.len() > torn {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        found.is_none()
    }

    /// A call that takes one type of number and gives one: whether the argument has it, and the
    /// type of the call.
    fn converted(&mut self, head: Head, line: u32, arg: Type, by_itself: bool) -> (bool, Type) {
        let (wanted, result) = converts(head).expect("a call that converts");
        // The model does not know the type of what is computed from a field of a place either.
        let result = Type::Number(match arg {
            Type::Number(group) if self.numbers.is_lent(group) => self.numbers.lent(result),
            _ => self.numbers.group(Some(result)),
        });
        let wanted = self.numbers.group(Some(wanted));
        let fits = match arg {
            Type::Number(group) => self.join(line, wanted, group, by_itself),
            _ => {
                self.vector_for_the_library(&[arg]);
                self.stranger(&[arg]);
                self.fault(self.element_code(arg), line);
                false
            }
        };
        (fits, result)
    }

    /// `(mix a b w)` or `(lerp a b w)`.
    fn mixed(
        &mut self,
        line: u32,
        args: &[Type],
        anchors: &[Option<Number>],
        nodes: &[Node],
    ) -> Given {
        let of_a_parameter = args[..2].iter().any(|t| matches!(t, Type::Var(_)));
        self.weight(line, args[2], anchors[2], nodes[2]);
        if self.of_one_type(line, &args[..2], (&anchors[..2], &nodes[..2])) {
            self.needs_lerp(args[0], of_a_parameter, line);
            return Given::Typed(args[0]);
        }
        // Whether a type that is missing `Lerp` is a second finding here, no rule says.
        if !self.is_float(args[0]) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        Given::Spoiled(Some(args[0]))
    }

    /// The call or the `xfade` in this line needs `Lerp` for values of this type, one of them perhaps
    /// that of a parameter of a `fn`.
    pub(super) fn needs_lerp(&mut self, of: Type, of_a_parameter: bool, line: u32) {
        // What stands around it may still make them a `Float`.
        self.library.mixes_literals |= matches!(self.types.now(of),
            Type::Number(group) if self.numbers.kind(group).is_none());
        self.later.push(Later::Lerp {
            of,
            of_a_parameter,
            line,
        });
    }

    /// The third argument of `mix`, a `Float`.
    fn weight(&mut self, line: u32, weight: Type, anchor: Option<Number>, node: Node) {
        let float = self.numbers.group(Some(Number::Float));
        match weight {
            Type::Number(group) => {
                self.join(line, float, group, anchor.is_some());
            }
            weight => {
                if !self.unify(weight, Type::Number(float)) {
                    self.no_element(weight, node, line);
                }
            }
        }
    }

    /// `(mix a b w)` where nobody knows one of them. The weight is a `Float` whatever the values are;
    /// whether the type of the one value is that of the call beside an unknown one, the readings
    /// tell apart.
    pub(super) fn mixed_with_unknown(
        &mut self,
        line: u32,
        args: &[Type],
        anchors: &[Option<Number>],
        nodes: &[Node],
    ) -> Given {
        if !args[..2].contains(&Type::Unknown) {
            return self.mixed(line, args, anchors, nodes);
        }
        self.weight(line, args[2], anchors[2], nodes[2]);
        let of = self.branch_beside_unknown(args[0], args[1]);
        if of != Type::Unknown {
            self.needs_lerp(of, matches!(of, Type::Var(_)), line);
        }
        Given::Typed(of)
    }

    /// A call that waited for the type of its argument, once that is known; whether it is.
    pub(super) fn library_solve(&mut self, head: Head, arg: Type, result: Type, line: u32) -> bool {
        let of = self.types.now(arg);
        if let Type::Var(_) = of {
            return false;
        }
        if self.seen(of) == Type::Unknown {
            self.turned_out_unknown(&[arg], result, line);
            return true;
        }
        // Over a collection that a parameter brings the model gives the finding at the call, with
        // another code.
        if self.types.is_collection(of) {
            self.unstated(COLLECTION_FINDINGS);
        }
        let before = (self.faults.len(), self.torn.len());
        let (_, given) = self.converted(head, line, of, false);
        if !self.unify(result, given) {
            self.fault("E-TYP-09", line);
            // As at the function of an operation: with which code, no rule says.
            let wanted = self.types.now(result);
            if self.types.is_collection(wanted) {
                self.unstated(COLLECTION_FINDINGS);
            }
        }
        if (self.faults.len(), self.torn.len()) != before {
            self.types.spoil(arg);
            self.types.spoil(result);
            if self.one_line.is_none() {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
        true
    }

    /// A call whose argument nothing else gives a type.
    pub(super) fn library_open(&mut self, head: Head, arg: Type, result: Type) {
        let (_, wanted) = converts(head).expect("a call that converts");
        let known = match self.types.now(result) {
            Type::Var(_) => false,
            // Beside literals without a point only, an `Int` stands where any reading puts one
            // (NUM-08).
            Type::Number(group) if self.numbers.kind(group).unwrap_or(Number::Int) == wanted => {
                true
            }
            _ => {
                self.unstated(FINDINGS_ON_THE_LIBRARY);
                return;
            }
        };
        let one_type = gives(head) == Gives::Int || head == Head::Float;
        if (one_type || known)
            && let Type::Var(v) = self.types.now(arg)
        {
            self.library.open_arguments.push(v);
        }
    }

    /// Stops where a call that waits in vain for its argument would give another number than what
    /// stands beside it takes: a rule names the type, and the model does not look.
    pub(super) fn library_in_vain(&mut self, waiting: &[Later]) {
        // The types such calls give, and those of `+` and its like over them.
        let mut numbers: HashMap<Type, Number> = HashMap::new();
        for later in waiting {
            let (args, result, wanted, given) = match later {
                Later::Library {
                    head, arg, result, ..
                } => {
                    let (wanted, given) = converts(*head).expect("a call that converts");
                    (
                        std::slice::from_ref(arg),
                        *result,
                        Some(wanted),
                        Some(given),
                    )
                }
                // What `seconds` and `cycle` give is not of the type they take.
                Later::Arithmetic {
                    call: Waiting::Timed(_),
                    args,
                    ..
                } => {
                    let args: Vec<Type> = args.iter().map(|&t| self.types.now(t)).collect();
                    if args.iter().any(|t| numbers.contains_key(t)) {
                        self.unstated(FINDINGS_ON_THE_LIBRARY);
                    }
                    continue;
                }
                Later::Arithmetic { args, result, .. } => (args.as_slice(), *result, None, None),
                Later::Lerp { of, .. } => {
                    (std::slice::from_ref(of), *of, Some(Number::Float), None)
                }
                _ => continue,
            };
            let args: Vec<Type> = args.iter().map(|&t| self.types.now(t)).collect();
            let Some(kind) = args.iter().find_map(|t| numbers.get(t).copied()).or(given) else {
                continue;
            };
            let other = args.iter().any(|t| {
                let of = match *t {
                    Type::Number(group) => Some(self.numbers.kind(group).unwrap_or(Number::Int)),
                    t => numbers.get(&t).copied(),
                };
                of.is_some_and(|of| of != wanted.unwrap_or(kind))
            });
            if other {
                self.unstated(FINDINGS_ON_THE_LIBRARY);
            }
            if let result @ Type::Var(_) = self.types.now(result) {
                numbers.insert(result, given.unwrap_or(kind));
            }
        }
    }

    /// Whether the type of `mix` has `Lerp`.
    pub(super) fn library_lerp(&mut self, of: Type, of_a_parameter: bool, line: u32) {
        match self.seen(of) {
            Type::Number(group) if self.numbers.kind(group) == Some(Number::Float) => {}
            // A number that nothing makes a `Float` is an `Int` (NUM-08).
            Type::Number(group) => {
                // Beside literals without a point only, a parameter could still be given a `Float`,
                // and the body of its `fn` is right for one (FN-09).
                if of_a_parameter && self.numbers.kind(group).is_none() {
                    self.unstated(FINDINGS_ON_THE_LIBRARY);
                }
                if self.is_open_in_rasters(group) {
                    self.unstated(RASTER_TYPES);
                }
                self.fault_on(&[of], "E-TYP-12", line);
            }
            Type::Bool
            | Type::String
            | Type::Keyword
            | Type::ShowTime
            | Type::Duration
            | Type::Id => self.fault("E-TYP-12", line),
            Type::Var(_) => {}
            Type::Made(shape) => match self.types.shapes[shape].kind {
                ShapeKind::Function => self.unstated(FN_FINDINGS),
                ShapeKind::List | ShapeKind::Pool | ShapeKind::Retained => {
                    self.fault("E-TYP-12", line);
                }
                ShapeKind::Raster(_) => self.unstated(RASTER_TYPES),
            },
            Type::Size(_) | Type::Place(_) => self.unstated(RASTER_TYPES),
            Type::Vector { .. } => self.unstated(LIBRARY),
            Type::Unit | Type::Events(_) => self.unstated(NUMBER_OF_FINDINGS),
            // The engine reads no instance that the program gives an interface of the library.
            Type::Defined(_) if self.scoped.interfaces.iter().any(|of| of.hides) => {
                self.unstated(RECORD_FINDINGS);
            }
            Type::Defined(_) => self.fault("E-TYP-12", line),
            // The finding is one of the definition (IFACE-03).
            Type::Rigid(_) | Type::Unknown => {}
        }
    }

    /// Stops where one of these types that nothing fixes is that of such an argument.
    pub(super) fn library_unfixed(&mut self, open: &[usize]) {
        for v in std::mem::take(&mut self.library.open_arguments) {
            if let Type::Var(v) = self.types.now(Type::Var(v))
                && open.contains(&v)
            {
                self.unstated(FINDINGS_ON_THE_LIBRARY);
            }
        }
    }

    /// Stops where a call of the library stands beside a finding on the types that it could be
    /// part of, or beside `E-AUFRUF-01` of a call that the walk before the types has given.
    pub(super) fn library_beside(&mut self) {
        let arity = self.findings.iter().any(|f| f.code == "E-AUFRUF-01");
        // A type without `Lerp`, and a type variable that asks for none, fit all the same.
        let another = |f: &Finding| !matches!(&f.code[..], "E-TYP-12" | "E-TYP-13");
        let others = arity || !self.torn.is_empty() || self.faults.iter().any(another);
        let seen = &self.library;
        if seen.converts_names && !self.torn.is_empty()
            || (seen.mixes_names || seen.mixes_literals) && others
        {
            self.unstated(FINDINGS_ON_THE_LIBRARY);
        }
    }
}
