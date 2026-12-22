//! Computing one tick of a program the checker has passed: a column for each expression.

use crate::check::NON_FINITE;
use crate::column::{Column, Data};
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::read::{Item, Tree};
use crate::scope::{Role, Scoped};
use crate::{Value, arithmetic};

/// The number of instances of a program without `for-each` (ADR-0053 sentence 5).
const LANES: usize = 1;

/// The value of `main` in one tick, or the reason to stop. The program has no finding that is an
/// error, so the last expression of `main` gives its value (TICK-06, LET-12).
///
/// Only what this value needs is computed (INCR-01): a binding when its name is first read, once
/// in the tick (LET-05), and the expression at `_` not at all (LET-16).
pub(crate) fn tick(
    tree: &Tree<'_>,
    scoped: &Scoped,
    floats: &[bool],
) -> Result<Value, &'static str> {
    let nodes = tree.nodes();
    let mut columns: Vec<Option<Column>> = vec![None; nodes.len()];
    let last = *tree.tops().last().expect("a program has an expression");
    // What is still to compute, the next on top; each needs what is put above it.
    let mut todo = vec![last];
    while let Some(&id) = todo.last() {
        if columns[id].is_some() {
            todo.pop();
            continue;
        }
        let needs: Vec<usize> = match &scoped.roles[id] {
            Role::Name(used) => vec![scoped.bindings[scoped.uses[*used].binding].expression],
            Role::Operator(_) => match &nodes[id].item {
                Item::Seq { children, .. } => children[1..].to_vec(),
                Item::Leaf(_) => unreachable!("a call is a bracket"),
            },
            Role::Body { body, .. } => vec![*body.last().expect("a body has an expression")],
            _ => Vec::new(),
        };
        let missing: Vec<usize> = needs
            .iter()
            .copied()
            .filter(|&k| columns[k].is_none())
            .collect();
        if !missing.is_empty() {
            todo.extend(missing.into_iter().rev());
            continue;
        }
        let computed = |k: usize| columns[k].as_ref().expect("computed before");
        let column = match (&scoped.roles[id], &nodes[id].item) {
            (Role::Literal, Item::Leaf(text)) => literal(text, floats[id]),
            (Role::Operator(op), _) => {
                let args: Vec<&Column> = needs.iter().map(|&k| computed(k)).collect();
                apply(*op, &args)
            }
            (Role::Name(_) | Role::Body { .. }, _) => computed(needs[0]).clone(),
            _ => unreachable!("the checker passes no other expression"),
        };
        if !column.is_finite() {
            return Err(NON_FINITE);
        }
        columns[id] = Some(column);
        todo.pop();
    }
    Ok(columns[last].as_ref().expect("it is computed").value(0))
}

/// The column of a leaf that is a value.
fn literal(text: &str, float: bool) -> Column {
    let data = match leaf::kind(text) {
        // binary32, rounded to nearest, ties to even (NUM-10).
        Kind::Number if float => Data::Float(vec![text.parse().expect("digits"); LANES]),
        Kind::Number => Data::Int(vec![
            text.parse().expect("the checker saw the range");
            LANES
        ]),
        Kind::Bool => Data::Bool(vec![text == "true"; LANES]),
        Kind::String => Data::String(vec![string_of(text); LANES]),
        Kind::Keyword => Data::Keyword(vec![text.to_string(); LANES]),
        _ => unreachable!("the checker passes only leaves that are values"),
    };
    Column::new(data, vec![true; LANES])
}

/// The characters of a string as it is written: what stands between its quotes, each escape as
/// its character (READ-05, READ-10).
fn string_of(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text[1..text.len() - 1].chars();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => match chars.next().expect("the reader saw the escape") {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                other => other,
            },
            c => c,
        });
    }
    out
}

/// An operator over its arguments, lane by lane; a lane that does not compute keeps a value of no
/// meaning.
fn apply(op: Op, args: &[&Column]) -> Column {
    let lanes = args[0].active.len();
    let active: Vec<bool> = (0..lanes)
        .map(|k| args.iter().all(|a| a.active[k]))
        .collect();
    let data = match (op, &args[0].data) {
        (Op::Not, Data::Bool(a)) => Data::Bool(a.iter().map(|&x| !x).collect()),
        // IFACE-01: numbers, `Bool`, `String` and `Keyword` compare by themselves.
        (Op::Equal, a) => Data::Bool(match (a, &args[1].data) {
            (Data::Int(a), Data::Int(b)) => zip(a, b, |a, b| a == b),
            // NUM-17: equal by IEEE 754.
            (Data::Float(a), Data::Float(b)) => zip(a, b, |a, b| a == b),
            (Data::Bool(a), Data::Bool(b)) => zip(a, b, |a, b| a == b),
            (Data::String(a), Data::String(b)) | (Data::Keyword(a), Data::Keyword(b)) => {
                a.iter().zip(b).map(|(a, b)| a == b).collect()
            }
            _ => unreachable!("the checker gives both sides one type"),
        }),
        (Op::Less, a) => Data::Bool(match (a, &args[1].data) {
            (Data::Int(a), Data::Int(b)) => zip(a, b, |a, b| a < b),
            // NUM-18: less by IEEE 754.
            (Data::Float(a), Data::Float(b)) => zip(a, b, |a, b| a < b),
            _ => unreachable!("the checker passes < only for numbers"),
        }),
        (Op::Subtract, Data::Int(a)) if args.len() == 1 => {
            Data::Int(a.iter().map(|&x| arithmetic::negate(x)).collect())
        }
        // LIB-08: the same Float with the other sign.
        (Op::Subtract, Data::Float(a)) if args.len() == 1 => {
            Data::Float(a.iter().map(|&x| -x).collect())
        }
        // More than two arguments are computed from the left (LIB-04).
        (_, Data::Int(first)) => {
            let operation = match op {
                Op::Add => arithmetic::add,
                Op::Subtract => arithmetic::subtract,
                Op::Multiply => arithmetic::multiply,
                Op::Divide => arithmetic::quotient,
                Op::Modulo => arithmetic::remainder,
                _ => unreachable!("an operator on two numbers"),
            };
            Data::Int(args[1..].iter().fold(first.clone(), |so_far, next| {
                let Data::Int(next) = &next.data else {
                    unreachable!("the checker gives the arguments one type")
                };
                zip(&so_far, next, operation)
            }))
        }
        // NUM-11: IEEE 754 in binary32, rounded to nearest, ties to even.
        (_, Data::Float(first)) => {
            let operation: fn(f32, f32) -> f32 = match op {
                Op::Add => |a, b| a + b,
                Op::Subtract => |a, b| a - b,
                Op::Multiply => |a, b| a * b,
                Op::Divide => |a, b| a / b,
                _ => unreachable!("an operator on two Float"),
            };
            Data::Float(args[1..].iter().fold(first.clone(), |so_far, next| {
                let Data::Float(next) = &next.data else {
                    unreachable!("the checker gives the arguments one type")
                };
                zip(&so_far, next, operation)
            }))
        }
        _ => unreachable!("the checker gives the arguments their types"),
    };
    // A step from the left that leaves the finite numbers does not come back into them: the
    // arguments are finite, and infinity or NaN beside a finite number stays one or the other.
    Column::new(data, active)
}

fn zip<T: Copy, R>(a: &[T], b: &[T], operation: impl Fn(T, T) -> R) -> Vec<R> {
    a.iter().zip(b).map(|(&a, &b)| operation(a, b)).collect()
}
