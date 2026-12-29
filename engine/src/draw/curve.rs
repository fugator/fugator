//! The curves of strokes (`77-draw`): the pieces between two anchors with the two handles between them
//! (DRAW-08, DRAW-09), cut up into straight ones (DRAW-15), and what happens to these before the tube
//! stands: `:grow` ends the stroke (DRAW-60), `:offset` moves its points (DRAW-61, DRAW-62).

use super::vector::{self, V3};

/// How many straight pieces stand for each of a curve.
const STRAIGHT: usize = 16;

/// (1 − t)³, 3(1 − t)²t, 3(1 − t)t² and t³ (DRAW-09).
pub(crate) fn weights(t: f32) -> [f32; 4] {
    let m = 1.0 - t;
    let (mm, tt) = (m * m, t * t);
    [mm * m, 3.0 * mm * t, 3.0 * m * tt, tt * t]
}

/// The sum of values, each with its weight, in their order.
pub(crate) fn mixed<const N: usize>(weights: [f32; N], values: [f32; N]) -> f32 {
    vector::dot(weights, values)
}

/// How curves are cut up into straight pieces (DRAW-15): the weights of the four vertices of a piece at
/// each of its points.
#[derive(Clone, Debug)]
pub(crate) struct Cuts([[f32; 4]; STRAIGHT + 1]);

impl Cuts {
    pub(crate) fn new() -> Cuts {
        Cuts(std::array::from_fn(|j| weights(j as f32 / STRAIGHT as f32)))
    }

    /// The points of a curve with so many vertices, one after the other: for each the first of the four
    /// vertices of its piece, and their weights. A piece begins where the one before ends, and that point
    /// stands once; vertices after the last full piece belong to none (DRAW-11).
    pub(crate) fn points(&self, vertices: usize) -> impl Iterator<Item = (usize, [f32; 4])> + '_ {
        (0..pieces(vertices)).flat_map(|piece| {
            let weights = self.0[usize::from(piece > 0)..].iter();
            weights.map(move |&weights| (3 * piece, weights))
        })
    }

    /// How many points these are.
    pub(crate) fn count(vertices: usize) -> usize {
        match pieces(vertices) {
            0 => 0,
            pieces => pieces * STRAIGHT + 1,
        }
    }
}

/// How many full pieces a curve with so many vertices has.
pub(crate) fn pieces(vertices: usize) -> usize {
    if vertices < 4 { 0 } else { (vertices - 1) / 3 }
}

/// A point of a stroke: where it lies, its width and colour (DRAW-14) and its length from the start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Point {
    pub(crate) place: V3,
    pub(crate) width: f32,
    pub(crate) color: [f32; 4],
    pub(crate) length: f32,
}

impl Point {
    /// Whether another one has the same bits.
    pub(crate) fn is(&self, other: &Point) -> bool {
        let bits = |of: &Point| {
            let [x, y, z] = of.place;
            let [r, g, b, a] = of.color;
            [x, y, z, of.width, r, g, b, a, of.length].map(f32::to_bits)
        };
        bits(self) == bits(other)
    }

    /// The point at s on the straight piece from here to another.
    pub(super) fn toward(&self, other: &Point, s: f32) -> Point {
        let along = |a, b| vector::between([a], [b], s)[0];
        Point {
            place: vector::between(self.place, other.place, s),
            width: along(self.width, other.width),
            color: vector::between(self.color, other.color, s),
            length: along(self.length, other.length),
        }
    }
}

/// This length and that of the straight way between two places.
fn with_the_way(length: f32, from: V3, to: V3) -> f32 {
    length + vector::length(vector::minus(to, from))
}

/// Gives each point the length of the way to it from the first.
pub(crate) fn measured(points: &mut [Point]) {
    for n in 1..points.len() {
        let before = points[n - 1];
        points[n].length = with_the_way(before.length, before.place, points[n].place);
    }
}

/// The length of the way from the first of these places over all others to the last. It is no number where one of the
/// ways between them is none.
pub(crate) fn length(mut places: impl Iterator<Item = V3>) -> f32 {
    let Some(mut before) = places.next() else {
        return 0.0;
    };
    places.fold(0.0, |length, place| {
        let length = with_the_way(length, before, place);
        before = place;
        length
    })
}

/// From the start to this share of the length (DRAW-60). Where it ends between two points, an end point
/// comes there; where it ends at one, that is the end; a share of 0 leaves a piece of length 0.
pub(crate) fn grown(points: &[Point], share: f32) -> Vec<Point> {
    let (Some(&first), Some(last)) = (points.first(), points.last()) else {
        return Vec::new();
    };
    // NaN is 0 here (LIB-62).
    let share = if share.is_nan() { 0.0 } else { share };
    let ends = share.clamp(0.0, 1.0) * last.length;
    let mut out = vec![first];
    for pair in points.windows(2) {
        let [p, q] = pair else {
            unreachable!("each window holds two")
        };
        if q.length <= ends {
            out.push(*q);
            continue;
        }
        if ends > p.length || out.len() == 1 {
            let s = (ends - p.length) / (q.length - p.length);
            out.push(p.toward(q, s));
        }
        break;
    }
    out
}

/// Whether the place and the width of each point are finite: a stroke with another one covers nothing
/// (FINITE-21).
pub(crate) fn is_finite(points: &[Point]) -> bool {
    let mut points = points.iter();
    points.all(|point| vector::is_finite(point.place) && point.width.is_finite())
}

/// The normal of a stroke at one of its points, in the plane of x and y (DRAW-62, DRAW-82).
pub(crate) fn normal(points: &[Point], n: usize) -> V3 {
    let last = points.len() - 1;
    let (before, after) = match n {
        0 => (0, 1),
        n if n == last => (n - 1, n),
        n => (n - 1, n + 1),
    };
    let [x, y, _] = vector::minus(points[after].place, points[before].place);
    vector::unit_or_zero([-y, x, 0.0])
}

/// The share of a length in that of the whole curve, 0 where that is 0 (DRAW-83).
pub(crate) fn share(length: f32, whole: f32) -> f32 {
    if whole == 0.0 { 0.0 } else { length / whole }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mixture_is_a_number() {
        for (_, weights) in Cuts::new().points(4) {
            assert!(weights.iter().all(|&weight| weight >= 0.0));
            assert!(mixed(weights, [f32::MAX; 4]).is_finite());
        }
    }
}
