//! Calls of the eight operators (`20-expressions`): what each takes and gives (NUM-05 to NUM-07,
//! NUM-13, NUM-14, LIB-04, LIB-08, TYPE-04, DEFOP-34).

use super::later::Later;
use super::types::{Number, Type};
use super::{Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node, UNSEEN, span, within};
use crate::op::Op;
use crate::part::LIBRARY;
use crate::read::Item;
use crate::scope::RASTER_TYPES;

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
        node.given = self.call(op, line, &args, same_line(node.names));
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
        let before = (self.faults.len(), self.torn.len());
        let anchors: Vec<Option<Number>> = args.iter().map(|arg| arg.anchor).collect();
        let given = self.typed_or_later(op, line, known, &anchors);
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
        let mut first = None;
        let mut fixed = (op == Op::Modulo).then_some(Number::Int);
        args.iter().filter_map(|arg| arg.any_type()).all(|arg| {
            let arg = self.types.now(arg);
            if matches!(arg, Type::Var(_)) {
                return true;
            }
            if op == Op::Not {
                return arg == Type::Bool;
            }
            if op != Op::Equal && !matches!(arg, Type::Number(_)) {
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
    /// `+ - * /` wait, as more than the numbers have them.
    pub(super) fn typed_or_later(
        &mut self,
        op: Op,
        line: u32,
        mut args: Vec<Type>,
        anchors: &[Option<Number>],
    ) -> Given {
        let open = args.iter().any(|t| matches!(t, Type::Var(_)));
        match op {
            Op::Library(head) => return self.library_call(head, line, args, anchors),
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
            Op::Equal | Op::Less if open || args.iter().any(|t| matches!(t, Type::Made(_))) => {
                if self.unify(args[0], args[1]) {
                    self.later.push(Later::Compared {
                        of: args[0],
                        less: op == Op::Less,
                        line,
                    });
                } else {
                    // Whether a function beside another value is two findings, that of the
                    // comparison (FN-27) and that of the types (TYPE-04), or one, no rule says.
                    if args.iter().any(|&t| self.types.is_function(t)) {
                        self.unstated(NUMBER_OF_FINDINGS);
                    }
                    self.fault("E-TYP-09", line);
                }
                return Given::Typed(Type::Bool);
            }
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide if open => {
                if args
                    .iter()
                    .any(|t| !matches!(t, Type::Var(_) | Type::Number(_)))
                {
                    self.fault("E-TYP-09", line);
                    return Given::Spoiled(None);
                }
                let result = self.types.var(line);
                self.later.push(Later::Arithmetic { args, result, line });
                return Given::Typed(result);
            }
            _ => {}
        }
        self.typed(op, line, &args, anchors)
    }

    /// A call with the right number of arguments, each with a type.
    fn typed(&mut self, op: Op, line: u32, args: &[Type], anchors: &[Option<Number>]) -> Given {
        match op {
            Op::Library(_) => unreachable!("library_call takes it"),
            // Two numbers of one type (NUM-05, NUM-06, NUM-07), more of them from the left
            // (LIB-04), one for the negation (LIB-08).
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide => {
                let mut group = None;
                let mut anchored = false;
                let mut fitting = true;
                let torn = self.torn.len();
                for (&arg, &anchor) in args.iter().zip(anchors) {
                    match (arg, group) {
                        (Type::Number(g), None) => group = Some(g),
                        (Type::Number(g), Some(first)) => {
                            fitting &= self.join(line, first, g, anchored && anchor.is_some());
                        }
                        _ => {
                            fitting = false;
                            self.fault("E-TYP-09", line);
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
                for (&arg, &anchor) in args.iter().zip(anchors) {
                    match arg {
                        Type::Number(g) => {
                            self.join(line, int, g, anchor.is_some());
                        }
                        _ => self.fault("E-TYP-09", line),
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
                        // What `<` does at another type than a number, only the library says.
                        if op == Op::Less {
                            self.open = Some(LIBRARY);
                        }
                    }
                    (a, b) => {
                        self.stranger(&[a, b]);
                        self.fault("E-TYP-09", line);
                    }
                }
                Given::Typed(Type::Bool)
            }
            Op::Not => {
                if args[0] != Type::Bool {
                    self.stranger(args);
                    self.fault("E-TYP-09", line);
                }
                Given::Typed(Type::Bool)
            }
        }
    }
}
