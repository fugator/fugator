//! `fit-curve` (DRAW-73 to DRAW-82): the curve through points taken from a hand, by least squares, split
//! where it lies too far from one of them.

use super::curve::{mixed, weights};
use super::vector;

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
pub(crate) fn fit<const N: usize>(places: &[[f32; N]], tolerance: f32) -> Vec<Piece<N>> {
    let toward =
        |from: usize, to: usize| vector::unit_or_zero(vector::minus(places[to], places[from]));
    let end = places.len() - 1;
    let (mut pieces, mut waiting) = (
        Vec::new(),
        vec![(0, end, toward(0, 1), toward(end, end - 1))],
    );
    while let Some((first, last, starts, ends)) = waiting.pop() {
        let section = &places[first..=last];
        let shares = shares(section);
        let handles = places_of_handles(section, &shares, [starts, ends]);
        let far = farthest(section, &shares, handles);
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

fn shares<const N: usize>(places: &[[f32; N]]) -> Vec<f32> {
    let mut lengths = vec![0.0; places.len()];
    for n in 1..places.len() {
        let way = vector::length(vector::minus(places[n], places[n - 1]));
        lengths[n] = lengths[n - 1] + way;
    }
    let whole = lengths[places.len() - 1];
    lengths.into_iter().map(|length| length / whole).collect()
}

/// The places of the two handles of a section with these directions at its ends: by least squares over
/// its vertices (DRAW-76), or a third of the way where that gives no two lengths above 0 (DRAW-77).
fn places_of_handles<const N: usize>(
    places: &[[f32; N]],
    shares: &[f32],
    [starts, ends]: [[f32; N]; 2],
) -> [[f32; N]; 2] {
    let (a, d) = (places[0], places[places.len() - 1]);
    let ([mut c00, mut c01, mut c11], [mut x0, mut x1]) = ([0.0; 3], [0.0; 2]);
    for (&place, &share) in places.iter().zip(shares) {
        let [b0, b1, b2, b3] = weights(share);
        let (of_a, of_d) = (vector::times(starts, b1), vector::times(ends, b2));
        let anchors = vector::plus(vector::times(a, b0 + b1), vector::times(d, b2 + b3));
        let rest = vector::minus(place, anchors);
        c00 += vector::dot(of_a, of_a);
        c01 += vector::dot(of_a, of_d);
        c11 += vector::dot(of_d, of_d);
        x0 += vector::dot(rest, of_a);
        x1 += vector::dot(rest, of_d);
    }
    let product = |a, b, c, d| a * b - c * d;
    let whole = product(c00, c11, c01, c01);
    let mut lengths = None;
    if whole != 0.0 {
        let of_a = product(x0, c11, c01, x1) / whole;
        let of_d = product(c00, x1, x0, c01) / whole;
        lengths = (of_a > 0.0 && of_d > 0.0).then_some([of_a, of_d]);
    }
    let [of_a, of_d] = lengths.unwrap_or_else(|| [vector::length(vector::minus(d, a)) / 3.0; 2]);
    [
        vector::plus(a, vector::times(starts, of_a)),
        vector::plus(d, vector::times(ends, of_d)),
    ]
}

/// Of the vertices between the ends of a section the first that lies the farthest from the piece at its
/// share, and how far that is (DRAW-78).
fn farthest<const N: usize>(
    places: &[[f32; N]],
    shares: &[f32],
    [b, c]: [[f32; N]; 2],
) -> Option<(f32, usize)> {
    let (a, d) = (places[0], places[places.len() - 1]);
    let distances = (1..places.len() - 1).map(|n| {
        let weights = weights(shares[n]);
        let on_piece = std::array::from_fn(|m| mixed(weights, [a[m], b[m], c[m], d[m]]));
        (vector::length(vector::minus(on_piece, places[n])), n)
    });
    distances.reduce(|far, next| if next.0 > far.0 { next } else { far })
}

/// One number of a field at the two handles of a piece, from those of the vertices of its section
/// (DRAW-80): on the straight way from the first to the last, both moved by the same so that the piece
/// comes as near as it can to the others, and by nothing where no number says how far (FINITE-25).
pub(crate) fn handles(values: &[f32], shares: &[f32]) -> [f32; 2] {
    let last = values.len() - 1;
    let (a, d) = (values[0], values[last]);
    let way = d - a;
    let b = a + way / 3.0;
    let c = a + 2.0 * way / 3.0;
    let (mut above, mut below) = (0.0, 0.0);
    for (&value, &share) in values[1..last].iter().zip(&shares[1..last]) {
        let weights = weights(share);
        let both = weights[1] + weights[2];
        let rest = value - mixed(weights, [a, b, c, d]);
        above += rest * both;
        below += both * both;
    }
    let moved: f32 = above / below;
    let moved = if moved.is_finite() { moved } else { 0.0 };
    [b + moved, c + moved]
}
