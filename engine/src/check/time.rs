//! Times (`74-time`): the types of `now`, `tick-dt` and `tick-rate`, what `seconds` and `cycle` take
//! and give (TIME-09, TIME-12), and `+` and `-` over times (TIME-05).

use super::later::{Later, Waiting};
use super::types::Type;
use super::{Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node, UNSEEN, span, within};
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::read::Item;
use crate::scope::Declared;
use crate::time::{Moment, OPEN_TIME, Timed};

impl Type {
    /// Whether it is a `ShowTime` or a `Duration`.
    pub(super) fn is_time(self) -> bool {
        matches!(self, Type::ShowTime | Type::Duration)
    }
}

/// What `(op a b)` over two values gives of which one is a time (TIME-05), and whether NR-68 asks
/// for its value; none where that is no call of the table.
fn pair(op: Op, a: Type, b: Type) -> Option<(Type, bool)> {
    match (op, a, b) {
        (Op::Subtract, Type::ShowTime, Type::ShowTime) => Some((Type::Duration, false)),
        (Op::Add | Op::Subtract, Type::ShowTime | Type::Duration, Type::Duration) => {
            Some((a, false))
        }
        (Op::Add | Op::Subtract, Type::Duration, Type::ShowTime) => Some((Type::ShowTime, true)),
        _ => None,
    }
}

impl Checker<'_, '_> {
    /// One of the names the language gives a value, or a field path on it: no time holds a field.
    pub(super) fn check_moment(&mut self, id: usize, moment: Moment) -> Node {
        let node = &self.tree.nodes()[id];
        if let Item::Leaf(text) = node.item
            && leaf::kind(text) == Kind::FieldPath
        {
            self.fault("E-TYP-11", node.line);
            return Node {
                given: Given::Spoiled(None),
                ..UNSEEN
            };
        }
        self.declared(&moment.declared())
    }

    /// A call of `seconds` or `cycle`, with what its arguments bring into it.
    pub(super) fn check_timed(&mut self, id: usize, timed: Timed) -> Node {
        let nodes = self.tree.nodes();
        let line = nodes[id].line;
        let Item::Seq { children, .. } = &nodes[id].item else {
            unreachable!("a call is a bracket")
        };
        let args: Vec<Node> = children[1..].iter().map(|&k| self.known[k]).collect();
        if args.iter().any(|arg| arg.tainted) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let names = args.iter().fold(None, |all, arg| span(all, arg.names));
        let same_line = children[1..].iter().all(|&k| nodes[k].line == line) && within(names, line);
        let before = self.faults.len();
        let given = self.timed(timed, line, &args);
        if self.faults.len() != before && !same_line {
            self.unstated(LINE_OF_A_FINDING);
        }
        let of = match given.any_type() {
            Some(Type::Duration) => self.declared(&Declared::Duration),
            Some(Type::Number(_)) => self.declared(&Declared::Float),
            _ => UNSEEN,
        };
        Node {
            given,
            names,
            outer: args.iter().fold(usize::MAX, |all, arg| all.min(arg.outer)),
            chained: args.iter().any(|arg| arg.deep || arg.chained),
            flawed: args.iter().any(|arg| arg.flawed),
            ..of
        }
    }

    /// What such a call over these arguments is.
    fn timed(&mut self, timed: Timed, line: u32, args: &[Node]) -> Given {
        let givens: Vec<Given> = args.iter().map(|arg| self.now(arg.given)).collect();
        let known: Vec<Option<Type>> = givens
            .iter()
            .map(|of| of.any_type().filter(|t| !matches!(t, Type::Var(_))))
            .collect();
        let wrong = known.iter().enumerate().any(|(k, &of)| match (timed, k) {
            (_, 2..) | (Timed::Seconds, 1) => false,
            (Timed::Seconds, _) => {
                of.is_some_and(|t| !t.is_time() && !matches!(t, Type::Number(_)))
            }
            (Timed::Cycle, 0) => of.is_some_and(|t| !t.is_time()),
            (Timed::Cycle, _) => {
                known[0] != Some(Type::Duration) && of.is_some_and(|t| t != Type::Duration)
            }
        });
        let result = match (timed, known.first().copied().flatten()) {
            (Timed::Seconds, Some(Type::Number(_))) => Some(Type::Duration),
            (Timed::Seconds, of) if !of.is_some_and(Type::is_time) => None,
            _ => self.declared(&Declared::Float).given.any_type(),
        };
        if args.len() != timed.takes() {
            self.fault("E-AUFRUF-01", line);
            // Whether an argument of the wrong type, or one too many, is a finding here too, no
            // rule says.
            if wrong || args.len() > timed.takes() {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            return Given::Spoiled(result);
        }
        if givens.iter().any(|of| !matches!(of, Given::Typed(_))) {
            self.passed_over = true;
            // Beside an argument without a type the call gives no finding of its own.
            if wrong {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            return Given::Spoiled(result);
        }
        if wrong {
            self.fault("E-TYP-09", line);
            return Given::Spoiled(result);
        }
        if known.iter().any(Option::is_none) {
            let result = self.types.var(line);
            self.later.push(Later::Arithmetic {
                call: Waiting::Timed(timed),
                args: args.iter().filter_map(|arg| arg.given.any_type()).collect(),
                result,
                line,
            });
            return Given::Typed(result);
        }
        if timed == Timed::Cycle && known[0] == Some(Type::Duration) {
            self.open.get_or_insert(OPEN_TIME);
        }
        Given::Typed(result.expect("the types are known"))
    }

    /// What a call that waited for the types of its arguments is.
    pub(super) fn timed_at_last(&mut self, timed: Timed, line: u32, args: &[Type]) -> Given {
        let args: Vec<Node> = args
            .iter()
            .map(|&of| Node {
                given: Given::Typed(of),
                ..UNSEEN
            })
            .collect();
        self.timed(timed, line, &args)
    }

    /// `+ - * /` over arguments of which one is a time, from the left (TIME-05, LIB-04).
    pub(super) fn over_times(&mut self, op: Op, line: u32, args: &[Type]) -> Given {
        let of: Vec<Option<Type>> = args.iter().copied().map(Some).collect();
        match self.fold_times(op, &of) {
            Ok((result, open)) => {
                if open {
                    self.open.get_or_insert(OPEN_TIME);
                }
                Given::Typed(result.expect("every argument has a type"))
            }
            Err(among) => {
                self.fault("E-TYP-09", line);
                // Whether a pair before the first time has a finding of its own, no rule says.
                if among {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                Given::Spoiled(None)
            }
        }
    }

    /// The type of `+ - * /` from the left over arguments of these types, as far as they are known,
    /// and whether NR-68 asks for the value. Where a pair is none of the table, whether one stands
    /// before it that has no time in it and is wrong, too.
    pub(super) fn fold_times(
        &mut self,
        op: Op,
        args: &[Option<Type>],
    ) -> Result<(Option<Type>, bool), bool> {
        let (&first, rest) = args.split_first().ok_or(false)?;
        if rest.is_empty() {
            // A `ShowTime` has no negation (TIME-05).
            return match (op, first) {
                (Op::Subtract, Some(Type::ShowTime)) => Err(false),
                _ => Ok((first, false)),
            };
        }
        let (mut so_far, mut open, mut wrong) = (first, false, false);
        for &next in rest {
            so_far = match (so_far, next) {
                (Some(a), Some(b)) if a.is_time() || b.is_time() => {
                    let (of, asked) = pair(op, a, b).ok_or(wrong)?;
                    open |= asked;
                    Some(of)
                }
                (Some(Type::Number(a)), Some(Type::Number(b))) => {
                    let (x, y) = (self.numbers.kind(a), self.numbers.kind(b));
                    wrong |= x.is_some() && y.is_some() && x != y;
                    so_far
                }
                (Some(a), Some(b)) => {
                    wrong = true;
                    [a, b].into_iter().find(|t| matches!(t, Type::Number(_)))
                }
                // No time multiplies.
                (None, Some(t)) | (Some(t), None)
                    if t.is_time() && matches!(op, Op::Multiply | Op::Divide) =>
                {
                    return Err(wrong);
                }
                _ => None,
            };
        }
        if wrong {
            Err(false)
        } else {
            Ok((so_far, open))
        }
    }
}
