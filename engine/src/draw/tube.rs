//! The tube of a straight piece of a stroke (DRAW-52): the balls around its points, each as wide as the
//! stroke there. A ray meets it where the gap between the two is at most 0 somewhere on the piece and
//! between `near` and `far` (DRAW-53).
//!
//! The gap of the point at s on the piece and the point at depth t on the ray is their squared distance
//! less the squared half of the width there: ss·s² + 2st·s·t + tt·t² + 2s·s + 2t·t + one, with the six
//! numbers of `Gap` (A to F in ADR-0094 P22 no. 4).

use std::ops::Range;

use super::bound::{Bound, Certain, bound, bound_for, is_certain, is_short};
use super::curve::Point;
use super::vector::{self, V3, clamp};
use super::view::{Rays, View};

/// A straight piece: its ends and the widths there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Piece {
    pub(super) ends: [V3; 2],
    pub(super) widths: [f32; 2],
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
    fn fixed(&self, view: &View) -> Fixed {
        let ([a, b], [wide_a, wide_b]) = (self.ends, self.widths);
        let (to, along) = (vector::minus(a, view.eye), vector::minus(b, a));
        let half = wide_a * 0.5;
        let grows = (wide_b - wide_a) * 0.5;
        Fixed {
            to,
            along,
            ss: (vector::dot(along, along) - grows * grows),
            s: (vector::dot(to, along) - half * grows),
            one: (vector::dot(to, to) - half * half),
        }
    }

    /// The gap at (s, t), from the two points themselves.
    fn at(&self, view: &View, ray: V3, s: f32, t: f32) -> f32 {
        let ([a, b], [wide_a, wide_b]) = (self.ends, self.widths);
        let from_eye = vector::minus(vector::between(a, b, s), view.eye);
        let apart = vector::minus(from_eye, vector::times(ray, t));
        let half = vector::between([wide_a], [wide_b], s)[0] * 0.5;
        vector::dot(apart, apart) - half * half
    }

    /// The least gap (DRAW-53, ADR-0094 P22 no. 5): in the hollow, where there is one and it lies in the
    /// range, else on an edge of the range, of equal ones the first.
    fn least(&self, gap: &Gap, view: &View, ray: V3) -> Least {
        let at = |s, t| Least {
            gap: self.at(view, ray, s, t),
            s,
            t,
        };
        if gap.ss > 0.0 {
            let whole = gap.ss * gap.tt - gap.st * gap.st;
            if whole > 0.0 {
                let of_s = gap.st * gap.t - gap.tt * gap.s;
                let of_t = gap.st * gap.s - gap.ss * gap.t;
                let (s, t) = (of_s / whole, of_t / whole);
                if (0.0..=1.0).contains(&s) && (view.near..=view.far).contains(&t) {
                    return at(s, t);
                }
            }
        }
        let on = |s: f32| {
            let t = -(gap.st * s + gap.t) / gap.tt;
            at(s, clamp(t, view.near, view.far))
        };
        let less = |a: Least, b: Least| if b.gap < a.gap { b } else { a };
        let least = less(on(0.0), on(1.0));
        if gap.ss > 0.0 {
            let on = |t| at(gap.nearest(t), t);
            less(less(least, on(view.near)), on(view.far))
        } else {
            least
        }
    }
}

impl Fixed {
    fn gap(&self, ray: V3) -> Gap {
        Gap {
            ss: self.ss,
            st: -vector::dot(self.along, ray),
            tt: vector::dot(ray, ray),
            s: self.s,
            t: -vector::dot(self.to, ray),
            one: self.one,
        }
    }
}

impl Gap {
    /// Where on the line of the piece the gap is the least for this t.
    fn on_line(&self, t: f32) -> f32 {
        -(self.st * t + self.s) / self.ss
    }

    /// Where on the piece it is.
    fn nearest(&self, t: f32) -> f32 {
        clamp(self.on_line(t), 0.0, 1.0)
    }
}

/// The t with p·t² + 2q·t + r = 0 (ADR-0094 P22 no. 6).
fn roots(p: f32, q: f32, r: f32) -> [Option<f32>; 2] {
    if p == 0.0 {
        return [(q != 0.0).then(|| -r / (2.0 * q)), None];
    }
    let under = q * q - p * r;
    if under < 0.0 {
        return [None, None];
    }
    let root = under.sqrt();
    [-q - root, -q + root].map(|of| Some(of / p))
}

/// A straight piece as the rays of a target meet it.
#[derive(Clone, Debug)]
pub(super) struct Tube {
    piece: Piece,
    fixed: Fixed,
    /// The texels outside of which no ray meets it.
    columns: [u32; 2],
    rows: [u32; 2],
    bound: Bound,
}

impl Tube {
    pub(super) fn new(a: &Point, b: &Point, rays: &Rays) -> Tube {
        let piece = Piece {
            ends: [a.place, b.place],
            widths: [a.width, b.width],
        };
        Tube::of(piece, rays)
    }

    fn of(piece: Piece, rays: &Rays) -> Tube {
        let ([columns, rows], bound) = match is_certain(&piece, rays) {
            true => bound(&piece, rays),
            false => ([0..rays.width, 0..rays.height], Bound::NONE),
        };
        let ends = |of: Range<usize>| [of.start as u32, of.end as u32];
        Tube {
            piece,
            fixed: piece.fixed(&rays.view),
            columns: ends(columns),
            rows: ends(rows),
            bound,
        }
    }

    pub(super) fn columns(&self) -> Range<usize> {
        self.columns[0] as usize..self.columns[1] as usize
    }

    pub(super) fn rows(&self) -> Range<usize> {
        self.rows[0] as usize..self.rows[1] as usize
    }

    /// The places of its ends.
    pub(super) fn ends(&self) -> [V3; 2] {
        self.piece.ends
    }

    /// Whether every step with it gives a number ([`is_certain`]).
    pub(super) fn is_certain(&self) -> bool {
        self.bound.is_there()
    }

    /// This piece where every step with it gives a number. One that is shorter than the last digit of the way there from the
    /// eye, as in a stroke that is nearly a point, has its ends in one place. None for any other one.
    pub(super) fn or_a_point(&self, rays: &Rays) -> Option<Tube> {
        if self.is_certain() {
            return Some(self.clone());
        }
        let ([place, other], widths) = (self.piece.ends, self.piece.widths);
        let away = vector::minus(place, rays.view.eye).map(f32::abs);
        let digit = away[0].max(away[1]).max(away[2]) * (f32::EPSILON / 2.0);
        let along = vector::minus(other, place);
        if !is_short(place, other) || along.iter().any(|x| x.abs() > digit) {
            return None;
        }
        let point = Piece {
            ends: [place; 2],
            widths,
        };
        Some(Tube::of(point, rays)).filter(Tube::is_certain)
    }

    /// How wide it is where it is widest.
    pub(super) fn widest(&self) -> f64 {
        let [a, b] = self.piece.widths;
        f64::from(a.abs().max(b.abs()))
    }

    /// How far a ray through a probe lies at most from the one through the middle of its texel, as deep as it lies.
    pub(super) fn apart(&self) -> f64 {
        self.bound.apart()
    }

    /// The same as wide as this everywhere; none where not every step with it gives a number.
    pub(super) fn as_wide_as(&self, width: f64, rays: &Rays) -> Option<Tube> {
        let piece = Piece {
            widths: [width as f32; 2],
            ..self.piece
        };
        Some(Tube::of(piece, rays)).filter(Tube::is_certain)
    }

    /// What the ray through the middle of a texel says of the probes of this texel.
    pub(super) fn certain(&self, view: &View, middle: V3) -> Option<Certain> {
        self.bound.certain(&self.piece, view, middle)
    }

    /// What the ray through the middle of a tile of so many texels to each side says of the probes of the tile.
    pub(super) fn of_a_tile(&self, rays: &Rays, side: usize) -> impl Fn(V3) -> Option<Certain> {
        let (_, bound) = bound_for(&self.piece, rays, side);
        let (piece, view) = (self.piece, rays.view);
        move |middle| bound.certain(&piece, &view, middle)
    }

    /// Its ends, each with its width, and what is certain of it for one who computes in binary32
    /// ([`Bound::in_binary32`]).
    pub(super) fn numbers(&self, view: &View) -> [f32; 11] {
        let ([[ax, ay, az], [bx, by, bz]], [wide_a, wide_b]) = (self.piece.ends, self.piece.widths);
        let [beyond, apart, more] = self.bound.in_binary32(&self.piece, view);
        [ax, ay, az, wide_a, bx, by, bz, wide_b, beyond, apart, more]
    }

    /// Whether a ray meets it (DRAW-53).
    pub(super) fn meets(&self, view: &View, ray: V3) -> bool {
        self.piece.least(&self.fixed.gap(ray), view, ray).gap <= 0.0
    }

    /// Whether the least gap of a ray is so near 0 that it may have another sign where the places are off by at most `off` of
    /// their size, as in [`Tube::or_a_point`].
    pub(super) fn is_near_the_edge(&self, view: &View, ray: V3, off: f64) -> bool {
        let gap = f64::from(self.piece.least(&self.fixed.gap(ray), view, ray).gap);
        let [a, b] = self.piece.ends;
        let sizes = a
            .iter()
            .chain(&b)
            .chain(&view.eye)
            .map(|x| f64::from(x.abs()))
            .sum::<f64>();
        let half = f64::from(self.piece.widths[0].abs().max(self.piece.widths[1].abs())) / 2.0;
        let off = (sizes + half) * off;
        gap.is_nan() || gap.abs() <= off * (2.0 * half + off)
    }

    /// The least depth of a point of the tube on a ray that meets it (DRAW-72, ADR-0094 P21).
    pub(super) fn depth(&self, view: &View, ray: V3) -> Option<f32> {
        let gap = self.fixed.gap(ray);
        let least = self.piece.least(&gap, view, ray);
        if least.gap.is_nan() || least.gap > 0.0 {
            return None;
        }
        let begins = |s| self.piece.at(view, ray, s, view.near) <= 0.0;
        let inside = if gap.ss > 0.0 {
            begins(gap.nearest(view.near))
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
            let (to, half) = (vector::minus(end, view.eye), width * 0.5);
            let one = vector::dot(to, to) - half * half;
            roots(gap.tt, -vector::dot(to, ray), one)
                .into_iter()
                .flatten()
                .for_each(&mut found);
        }
        if gap.ss > 0.0 {
            let product = |a, b, c, d| a * b - c * d;
            let p = product(gap.ss, gap.tt, gap.st, gap.st);
            let q = product(gap.ss, gap.t, gap.st, gap.s);
            let r = product(gap.ss, gap.one, gap.s, gap.s);
            for t in roots(p, q, r).into_iter().flatten() {
                if (0.0..=1.0).contains(&gap.on_line(t)) {
                    found(t);
                }
            }
        }
        Some(depth)
    }

    /// Where on the piece its centre line comes nearest to a point, and the squared distance (DRAW-66,
    /// ADR-0094 P22 no. 10).
    pub(super) fn nearest_to(&self, point: V3) -> (f32, f32) {
        let [a, b] = self.piece.ends;
        let along = vector::minus(b, a);
        let square = vector::dot(along, along);
        let s = if square == 0.0 {
            0.0
        } else {
            let of = vector::dot(vector::minus(point, a), along);
            clamp(of / square, 0.0, 1.0)
        };
        let apart = vector::minus(vector::between(a, b, s), point);
        (vector::dot(apart, apart), s)
    }

    /// Where the centre line comes nearest to a ray: the squared distance, the place on the piece and
    /// the depth on the ray (DRAW-68).
    pub(super) fn nearest_to_ray(&self, view: &View, ray: V3) -> (f32, f32, f32) {
        let line = Piece {
            widths: [0.0; 2],
            ..self.piece
        };
        let least = line.least(&line.fixed(view).gap(ray), view, ray);
        (least.gap, least.s, least.t)
    }
}

#[cfg(test)]
mod tests {
    use super::roots;

    /// How often p·t² + 2q·t + r is 0, and that it is 0 there.
    fn zeros([p, q, r]: [f32; 3]) -> usize {
        let found: Vec<f32> = roots(p, q, r).into_iter().flatten().collect();
        for &t in &found {
            let rest = p * t * t + 2.0 * q * t + r;
            assert!(rest.abs() < 1e-3, "{rest} at {t} of {p} {q} {r}");
        }
        assert!(found.len() < 2 || found[0] != found[1], "{found:?}");
        found.len()
    }

    #[test]
    fn a_root_is_where_it_is_0() {
        let two = [[1.0, 2.0, 3.0], [-0.5, 3.0, 2.0], [2.0, 0.0, -8.0]];
        let one = [[0.0, 2.0, 3.0], [0.0, -0.25, 1.0]];
        let none = [[1.0, 1.0, 3.0], [0.0, 0.0, 1.0]];
        assert_eq!(two.map(zeros), [2; 3]);
        assert_eq!(one.map(zeros), [1; 2]);
        assert_eq!(none.map(zeros), [0; 2]);
    }
}
