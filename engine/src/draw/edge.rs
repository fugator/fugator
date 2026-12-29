//! What a triangle covers in the space of the target (DRAW-41): the edge functions of its corners and
//! the probes, exact numbers of the `Float`s they come from. Were they rounded, an edge would not be
//! the same one for the two triangles that share it, and a probe on it could lie in neither.

use std::cmp::Ordering;
use std::ops::Range;

use super::bound::texels;
use super::vector::is_finite;
use super::view::Rays;

/// A place in the space of the target: to the right and down.
type Place = [f32; 2];

/// An edge of a polygon with its inside on the side of positive numbers.
#[derive(Clone, Copy, Debug)]
pub(super) struct Edge {
    from: Place,
    to: Place,
    /// The factors of the edge function and its constant, in binary64, nearly the exact ones.
    near: [f64; 3],
    /// Beyond this the number they give has the sign of the exact one, at every place of the target.
    doubt: f64,
    /// Whether a probe on it is inside: it is a top or a left edge (DRAW-41).
    holds: bool,
}

impl Edge {
    pub(super) fn new(from: Place, to: Place) -> Edge {
        let ([a0, a1], [b0, b1]) = (from.map(f64::from), to.map(f64::from));
        let near = [a1 - b1, b0 - a0, b1 * a0 - b0 * a1];
        let size = a0.abs() + a1.abs() + b0.abs() + b1.abs() + (b1 * a0).abs() + (b0 * a1).abs();
        // Each of the numbers added is rounded at most five times, each time by 2⁻⁵³ of itself.
        let doubt = size * f64::EPSILON * 8.0;
        let holds = from[1] > to[1] || from[1] == to[1] && to[0] > from[0];
        Edge {
            from,
            to,
            near,
            doubt,
            holds,
        }
    }

    /// Whether a whole rectangle, from its first corner to its last, lies on its inner side; None where
    /// only a part of it does, or it is not sure.
    fn holds_all(&self, first: Place, last: Place) -> Option<bool> {
        let [across, down, rest] = self.near;
        // The least and the greatest number are at two corners.
        let ends = |factor: f64, n: usize| {
            let (a, b) = (factor * f64::from(first[n]), factor * f64::from(last[n]));
            (a.min(b), a.max(b))
        };
        let (x, y) = (ends(across, 0), ends(down, 1));
        if x.0 + y.0 + rest > self.doubt {
            Some(true)
        } else if x.1 + y.1 + rest < -self.doubt {
            Some(false)
        } else {
            None
        }
    }

    /// Nearly where a level line through this row meets it.
    pub(super) fn across(&self, y: f32) -> f32 {
        let [across, down, rest] = self.near;
        (-(down * f64::from(y) + rest) / across) as f32
    }

    /// Whether a place of the target lies on its inner side.
    pub(super) fn inside(&self, x: f32, y: f32) -> bool {
        let [across, down, rest] = self.near;
        let near = across * f64::from(x) + down * f64::from(y) + rest;
        if near.abs() > self.doubt {
            return near > 0.0;
        }
        let ([a0, a1], [b0, b1]) = (self.from.map(f64::from), self.to.map(f64::from));
        let (x, y) = (f64::from(x), f64::from(y));
        let products = [a1 * x, -b1 * x, b0 * y, -a0 * y, b1 * a0, -b0 * a1];
        match sign(&products, &mut [0.0; 6]) {
            Ordering::Less => false,
            Ordering::Equal => self.holds,
            Ordering::Greater => true,
        }
    }
}

/// The sign of the exact sum of numbers, such as products of two `Float`s, which binary64 holds exactly. The
/// sum is kept as numbers that share no digits, the greatest last (Shewchuk 1997, Grow-Expansion), in as
/// many places as there are numbers.
pub(crate) fn sign(products: &[f64], sum: &mut [f64]) -> Ordering {
    for (n, &product) in products.iter().enumerate() {
        let mut carried = product;
        for part in &mut sum[..n] {
            (carried, *part) = exact_sum(carried, *part);
        }
        sum[n] = carried;
    }
    let greatest = sum.iter().rev().find(|&&part| part != 0.0);
    greatest.map_or(Ordering::Equal, |part| part.total_cmp(&0.0))
}

/// The rounded sum of two numbers, and what the rounding lost.
fn exact_sum(a: f64, b: f64) -> (f64, f64) {
    let sum = a + b;
    let of_b = sum - a;
    (sum, (a - (sum - of_b)) + (b - of_b))
}

/// A polygon in the space of the target, as far as it covers something.
#[derive(Clone, Debug, Default)]
pub(crate) struct Polygon {
    edges: Vec<Edge>,
    /// The least and the greatest place of its corners. What it covers lies between them: around a
    /// place on the inner side of each edge the corners go all the way round.
    least: Place,
    greatest: Place,
}

impl Polygon {
    /// The columns and the rows of the texels that it can cover.
    pub(super) fn reach(&self, rays: &Rays) -> [Range<usize>; 2] {
        [(0, rays.width), (1, rays.height)]
            .map(|(n, side)| texels(f64::from(self.least[n]), f64::from(self.greatest[n]), side))
    }

    /// The polygon with these corners, in either order; without an area, or with a corner that is not finite
    /// (FINITE-20), it covers nothing.
    pub(super) fn new(corners: &[Place]) -> Polygon {
        if !corners.iter().all(|&corner| is_finite(corner)) {
            return Polygon::default();
        }
        let edges = || {
            corners
                .iter()
                .enumerate()
                .map(|(n, &to)| (corners[(n + corners.len() - 1) % corners.len()], to))
        };
        let mut products = Vec::with_capacity(2 * corners.len());
        for (a, b) in edges() {
            products.extend([
                f64::from(a[0]) * f64::from(b[1]),
                -f64::from(b[0]) * f64::from(a[1]),
            ]);
        }
        let edges = match sign(&products, &mut vec![0.0; products.len()]) {
            Ordering::Equal => return Polygon::default(),
            Ordering::Greater => edges().map(|(a, b)| Edge::new(a, b)).collect(),
            Ordering::Less => edges().map(|(a, b)| Edge::new(b, a)).collect(),
        };
        let end = |pick: fn(f32, f32) -> f32| {
            [0, 1].map(|n| {
                corners
                    .iter()
                    .map(|c| c[n])
                    .reduce(pick)
                    .unwrap_or_default()
            })
        };
        Polygon {
            edges,
            least: end(f32::min),
            greatest: end(f32::max),
        }
    }

    /// Whether it covers a place of the target.
    pub(super) fn covers(&self, [x, y]: Place) -> bool {
        !self.edges.is_empty() && self.edges.iter().all(|edge| edge.inside(x, y))
    }

    /// Whether it covers a whole rectangle, or nothing of it; None where that is not sure.
    pub(super) fn covers_all(&self, [first, last]: [Place; 2]) -> Option<bool> {
        let mut whole = true;
        for edge in &self.edges {
            match edge.holds_all(first, last) {
                Some(false) => return Some(false),
                held => whole &= held.is_some(),
            }
        }
        (whole || self.edges.is_empty()).then_some(!self.edges.is_empty())
    }
}
