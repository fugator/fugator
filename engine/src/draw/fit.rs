//! `fit-curve` (DRAW-73 to DRAW-82): the curve through points taken from a hand, by least squares, split
//! where it lies too far from one of them.

use super::curve::{mixed, weights};
use super::steps::Steps;

/// A piece of the curve: the first and the last vertex of its section, the places of its two handles,
/// and the share of each vertex of the section in the length of the way through them (DRAW-76).
#[derive(Clone, Debug)]
pub(crate) struct Piece<const N: usize> {
    pub(crate) first: usize,
    pub(crate) last: usize,
    pub(crate) handles: [[f32; N]; 2],
    pub(crate) shares: Vec<f32>,
}

/// The pieces of the curve through at least two places, of which no two in a row are the same (DRAW-74).
pub(crate) fn fit<const N: usize>(
    places: &[[f32; N]],
    tolerance: f32,
    steps: &impl Steps,
) -> Vec<Piece<N>> {
    let toward = |from: usize, to: usize| steps.unit_or_zero(steps.minus(places[to], places[from]));
    let end = places.len() - 1;
    let (mut pieces, mut waiting) = (
        Vec::new(),
        vec![(0, end, toward(0, 1), toward(end, end - 1))],
    );
    while let Some((first, last, starts, ends)) = waiting.pop() {
        let section = &places[first..=last];
        let shares = shares(section, steps);
        let handles = places_of_handles(section, &shares, [starts, ends], steps);
        let far = farthest(section, &shares, handles, steps);
        let Some((_, at)) = far.filter(|&(distance, _)| distance > tolerance) else {
            pieces.push(Piece {
                first,
                last,
                handles,
                shares,
            });
            continue;
        };
        // The front part comes first (DRAW-78), and at the vertex between them both have one direction.
        let at = first + at;
        waiting.push((at, last, toward(at - 1, at + 1), ends));
        waiting.push((first, at, starts, toward(at + 1, at - 1)));
    }
    pieces
}

fn shares<const N: usize>(places: &[[f32; N]], steps: &impl Steps) -> Vec<f32> {
    let mut lengths = vec![0.0; places.len()];
    for n in 1..places.len() {
        let way = steps.length(steps.minus(places[n], places[n - 1]));
        lengths[n] = steps.add(lengths[n - 1], way);
    }
    let whole = lengths[places.len() - 1];
    lengths
        .into_iter()
        .map(|length| steps.div(length, whole))
        .collect()
}

/// The places of the two handles of a section with these directions at its ends: by least squares over
/// its vertices (DRAW-76), or a third of the way where that gives no two lengths above 0 (DRAW-77).
fn places_of_handles<const N: usize>(
    places: &[[f32; N]],
    shares: &[f32],
    [starts, ends]: [[f32; N]; 2],
    steps: &impl Steps,
) -> [[f32; N]; 2] {
    let (a, d) = (places[0], places[places.len() - 1]);
    let ([mut c00, mut c01, mut c11], [mut x0, mut x1]) = ([0.0; 3], [0.0; 2]);
    for (&place, &share) in places.iter().zip(shares) {
        let [b0, b1, b2, b3] = weights(steps, share);
        let (of_a, of_d) = (steps.times(starts, b1), steps.times(ends, b2));
        let anchors = steps.plus(
            steps.times(a, steps.add(b0, b1)),
            steps.times(d, steps.add(b2, b3)),
        );
        let rest = steps.minus(place, anchors);
        c00 = steps.add(c00, steps.dot(of_a, of_a));
        c01 = steps.add(c01, steps.dot(of_a, of_d));
        c11 = steps.add(c11, steps.dot(of_d, of_d));
        x0 = steps.add(x0, steps.dot(rest, of_a));
        x1 = steps.add(x1, steps.dot(rest, of_d));
    }
    let product = |a, b, c, d| steps.sub(steps.mul(a, b), steps.mul(c, d));
    let whole = product(c00, c11, c01, c01);
    let mut lengths = None;
    if whole != 0.0 {
        let of_a = steps.div(product(x0, c11, c01, x1), whole);
        let of_d = steps.div(product(c00, x1, x0, c01), whole);
        lengths = (of_a > 0.0 && of_d > 0.0).then_some([of_a, of_d]);
    }
    let [of_a, of_d] =
        lengths.unwrap_or_else(|| [steps.div(steps.length(steps.minus(d, a)), 3.0); 2]);
    [
        steps.plus(a, steps.times(starts, of_a)),
        steps.plus(d, steps.times(ends, of_d)),
    ]
}

/// Of the vertices between the ends of a section the first that lies the farthest from the piece at its
/// share, and how far that is (DRAW-78).
fn farthest<const N: usize>(
    places: &[[f32; N]],
    shares: &[f32],
    [b, c]: [[f32; N]; 2],
    steps: &impl Steps,
) -> Option<(f32, usize)> {
    let (a, d) = (places[0], places[places.len() - 1]);
    let distances = (1..places.len() - 1).map(|n| {
        let weights = weights(steps, shares[n]);
        let on_piece = std::array::from_fn(|m| mixed(steps, weights, [a[m], b[m], c[m], d[m]]));
        (steps.length(steps.minus(on_piece, places[n])), n)
    });
    distances.reduce(|far, next| if next.0 > far.0 { next } else { far })
}

/// One number of a field at the two handles of a piece, from those of the vertices of its section
/// (DRAW-80): on the straight way from the first to the last, both moved by the same so that the piece
/// comes as near as it can to the others.
pub(crate) fn handles(values: &[f32], shares: &[f32], steps: &impl Steps) -> [f32; 2] {
    let last = values.len() - 1;
    let (a, d) = (values[0], values[last]);
    let way = steps.sub(d, a);
    let b = steps.add(a, steps.div(way, 3.0));
    let c = steps.add(a, steps.div(steps.mul(2.0, way), 3.0));
    let mut moved = 0.0;
    if last > 1 {
        let (mut above, mut below) = (0.0, 0.0);
        for (&value, &share) in values[1..last].iter().zip(&shares[1..last]) {
            let weights = weights(steps, share);
            let both = steps.add(weights[1], weights[2]);
            let rest = steps.sub(value, mixed(steps, weights, [a, b, c, d]));
            above = steps.add(above, steps.mul(rest, both));
            below = steps.add(below, steps.mul(both, both));
        }
        moved = steps.div(above, below);
    }
    [steps.add(b, moved), steps.add(c, moved)]
}
