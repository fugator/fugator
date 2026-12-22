//! The names of the library (`docs/spec/73-library.md`) that compute with single numbers and
//! `Bool`: how many arguments each takes and what it gives. Their types are in `check/library.rs`.
//! A vector, a colour, a list or an `Option` is no value the engine has, so what these names give
//! per component (LIB-33) is still among the reasons to stop.
//!
//! The warnings at run time (LIB-10, LIB-27) are not findings of the checker and are not given
//! yet.

use crate::arithmetic;
use crate::column::{Column, Data};
use crate::compute::zip;

/// A name of the library, by the head of its call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Head {
    And,
    Or,
    Greater,
    AtMost,
    AtLeast,
    Min,
    Max,
    Clamp,
    Abs,
    Sqrt,
    Floor,
    Ceil,
    Round,
    Fract,
    FloorInt,
    CeilInt,
    RoundInt,
    Int,
    Float,
    Mix,
}

impl Head {
    /// What this name calls, where no binding of the program hides it.
    pub(crate) fn of(name: &str) -> Option<Head> {
        Some(match name {
            "and" => Head::And,
            "or" => Head::Or,
            ">" => Head::Greater,
            "<=" => Head::AtMost,
            ">=" => Head::AtLeast,
            "min" => Head::Min,
            "max" => Head::Max,
            "clamp" => Head::Clamp,
            "abs" => Head::Abs,
            "sqrt" => Head::Sqrt,
            "floor" => Head::Floor,
            "ceil" => Head::Ceil,
            "round" => Head::Round,
            "fract" => Head::Fract,
            "floor-int" => Head::FloorInt,
            "ceil-int" => Head::CeilInt,
            "round-int" => Head::RoundInt,
            "int" => Head::Int,
            "float" => Head::Float,
            "mix" => Head::Mix,
            _ => return None,
        })
    }

    /// Whether it takes this many arguments: `and` and `or` two or more (LIB-03), the others as
    /// many as their rules write (LIB-11 to LIB-29). Another number is `E-AUFRUF-01`
    /// (DEFOP-34).
    pub(crate) fn takes(self, count: usize) -> bool {
        match self {
            Head::And | Head::Or => count >= 2,
            Head::Greater | Head::AtMost | Head::AtLeast | Head::Min | Head::Max => count == 2,
            Head::Clamp | Head::Mix => count == 3,
            Head::Abs
            | Head::Sqrt
            | Head::Floor
            | Head::Ceil
            | Head::Round
            | Head::Fract
            | Head::FloorInt
            | Head::CeilInt
            | Head::RoundInt
            | Head::Int
            | Head::Float => count == 1,
        }
    }
}

/// What a call gives, lane by lane; a lane that does not compute keeps a value of no meaning.
pub(crate) fn apply(head: Head, args: &[&Column]) -> Data {
    match head {
        // Every argument is computed (LIB-05); more than two from the left (LIB-04).
        Head::And => logic(args, |a, b| a && b),
        Head::Or => logic(args, |a, b| a || b),
        // LIB-11 to LIB-13 say these with `<` and `=`: false beside NaN (NUM-17, NUM-18).
        Head::Greater => compared(args, |a, b| a > b, |a, b| a > b),
        Head::AtMost => compared(args, |a, b| a <= b, |a, b| a <= b),
        Head::AtLeast => compared(args, |a, b| a >= b, |a, b| a >= b),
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
        Head::Mix => mixed(args),
    }
}

fn logic(args: &[&Column], operation: fn(bool, bool) -> bool) -> Data {
    let of = |arg: &Column| match &arg.data {
        Data::Bool(a) => a.clone(),
        _ => unreachable!("the checker gives and and or only Bool"),
    };
    let from_left = |so_far: Vec<bool>, next: &&Column| zip(&so_far, &of(next), operation);
    Data::Bool(args[1..].iter().fold(of(args[0]), from_left))
}

fn compared(args: &[&Column], ints: fn(i32, i32) -> bool, floats: fn(f32, f32) -> bool) -> Data {
    Data::Bool(match (&args[0].data, &args[1].data) {
        (Data::Int(a), Data::Int(b)) => zip(a, b, ints),
        (Data::Float(a), Data::Float(b)) => zip(a, b, floats),
        _ => unreachable!("the checker passes an order only for two numbers of one type"),
    })
}

/// LIB-14: the first one where neither is less.
fn smaller(a: &Data, b: &Data) -> Data {
    chosen(a, b, |a, b| b < a, |a, b| b < a || a.is_nan())
}

/// LIB-15: the first one where neither is less.
fn larger(a: &Data, b: &Data) -> Data {
    chosen(a, b, |a, b| a < b, |a, b| a < b || a.is_nan())
}

/// The second one where `second` says so, else the first.
fn chosen(a: &Data, b: &Data, ints: fn(i32, i32) -> bool, floats: fn(f32, f32) -> bool) -> Data {
    match (a, b) {
        (Data::Int(a), Data::Int(b)) => Data::Int(zip(a, b, |a, b| if ints(a, b) { b } else { a })),
        (Data::Float(a), Data::Float(b)) => {
            Data::Float(zip(a, b, |a, b| if floats(a, b) { b } else { a }))
        }
        _ => unreachable!("the checker passes an order only for two numbers of one type"),
    }
}

fn floats<R>(arg: &Column, operation: impl Fn(f32) -> R) -> Vec<R> {
    match &arg.data {
        Data::Float(a) => a.iter().map(|&x| operation(x)).collect(),
        _ => unreachable!("the checker gives this name a Float"),
    }
}

/// `mix` is `lerp` (LIB-29), and that is `(+ (* (- 1.0 w) a) (* w b))`, each step rounded
/// (FADE-18).
fn mixed(args: &[&Column]) -> Data {
    let (Data::Float(a), Data::Float(b), Data::Float(w)) =
        (&args[0].data, &args[1].data, &args[2].data)
    else {
        unreachable!("the checker gives mix three Float")
    };
    let first = zip(w, a, |w, a| (1.0 - w) * a);
    let second = zip(w, b, |w, b| w * b);
    Data::Float(zip(&first, &second, |a, b| a + b))
}
