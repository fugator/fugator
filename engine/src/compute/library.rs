//! What the names of the library over single numbers, times and `Bool` give (`73-library`), lane by
//! lane.
//!
//! The warnings at run time (LIB-10, LIB-27) are not findings of the checker and are not given
//! yet.

use std::cmp::Ordering;

use super::operators::zip;
use crate::arithmetic;
use crate::column::{Column, Data};
use crate::exact;
use crate::library::Head;
use crate::noise::noise;
use crate::row::Row;

/// What a call gives, lane by lane; a lane that does not compute keeps a value of no meaning.
pub(super) fn apply(head: Head, args: &[&Column]) -> Data {
    match head {
        // Every argument is computed (LIB-05); more than two from the left (LIB-04).
        Head::And => logic(args, |a, b| a && b),
        Head::Or => logic(args, |a, b| a || b),
        // LIB-11 to LIB-13 say these with `<` and `=`: false beside NaN (NUM-17, NUM-18).
        Head::Greater => compared(args, |a, b| a > b, Ordering::is_gt),
        Head::AtMost => compared(args, |a, b| a <= b, Ordering::is_le),
        Head::AtLeast => compared(args, |a, b| a >= b, Ordering::is_ge),
        Head::Min => smaller(&args[0].data, &args[1].data),
        Head::Max => larger(&args[0].data, &args[1].data),
        // LIB-16.
        Head::Clamp => smaller(&larger(&args[0].data, &args[1].data), &args[2].data),
        // LIB-18, LIB-19.
        Head::Abs => match &args[0].data {
            Data::Int(a) => Data::Int(a.iter().map(|&n| arithmetic::magnitude(n)).collect()),
            _ => Data::Float(floats(args[0], f32::abs)),
        },
        // LIB-20: IEEE 754 rounds the root correctly.
        Head::Sqrt => Data::Float(floats(args[0], f32::sqrt)),
        // LIB-21, LIB-22: a zero keeps the sign of the argument.
        Head::Floor => Data::Float(floats(args[0], f32::floor)),
        Head::Ceil => Data::Float(floats(args[0], f32::ceil)),
        Head::Round => Data::Float(floats(args[0], f32::round_ties_even)),
        // LIB-23.
        Head::Fract => Data::Float(floats(args[0], |x| x - x.floor())),
        // LIB-24.
        Head::FloorInt => Data::Int(floats(args[0], |x| arithmetic::whole(x.floor()))),
        Head::CeilInt => Data::Int(floats(args[0], |x| arithmetic::whole(x.ceil()))),
        Head::RoundInt => Data::Int(floats(args[0], |x| arithmetic::whole(x.round_ties_even()))),
        Head::Int => Data::Int(floats(args[0], arithmetic::whole)),
        Head::Float => match &args[0].data {
            // LIB-28: rounded to nearest, ties to even.
            Data::Int(a) => Data::Float(a.iter().map(|&n| n as f32).collect()),
            _ => unreachable!("the checker gives float an Int"),
        },
        Head::Mix | Head::Lerp => mixed(args),
        // STATE-36 to STATE-39, each step rounded.
        Head::EaseIn => Data::Float(floats(args[0], ease_in)),
        Head::EaseOut => Data::Float(floats(args[0], ease_out)),
        Head::EaseInOut => Data::Float(floats(args[0], ease_in_out)),
        // MATH-09 to MATH-19: each rounded exactly (NUM-20).
        Head::Sin => Data::Float(floats(args[0], exact::sin)),
        Head::Cos => Data::Float(floats(args[0], exact::cos)),
        Head::Tan => Data::Float(floats(args[0], exact::tan)),
        Head::Asin => Data::Float(floats(args[0], exact::asin)),
        Head::Acos => Data::Float(floats(args[0], exact::acos)),
        Head::Atan => Data::Float(floats(args[0], exact::atan)),
        Head::Exp => Data::Float(floats(args[0], exact::exp)),
        Head::Log => Data::Float(floats(args[0], exact::log)),
        Head::Atan2 => Data::Float(pairs(args, exact::atan2)),
        Head::Pow => Data::Float(pairs(args, exact::pow)),
        _ => unreachable!("`compute/components.rs` and `compute/composed.rs` compute the others"),
    }
}

fn pairs(args: &[&Column], operation: impl Fn(f32, f32) -> f32) -> Row<f32> {
    match (&args[0].data, &args[1].data) {
        (Data::Float(a), Data::Float(b)) => zip(a, b, operation),
        _ => unreachable!("the checker gives this name two Float"),
    }
}

/// `noise2` or `noise3` over the components of the places and the seeds (MATH-30).
pub(super) fn noises(at: &[&Column], seeds: &Column) -> Row<f32> {
    let Data::Int(seeds) = &seeds.data else {
        unreachable!("the checker gives a seed the type Int")
    };
    let at = at.iter().map(|component| match &component.data {
        Data::Float(of) => &of[..],
        _ => unreachable!("the checker gives a noise a vector of Float"),
    });
    let lanes = seeds.iter().enumerate();
    match at.collect::<Vec<_>>()[..] {
        [x, y] => lanes.map(|(k, &seed)| noise([x[k], y[k]], seed)).collect(),
        [x, y, z] => lanes
            .map(|(k, &seed)| noise([x[k], y[k], z[k]], seed))
            .collect(),
        _ => unreachable!("a place has two components or three"),
    }
}

pub(super) fn ease_in(x: f32) -> f32 {
    let x = within_one(x);
    x * x
}

pub(super) fn ease_out(x: f32) -> f32 {
    let x = within_one(x);
    x * (2.0 - x)
}

pub(super) fn ease_in_out(x: f32) -> f32 {
    let x = within_one(x);
    let rest = 1.0 - x;
    match x < 0.5 {
        true => 2.0 * (x * x),
        false => 1.0 - 2.0 * (rest * rest),
    }
}

/// `(clamp x 0.0 1.0)`, where a zero stays the one it is (LIB-16) and NaN is 0.0 (LIB-62).
fn within_one(x: f32) -> f32 {
    let larger = if x < 0.0 || x.is_nan() { 0.0 } else { x };
    if larger > 1.0 { 1.0 } else { larger }
}

fn logic(args: &[&Column], operation: fn(bool, bool) -> bool) -> Data {
    let of = |arg: &Column| match &arg.data {
        Data::Bool(a) => a.clone(),
        _ => unreachable!("the checker gives and and or only Bool"),
    };
    let from_left = |so_far: Row<bool>, next: &&Column| zip(&so_far, &of(next), operation);
    Data::Bool(args[1..].iter().fold(of(args[0]), from_left))
}

/// LIB-11 to LIB-13. Two times compare like two numbers (TIME-06). Two values that hold NaN may be neither less nor
/// equal.
fn compared(args: &[&Column], floats: fn(f32, f32) -> bool, others: fn(Ordering) -> bool) -> Data {
    let ([a, b], lanes) = ([&args[0].data, &args[1].data], args[0].active.len());
    Data::Bool(match (a, b) {
        (Data::Float(a), Data::Float(b)) => zip(a, b, floats),
        (Data::Record(_) | Data::Case(_), _) => {
            let is_equal = match others(Ordering::Equal) {
                true => a.equal(b, lanes),
                false => Row::all(false, lanes),
            };
            let order = a.order(b, lanes).into_iter().zip(&is_equal);
            order
                .map(|(order, &is_equal)| is_equal || order.is_ne() && others(order))
                .collect()
        }
        _ => a.order(b, lanes).into_iter().map(others).collect(),
    })
}

/// LIB-14: the first one where neither is less.
fn smaller(a: &Data, b: &Data) -> Data {
    chosen(a, b, arithmetic::smaller, Ordering::is_gt)
}

/// LIB-15: the first one where neither is less.
fn larger(a: &Data, b: &Data) -> Data {
    chosen(a, b, arithmetic::larger, Ordering::is_lt)
}

/// Of two `Float` the one that this gives; of other values the second one where the order says so, else the first.
fn chosen(a: &Data, b: &Data, floats: fn(f32, f32) -> f32, others: fn(Ordering) -> bool) -> Data {
    match (a, b) {
        (Data::Float(a), Data::Float(b)) => Data::Float(zip(a, b, floats)),
        _ => {
            let second: Vec<bool> = a.order(b, a.len()).into_iter().map(others).collect();
            Data::select(&second, b, a)
        }
    }
}

fn floats<R, V: FromIterator<R>>(arg: &Column, operation: impl Fn(f32) -> R) -> V {
    match &arg.data {
        Data::Float(a) => a.iter().map(|&x| operation(x)).collect(),
        _ => unreachable!("the checker gives this name a Float"),
    }
}

/// `mix` is `lerp` (LIB-29), and that is `(+ (* (- 1.0 w) a) (* w b))`, each step rounded
/// (FADE-18).
fn mixed(args: &[&Column]) -> Data {
    // Of a number whose type a hole leaves open the program makes an `Int` (TYPE-39), but only a `Float` mixes.
    let numbers = |arg: &Column| -> Row<f32> {
        match &arg.data {
            Data::Int(of) => of.iter().map(|&x| x as f32).collect(),
            _ => floats(arg, |x| x),
        }
    };
    let [a, b, w] = [args[0], args[1], args[2]].map(numbers);
    let first: Row<f32> = zip(&w, &a, |w, a| (1.0 - w) * a);
    let second: Row<f32> = zip(&w, &b, |w, b| w * b);
    Data::Float(zip(&first, &second, |a, b| a + b))
}
