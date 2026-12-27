//! `k`, twice the tangent of half the angle of a camera (CAM-06), as the `Float` nearest to the exact
//! number (CAM-11).
//!
//! With h, half of `fov` in radians, k is `fov` times (π/180)·(sin h / h)/cos h. Only this second
//! factor is rounded on the way: it is computed with whole numbers, in parts of 2⁻¹²⁰, and `fov` has
//! 24 digits, by which it is multiplied exactly. The cosine is above 2⁻²³ up to the last `Float` before
//! 180, so the factor misses by less than 2⁻⁸⁸ of itself.

/// The digits after the point.
pub(crate) const DIGITS: u32 = 120;

/// The number 1.
pub(crate) const ONE: u128 = 1 << DIGITS;

/// π, rounded down.
pub(crate) const PI: u128 = 0x0324_3f6a_8885_a308_d313_198a_2e03_7073;

/// The digits of a `Float`, and the exponent of the last digit of the smallest one.
const PRECISION: u32 = 24;
const LEAST: i32 = -149;

/// 2·tan(`fov`/2) for an angle in degrees above 0 and below 180; NaN for NaN (NUM-22).
pub(crate) fn double_tangent(fov: f32) -> f32 {
    if fov.is_nan() {
        return fov;
    }
    let (digits, exponent) = parts(fov);
    // What is lost of an angle under 2⁻⁹⁶ is far below a part of the factor.
    let whole = match exponent + DIGITS as i32 {
        up @ 0.. => digits << up,
        down => digits.checked_shr(down.unsigned_abs()).unwrap_or(0),
    };
    let half = product(whole, PI / 360);
    let square = product(half, half);
    let sine = series(square, 1);
    let cosine = series(square, 0);
    // The cosine from a half up to 1, so that the quotient keeps its digits.
    let up = cosine.leading_zeros() - (u128::BITS - DIGITS - 1);
    let factor = quotient(product(PI / 180, sine), cosine << up);
    let spare = PRECISION - (u128::BITS - DIGITS) - 4;
    nearest(
        (factor >> spare) * digits,
        exponent + (up + spare) as i32 - DIGITS as i32,
    )
}

/// A positive `Float` as its digits, a whole number below 2²⁴, and the exponent of the last one.
pub(crate) fn parts(x: f32) -> (u128, i32) {
    let bits = x.to_bits();
    let (above, below) = ((bits >> 23) as i32, u128::from(bits & 0x7f_ffff));
    if above == 0 {
        (below, LEAST)
    } else {
        (below | 1 << 23, above + LEAST - 1)
    }
}

/// The sum of (−1)ⁿ·xⁿ/(2n + `first`)!: the cosine of a number with the square x for `first` 0, its
/// sine divided by it for 1.
pub(crate) fn series(x: u128, first: u128) -> u128 {
    let (mut sums, mut term, mut n) = ([0, 0], ONE, 0);
    while term > 0 {
        sums[n as usize % 2] += term;
        n += 1;
        term = product(term, x) / ((2 * n + first) * (2 * n + first - 1));
    }
    sums[0] - sums[1]
}

/// a·b, rounded down, where it is below 2⁸.
pub(crate) fn product(a: u128, b: u128) -> u128 {
    const LOW: u128 = u64::MAX as u128;
    let (a1, a0, b1, b0) = (a >> 64, a & LOW, b >> 64, b & LOW);
    let (low, left, right) = (a0 * b0, a1 * b0, a0 * b1);
    let middle = (low >> 64) + (left & LOW) + (right & LOW);
    let high = a1 * b1 + (left >> 64) + (right >> 64) + (middle >> 64);
    let low = (middle << 64) | (low & LOW);
    (high << (u128::BITS - DIGITS)) | (low >> DIGITS)
}

/// a/b, rounded down, where it is below 1 and b at most 1.
fn quotient(a: u128, b: u128) -> u128 {
    let (mut found, mut rest) = (0, a);
    for _ in 0..DIGITS {
        rest <<= 1;
        found <<= 1;
        if rest >= b {
            rest -= b;
            found |= 1;
        }
    }
    found
}

/// The `Float` nearest to `digits`·2^`exponent`.
pub(crate) fn nearest(digits: u128, exponent: i32) -> f32 {
    let length = (u128::BITS - digits.leading_zeros()) as i32;
    let last = (exponent + length - PRECISION as i32).max(LEAST);
    // Under half of the smallest `Float` it is 0.
    let Some(below) = u32::try_from(last - exponent)
        .ok()
        .filter(|&n| 0 < n && n < u128::BITS)
    else {
        return 0.0;
    };
    let (kept, rest, middle) = (
        digits >> below,
        digits & ((1 << below) - 1),
        1 << (below - 1),
    );
    let up = rest > middle || rest == middle && kept % 2 == 1;
    let power = f64::from_bits(((1023 + last) as u64) << 52);
    ((kept as u32 + u32::from(up)) as f64 * power) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CAM-06: the factor grows with the angle, and against the function of the standard library it misses by no
    /// more than a last digit, which that function may miss too.
    #[test]
    fn the_factor_grows_with_the_angle() {
        // The powers of two below, and from there on every 64th part of a degree.
        let powers = (0..23)
            .map(|n| 1 << n)
            .chain((1..121).map(|n| n << 23))
            .map(f32::from_bits);
        let angles = (1..180 * 64)
            .map(|n| n as f32 / 64.0)
            .chain([180f32.next_down()]);
        let mut before = 0.0;
        for fov in powers.chain(angles) {
            let factor = double_tangent(fov);
            assert!(factor >= before, "{fov}");
            before = factor;
            let near = 2.0 * (f64::from(fov).to_radians() / 2.0).tan();
            if near > f64::from(f32::MIN_POSITIVE) && fov < 179.0 {
                let off = (f64::from(factor) - near).abs() / near;
                assert!(off <= f64::from(f32::EPSILON), "{fov}: {factor} {near}");
            }
        }
        assert_eq!(double_tangent(90.0), 2.0);
    }
}
