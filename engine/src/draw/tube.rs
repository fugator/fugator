//! The tube of a straight piece of a stroke (DRAW-52): the balls around its points, each as wide as the
//! stroke there. A ray meets it where the gap between the two is at most 0 somewhere on the piece and
//! between `near` and `far` (DRAW-53).
//!
//! The gap of the point at s on the piece and the point at depth t on the ray is their squared distance
//! less the squared half of the width there: ss·s² + 2st·s·t + tt·t² + 2s·s + 2t·t + one, with the six
//! numbers of `Gap` (A to F in ADR-0094 P22 no. 4).

use std::ops::Range;

use super::curve::Point;
use super::steps::{Certain, Steps, V3, Watched, clamp};
use super::view::{Rays, View};

/// A straight piece: its ends and the widths there.
#[derive(Clone, Copy, Debug)]
struct Piece {
    ends: [V3; 2],
    widths: [f32; 2],
}

/// What of the gap is the same for every ray.
#[derive(Clone, Copy, Debug)]
struct Fixed {
    /// From the eye to the start of the piece, and from there to its end.
    to: V3,
    along: V3,
    ss: f32,
    s: f32,
    one: f32,
}

/// The gap of a piece and a ray.
#[derive(Clone, Copy, Debug)]
struct Gap {
    ss: f32,
    st: f32,
    tt: f32,
    s: f32,
    t: f32,
    one: f32,
}

/// Where a gap is the least, and how much it is there.
#[derive(Clone, Copy, Debug)]
struct Least {
    gap: f32,
    s: f32,
    t: f32,
}

impl Piece {
    fn fixed(&self, view: &View, steps: &impl Steps) -> Fixed {
        let ([a, b], [wide_a, wide_b]) = (self.ends, self.widths);
        let (to, along) = (steps.minus(a, view.eye), steps.minus(b, a));
        let half = steps.mul(wide_a, 0.5);
        let grows = steps.mul(steps.sub(wide_b, wide_a), 0.5);
        Fixed {
            to,
            along,
            ss: steps.sub(steps.dot(along, along), steps.mul(grows, grows)),
            s: steps.sub(steps.dot(to, along), steps.mul(half, grows)),
            one: steps.sub(steps.dot(to, to), steps.mul(half, half)),
        }
    }

    /// The gap at (s, t), from the two points themselves.
    fn at(&self, view: &View, ray: V3, s: f32, t: f32, steps: &impl Steps) -> f32 {
        let ([a, b], [wide_a, wide_b]) = (self.ends, self.widths);
        let from_eye = steps.minus(steps.between(a, b, s), view.eye);
        let apart = steps.minus(from_eye, steps.times(ray, t));
        let half = steps.mul(steps.between([wide_a], [wide_b], s)[0], 0.5);
        steps.sub(steps.dot(apart, apart), steps.mul(half, half))
    }

    /// The least gap (DRAW-53, ADR-0094 P22 no. 5): in the hollow, where there is one and it lies in the
    /// range, else on an edge of the range, of equal ones the first.
    fn least(&self, gap: &Gap, view: &View, ray: V3, steps: &impl Steps) -> Least {
        let at = |s, t| Least {
            gap: self.at(view, ray, s, t, steps),
            s,
            t,
        };
        if gap.ss > 0.0 {
            let whole = steps.sub(steps.mul(gap.ss, gap.tt), steps.mul(gap.st, gap.st));
            if whole > 0.0 {
                let of_s = steps.sub(steps.mul(gap.st, gap.t), steps.mul(gap.tt, gap.s));
                let of_t = steps.sub(steps.mul(gap.st, gap.s), steps.mul(gap.ss, gap.t));
                let (s, t) = (steps.div(of_s, whole), steps.div(of_t, whole));
                if (0.0..=1.0).contains(&s) && (view.near..=view.far).contains(&t) {
                    return at(s, t);
                }
            }
        }
        let on = |s| {
            let t = steps.div(-steps.add(steps.mul(gap.st, s), gap.t), gap.tt);
            at(s, clamp(t, view.near, view.far))
        };
        let less = |a: Least, b: Least| if b.gap < a.gap { b } else { a };
        let least = less(on(0.0), on(1.0));
        if gap.ss > 0.0 {
            let on = |t| at(gap.nearest(t, steps), t);
            less(less(least, on(view.near)), on(view.far))
        } else {
            least
        }
    }
}

impl Fixed {
    fn gap(&self, ray: V3, steps: &impl Steps) -> Gap {
        Gap {
            ss: self.ss,
            st: -steps.dot(self.along, ray),
            tt: steps.dot(ray, ray),
            s: self.s,
            t: -steps.dot(self.to, ray),
            one: self.one,
        }
    }
}

impl Gap {
    /// Where on the line of the piece the gap is the least for this t.
    fn on_line(&self, t: f32, steps: &impl Steps) -> f32 {
        steps.div(-steps.add(steps.mul(self.st, t), self.s), self.ss)
    }

    /// Where on the piece it is.
    fn nearest(&self, t: f32, steps: &impl Steps) -> f32 {
        clamp(self.on_line(t, steps), 0.0, 1.0)
    }
}

/// The t with p·t² + 2q·t + r = 0 (ADR-0094 P22 no. 6).
fn roots(p: f32, q: f32, r: f32, steps: &impl Steps) -> [Option<f32>; 2] {
    if p == 0.0 {
        return [(q != 0.0).then(|| steps.div(-r, steps.mul(2.0, q))), None];
    }
    let under = steps.sub(steps.mul(q, q), steps.mul(p, r));
    if under < 0.0 {
        return [None, None];
    }
    let root = steps.root(under);
    [steps.sub(-q, root), steps.add(-q, root)].map(|of| Some(steps.div(of, p)))
}

/// A straight piece as the rays of a target meet it.
#[derive(Clone, Debug)]
pub(super) struct Tube {
    piece: Piece,
    /// Where none of the steps to the least gap can leave the numbers, whatever the ray, what these
    /// have in common.
    certain: Option<Fixed>,
    /// The texels outside of which no ray meets it.
    pub(super) columns: Range<usize>,
    pub(super) rows: Range<usize>,
}

impl Tube {
    pub(super) fn new(a: &Point, b: &Point, rays: &Rays) -> Tube {
        let view = &rays.view;
        let piece = Piece {
            ends: [a.place, b.place],
            widths: [a.width, b.width],
        };
        let certain = is_certain(&piece, rays).then(|| piece.fixed(view, &Certain));
        let whole = [0..rays.width, 0..rays.height];
        let [columns, rows] = if certain.is_some() {
            reach(&piece, rays)
        } else {
            whole
        };
        Tube {
            piece,
            certain,
            columns,
            rows,
        }
    }

    /// The least gap to a ray.
    fn least(&self, view: &View, ray: V3, steps: &Watched) -> Least {
        match &self.certain {
            Some(fixed) => self
                .piece
                .least(&fixed.gap(ray, &Certain), view, ray, &Certain),
            None => {
                let gap = self.piece.fixed(view, steps).gap(ray, steps);
                self.piece.least(&gap, view, ray, steps)
            }
        }
    }

    /// Whether a ray meets it (DRAW-53).
    pub(super) fn meets(&self, view: &View, ray: V3, steps: &Watched) -> bool {
        self.least(view, ray, steps).gap <= 0.0
    }

    /// The least depth of a point of the tube on a ray that meets it (DRAW-72, ADR-0094 P21).
    pub(super) fn depth(&self, view: &View, ray: V3, steps: &Watched) -> Option<f32> {
        let least = self.least(view, ray, steps);
        if least.gap > 0.0 {
            return None;
        }
        let gap = self.piece.fixed(view, steps).gap(ray, steps);
        let begins = |s| self.piece.at(view, ray, s, view.near, steps) <= 0.0;
        let inside = if gap.ss > 0.0 {
            begins(gap.nearest(view.near, steps))
        } else {
            begins(0.0) || begins(1.0)
        };
        if inside {
            return Some(view.near);
        }
        let mut depth = least.t;
        let mut found = |t: f32| {
            if (view.near..=view.far).contains(&t) && t < depth {
                depth = t;
            }
        };
        for (end, width) in self.piece.ends.into_iter().zip(self.piece.widths) {
            let (to, half) = (steps.minus(end, view.eye), steps.mul(width, 0.5));
            let one = steps.sub(steps.dot(to, to), steps.mul(half, half));
            roots(gap.tt, -steps.dot(to, ray), one, steps)
                .into_iter()
                .flatten()
                .for_each(&mut found);
        }
        if gap.ss > 0.0 {
            let product = |a, b, c, d| steps.sub(steps.mul(a, b), steps.mul(c, d));
            let p = product(gap.ss, gap.tt, gap.st, gap.st);
            let q = product(gap.ss, gap.t, gap.st, gap.s);
            let r = product(gap.ss, gap.one, gap.s, gap.s);
            for t in roots(p, q, r, steps).into_iter().flatten() {
                if (0.0..=1.0).contains(&gap.on_line(t, steps)) {
                    found(t);
                }
            }
        }
        Some(depth)
    }

    /// Where on the piece its centre line comes nearest to a point, and the squared distance (DRAW-66,
    /// ADR-0094 P22 no. 10).
    pub(super) fn nearest_to(&self, point: V3, steps: &Watched) -> (f32, f32) {
        let [a, b] = self.piece.ends;
        let along = steps.minus(b, a);
        let square = steps.dot(along, along);
        let s = if square == 0.0 {
            0.0
        } else {
            let of = steps.dot(steps.minus(point, a), along);
            clamp(steps.div(of, square), 0.0, 1.0)
        };
        let apart = steps.minus(steps.between(a, b, s), point);
        (steps.dot(apart, apart), s)
    }

    /// Where the centre line comes nearest to a ray: the squared distance, the place on the piece and
    /// the depth on the ray (DRAW-68).
    pub(super) fn nearest_to_ray(&self, view: &View, ray: V3, steps: &Watched) -> (f32, f32, f32) {
        let line = Piece {
            widths: [0.0; 2],
            ..self.piece
        };
        let least = line.least(&line.fixed(view, steps).gap(ray, steps), view, ray, steps);
        (least.gap, least.s, least.t)
    }
}

/// Bounds for `is_certain`: of the places and widths, of the depths, of the parts of a ray, and the
/// least square of the length of a piece that is not a point.
const PLACES: f32 = 16384.0;
const DEPTHS: f32 = 1048576.0;
const SLOPES: f64 = 64.0;
const SQUARE: f32 = 1.0 / 1125899906842624.0;

/// Whether every step to the least gap of a piece gives a number, for every ray of a target.
///
/// No sum and no product comes near the largest `Float`: places go up to 2¹⁴, depths to 2²⁰, the parts
/// of a ray to 2⁶. What remains are the divisions. That by tt is one by the square of a ray whose part
/// along the view is about 1. The others are by ss and by ss·tt − st², only where these are above 0;
/// with l the length of the piece, at least 2⁻²⁵, and e that of the ray, both are differences of two
/// rounded numbers, so ss is at least 2⁻²⁴·l² and the second at least 2⁻⁴⁹·l²·e². What is divided is
/// at most 2²⁸·l in the first case, and 2¹⁹·l·e² or 2¹⁹·l²·e in the second, as half the growth of the
/// width is below l where ss is above 0. So no quotient reaches 2¹⁰⁰.
fn is_certain(piece: &Piece, rays: &Rays) -> bool {
    let view = &rays.view;
    let [a, b] = piece.ends;
    let mut places = a.iter().chain(&b).chain(&view.eye).chain(&piece.widths);
    if !places.all(|x| x.abs() <= PLACES)
        || view.far > DEPTHS
        || slopes(rays) > SLOPES
        || dual(view).is_none()
    {
        return false;
    }
    let along = Certain.minus(b, a);
    let square = Certain.dot(along, along);
    square == 0.0 || square >= SQUARE
}

/// A bound of the parts of the rays of a target.
fn slopes(rays: &Rays) -> f64 {
    1.0 + f64::from(rays.view.k) * (1.0 + f64::from(rays.aspect)) / 2.0
}

/// The directions by which the products with a point give its parts along the view, to the right and up:
/// these three are at right angles only as far as their steps were exact. None where they hardly span
/// the space.
fn dual(view: &View) -> Option<[[f64; 3]; 3]> {
    let [f, r, u] = [view.forward, view.right, view.up].map(|v| v.map(f64::from));
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let across = [cross(r, u), cross(u, f), cross(f, r)];
    let whole = dot(f, across[0]);
    (whole.abs() >= 0.5).then(|| across.map(|v| v.map(|x| x / whole)))
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The columns and the rows of the texels outside of which no ray meets a piece, in spite of all
/// rounding: those of the two balls around its ends, both as wide as the wider one and a little wider,
/// and of all that lies between them.
fn reach(piece: &Piece, rays: &Rays) -> [Range<usize>; 2] {
    let view = &rays.view;
    let whole = [0..rays.width, 0..rays.height];
    let Some(dual) = dual(view) else { return whole };
    let size = |v: V3| v.iter().map(|x| f64::from(x.abs())).sum::<f64>();
    let [a, b] = piece.ends;
    let half = f64::from(piece.widths[0].abs().max(piece.widths[1].abs())) / 2.0;
    // Each step is off by at most 2⁻²⁴ of what it computes with, and below 2⁻⁷⁵ a square is lost.
    let off = (size(a) + size(b) + size(view.eye) + half) * slopes(rays) / 262144.0 + 1e-21;
    let wide = half + off;
    let reaches = dual.map(|v| wide * dot(v, v).sqrt());
    let parts = piece.ends.map(|end| {
        let to: [f64; 3] = std::array::from_fn(|n| f64::from(end[n]) - f64::from(view.eye[n]));
        dual.map(|v| dot(v, to))
    });
    if parts
        .iter()
        .all(|part| part[0] + reaches[0] < f64::from(view.near))
    {
        return [0..0, 0..0];
    }
    if parts.iter().any(|part| part[0] <= reaches[0]) {
        return whole;
    }
    let k = f64::from(view.k);
    let scales = [k * f64::from(rays.aspect), -k];
    if scales.iter().any(|scale| scale.abs() < 1e-20) {
        return whole;
    }
    let sides = [rays.width, rays.height];
    std::array::from_fn(|n| {
        let slopes = parts.iter().flat_map(|part| {
            [-1.0, 1.0].into_iter().flat_map(move |by| {
                [-1.0, 1.0]
                    .map(|deep| (part[n + 1] + by * reaches[n + 1]) / (part[0] + deep * reaches[0]))
            })
        });
        let places = slopes.map(|slope| 0.5 + slope / scales[n]);
        let (least, greatest) = places.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, g), x| {
            (l.min(x), g.max(x))
        });
        texels(least, greatest, sides[n])
    })
}

/// The columns or rows of texels with a probe between two places, and one more on each side.
pub(super) fn texels(least: f64, greatest: f64, side: usize) -> Range<usize> {
    if least.is_nan() || greatest.is_nan() {
        return 0..side;
    }
    // A number under 0 becomes 0, and one beyond the last texel the end.
    let first = (least * side as f64).floor() - 1.0;
    let end = (greatest * side as f64).floor() + 2.0;
    (first as usize).min(side)..(end as usize).min(side)
}
