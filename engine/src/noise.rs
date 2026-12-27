//! The noise of `noise2` and `noise3` (MATH-30 to MATH-37): each corner of the cell around a place has a
//! direction, which its coordinates and the seed give, and between the corners the values are mixed.
//!
//! Each step is one of the rules, rounded to binary32. At a finite place none of them leaves the finite
//! numbers; at any other the sum is NaN, and the bounds of MATH-37 give the lower one for it (LIB-16).

use crate::arithmetic::{larger, smaller};
use crate::identity::Hash;

/// The value at this place, with this seed.
pub(crate) fn noise<const N: usize>(place: [f32; N], seed: i32) -> f32 {
    let low = place.map(f32::floor);
    let inside: [f32; N] = std::array::from_fn(|axis| place[axis] - low[axis]);
    // The bits of the number of a corner say in which directions it stands at the upper end, the lowest one
    // `x`. Two corners of which only the last directions differ share the hash up to there.
    let mut hashes = [Hash::default(); 8];
    hashes[0].word(seed as u32);
    // How far the place is from the lower and from the upper corner.
    let mut away = [[0.0; 2]; N];
    for axis in 0..N {
        let ends = [low[axis], low[axis] + 1.0];
        away[axis] = ends.map(|end| inside[axis] - (end - low[axis]));
        for corner in 0..1 << axis {
            hashes[corner | 1 << axis] = hashes[corner].and_float(ends[1]);
            hashes[corner] = hashes[corner].and_float(ends[0]);
        }
    }
    let mut values = [0.0; 8];
    for corner in 0..1 << N {
        let share = |axis: usize| {
            let away = away[axis][corner >> axis & 1];
            match hashes[corner].int() << axis < 0 {
                true => -away,
                false => away,
            }
        };
        values[corner] = (1..N).fold(share(0), |sum, axis| sum + share(axis));
    }
    for (axis, &inside) in inside.iter().enumerate() {
        let weight = weight(inside);
        for pair in 0..1 << (N - axis - 1) {
            let [a, b] = [values[2 * pair], values[2 * pair + 1]];
            values[pair] = (1.0 - weight) * a + weight * b;
        }
    }
    let value = match N {
        3 => values[0] / 1.5,
        _ => values[0],
    };
    smaller(larger(value, -1.0), 1.0)
}

/// How much the upper corner counts at this place between the two.
fn weight(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}
