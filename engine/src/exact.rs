//! `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `log` and `pow` on the CPU: their exact result,
//! rounded to the nearest `Float`, at a tie to the one with an even last digit (NUM-20). So they give the same
//! bits on every computer, which those of Rust's standard library do not promise.
//!
//! Each is computed twice at most. First with basic steps of binary64, whose error is known to be less than
//! [`DOUBT`]: where all that this leaves possible rounds to one `Float`, that is it. For about one number in a
//! million it does not, and there [`whole`] computes in whole numbers on which side of the middle between two
//! `Float` the result lies.

mod whole;

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, LN_2, PI};

/// By how much of itself a result of binary64 can miss the exact one here: less than this.
const DOUBT: f64 = 1.0 / (1u64 << 48) as f64;

/// The same for `pow`, whose exponent of e is up to a hundred times as large as what `exp` rounds.
const DOUBT_OF_POW: f64 = 32.0 * DOUBT;

/// Which number is rounded: a function at a place where it has a real value that is no `Float`.
#[derive(Clone, Copy, Debug)]
enum Of {
    /// Of a number from 0 on.
    Sin(f32),
    Cos(f32),
    Tan(f32),
    /// Of one from 0 to 1.
    Asin(f32),
    /// Of one from -1 to 1.
    Acos(f32),
    /// The angle of the point (x, y), y above 0.
    Angle {
        y: f32,
        x: f32,
    },
    Exp(f32),
    /// Of a number above 0.
    Log(f32),
    /// The first one above 0, to the second one.
    Pow(f32, f32),
}

/// The `Float` nearest to the number `of`, which `found` misses by less than `doubt` of itself.
#[inline(always)]
fn rounded(of: Of, found: f64, doubt: f64) -> f32 {
    if found.is_nan() {
        return f32::NAN;
    }
    let far = found.abs() * doubt;
    let (low, high) = ((found - far) as f32, (found + far) as f32);
    match low == high {
        true => high,
        false => whole::nearer(of, low, high),
    }
}

/// Of a function whose value turns its sign with its argument (NUM-21).
#[inline(always)]
fn odd(x: f32, size: impl Fn(f32) -> f32) -> f32 {
    size(x.abs()) * sign(x)
}

/// 1.0 or -1.0, the latter also for -0.0.
fn sign(x: f32) -> f32 {
    1.0f32.copysign(x)
}

#[inline(always)]
pub(crate) fn sin(x: f32) -> f32 {
    let (sine, _) = circle(x.abs());
    rounded(Of::Sin(x.abs()), sine, DOUBT) * sign(x)
}

#[inline(always)]
pub(crate) fn cos(x: f32) -> f32 {
    let (_, cosine) = circle(x.abs());
    rounded(Of::Cos(x.abs()), cosine, DOUBT)
}

#[inline(always)]
pub(crate) fn tan(x: f32) -> f32 {
    let (sine, cosine) = circle(x.abs());
    rounded(Of::Tan(x.abs()), sine / cosine, DOUBT) * sign(x)
}

/// NaN outside -1 to 1, as `acos` (MATH-15).
#[inline(always)]
pub(crate) fn asin(x: f32) -> f32 {
    odd(x, |size| {
        let y = f64::from(size);
        rounded(Of::Asin(size), angle(y, across(y)), DOUBT)
    })
}

#[inline(always)]
pub(crate) fn acos(x: f32) -> f32 {
    let along = f64::from(x);
    rounded(Of::Acos(x), angle(across(along), along), DOUBT)
}

#[inline(always)]
pub(crate) fn atan(x: f32) -> f32 {
    atan2(x, 1.0)
}

/// On the negative x axis it is `pi` for either zero (MATH-16), and 0.0 at the origin (MATH-22).
#[inline(always)]
pub(crate) fn atan2(y: f32, x: f32) -> f32 {
    if y == 0.0 && x <= 0.0 {
        return if x == 0.0 { 0.0 } else { PI as f32 };
    }
    odd(y, |y| {
        let found = angle(f64::from(y), f64::from(x));
        rounded(Of::Angle { y, x }, found, DOUBT)
    })
}

#[inline(always)]
pub(crate) fn exp(x: f32) -> f32 {
    // Further out it is far beyond the largest `Float` or far below the smallest.
    let near = f64::from(x).clamp(-200.0, 200.0);
    rounded(Of::Exp(x), power_of_e(near), DOUBT)
}

/// -oo at 0 (MATH-19) and NaN below (MATH-15).
#[inline(always)]
pub(crate) fn log(x: f32) -> f32 {
    match x > 0.0 {
        true => rounded(Of::Log(x), logarithm(f64::from(x)), DOUBT),
        false if x == 0.0 => f32::NEG_INFINITY,
        false => f32::NAN,
    }
}

/// 1.0 with the exponent 0 (MATH-17), oo for 0 with one below (MATH-18), and NaN for a negative number with one
/// that is not whole (MATH-15).
#[inline(always)]
pub(crate) fn pow(x: f32, y: f32) -> f32 {
    if y == 0.0 {
        return 1.0;
    }
    if x == 0.0 && y < 0.0 {
        return f32::INFINITY;
    }
    if x < 0.0 && y != y.floor() {
        return f32::NAN;
    }
    // An odd number of factors keeps the sign.
    let sign = if y % 2.0 == 0.0 || y != y.floor() {
        1.0
    } else {
        sign(x)
    };
    let x = x.abs();
    if x == 0.0 {
        return 0.0 * sign;
    }
    let exponent = f64::from(y) * logarithm(f64::from(x));
    let found = power_of_e(exponent.clamp(-200.0, 200.0));
    rounded(Of::Pow(x, y), found, DOUBT_OF_POW) * sign
}

/// The sine and the cosine of a number from 0 on.
#[inline(always)]
fn circle(x: f32) -> (f64, f64) {
    let (turns, rest) = match f64::from(x) {
        x if x <= FRAC_PI_4 => (0, x),
        x if x.is_finite() => {
            let (turns, rest) = whole::quarter_turns(x);
            (
                turns,
                whole::near(rest) * (FRAC_PI_2 / whole::QUARTER as f64),
            )
        }
        _ => (0, f64::NAN),
    };
    let square = rest * rest;
    let both = [rest * series(square, &SINE), series(square, &COSINE)];
    // Every quarter turn takes them by one further: sine, cosine, -sine, -cosine. No jump, which the computer
    // could not foresee.
    let further = |by: u32| {
        let at = turns + by;
        both[at as usize % 2] * [1.0, -1.0][at as usize / 2 % 2]
    };
    (further(0), further(1))
}

/// The other coordinate, from 0 on, of a point of the circle of radius 1; NaN where there is none.
#[inline(always)]
fn across(x: f64) -> f64 {
    ((1.0 - x) * (1.0 + x)).sqrt()
}

/// The angle of the point (x, y), y not below 0, and not both of them 0: up to an eighth of a turn that of a point
/// on one of nine rays and the angle from there.
#[inline(always)]
fn angle(y: f64, x: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    let (near, far) = (y.min(x.abs()), y.max(x.abs()));
    let ray = (near / far * 8.0 + 0.5) as usize;
    let slope = ray as f64 / 8.0;
    let rest = (near - slope * far) / (far + slope * near);
    let angle = RAYS[ray] + rest * series(rest * rest, &ARCTANGENT);
    let angle = if y > x.abs() {
        FRAC_PI_2 - angle
    } else {
        angle
    };
    if x < 0.0 { PI - angle } else { angle }
}

/// e to a number from -200 to 200.
#[inline(always)]
fn power_of_e(x: f64) -> f64 {
    // The nearest whole number: a `Float` this large has no digits behind the point.
    const LARGE: f64 = 1.5 * (1u64 << 52) as f64;
    let twos = (x * (1.0 / LN_2) + LARGE) - LARGE;
    // The first product is exact.
    let rest = x - twos * LN_2_HIGH - twos * LN_2_LOW;
    let two_to = f64::from_bits(((1023 + twos as i64) as u64) << 52);
    series(rest, &EXPONENTIAL) * two_to
}

/// The natural logarithm of a `Float` above 0.
#[inline(always)]
fn logarithm(x: f64) -> f64 {
    let bits = x.to_bits();
    let mut twos = (bits >> 52) as i64 - 1023;
    let mut size = f64::from_bits(bits & ((1 << 52) - 1) | 1023 << 52);
    if size > std::f64::consts::SQRT_2 {
        size /= 2.0;
        twos += 1;
    }
    let part = (size - 1.0) / (size + 1.0);
    let rest = 2.0 * part * series(part * part, &LOGARITHM);
    twos as f64 * LN_2 + rest
}

/// c0 + c1 x + c2 x^2 + ..., four terms at a time, so that the computer finds steps to do side by side.
#[inline(always)]
fn series<const N: usize>(x: f64, terms: &[f64; N]) -> f64 {
    let square = x * x;
    let fourth = square * square;
    let (fours, rest) = terms.as_chunks::<4>();
    let mut sum = 0.0;
    let mut power = 1.0;
    for &term in rest.iter() {
        sum += term * power;
        power *= x;
    }
    for &[a, b, c, d] in fours.iter().rev() {
        sum = sum * fourth + ((a + b * x) + (c + d * x) * square);
    }
    sum
}

/// ln 2 with thirty of its digits, and what is missing to it.
const LN_2_HIGH: f64 = f64::from_bits(0x3fe6_2e42_fee0_0000);
const LN_2_LOW: f64 = f64::from_bits(0x3dea_39ef_3579_3c76);

/// 1/k!
const EXPONENTIAL: [f64; 13] = {
    let mut terms = [1.0; 13];
    let mut k = 1;
    while k < terms.len() {
        terms[k] = 1.0 / factorial(k);
        k += 1;
    }
    terms
};

/// (-1)^k / (2 k + 1)!
const SINE: [f64; 8] = {
    let mut terms = [1.0; 8];
    let mut k = 1;
    while k < terms.len() {
        terms[k] = alternating(k) / factorial(2 * k + 1);
        k += 1;
    }
    terms
};

/// (-1)^k / (2 k)!
const COSINE: [f64; 9] = {
    let mut terms = [1.0; 9];
    let mut k = 1;
    while k < terms.len() {
        terms[k] = alternating(k) / factorial(2 * k);
        k += 1;
    }
    terms
};

/// (-1)^k / (2 k + 1)
const ARCTANGENT: [f64; 7] = {
    let mut terms = [1.0; 7];
    let mut k = 1;
    while k < terms.len() {
        terms[k] = alternating(k) / (2 * k + 1) as f64;
        k += 1;
    }
    terms
};

/// 1 / (2 k + 1)
const LOGARITHM: [f64; 11] = {
    let mut terms = [1.0; 11];
    let mut k = 1;
    while k < terms.len() {
        terms[k] = 1.0 / (2 * k + 1) as f64;
        k += 1;
    }
    terms
};

const fn alternating(k: usize) -> f64 {
    if k.is_multiple_of(2) { 1.0 } else { -1.0 }
}

const fn factorial(k: usize) -> f64 {
    let mut product = 1.0;
    let mut n = 2;
    while n <= k {
        product *= n as f64;
        n += 1;
    }
    product
}

/// The angles whose tangent is 0, 1/8, 2/8 and so on up to 1.
const RAYS: [f64; 9] = [
    0.0,
    0.12435499454676144,
    0.24497866312686414,
    0.35877067027057225,
    0.4636476090008061,
    0.5585993153435624,
    0.6435011087932844,
    0.7188299996216245,
    FRAC_PI_4,
];
