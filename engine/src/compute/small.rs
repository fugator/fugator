//! The small steps, and what each of them computes: the one place on the CPU, beside the walk, that says it.
//! A plan is a list of them over a row of numbers, each in 32 bits, and each number has a lane for every value that is
//! computed at once: one for the samples of an island ([`super::samples`]), and many for the texels of a raster and the
//! elements of a `for-each` ([`super::blocks`]).
//!
//! The walk computes the same with columns (`operators.rs`, `library.rs`). It stays apart, as what this is held against.

use super::in_words::units_of;
use crate::arithmetic;
use crate::exact;
use crate::half::half;
use crate::identity::{Hash, bits, word_of};
use crate::kernel::{Kind, Scalar, Step, Words};
use crate::library::Head;
use crate::noise::noise;
use crate::op::Op;
use crate::time;

/// A number of a row: 32 bits for each lane.
pub(super) type Lanes<const N: usize> = [u32; N];

/// What a small step computes with the numbers of the row at `a`, `b`, `c` and `d`, and at two more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Code {
    Copy,
    AddFloat,
    SubtractFloat,
    MultiplyFloat,
    DivideFloat,
    NegateFloat,
    Smaller,
    Larger,
    Clamp,
    AbsFloat,
    Sqrt,
    Floor,
    Ceil,
    Round,
    Fract,
    EaseIn,
    EaseOut,
    EaseInOut,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Exp,
    Log,
    Atan2,
    Pow,
    LessFloat,
    EqualFloat,
    GreaterFloat,
    AtMostFloat,
    AtLeastFloat,
    SameFloat,
    AddInt,
    SubtractInt,
    MultiplyInt,
    DivideInt,
    ModuloInt,
    NegateInt,
    MinInt,
    MaxInt,
    ClampInt,
    AbsInt,
    LessInt,
    /// Of `Int` and of `Bool`.
    EqualBits,
    GreaterInt,
    AtMostInt,
    AtLeastInt,
    Whole,
    FloorInt,
    CeilInt,
    RoundInt,
    FloatOfInt,
    Not,
    And,
    Or,
    /// `a` and not `b`.
    AndNot,
    /// `b` where `a` holds, else `c`.
    If,
    Half,
    HashInt,
    HashFloats,
    HashedFloat,
    /// The place at `a` and `b`, and the seed at `c`.
    Noise2,
    /// The place at `a`, `b` and `c`, and the seed at `d`.
    Noise3,
    /// What stands over a time in words, and what is made of one, as [`Words`] says it.
    Carry,
    Borrow,
    Below,
    Sign,
    LowOfInt,
    HighOfInt,
    LowOfFloat,
    HighOfFloat,
    Seconds,
    Cycle,
    /// These only a list for one value has ([`super::alone::run`]). Where `a` does not hold, it goes on so many steps later.
    Unless,
    /// A loop begins that makes at least `a` rounds of so many steps.
    Begins,
    /// It goes on with the one that lies so many before.
    Back,
    /// The texel that the step with the number `a` reads; in a sample a side of a source, whose number and that of the side
    /// stand behind the four words of the time.
    Read,
}

impl Code {
    /// Whether it calls a function that is rounded once: that takes far longer than any other.
    pub(super) fn is_rounded_once(self) -> bool {
        matches!(
            self,
            Code::Sin
                | Code::Cos
                | Code::Tan
                | Code::Asin
                | Code::Acos
                | Code::Atan
                | Code::Exp
                | Code::Log
                | Code::Atan2
                | Code::Pow
        )
    }
}

/// How many numbers a small step takes at most.
pub(super) const MOST_TAKEN: usize = 6;

/// A small step: what it computes, from which numbers of the row, and where that goes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Small {
    pub(super) code: Code,
    pub(super) from: [u32; MOST_TAKEN],
    pub(super) to: u32,
}

/// What a lane can hold.
trait Number: Copy {
    fn of(bits: u32) -> Self;
    fn bits(self) -> u32;
}

impl Number for u32 {
    #[inline(always)]
    fn of(bits: u32) -> u32 {
        bits
    }

    #[inline(always)]
    fn bits(self) -> u32 {
        self
    }
}

impl Number for i32 {
    #[inline(always)]
    fn of(bits: u32) -> i32 {
        bits.cast_signed()
    }

    #[inline(always)]
    fn bits(self) -> u32 {
        self.cast_unsigned()
    }
}

impl Number for f32 {
    #[inline(always)]
    fn of(bits: u32) -> f32 {
        f32::from_bits(bits)
    }

    #[inline(always)]
    fn bits(self) -> u32 {
        self.to_bits()
    }
}

/// A `true` is a 1.
impl Number for bool {
    #[inline(always)]
    fn of(bits: u32) -> bool {
        bits != 0
    }

    #[inline(always)]
    fn bits(self) -> u32 {
        self.into()
    }
}

/// Puts into each lane what this gives there. With one lane a number may go where one of those stands that it is made
/// of. With more, all of these lie before it, so that the compiler computes several lanes at once.
#[inline(always)]
fn put<const N: usize, const M: usize>(
    row: &mut [Lanes<N>],
    small: &Small,
    of: impl Fn([u32; M]) -> u32,
) {
    let to = small.to as usize;
    if N == 1 {
        let mut from = [0; M];
        for (value, &place) in from.iter_mut().zip(&small.from) {
            *value = row[place as usize][0];
        }
        row[to][0] = of(from);
        return;
    }
    let (before, behind) = row.split_at_mut(to);
    let to = &mut behind[0];
    let mut from = [&before[0]; M];
    for (value, &place) in from.iter_mut().zip(&small.from) {
        *value = &before[place as usize];
    }
    for (lane, to) in to.iter_mut().enumerate() {
        let mut values = [0; M];
        for (value, from) in values.iter_mut().zip(&from) {
            *value = from[lane];
        }
        *to = of(values);
    }
}

#[inline(always)]
fn one<A: Number, R: Number, const N: usize>(
    row: &mut [Lanes<N>],
    small: &Small,
    of: impl Fn(A) -> R,
) {
    put(row, small, |[a]| of(A::of(a)).bits());
}

#[inline(always)]
fn two<A: Number, B: Number, R: Number, const N: usize>(
    row: &mut [Lanes<N>],
    small: &Small,
    of: impl Fn(A, B) -> R,
) {
    put(row, small, |[a, b]| of(A::of(a), B::of(b)).bits());
}

#[inline(always)]
fn three<A: Number, B: Number, C: Number, R: Number, const N: usize>(
    row: &mut [Lanes<N>],
    small: &Small,
    of: impl Fn(A, B, C) -> R,
) {
    put(row, small, |[a, b, c]| {
        of(A::of(a), B::of(b), C::of(c)).bits()
    });
}

/// Computes these steps, one after the other.
#[inline(always)]
pub(super) fn go<const N: usize>(steps: &[Small], row: &mut [Lanes<N>]) {
    for step in steps {
        compute(step, row);
    }
}

/// Computes this step in every lane.
#[inline(always)]
pub(super) fn compute<const N: usize>(small: &Small, row: &mut [Lanes<N>]) {
    use super::library::{ease_in, ease_in_out, ease_out};
    match small.code {
        Code::Copy => one(row, small, |a: u32| a),
        Code::AddFloat => two(row, small, |a: f32, b: f32| a + b),
        Code::SubtractFloat => two(row, small, |a: f32, b: f32| a - b),
        Code::MultiplyFloat => two(row, small, |a: f32, b: f32| a * b),
        Code::DivideFloat => two(row, small, |a: f32, b: f32| a / b),
        Code::NegateFloat => one(row, small, |a: f32| -a),
        Code::Smaller => two(row, small, arithmetic::smaller),
        Code::Larger => two(row, small, arithmetic::larger),
        Code::Clamp => three(row, small, |x, low, high| {
            arithmetic::smaller(arithmetic::larger(x, low), high)
        }),
        Code::AbsFloat => one(row, small, f32::abs),
        Code::Sqrt => one(row, small, f32::sqrt),
        Code::Floor => one(row, small, floor),
        Code::Ceil => one(row, small, |a: f32| -floor(-a)),
        Code::Round => one(row, small, f32::round_ties_even),
        Code::Fract => one(row, small, |a: f32| a - floor(a)),
        Code::EaseIn => one(row, small, ease_in),
        Code::EaseOut => one(row, small, ease_out),
        Code::EaseInOut => one(row, small, ease_in_out),
        Code::Sin => one(row, small, exact::sin),
        Code::Cos => one(row, small, exact::cos),
        Code::Tan => one(row, small, exact::tan),
        Code::Asin => one(row, small, exact::asin),
        Code::Acos => one(row, small, exact::acos),
        Code::Atan => one(row, small, exact::atan),
        Code::Exp => one(row, small, exact::exp),
        Code::Log => one(row, small, exact::log),
        Code::Atan2 => two(row, small, exact::atan2),
        Code::Pow => two(row, small, exact::pow),
        Code::LessFloat => two(row, small, |a: f32, b: f32| a < b),
        Code::EqualFloat => two(row, small, |a: f32, b: f32| a == b),
        Code::GreaterFloat => two(row, small, |a: f32, b: f32| a > b),
        Code::AtMostFloat => two(row, small, |a: f32, b: f32| a <= b),
        Code::AtLeastFloat => two(row, small, |a: f32, b: f32| a >= b),
        Code::SameFloat => two(row, small, |a, b| bits(a) == bits(b)),
        Code::AddInt => two(row, small, arithmetic::add),
        Code::SubtractInt => two(row, small, arithmetic::subtract),
        Code::MultiplyInt => two(row, small, arithmetic::multiply),
        Code::DivideInt => two(row, small, arithmetic::quotient),
        Code::ModuloInt => two(row, small, arithmetic::remainder),
        Code::NegateInt => one(row, small, arithmetic::negate),
        Code::MinInt => two(row, small, i32::min),
        Code::MaxInt => two(row, small, i32::max),
        Code::ClampInt => three(row, small, |x: i32, low: i32, high: i32| {
            x.max(low).min(high)
        }),
        Code::AbsInt => one(row, small, arithmetic::magnitude),
        Code::LessInt => two(row, small, |a: i32, b: i32| a < b),
        Code::EqualBits => two(row, small, |a: u32, b: u32| a == b),
        Code::GreaterInt => two(row, small, |a: i32, b: i32| a > b),
        Code::AtMostInt => two(row, small, |a: i32, b: i32| a <= b),
        Code::AtLeastInt => two(row, small, |a: i32, b: i32| a >= b),
        Code::Whole => one(row, small, arithmetic::whole),
        Code::FloorInt => one(row, small, |a| arithmetic::whole(floor(a))),
        Code::CeilInt => one(row, small, |a: f32| arithmetic::whole(-floor(-a))),
        Code::RoundInt => one(row, small, |a: f32| arithmetic::whole(a.round_ties_even())),
        Code::FloatOfInt => one(row, small, |a: i32| a as f32),
        Code::Not => one(row, small, |a: u32| a ^ 1),
        Code::And => two(row, small, |a: u32, b: u32| a & b),
        Code::Or => two(row, small, |a: u32, b: u32| a | b),
        Code::AndNot => two(row, small, |a: u32, b: u32| a & (b ^ 1)),
        Code::If => three(row, small, |a: bool, b: u32, c: u32| if a { b } else { c }),
        Code::Half => one(row, small, half),
        Code::HashInt => two(row, small, |before: i32, word: u32| {
            let mut hash = Hash::after(before);
            hash.word(word);
            hash.int()
        }),
        Code::HashFloats => two(row, small, |before: i32, value: f32| {
            let mut hash = Hash::after(before);
            hash.word(word_of(value));
            hash.int()
        }),
        Code::HashedFloat => one(row, small, |hash: i32| Hash::after(hash).float()),
        Code::Noise2 => three(row, small, |x: f32, y: f32, seed: i32| noise([x, y], seed)),
        Code::Noise3 => put(row, small, |[x, y, z, seed]| {
            noise([x, y, z].map(f32::of), i32::of(seed)).bits()
        }),
        Code::Carry => three(row, small, |a: u32, b: u32, c: u32| {
            let (sum, first) = a.overflowing_add(b);
            first | sum.overflowing_add(c).1
        }),
        Code::Borrow => three(row, small, |a: u32, b: u32, c: u32| {
            let (rest, first) = a.overflowing_sub(b);
            first | rest.overflowing_sub(c).1
        }),
        Code::Below => three(row, small, |a: i32, b: i32, c: i32| {
            i64::from(a) - i64::from(b) < i64::from(c)
        }),
        Code::Sign => one(row, small, |a: i32| a >> 31),
        Code::LowOfInt => one(row, small, |x| time::of_int(x) as u32),
        Code::HighOfInt => one(row, small, |x| (time::of_int(x) >> 32) as u32),
        Code::LowOfFloat => one(row, small, |x| time::of_float(x) as u32),
        Code::HighOfFloat => one(row, small, |x| (time::of_float(x) >> 32) as u32),
        Code::Seconds => put(row, small, |words: [u32; 4]| {
            time::in_seconds(units_of(words.into_iter())).bits()
        }),
        Code::Cycle => put(row, small, |[a, b, c, d, low, high]| {
            let period = units_of([low, high].into_iter()) as i64;
            time::share(units_of([a, b, c, d].into_iter()), period).bits()
        }),
        Code::Unless | Code::Begins | Code::Back | Code::Read => {
            unreachable!("such a list has none")
        }
    }
}

/// `f32::floor`, bit for bit, in steps that the compiler makes for several lanes at once. The other one
/// is a call for each of them, where a program is built for any x86-64.
#[inline(always)]
pub(super) fn floor(x: f32) -> f32 {
    /// From here on every `Float` is a whole number.
    const WHOLE: f32 = 8_388_608.0;
    let whole = arithmetic::whole(x) as f32;
    let below = if whole > x { whole - 1.0 } else { whole };
    if x.abs() < WHOLE {
        below.copysign(x)
    } else {
        x
    }
}

/// The 32 bits of a number.
pub(super) fn bits_of(value: Scalar) -> u32 {
    match value {
        Scalar::Int(x) => x.bits(),
        Scalar::Float(x) => x.to_bits(),
        Scalar::Bool(x) => x.bits(),
    }
}

/// The number of this kind that they are.
pub(super) fn scalar(bits: u32, kind: Kind) -> Scalar {
    match kind {
        Kind::Int => Scalar::Int(i32::of(bits)),
        Kind::Float => Scalar::Float(f32::from_bits(bits)),
        Kind::Bool => Scalar::Bool(bool::of(bits)),
    }
}

pub(super) fn kind_of(value: Scalar) -> Kind {
    match value {
        Scalar::Int(_) => Kind::Int,
        Scalar::Float(_) => Kind::Float,
        Scalar::Bool(_) => Kind::Bool,
    }
}

/// The small step of an operator over so many numbers of this kind, and the kind of what it gives; none where it is
/// more than one step, or no operator over such numbers.
pub(super) fn code_of(op: Op, count: usize, of: Kind) -> Option<(Code, Kind)> {
    use Kind::{Bool, Float, Int};
    let code = match (of, op) {
        (Float, Op::Subtract) if count == 1 => Code::NegateFloat,
        (Float, Op::Add) => Code::AddFloat,
        (Float, Op::Subtract) => Code::SubtractFloat,
        (Float, Op::Multiply) => Code::MultiplyFloat,
        (Float, Op::Divide) => Code::DivideFloat,
        (Float, Op::Less) => return Some((Code::LessFloat, Bool)),
        (Float, Op::Equal) => return Some((Code::EqualFloat, Bool)),
        (Int, Op::Subtract) if count == 1 => Code::NegateInt,
        (Int, Op::Add) => Code::AddInt,
        (Int, Op::Subtract) => Code::SubtractInt,
        (Int, Op::Multiply) => Code::MultiplyInt,
        (Int, Op::Divide) => Code::DivideInt,
        (Int, Op::Modulo) => Code::ModuloInt,
        (Int, Op::Less) => return Some((Code::LessInt, Bool)),
        (Int | Bool, Op::Equal) => return Some((Code::EqualBits, Bool)),
        (Bool, Op::Not) => Code::Not,
        (_, Op::Library(head)) => return of_the_library(head, of),
        _ => return None,
    };
    Some((code, of))
}

fn of_the_library(head: Head, of: Kind) -> Option<(Code, Kind)> {
    use Kind::{Bool, Float, Int};
    Some(match (of, head) {
        (Float, Head::Min) => (Code::Smaller, Float),
        (Float, Head::Max) => (Code::Larger, Float),
        (Float, Head::Clamp) => (Code::Clamp, Float),
        (Float, Head::Abs) => (Code::AbsFloat, Float),
        (Float, Head::Sqrt) => (Code::Sqrt, Float),
        (Float, Head::Floor) => (Code::Floor, Float),
        (Float, Head::Ceil) => (Code::Ceil, Float),
        (Float, Head::Round) => (Code::Round, Float),
        (Float, Head::Fract) => (Code::Fract, Float),
        (Float, Head::EaseIn) => (Code::EaseIn, Float),
        (Float, Head::EaseOut) => (Code::EaseOut, Float),
        (Float, Head::EaseInOut) => (Code::EaseInOut, Float),
        (Float, Head::Sin) => (Code::Sin, Float),
        (Float, Head::Cos) => (Code::Cos, Float),
        (Float, Head::Tan) => (Code::Tan, Float),
        (Float, Head::Asin) => (Code::Asin, Float),
        (Float, Head::Acos) => (Code::Acos, Float),
        (Float, Head::Atan) => (Code::Atan, Float),
        (Float, Head::Exp) => (Code::Exp, Float),
        (Float, Head::Log) => (Code::Log, Float),
        (Float, Head::Atan2) => (Code::Atan2, Float),
        (Float, Head::Pow) => (Code::Pow, Float),
        (Float, Head::FloorInt) => (Code::FloorInt, Int),
        (Float, Head::CeilInt) => (Code::CeilInt, Int),
        (Float, Head::RoundInt) => (Code::RoundInt, Int),
        (Float, Head::Int) => (Code::Whole, Int),
        (Float, Head::Greater) => (Code::GreaterFloat, Bool),
        (Float, Head::AtMost) => (Code::AtMostFloat, Bool),
        (Float, Head::AtLeast) => (Code::AtLeastFloat, Bool),
        (Int, Head::Float) => (Code::FloatOfInt, Float),
        (Int, Head::Min) => (Code::MinInt, Int),
        (Int, Head::Max) => (Code::MaxInt, Int),
        (Int, Head::Clamp) => (Code::ClampInt, Int),
        (Int, Head::Abs) => (Code::AbsInt, Int),
        (Int, Head::Greater) => (Code::GreaterInt, Bool),
        (Int, Head::AtMost) => (Code::AtMostInt, Bool),
        (Int, Head::AtLeast) => (Code::AtLeastInt, Bool),
        (Bool, Head::And) => (Code::And, Bool),
        (Bool, Head::Or) => (Code::Or, Bool),
        _ => return None,
    })
}

/// The small step that a step of a kernel is, from where those lie that it takes and of which kind they are, and the
/// kind of what it gives; none where it is no such step.
pub(super) fn small_of(
    step: &Step,
    of: impl Fn(usize) -> (u32, Kind),
    to: u32,
) -> Option<(Small, Kind)> {
    let mut from = [0; MOST_TAKEN];
    let mut take = |steps: &[usize]| {
        for (place, &step) in from.iter_mut().zip(steps) {
            *place = of(step).0;
        }
    };
    let is_float = |step: usize| of(step).1 == Kind::Float;
    let (code, kind) = match step {
        Step::Call(op, args) => {
            take(args);
            code_of(*op, args.len(), of(args[0]).1)?
        }
        Step::If(condition, then, otherwise) => {
            take(&[*condition, *then, *otherwise]);
            (Code::If, of(*then).1)
        }
        Step::Same(a, b) => {
            take(&[*a, *b]);
            let code = match is_float(*a) {
                true => Code::SameFloat,
                false => Code::EqualBits,
            };
            (code, Kind::Bool)
        }
        Step::Hash(before, value) => {
            take(&[*before, *value]);
            let code = match is_float(*value) {
                true => Code::HashFloats,
                false => Code::HashInt,
            };
            (code, Kind::Int)
        }
        Step::HashFloat(hash) => {
            take(&[*hash]);
            (Code::HashedFloat, Kind::Float)
        }
        Step::Half(value) => {
            take(&[*value]);
            (Code::Half, Kind::Float)
        }
        Step::Noise(place, seed) => match place[..] {
            [x, y] => {
                take(&[x, y, *seed]);
                (Code::Noise2, Kind::Float)
            }
            [x, y, z] => {
                take(&[x, y, z, *seed]);
                (Code::Noise3, Kind::Float)
            }
            _ => unreachable!("a place has two components or three"),
        },
        Step::Words(words, args) => {
            take(args);
            match words {
                Words::Carry => (Code::Carry, Kind::Int),
                Words::Borrow => (Code::Borrow, Kind::Int),
                Words::Below => (Code::Below, Kind::Bool),
                Words::Sign => (Code::Sign, Kind::Int),
                Words::OfSeconds(word) => {
                    let code = match (is_float(args[0]), word) {
                        (true, 0) => Code::LowOfFloat,
                        (true, _) => Code::HighOfFloat,
                        (false, 0) => Code::LowOfInt,
                        (false, _) => Code::HighOfInt,
                    };
                    (code, Kind::Int)
                }
                Words::Seconds => (Code::Seconds, Kind::Float),
                Words::Cycle => (Code::Cycle, Kind::Float),
                Words::Sound(source, side) => {
                    [from[4], from[5]] = [*source as u32, *side as u32];
                    (Code::Read, Kind::Float)
                }
            }
        }
        _ => return None,
    };
    Some((Small { code, from, to }, kind))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::column::{Column, Data};
    use crate::compute::operators::apply;

    /// The kind of a value and its bits: 0.0 is not -0.0.
    pub(in crate::compute) fn same(value: Scalar) -> (u8, u32) {
        (kind_of(value) as u8, bits_of(value))
    }

    /// What the walk gives for the operator over one lane of these values.
    pub(in crate::compute) fn as_a_column(op: Op, args: &[Scalar]) -> Scalar {
        let column = |value: &Scalar| {
            let data = match *value {
                Scalar::Int(n) => Data::Int(vec![n].into()),
                Scalar::Float(x) => Data::Float(vec![x].into()),
                Scalar::Bool(b) => Data::Bool(vec![b].into()),
            };
            Column::new(data, [true])
        };
        let columns: Vec<Column> = args.iter().map(column).collect();
        let columns: Vec<&Column> = columns.iter().collect();
        match apply(op, &columns, [true].into()).data {
            Data::Int(of) => Scalar::Int(of[0]),
            Data::Float(of) => Scalar::Float(of[0]),
            Data::Bool(of) => Scalar::Bool(of[0]),
            _ => unreachable!("a number or a Bool"),
        }
    }

    /// NUM-11, LIB-04 to LIB-24, MATH-09 to MATH-19: a small step gives the bits that the walk gives for a column, in one
    /// lane and in each of several.
    #[test]
    fn a_small_step_gives_what_a_column_gives() {
        let ints = [0, 1, -1, 2, -7, 12, i32::MAX, i32::MIN].map(Scalar::Int);
        let floats = [
            0.0,
            -0.0,
            0.25,
            0.5,
            -0.5,
            1.0,
            1.5,
            2.5,
            -3.75,
            9.5,
            1e-40,
            3e9,
            -1e20,
            f32::MAX,
        ];
        let floats = floats.map(Scalar::Float);
        let bools = [true, false].map(Scalar::Bool);
        for name in NAMES {
            let op = Op::of(name).unwrap_or_else(|| panic!("{name}"));
            let mut computed = 0;
            for values in [&ints[..], &floats, &bools] {
                for count in (1..=3).filter(|&count| op.takes(count)) {
                    // More than two go one after the other, but for `clamp`.
                    let Some((code, kind)) = code_of(op, count, kind_of(values[0])) else {
                        continue;
                    };
                    if count == 3 && !matches!(code, Code::Clamp | Code::ClampInt) {
                        continue;
                    }
                    let mut all = Vec::new();
                    for number in 0..values.len().pow(count as u32) {
                        let arg = |k: u32| values[number / values.len().pow(k) % values.len()];
                        all.push((0..count as u32).map(arg).collect::<Vec<_>>());
                    }
                    let (from, to) = ([0, 1, 2, 0, 0, 0], 3);
                    let small = Small { code, from, to };
                    for some in all.chunks(LANES) {
                        let mut rows = [[0; LANES]; 4];
                        for (lane, args) in some.iter().enumerate() {
                            let mut row = [[0]; 4];
                            for (place, &arg) in args.iter().enumerate() {
                                (row[place][0], rows[place][lane]) = (bits_of(arg), bits_of(arg));
                            }
                            compute(&small, &mut row);
                            let one = scalar(row[3][0], kind);
                            let column = as_a_column(op, args);
                            assert_eq!(same(one), same(column), "{name} {args:?}");
                            computed += 1;
                            rows[3][lane] = !row[3][0];
                        }
                        let ones = rows[3];
                        compute(&small, &mut rows);
                        for lane in 0..some.len() {
                            assert_eq!(rows[3][lane], !ones[lane], "{name} {:?}", some[lane]);
                        }
                    }
                }
            }
            assert!(computed > 0, "{name}");
        }
    }

    fn computed<const M: usize>(code: Code, args: [u32; M]) -> u32 {
        let (mut from, mut row) = ([0; MOST_TAKEN], [[0]; MOST_TAKEN + 1]);
        for (k, arg) in args.into_iter().enumerate() {
            (from[k], row[k]) = (k as u32, [arg]);
        }
        let to = MOST_TAKEN as u32;
        compute(&Small { code, from, to }, &mut row);
        row[MOST_TAKEN][0]
    }

    /// TIME-02, TIME-07: what steps over the words of times give is what whole numbers give.
    #[test]
    fn words_give_what_whole_numbers_give() {
        let words = [
            0,
            1,
            2,
            0x7fff_ffff,
            0x8000_0000,
            0x8000_0001,
            u32::MAX - 1,
            u32::MAX,
        ];
        for a in words {
            assert_eq!(
                computed(Code::Sign, [a]),
                (i64::from(a.cast_signed()) >> 32) as u32
            );
            for b in words {
                for c in [0, 1] {
                    let [x, y, z] = [a, b, c].map(i64::from);
                    assert_eq!(computed(Code::Carry, [a, b, c]), ((x + y + z) >> 32) as u32);
                    let is_less = |x: i64, y: i64| u32::from(x < y + z);
                    assert_eq!(computed(Code::Borrow, [a, b, c]), is_less(x, y));
                    let [x, y] = [a, b].map(|of| of.cast_signed().into());
                    assert_eq!(computed(Code::Below, [a, b, c]), is_less(x, y));
                }
                for (c, d) in words.into_iter().zip(words.into_iter().rev()) {
                    let time = i128::from(d.cast_signed()) << 96
                        | i128::from(c) << 64
                        | i128::from(b) << 32
                        | i128::from(a);
                    let seconds = f32::from_bits(computed(Code::Seconds, [a, b, c, d]));
                    assert_eq!(seconds, time::in_seconds(time));
                    let period = i64::from(d.cast_signed()) << 32 | i64::from(a);
                    let share = f32::from_bits(computed(Code::Cycle, [a, b, c, d, a, d]));
                    assert_eq!(share, time::share(time, period));
                }
            }
        }
        for seconds in [0, 1, -1, 7, i32::MAX, i32::MIN] {
            let words = [Code::LowOfInt, Code::HighOfInt];
            let [low, high] = words.map(|code| computed(code, [seconds.cast_unsigned()]));
            let there = i64::from(high.cast_signed()) << 32 | i64::from(low);
            assert_eq!(there, time::of_int(seconds));
        }
        for seconds in [0.0, -0.25, 1e-13, 3e9, -1e20, f32::INFINITY, f32::NAN] {
            let words = [Code::LowOfFloat, Code::HighOfFloat];
            let [low, high] = words.map(|code| computed(code, [seconds.to_bits()]));
            let there = i64::from(high.cast_signed()) << 32 | i64::from(low);
            assert_eq!(there, time::of_float(seconds));
        }
    }

    const LANES: usize = 5;

    const NAMES: [&str; 40] = [
        "+",
        "-",
        "*",
        "/",
        "mod",
        "<",
        "=",
        "not",
        "and",
        "or",
        ">",
        "<=",
        ">=",
        "min",
        "max",
        "clamp",
        "abs",
        "sqrt",
        "floor",
        "ceil",
        "round",
        "fract",
        "floor-int",
        "ceil-int",
        "round-int",
        "int",
        "float",
        "ease-in",
        "ease-out",
        "ease-in-out",
        "sin",
        "cos",
        "tan",
        "asin",
        "acos",
        "atan",
        "exp",
        "log",
        "atan2",
        "pow",
    ];
}
