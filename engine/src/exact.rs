//! `exp` on the CPU: its exact result, rounded to the nearest `Float`, at a tie to the one with an even last digit
//! (NUM-20). So it gives the same bits on every computer, which that of Rust's standard library does not promise.
//!
//! It is computed twice at most. First with basic steps of binary64, whose error is known to be less than
//! [`DOUBT`]: where all that this leaves possible rounds to one `Float`, that is it. For about one number in a
//! million it does not, and there [`whole`] computes in whole numbers on which side of the middle between two
//! `Float` the result lies.

mod whole;

use std::f64::consts::LN_2;

/// By how much of itself a result of binary64 can miss the exact one here: less than this.
const DOUBT: f64 = 1.0 / (1u64 << 48) as f64;

/// The `Float` nearest to e to the x, which `found` misses by less than [`DOUBT`] of itself.
#[inline(always)]
fn rounded(x: f32, found: f64) -> f32 {
    let far = found.abs() * DOUBT;
    let (low, high) = ((found - far) as f32, (found + far) as f32);
    match low == high {
        true => high,
        false => whole::nearer(x, low, high),
    }
}

/// e to the x, which is no NaN.
#[inline(always)]
pub(crate) fn exp(x: f32) -> f32 {
    // Further out it is far beyond the largest `Float` or far below the smallest.
    let near = f64::from(x).clamp(-200.0, 200.0);
    rounded(x, power_of_e(near))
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

const fn factorial(k: usize) -> f64 {
    let mut product = 1.0;
    let mut n = 2;
    while n <= k {
        product *= n as f64;
        n += 1;
    }
    product
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers by chance whose power is a `Float`, the same ones in every run.
    fn by_chance(count: usize) -> impl Iterator<Item = f32> {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut word = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 16) as u32
        };
        let numbers = (0..count).map(move |k| match k % 2 {
            0 => (word() >> 8) as f32 / (1 << 24) as f32 * 180.0 - 95.0,
            _ => f32::from_bits(word()),
        });
        numbers.filter(|x| x.abs() < 80.0)
    }

    /// The one `Float` that everything near this number is rounded to; none where two are possible.
    fn clear(found: f64) -> Option<f32> {
        let far = found.abs() * DOUBT;
        let (low, high) = ((found - far) as f32, (found + far) as f32);
        (low == high).then_some(low)
    }

    /// NUM-20: where the number is clear in binary64, it is the one that it is rounded to there.
    #[test]
    fn a_clear_result_is_that_of_binary64() {
        let mut seen = 0;
        for x in by_chance(50_000) {
            if let Some(due) = clear(f64::from(x).exp()) {
                assert_eq!(exp(x).to_bits(), due.to_bits(), "at {x}");
                seen += 1;
            }
        }
        assert!(seen > 10_000, "{seen}");
    }

    /// NUM-20: in whole numbers it comes out the same, so that is right where the number is not clear, too.
    #[test]
    fn whole_numbers_find_the_same() {
        let mut seen = 0;
        for x in by_chance(3_000) {
            let found = f64::from(x).exp();
            let Some(due) = clear(found) else {
                continue;
            };
            // The two `Float` between which it lies.
            let (low, high) = match f64::from(due) {
                near if near < found => (due, due.next_up()),
                near if near > found => (due.next_down(), due),
                _ => continue,
            };
            let given = whole::nearer(x, low, high);
            assert_eq!(given.to_bits(), due.to_bits(), "at {x}");
            seen += 1;
        }
        assert!(seen > 500, "{seen}");
    }
}
