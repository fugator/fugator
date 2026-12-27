//! Calls of the eight operators (`20-expressions`), lane by lane; over a raster they are lifted
//! (`compute/lifted.rs`), and over vectors and colours they compute per component.

use std::rc::Rc;

use super::civil::over_civil;
use super::components::over_all;
use super::composed::over_lanes;
use super::library;
use super::lifted::Texel;
use super::mixing::Way;
use super::time::over_times;
use super::{Key, Walk};
use crate::arithmetic;
use crate::column::{Column, Data, Mask, Names, finite_in_both};
use crate::library::Head;
use crate::op::Op;
use crate::{Lack, Voice};

impl Walk<'_, '_, '_> {
    pub(super) fn compute_operator(
        &mut self,
        at: Key,
        nodes: &[usize],
        op: Op,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let (instance, id) = at;
        if self.typed.unread.contains(&id) {
            // No rule says what comes of two Int, but the one that reads it has no value (TYPE-35).
            let first = self.computed((instance, nodes[0])).data.clone();
            return Ok(Column::new(first, active));
        }
        if let Some(mean) = self.all_mixed(at) {
            return Ok(Column::new(mean, active));
        }
        let texel = match self.way_of_the_texels(at) {
            Way::Library => Texel::Operator(op),
            way => Texel::Mixed(way),
        };
        if let Some(rasters) = self.over_rasters(&texel, (instance, nodes), &active)? {
            return Ok(rasters);
        }
        let data = |k: usize| &self.computed((instance, k)).data;
        let text = nodes.iter().map(|&k| data(k).text());
        let text = text.fold(0, usize::saturating_add);
        self.more_steps(text)?;
        let args = nodes.iter().map(|&k| self.computed((instance, k)));
        let args: Vec<&Column> = args.collect();
        let is_a_sign = matches!(op, Op::Add | Op::Subtract | Op::Multiply | Op::Divide);
        if is_a_sign && args.iter().any(|arg| arg.data.is_of_the_program()) {
            // A hole leaves open which sign of the program it means (SIGN-09).
            return Ok(self.fails(&active, &Lack::hole()));
        }
        Ok(apply(op, &args, active))
    }
}

/// An operator over its arguments, lane by lane; a lane that does not compute keeps a value of no
/// meaning.
pub(super) fn apply(op: Op, args: &[&Column], active: Mask) -> Column {
    if let Op::Library(head) = op
        && head.is_composed()
    {
        return over_lanes(head, args, &active);
    }
    if let Op::Library(head) = op
        && !head.is_per_component()
    {
        let args: Vec<&Data> = args.iter().map(|arg| &arg.data).collect();
        return Column::new(over_all(head, &args, active.len()), active);
    }
    // A record after `(derive Lerp …)` mixes field by field (IFACE-28), as a vector does.
    let mixes = matches!(op, Op::Library(Head::Mix | Head::Lerp));
    let parts = args.iter().find_map(|arg| match &arg.data {
        Data::Record(of) if mixes => Some(of.names()),
        data => data.vector(),
    });
    if let Some(names) = parts.filter(|_| op != Op::Equal) {
        return per_component(names, args, active, |args, active| apply(op, args, active));
    }
    if let Op::Library(head) = op {
        return Column::new(library::apply(head, args), active);
    }
    if args.iter().any(|arg| matches!(arg.data, Data::Audio(_))) {
        return over_sounds(op, args, active);
    }
    if let Some(data) = over_civil(op, args).or_else(|| over_times(op, args)) {
        return Column::new(data, active);
    }
    let data = match (op, &args[0].data) {
        (Op::Not, Data::Bool(a)) => Data::Bool(a.iter().map(|&x| !x).collect()),
        (Op::Equal, a) => Data::Bool(a.equal(&args[1].data, active.len())),
        (Op::Less, a) => Data::Bool(match (a, &args[1].data) {
            (Data::Int(a), Data::Int(b)) => zip(a, b, |a, b| a < b),
            // NUM-18: less by IEEE 754.
            (Data::Float(a), Data::Float(b)) => zip(a, b, |a, b| a < b),
            // IFACE-21, IFACE-23, IFACE-24.
            (a, b) => a.less(b, active.len()),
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

/// Two sounds at once, or a sound with a factor (FILE-20), from the left.
fn over_sounds(op: Op, args: &[&Column], active: Mask) -> Column {
    let (first, rest) = args
        .split_first()
        .expect("the checker counted the arguments");
    let mut so_far = Column {
        active,
        ..(*first).clone()
    };
    for next in rest {
        let active = so_far.active.clone();
        so_far = match (&so_far.data, &next.data) {
            (Data::Audio(a), Data::Audio(b)) => {
                let both = a
                    .iter()
                    .zip(b)
                    .map(|(a, b)| a.iter().chain(&**b).cloned().collect());
                Column::new(Data::Audio(both.collect()), active)
            }
            (Data::Audio(sounds), factors) | (factors, Data::Audio(sounds)) => {
                let factor = |lane: usize| match factors {
                    Data::Int(of) => f64::from(of[lane]),
                    Data::Float(of) => f64::from(of[lane]),
                    _ => unreachable!("the checker saw a number"),
                };
                let louder = sounds.iter().enumerate().map(|(lane, voices)| {
                    let voices = voices.iter().map(|voice| Voice {
                        factor: (f64::from(voice.factor) * factor(lane)) as f32,
                        ..voice.clone()
                    });
                    voices.collect()
                });
                Column::new(Data::Audio(louder.collect()), active)
            }
            _ => apply(op, &[&so_far, next], active),
        };
    }
    so_far
}

/// What this gives over vectors, colours or records: for each component by itself, a number beside them with
/// each (LIB-33, LIB-34, LIB-43).
fn per_component(
    names: &Rc<Names>,
    args: &[&Column],
    active: Mask,
    of_one: impl Fn(&[&Column], Mask) -> Column,
) -> Column {
    let mut finite = None;
    let components = (0..names.parts.len()).map(|k| {
        let args = args.iter().map(|arg| match &arg.data {
            Data::Record(of) => Column {
                data: of.fields()[k].clone(),
                active: arg.active.clone(),
                finite: arg.finite.clone(),
            },
            _ => (*arg).clone(),
        });
        let args: Vec<Column> = args.collect();
        let args: Vec<&Column> = args.iter().collect();
        let component = of_one(&args, active.clone());
        finite = finite_in_both(finite.as_ref(), component.finite.as_ref());
        component.data
    });
    let components = components.collect();
    Column {
        data: Data::record(names, components, active.len()),
        active,
        finite,
    }
}

pub(super) fn zip<T: Copy, R, V: FromIterator<R>>(
    a: &[T],
    b: &[T],
    operation: impl Fn(T, T) -> R,
) -> V {
    a.iter().zip(b).map(|(&a, &b)| operation(a, b)).collect()
}
