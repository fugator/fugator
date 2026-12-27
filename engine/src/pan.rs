//! Where `pan` puts a sound between two loudspeakers (`97-stereo`): with which factors each channel plays on the
//! left and on the right.
//!
//! The factors are the exact cosine and sine of an angle from 0 to a quarter turn, rounded once (STEREO-50). They are
//! computed with whole numbers, as `k` of a camera is ([`crate::draw::angle`]): what is lost on the way is less than a
//! part in 2^110 of what comes out.

use std::array::from_fn;

use crate::draw::angle::{DIGITS, ONE, PI, nearest, parts, product, series};

/// With which factors one channel plays on the left and on the right.
pub(crate) type Sides = [f32; 2];

/// The place as `pan` counts it (STEREO-53); of NaN the lower end (LIB-62).
pub(crate) fn on_the_line(p: f32) -> f32 {
    match p.is_nan() {
        true => -1.0,
        false => p.clamp(-1.0, 1.0),
    }
}

/// How a `pan` at `p` plays a sound with one channel (STEREO-48).
pub(crate) fn of_one(p: f32) -> Sides {
    let p = on_the_line(p);
    let size = whole(p.abs());
    let (near, far) = ((ONE - size) / 2, (ONE + size) / 2);
    match p < 0.0 {
        true => [sine(far, 0), sine(near, 0)],
        false => [sine(near, 0), sine(far, 0)],
    }
}

/// How it plays the left and the right of two channels (STEREO-49): the one that it leads away from goes over to the
/// other side.
pub(crate) fn of_two(p: f32) -> [Sides; 2] {
    let p = on_the_line(p);
    let (digits, exponent) = parts(p.abs());
    // The digits stand at the top, so that none is lost however small the place is.
    let up = digits.leading_zeros() - (u128::BITS - DIGITS - 1);
    let goes = match digits {
        0 => 0.0,
        _ => sine(digits << up, (up as i32 - DIGITS as i32 - exponent) as u32),
    };
    let stays = sine(ONE - whole(p.abs()), 0);
    match p < 0.0 {
        true => [[1.0, 0.0], [goes, stays]],
        false => [[stays, goes], [0.0, 1.0]],
    }
}

/// How a voice of a file with one channel or two plays after each of these `pan`, the inner one first (STEREO-51).
/// Without any, a single channel plays on both sides as it is, and each of two on its own (STEREO-62). A single one
/// counts as two that are the same, the one for the left and the other for the right.
pub(crate) fn through(is_mono: bool, places: &[f32]) -> [Sides; 2] {
    let Some((&first, others)) = places.split_first() else {
        return [[1.0, 0.0], [0.0, 1.0]];
    };
    let pans = |sides: Sides| {
        let pan = |sides, &p: &f32| side_by_side(sides, of_two(p));
        others.iter().fold(sides, pan)
    };
    match is_mono {
        true => {
            let [left, right] = pans(of_one(first));
            [[left, 0.0], [0.0, right]]
        }
        false => of_two(first).map(pans),
    }
}

/// What the two loudspeakers play for a sample of two channels, each product and each sum rounded (STEREO-60).
pub(crate) fn side_by_side(channels: [f32; 2], by: [Sides; 2]) -> [f32; 2] {
    from_fn(|side| channels[0] * by[0][side] + channels[1] * by[1][side])
}

/// A number from 0 to 1 in parts of [`ONE`], rounded down.
fn whole(x: f32) -> u128 {
    let (digits, exponent) = parts(x);
    match exponent + DIGITS as i32 {
        up @ 0.. => digits << up,
        down => digits.checked_shr(down.unsigned_abs()).unwrap_or(0),
    }
}

/// The sine of a share of a quarter turn: of `share`/2^`down`, in parts of [`ONE`].
fn sine(share: u128, down: u32) -> f32 {
    if share == 0 {
        return 0.0;
    }
    let angle = product(share.checked_shr(down).unwrap_or(0), PI / 2);
    let factor = product(PI / 2, series(product(angle, angle), 1));
    nearest(product(share, factor), -((DIGITS + down) as i32))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Places from the smallest `Float` on, on both sides of the middle and beyond the ends.
    fn places() -> Vec<f32> {
        let powers = (0..=151).map(|k| 2f64.powi(k - 149) as f32);
        let between = (1..256).map(|k| k as f32 / 256.0);
        let all = powers
            .chain(between)
            .chain([1f32.next_down(), f32::INFINITY]);
        all.flat_map(|p| [p, -p]).collect()
    }

    const PLAIN: [Sides; 2] = [[1.0, 0.0], [0.0, 1.0]];

    /// STEREO-48, STEREO-50: from the left to the right one side gets quieter and the other louder, as loud together
    /// everywhere, and the two halves mirror each other.
    #[test]
    fn a_channel_goes_from_one_side_to_the_other() {
        let mut all = places();
        all.sort_by(f32::total_cmp);
        let mut before = [1.0, 0.0];
        for p in all {
            let [left, right] = of_one(p);
            assert!(left <= before[0] && right >= before[1], "{p}");
            assert_eq!(of_one(-p), [right, left], "{p}");
            let together = f64::from(left).powi(2) + f64::from(right).powi(2);
            assert!(
                (together - 1.0).abs() < 2.0 * f64::from(f32::EPSILON),
                "{p}"
            );
            before = [left, right];
        }
        assert_eq!(before, [0.0, 1.0]);
        let [left, right] = of_one(0.0);
        assert_eq!(left, right);
    }

    /// STEREO-49, STEREO-50: with two channels the side that `pan` goes to stays as it is, and the other goes there as a
    /// single one would, from twice as far away.
    #[test]
    fn of_two_channels_one_goes_over_to_the_other() {
        for p in places() {
            let [left, right] = of_two(p);
            let goes = if p < 0.0 { right } else { left };
            let [stays, there] = if p < 0.0 {
                [left, right]
            } else {
                [right, left]
            };
            assert_eq!(stays, if p < 0.0 { PLAIN[0] } else { PLAIN[1] }, "{p}");
            assert_eq!(goes, there);
            let mirrored = |sides: Sides| [sides[1], sides[0]];
            assert_eq!(of_two(-p), [mirrored(right), mirrored(left)], "{p}");
            // Nearer to the middle a `Float` cannot say the place that is twice as far away.
            if p.abs() >= 0.25 {
                assert_eq!(of_two(p.abs())[0], of_one(2.0 * p.abs() - 1.0), "{p}");
            }
        }
        for middle in [0.0, -0.0] {
            assert_eq!(of_two(middle), PLAIN);
        }
    }

    /// STEREO-53, LIB-62.
    #[test]
    fn beyond_the_ends_is_at_the_end() {
        for (beyond, end) in [
            (1.5, 1.0),
            (-7.0, -1.0),
            (f32::INFINITY, 1.0),
            (f32::NAN, -1.0),
        ] {
            assert_eq!(on_the_line(beyond), end);
            assert_eq!(of_one(beyond), of_one(end));
            assert_eq!(of_two(beyond), of_two(end));
        }
    }

    /// STEREO-51, STEREO-62: after the first `pan` one in the middle changes nothing, and none at all lets the file sound
    /// as it is.
    #[test]
    fn one_after_the_other() {
        assert_eq!(
            [true, false].map(|is_mono| through(is_mono, &[])),
            [PLAIN; 2]
        );
        for p in places() {
            for is_mono in [true, false] {
                let once = through(is_mono, &[p]);
                assert_eq!(through(is_mono, &[p, 0.0]), once, "{p}");
                // All on one side stays there.
                let [left, right] = through(is_mono, &[p, -1.0]);
                assert_eq!([left[1], right[1]], [0.0; 2], "{p}");
            }
            let [left, right] = through(true, &[p]);
            assert_eq!([left[0], right[1]], of_one(p));
        }
    }
}
