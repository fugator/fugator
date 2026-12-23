//! Calls of the eight operators (`20-expressions`), lane by lane; over a raster they are lifted
//! (`compute/lifted.rs`).

use super::Walk;
use super::cells::Key;
use super::library;
use super::lifted::Texel;
use super::time::over_times;
use crate::arithmetic;
use crate::column::{Column, Data};
use crate::op::Op;

impl Walk<'_, '_, '_> {
    pub(super) fn compute_operator(
        &mut self,
        (instance, id): Key,
        op: Op,
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let nodes = self.arguments(id);
        let data = |k: usize| &self.computed((instance, k)).data;
        if nodes.iter().any(|&k| matches!(data(k), Data::Raster(_))) {
            return self.compute_lifted(instance, Texel::Operator(op), nodes, active);
        }
        let text = nodes.iter().map(|&k| data(k).text()).sum();
        self.more_steps(text)?;
        let args = nodes.iter().map(|&k| self.computed((instance, k)));
        let args: Vec<&Column> = args.collect();
        Ok(apply(op, &args, active))
    }
}

/// An operator over its arguments, lane by lane; a lane that does not compute keeps a value of no
/// meaning.
pub(super) fn apply(op: Op, args: &[&Column], active: Vec<bool>) -> Column {
    if let Op::Library(head) = op {
        return Column::new(library::apply(head, args), active);
    }
    if let Some(data) = over_times(op, args) {
        return Column::new(data, active);
    }
    let data = match (op, &args[0].data) {
        (Op::Not, Data::Bool(a)) => Data::Bool(a.iter().map(|&x| !x).collect()),
        (Op::Equal, a) => Data::Bool(a.equal(&args[1].data, active.len())),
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

pub(super) fn zip<T: Copy, R>(a: &[T], b: &[T], operation: impl Fn(T, T) -> R) -> Vec<R> {
    a.iter().zip(b).map(|(&a, &b)| operation(a, b)).collect()
}
