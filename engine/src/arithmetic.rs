//! The numbers one by one: which of two `Float` is the smaller one, and `Int` in 32 bits (NUM-01). A result
//! outside the range is the number in it that differs by a multiple of 2³² (NUM-03, LIB-09); a division rounds
//! toward zero (NUM-13), the remainder is zero or has the sign of the divided number (NUM-14), and both are 0 for
//! a divisor 0 (NUM-15).
//!
//! The warnings at run time (NUM-04, NUM-16) are not findings of the checker and are not given yet.

pub(crate) fn add(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

pub(crate) fn subtract(a: i32, b: i32) -> i32 {
    a.wrapping_sub(b)
}

pub(crate) fn multiply(a: i32, b: i32) -> i32 {
    a.wrapping_mul(b)
}

pub(crate) fn negate(a: i32) -> i32 {
    a.wrapping_neg()
}

pub(crate) fn quotient(a: i32, b: i32) -> i32 {
    if b == 0 { 0 } else { a.wrapping_div(b) }
}

pub(crate) fn remainder(a: i32, b: i32) -> i32 {
    if b == 0 { 0 } else { a.wrapping_rem(b) }
}

/// The number without its sign (LIB-19); that of −2147483648 is itself (LIB-09).
pub(crate) fn magnitude(a: i32) -> i32 {
    a.wrapping_abs()
}

/// The whole number in a `Float` toward zero (LIB-24): outside the range the nearer bound (LIB-25),
/// 0 for NaN (LIB-26).
pub(crate) fn whole(x: f32) -> i32 {
    x as i32
}

/// LIB-14: the first one where the second is not less; NaN only where both are.
pub(crate) fn smaller(a: f32, b: f32) -> f32 {
    if b < a || a.is_nan() { b } else { a }
}

/// LIB-15: the first one where it is not less; NaN only where both are.
pub(crate) fn larger(a: f32, b: f32) -> f32 {
    if a < b || a.is_nan() { b } else { a }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ends of the range and their neighbours, and numbers around zero.
    const NUMBERS: &[i32] = &[
        i32::MIN,
        i32::MIN + 1,
        -46341,
        -7,
        -2,
        -1,
        0,
        1,
        2,
        7,
        65536,
        i32::MAX - 1,
        i32::MAX,
    ];

    fn pairs() -> impl Iterator<Item = (i32, i32)> {
        NUMBERS
            .iter()
            .flat_map(|&a| NUMBERS.iter().map(move |&b| (a, b)))
    }

    /// NUM-01, NUM-03, LIB-09: a result differs from the exact one by a multiple of 2³².
    #[test]
    fn a_result_runs_around_the_range() {
        let around = |exact: i64, given: i32| (exact - i64::from(given)).rem_euclid(1 << 32) == 0;
        for (a, b) in pairs() {
            let (x, y) = (i64::from(a), i64::from(b));
            assert!(around(x + y, add(a, b)));
            assert!(around(x - y, subtract(a, b)));
            assert!(around(x.wrapping_mul(y), multiply(a, b)));
            assert!(around(-x, negate(a)));
        }
    }

    /// LIB-09, LIB-19: the magnitude is the number or its negation, and not negative except at the
    /// end of the range that has no negation.
    #[test]
    fn a_magnitude_is_the_number_or_its_negation() {
        for &a in NUMBERS {
            let given = magnitude(a);
            assert_eq!(given, if a < 0 { negate(a) } else { a });
            assert!(given >= 0 || a == i32::MIN);
        }
    }

    /// LIB-24, LIB-25, LIB-26: the bounds hold what lies beyond them, and what lies between them
    /// differs from its whole number by less than one, toward zero.
    #[test]
    fn a_whole_number_stays_in_the_range() {
        assert_eq!(whole(f32::NAN), 0);
        for x in [2147483648.0, 3.0e10, f32::MAX, f32::INFINITY] {
            assert_eq!((whole(x), whole(-x)), (i32::MAX, i32::MIN));
        }
        for x in [0.0, 0.5, 1.0, 2.5, 7.9999995, 8388607.5, 2147483520.0] {
            let given = whole(x) as f32;
            assert!(given <= x && x - given < 1.0);
            assert_eq!(whole(-x), -whole(x));
        }
    }

    /// NUM-03, NUM-13, NUM-14, NUM-15: the quotient is the exact one rounded toward zero, the
    /// remainder is what is left of it, and both are 0 for a divisor 0.
    #[test]
    fn a_division_rounds_toward_zero() {
        for (a, b) in pairs() {
            if b == 0 {
                assert_eq!((quotient(a, b), remainder(a, b)), (0, 0));
                continue;
            }
            let (x, y, rest) = (i64::from(a), i64::from(b), i64::from(remainder(a, b)));
            assert!(rest.abs() < y.abs() && (rest == 0 || (rest < 0) == (x < 0)));
            assert_eq!((x - rest) % y, 0);
            assert_eq!(quotient(a, b), ((x - rest) / y) as i32);
        }
    }
}
