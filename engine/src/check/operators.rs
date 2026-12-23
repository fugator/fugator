//! Calls of the eight operators (`20-expressions`): what each takes and gives (NUM-05 to NUM-07,
//! NUM-13, NUM-14, LIB-04, LIB-08, TYPE-04, DEFOP-34).

use super::later::{Later, Waiting};
use super::types::{Number, Type};
use super::{Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node, UNSEEN, span, within};
use crate::library::Head;
use crate::op::Op;
use crate::part::LIBRARY;
use crate::read::Item;
use crate::scope::{COLLECTION_FINDINGS, RASTER_TYPES, Role};

impl Checker<'_, '_> {
    /// A call of an operator, with what its arguments bring into it.
    pub(super) fn check_operator(&mut self, id: usize, op: Op) -> Node {
        let nodes = self.tree.nodes();
        let line = nodes[id].line;
        let Item::Seq { children, .. } = &nodes[id].item else {
            unreachable!("a call is a bracket")
        };
        let args: Vec<Node> = children[1..].iter().map(|&k| self.known[k]).collect();
        if args.iter().any(|arg| arg.tainted) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let same_line =
            |names| children[1..].iter().all(|&k| nodes[k].line == line) && within(names, line);
        if matches!(op, Op::Library(_)) {
            self.raster_for_the_library(&children[1..]);
        } else if let Some(lifted) = self.lifted(&children[1..]) {
            let names = args.iter().fold(None, |all, arg| span(all, arg.names));
            return self.check_lifted(op, line, &children[1..], lifted, same_line(names));
        }
        let mut node = UNSEEN;
        node.flawed = args.iter().any(|arg| arg.flawed);
        node.names = args.iter().fold(None, |all, arg| span(all, arg.names));
        node.outer = args.iter().fold(usize::MAX, |all, arg| all.min(arg.outer));
        node.pointed = op != Op::Modulo && args.iter().any(|arg| arg.pointed);
        let arithmetic = matches!(op, Op::Add | Op::Subtract | Op::Multiply | Op::Divide);
        node.named = arithmetic && !node.pointed && args.iter().any(|arg| arg.named);
        node.applied = arithmetic && args.iter().any(|arg| arg.applied);
        node.deep = args.iter().any(|arg| arg.deep);
        node.chained = args.iter().any(|arg| arg.deep || arg.chained);
        let same_line = same_line(node.names);
        let before = self.faults.len();
        node.given = self.call(op, line, &args, same_line);
        // Whether the wrong count of arguments leaves a method in one of them without its instance, no
        // rule says.
        let methods = |k: usize| {
            matches!(self.scoped.roles[k], Role::Call { defop, .. }
                if self.scoped.defops[defop].method.is_some())
        };
        if !op.takes(args.len()) && (id..self.scoped.ends[id]).any(methods) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        // As where a type is expected (`meet`).
        if matches!(op, Op::Less | Op::Equal | Op::Not)
            && args.iter().any(|arg| arg.applied)
            && self.faults[before..].iter().any(|f| f.code == "E-TYP-06")
        {
            self.unstated(COLLECTION_FINDINGS);
        }
        node.anchor = match op {
            Op::Library(head) => self.library_note(&mut node, head, &args),
            Op::Modulo => Some(Number::Int),
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide => {
                args.iter().find_map(|arg| arg.anchor)
            }
            Op::Less | Op::Equal | Op::Not => None,
        };
        node
    }

    /// What a call of an operator over these arguments is.
    fn call(&mut self, op: Op, line: u32, args: &[Node], same_line: bool) -> Given {
        let givens: Vec<Given> = args.iter().map(|arg| self.now(arg.given)).collect();
        if givens
            .iter()
            .any(|arg| matches!(arg, Given::Typed(Type::Size(_) | Type::Place(_))))
        {
            self.unstated(RASTER_TYPES);
        }
        if !matches!(op, Op::Equal | Op::Less | Op::Not) {
            let known: Vec<Type> = givens.iter().filter_map(|arg| arg.any_type()).collect();
            self.vector_for_the_library(&known);
        }
        if !op.takes(args.len()) {
            self.fault("E-AUFRUF-01", line);
            // Whether an argument of the wrong type is a finding here too, no rule says.
            if !self.fits(op, &givens) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            if !same_line {
                self.unstated(LINE_OF_A_FINDING);
            }
            return Given::Spoiled(self.result(op, &givens));
        }
        let known: Option<Vec<Type>> = givens
            .iter()
            .map(|&arg| match arg {
                Given::Typed(t) => Some(t),
                _ => None,
            })
            .collect();
        let Some(known) = known else {
            self.passed_over = true;
            // Beside an argument without a type the call gives no finding of its own; where it
            // would have one on any reading of that argument, no rule says whether it is given.
            if !self.fits(op, &givens) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            return Given::Spoiled(self.result(op, &givens));
        };
        let anchors: Vec<Option<Number>> = args.iter().map(|arg| arg.anchor).collect();
        if known.contains(&Type::Unknown) {
            return match op {
                Op::Library(Head::Mix | Head::Lerp) => {
                    self.mixed_with_unknown(line, &known, &anchors, args)
                }
                _ => self.over_unknown(&known),
            };
        }
        let before = (self.faults.len(), self.torn.len());
        let units = known.iter().filter(|&&t| t == Type::Unit).count();
        let given = self.typed_or_later(op, line, known, &anchors, args);
        // Whether that nothing fixes the type of an empty list is one more, no rule says.
        if self.empty && (self.faults.len(), self.torn.len()) != before {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        // Where a name stands beside a value without `=`, the model finds that, too: what follows
        // from the first finding, no rule says.
        if op == Op::Equal && units == 1 && args.iter().any(|arg| arg.names.is_some()) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        if (self.faults.len(), self.torn.len()) != before && !same_line {
            self.unstated(LINE_OF_A_FINDING);
        }
        given
    }

    /// The type a call of this operator gives: `mod` an `Int`, the comparisons and `not` a `Bool`,
    /// the others a number of the type of their arguments: of the first one whose type is fixed
    /// already, so that a call over this one meets what its arguments say (NUM-07).
    fn result(&mut self, op: Op, args: &[Given]) -> Option<Type> {
        Some(match op {
            Op::Library(head) => return self.library_result(head, args),
            Op::Modulo => Type::Number(self.numbers.group(Some(Number::Int))),
            Op::Less | Op::Equal | Op::Not => Type::Bool,
            _ if self.has_times(args) => {
                let of: Vec<_> = args.iter().map(|arg| arg.any_type()).collect();
                return self.fold_times(op, &of).ok().and_then(|(of, _)| of);
            }
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide => {
                let mut number = None;
                for arg in args {
                    let Some(Type::Number(group)) = arg.any_type().map(|t| self.types.now(t))
                    else {
                        continue;
                    };
                    if self.numbers.kind(group).is_some() {
                        number = Some(group);
                        break;
                    }
                    number.get_or_insert(group);
                }
                Type::Number(number.unwrap_or_else(|| self.numbers.group(None)))
            }
        })
    }

    /// Whether every argument whose type the engine knows is one the operator can take beside the
    /// others, whatever their number. It fixes no type.
    pub(super) fn fits(&mut self, op: Op, args: &[Given]) -> bool {
        if let Op::Library(head) = op {
            return self.library_fits(head, args);
        }
        let arithmetic = matches!(op, Op::Add | Op::Subtract | Op::Multiply | Op::Divide);
        if arithmetic && self.has_times(args) {
            let of: Vec<_> = args.iter().map(|arg| arg.any_type()).collect();
            return self.fold_times(op, &of).is_ok();
        }
        let mut first = None;
        let mut fixed = (op == Op::Modulo).then_some(Number::Int);
        args.iter().filter_map(|arg| arg.any_type()).all(|arg| {
            let arg = self.seen(arg);
            if matches!(arg, Type::Var(_) | Type::Unknown) {
                return true;
            }
            if op == Op::Not {
                return arg == Type::Bool;
            }
            let compared = match op {
                // Without `=` they have a finding here, whatever the other argument is.
                Op::Equal if matches!(arg, Type::Unit | Type::Events(_)) => false,
                Op::Equal => self.compares(arg, false),
                Op::Less => arg.is_time(),
                _ => false,
            };
            if !compared && !matches!(arg, Type::Number(_)) {
                return false;
            }
            match (*first.get_or_insert(arg), arg) {
                (Type::Number(_), Type::Number(b)) => match self.numbers.kind(b) {
                    Some(kind) => *fixed.get_or_insert(kind) == kind,
                    None => true,
                },
                (a, b) => self.can_be_one(a, b),
            }
        })
    }

    /// Whether one of the arguments is a time.
    pub(super) fn has_times(&mut self, args: &[Given]) -> bool {
        args.iter()
            .filter_map(|arg| arg.any_type())
            .any(|of| self.types.now(of).is_time())
    }

    /// Makes two groups of numbers one. Where they are of two types, that is `E-TYP-09` if each
    /// side has its type by itself; else two uses of a name need two types.
    pub(super) fn join(&mut self, line: u32, a: usize, b: usize, by_themselves: bool) -> bool {
        let joined = self.numbers.join(a, b);
        if !joined {
            if by_themselves {
                self.clashed.push((a, b));
                self.fault("E-TYP-09", line);
            } else {
                self.torn.push((a, b));
            }
        }
        joined
    }

    /// A call with the right number of arguments, each with a type, some of which nothing may
    /// have fixed yet. `not` takes a `Bool`, `mod` two `Int`, `=` and `<` two values of one type;
    /// `+ - * /` wait, as more than the numbers have them; a wrong pair before the first argument
    /// that waits is one whatever that becomes (FN-09).
    pub(super) fn typed_or_later(
        &mut self,
        op: Op,
        line: u32,
        mut args: Vec<Type>,
        anchors: &[Option<Number>],
        nodes: &[Node],
    ) -> Given {
        let open = args.iter().any(|t| matches!(t, Type::Var(_)));
        match op {
            Op::Library(head) => return self.library_call(head, line, args, anchors, nodes),
            Op::Not if open => {
                self.unify(args[0], Type::Bool);
                args[0] = Type::Bool;
            }
            Op::Modulo if open => {
                for arg in &mut args {
                    if matches!(arg, Type::Var(_)) {
                        let int = Type::Number(self.numbers.group(Some(Number::Int)));
                        self.unify(*arg, int);
                        *arg = int;
                    }
                }
            }
            Op::Equal | Op::Less
                if open
                    || args.iter().any(|t| {
                        matches!(
                            t,
                            Type::Made(_) | Type::Defined(_) | Type::Rigid(_) | Type::Vector { .. }
                        )
                    }) =>
            {
                let collection = |t| self.types.is_collection(t);
                let collections = (collection(args[0]), collection(args[1]));
                let (a, b) = self.types.peeled(args[0], args[1]);
                let fits = match (a, b) {
                    _ if collections.0 != collections.1 && !open => {
                        // A collection beside an element is one where an element is expected,
                        // whichever of them stands first (COLL-03). Where the element is a name,
                        // the model gives the code that the order of the bindings brings.
                        let element = &nodes[usize::from(collections.0)];
                        if element.named || element.applied {
                            self.unstated(COLLECTION_FINDINGS);
                        }
                        let other = args[usize::from(collections.0)];
                        if self.compares(other, op == Op::Less) {
                            self.fault("E-TYP-06", line);
                            return Given::Typed(Type::Bool);
                        }
                        false
                    }
                    (Type::Number(g), Type::Number(h)) => {
                        self.join(line, g, h, anchors.iter().all(Option::is_some));
                        true
                    }
                    (a, b) => self.unify(a, b),
                };
                if fits {
                    if let Type::Defined(of) = self.types.now(args[0]) {
                        self.compared_values(of, op == Op::Less, line);
                        return Given::Typed(Type::Bool);
                    }
                    self.later.push(Later::Compared {
                        of: args[0],
                        less: op == Op::Less,
                        line,
                    });
                } else {
                    // Whether a value that does not compare, beside one of another type, is two
                    // findings, that of the comparison (FN-27, IFACE-12) and that of the types
                    // (TYPE-04), or one, no rule says.
                    if args.iter().any(|&t| !self.compares(t, op == Op::Less)) {
                        self.unstated(NUMBER_OF_FINDINGS);
                    }
                    // As above, for the elements of two collections, and where a call gives them
                    // their type, whatever they are.
                    if self.types.is_collection(a) != self.types.is_collection(b)
                        && nodes.iter().any(|of| of.named || of.applied)
                        || self.types.is_collection(args[0]) && nodes.iter().any(|of| of.applied)
                    {
                        self.unstated(COLLECTION_FINDINGS);
                    }
                    self.beside_a_unit(a, b);
                    self.fault_on(&args, "E-TYP-09", line);
                }
                return Given::Typed(Type::Bool);
            }
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide if open => {
                let other =
                    |t: &&Type| !matches!(t, Type::Var(_) | Type::Number(_)) && !t.is_time();
                let other = args.iter().find(other).copied();
                let known = args.iter().position(|t| matches!(t, Type::Var(_)));
                let known: Vec<_> = args[..known.unwrap_or(0)]
                    .iter()
                    .copied()
                    .map(Some)
                    .collect();
                let times = known.iter().flatten().any(|t| t.is_time());
                if other.is_some()
                    || times && known.len() > 1 && self.fold_times(op, &known).is_err()
                {
                    self.no_numbers(&args);
                    if args.iter().any(|t| t.is_time()) {
                        self.no_collection(&args);
                    }
                    let code = other.map_or("E-TYP-09", |other| self.element_code(other));
                    self.fault(code, line);
                    return Given::Spoiled(None);
                }
                let result = self.types.var(line);
                self.later.push(Later::Arithmetic {
                    call: Waiting::Operator(op),
                    args,
                    result,
                    line,
                });
                return Given::Typed(result);
            }
            _ => {}
        }
        self.typed(op, line, &args, anchors)
    }

    /// The code of a value of this type where an element of another is expected: that of a
    /// collection is `E-TYP-06` (COLL-03).
    pub(super) fn element_code(&self, got: Type) -> &'static str {
        match self.types.is_collection(got) {
            true => "E-TYP-06",
            false => "E-TYP-09",
        }
    }

    /// The finding on `of`, a value of the type `got` where an element of another is expected.
    pub(super) fn no_element(&mut self, got: Type, of: Node, line: u32) {
        self.stranger(&[got]);
        let code = self.element_code(got);
        self.fault_on(&[got], code, line);
        // As where two types meet otherwise (`meet`).
        if code != "E-TYP-09" && of.applied {
            self.unstated(COLLECTION_FINDINGS);
        }
    }

    /// Where two arguments that are no numbers give findings with two codes, no rule says whether
    /// both are given.
    fn no_numbers(&mut self, args: &[Type]) {
        let mut codes = args
            .iter()
            .filter(|t| !matches!(t, Type::Number(_) | Type::Var(_)))
            .map(|&t| self.element_code(t));
        if let Some(first) = codes.next()
            && codes.any(|code| code != first)
        {
            self.unstated(NUMBER_OF_FINDINGS);
        }
    }

    /// A call with the right number of arguments, each with a type.
    fn typed(&mut self, op: Op, line: u32, args: &[Type], anchors: &[Option<Number>]) -> Given {
        match op {
            Op::Library(_) => unreachable!("library_call takes it"),
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide
                if args.iter().any(|t| t.is_time()) =>
            {
                self.over_times(op, line, args)
            }
            // Two numbers of one type (NUM-05, NUM-06, NUM-07), more of them from the left
            // (LIB-04), one for the negation (LIB-08).
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide => {
                let mut group = None;
                let mut anchored = false;
                let mut fitting = true;
                let torn = self.torn.len();
                self.no_numbers(args);
                for (&arg, &anchor) in args.iter().zip(anchors) {
                    match (arg, group) {
                        (Type::Number(g), None) => group = Some(g),
                        (Type::Number(g), Some(first)) => {
                            fitting &= self.join(line, first, g, anchored && anchor.is_some());
                        }
                        _ => {
                            fitting = false;
                            let code = self.element_code(arg);
                            self.fault(code, line);
                        }
                    }
                    anchored |= anchor.is_some();
                }
                // Each argument is joined with the first one only. Where one of more than two does
                // not join for the uses of a name, what else the others break among themselves is
                // not looked at, and no rule says how many findings that makes.
                if args.len() > 2 && self.torn.len() > torn {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                let group = group.unwrap_or_else(|| self.numbers.group(None));
                if fitting {
                    Given::Typed(Type::Number(group))
                } else {
                    Given::Spoiled(Some(Type::Number(group)))
                }
            }
            // Two `Int` (NUM-13, NUM-14).
            Op::Modulo => {
                let int = self.numbers.group(Some(Number::Int));
                self.no_numbers(args);
                for (&arg, &anchor) in args.iter().zip(anchors) {
                    match arg {
                        Type::Number(g) => {
                            self.join(line, int, g, anchor.is_some());
                        }
                        _ => {
                            let code = self.element_code(arg);
                            self.fault(code, line);
                        }
                    }
                }
                Given::Typed(Type::Number(int))
            }
            // Two values of one type (TYPE-04, NUM-07).
            Op::Equal | Op::Less => {
                match (args[0], args[1]) {
                    (Type::Number(a), Type::Number(b)) => {
                        self.join(line, a, b, anchors.iter().all(Option::is_some));
                    }
                    (a, b) if a == b => {
                        // Two times are ordered (TIME-06). What `<` does at another type than a
                        // number, only the library says.
                        // With an `Id` there is nothing to compute (ID-01).
                        if op == Op::Less && a == Type::Id {
                            self.fault("E-TYP-09", line);
                        } else if op == Op::Less && !a.is_time() {
                            self.open = Some(LIBRARY);
                        } else if matches!(a, Type::Unit | Type::Events(_)) {
                            // `Unit` has no `=` (IFACE-01), and no rule gives events one.
                            self.fault("E-TYP-12", line);
                        }
                    }
                    (a, b) => {
                        self.stranger(&[a, b]);
                        self.fault_on(&[a, b], "E-TYP-09", line);
                    }
                }
                Given::Typed(Type::Bool)
            }
            Op::Not => {
                if args[0] != Type::Bool {
                    self.stranger(args);
                    let code = self.element_code(args[0]);
                    self.fault_on(args, code, line);
                }
                Given::Typed(Type::Bool)
            }
        }
    }
}
