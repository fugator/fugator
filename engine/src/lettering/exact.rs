//! Places in a text that is set, rounded once from what is exact (LETTER-63).

use std::cmp::Ordering;

use crate::draw::sign;

/// How many numbers of binary64 hold a place and what it is held against, each exactly.
const TERMS: usize = 10;

/// What the places of a text are made of: parts of its size, and of the way from one line to the next as `:line` says it
/// (LETTER-19, LETTER-20).
#[derive(Clone, Copy, Debug)]
pub(super) struct Exact {
    size: f64,
    /// `:size` times `:line`: binary64 holds the product of two `Float`.
    step: f64,
    /// How many of these parts each of both has.
    parts: f64,
}

impl Exact {
    /// The size is greater than 0, and there are fewer than 2³² parts.
    pub(super) fn new(size: f32, line: f32, parts: i64) -> Exact {
        Exact {
            size: f64::from(size),
            step: f64::from(size) * f64::from(line),
            parts: parts as f64,
        }
    }

    /// So many parts of the size and so many of the way between the lines, rounded to the nearest `Float`.
    pub(super) fn at(&self, of_the_size: i64, of_the_step: i64) -> f32 {
        let of_the_size = (self.size, of_the_size);
        let of_the_step = (self.step, of_the_step);
        let [a, b] = [of_the_size, of_the_step].map(|(of, count)| of * count as f64);
        // Four roundings lie before the last one, each by at most 2⁻⁵³ of what it rounds.
        let doubt = (a.abs() + b.abs()) * f64::EPSILON * 4.0;
        let [low, high] = [a + b - doubt, a + b + doubt].map(|of| (of / self.parts) as f32);
        match low.to_bits() == high.to_bits() {
            true => low,
            false => self.nearest([of_the_size, of_the_step]),
        }
    }

    /// The same where it lies so near to the middle of two `Float` that only the exact sum tells.
    fn nearest(&self, of: [(f64, i64); 2]) -> f32 {
        let mut terms = [0.0; TERMS];
        for (terms, (of, count)) in terms.as_chunks_mut::<4>().0.iter_mut().zip(of) {
            // Binary64 holds each half.
            let low = count & i64::from(u32::MAX);
            let halves = [count - low, low].map(|half| product(of, half as f64));
            terms.copy_from_slice(halves.as_flattened());
        }
        let mut sum = [0.0; TERMS];
        if sign(&terms, &mut sum) == Ordering::Equal {
            return 0.0;
        }
        let mut near = (sum.iter().sum::<f64>() / self.parts) as f32;
        // On which side of the middle between two neighbours it lies.
        let mut beside = |a: f32, b: f32| {
            let middle = (wide(a) + wide(b)) / 2.0;
            terms[TERMS - 2..].copy_from_slice(&product(-middle, self.parts));
            sign(&terms, &mut [0.0; TERMS])
        };
        let is_beyond = |side: Ordering, beyond: Ordering, near: f32| {
            side == beyond || side == Ordering::Equal && near.to_bits() & 1 == 1
        };
        while near != f32::INFINITY
            && is_beyond(beside(near, near.next_up()), Ordering::Greater, near)
        {
            near = near.next_up();
        }
        while near != f32::NEG_INFINITY
            && is_beyond(beside(near.next_down(), near), Ordering::Less, near)
        {
            near = near.next_down();
        }
        near
    }
}

/// A product, as what is rounded and what that lost.
fn product(a: f64, b: f64) -> [f64; 2] {
    let rounded = a * b;
    [rounded, a.mul_add(b, -rounded)]
}

/// A `Float` in binary64; an infinite one is the number that would come behind the greatest.
fn wide(of: f32) -> f64 {
    match of.is_infinite() {
        true => 2.0f64.powi(128).copysign(of.into()),
        false => of.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::Exact;

    /// How far a `Float` lies from a / b, times 2ᵏ · b, where that is a whole number.
    fn away(of: f32, [a, b]: [i128; 2], k: i32) -> i128 {
        let whole = f64::from(of) * 2f64.powi(k);
        assert_eq!(whole.fract(), 0.0);
        ((whole as i128) * b - (a << k)).abs()
    }

    #[test]
    fn a_place_is_the_nearest_float_and_of_two_the_even_one() {
        // 2²⁵ + 1 and such lie in the middle of two, and a part more or less makes the difference.
        let sizes = [1.0f32, 3.0, 5.0, 8_388_609.0, 16_777_215.0];
        let counts = [1i64, 5, 7, 33_554_433, 33_554_435, 100_663_297, -33_554_437];
        let mut is_exact = false;
        for size in sizes {
            for line in [1.0f32, 3.0] {
                for parts in [1i64, 3, 4_096, 10_240, 536_870_909] {
                    let exact = Exact::new(size, line, parts);
                    for a in counts {
                        for b in [0, 1, -1, 12_345_677] {
                            let place = exact.at(a * parts, b);
                            let step = i128::from(b) * size as i128 * line as i128;
                            let sum = i128::from(a * parts) * size as i128 + step;
                            if sum == 0 {
                                assert_eq!(place, 0.0);
                                continue;
                            }
                            let of = [sum, parts.into()];
                            let k = 40;
                            let here = away(place, of, k);
                            let beside = [place.next_down(), place.next_up()];
                            let beside = beside.map(|other| away(other, of, k));
                            assert!(beside.iter().all(|&other| here <= other));
                            let is_middle = beside.contains(&here);
                            assert!(!is_middle || place.to_bits() & 1 == 0);
                            is_exact |= is_middle;
                        }
                    }
                }
            }
        }
        assert!(is_exact);
    }

    #[test]
    fn only_an_exact_zero_has_no_sign() {
        let least = f32::from_bits(1);
        let exact = Exact::new(least, 1.0, 10);
        assert_eq!(exact.at(-1, 0).to_bits(), (-0.0f32).to_bits());
        assert_eq!(exact.at(-1, 1).to_bits(), 0.0f32.to_bits());
        // Half of the least one lies in the middle, and the even one of both is zero.
        assert_eq!(exact.at(-5, 0).to_bits(), (-0.0f32).to_bits());
        assert_eq!(exact.at(-6, 0), -least);
        assert_eq!(Exact::new(f32::MAX, 1.0, 1).at(1, 1), f32::INFINITY);
    }
}
