//! What is certain of the tube of a straight piece (`tube.rs`) in spite of all rounding: which texels it does not reach,
//! and which texels it covers with all their probes. Who asks here first asks for each probe only at its edge.
//!
//! The numbers here are of binary64. What they are off by is far less than what the bounds leave, which stand for the
//! steps in binary32 that they spare.

use std::ops::Range;

use super::tube::Piece;
use super::vector::{self, V3};
use super::view::{Rays, View};

type Exact = [f64; 3];

/// What holds for all probes of a texel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Certain {
    /// No ray through one of them meets the tube.
    Outside,
    /// Each of these rays meets it.
    Inside,
}

/// How near the ray through the middle of a texel comes to the centre line of a piece where something is certain of its
/// probes. Rounded so that less is certain and not more.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bound {
    /// The square of the distance beyond which no probe is met.
    beyond: f32,
    /// How far apart the rays of a texel are at most, at the depths where the tube lies.
    apart: f32,
    /// By how much the square of half the width must be more than that of the distance.
    more: f32,
}

/// What [`is_certain`] asks for: bounds of the places and widths, of the depths, of the parts of a ray, and the
/// least square of the length of a piece that is not a point.
const PLACES: f32 = 16384.0;
const DEPTHS: f32 = 1048576.0;
const SLOPES: f64 = 64.0;
const SQUARE: f32 = 1.0 / 1208925819614629174706176.0;

/// How far the rays of a texel may lie apart at depth 1 where one of them speaks for all ([`slack`]).
const NEAR_ONE_ANOTHER: f64 = 1.0 / 20.0;

/// What the bounds of all pieces for the rays of one target have in common.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sight {
    /// The directions by which the products with a point give its parts along the view, to the right and up:
    /// these three are at right angles only as far as their steps were exact. None where they hardly span
    /// the space. With each how long it is.
    dual: Option<[(Exact, f64); 3]>,
    /// A bound of the parts of the rays.
    slopes: f64,
    /// How far apart the rays through two texels beside each other are at depth 1, to the side and up together.
    of_a_texel: f64,
}

impl Sight {
    pub(super) fn new(view: &View, [width, height]: [usize; 2], aspect: f32) -> Sight {
        let [f, r, u] = [view.forward, view.right, view.up].map(exact);
        let across = [cross(r, u), cross(u, f), cross(f, r)];
        let whole = dot(f, across[0]);
        let dual = (whole.abs() >= 0.5).then(|| across.map(|v| v.map(|x| x / whole)));
        let texel = |unit: V3, side: usize| length(exact(unit)) * f64::from(view.k) / side as f64;
        Sight {
            dual: dual.map(|dual| dual.map(|v| (v, length(v)))),
            slopes: 1.0 + f64::from(view.k) * (1.0 + f64::from(aspect)) / 2.0,
            of_a_texel: texel(view.right, width) * f64::from(aspect) + texel(view.up, height),
        }
    }

    /// How far the ray through a probe can lie from that through the middle of its texel, or of its tile of so many texels
    /// to each side, at depth 1.
    fn apart(&self, side: usize) -> f64 {
        // Each probe lies at most three eighths of a texel from the middle of its texel to each side, as far as its steps
        // were exact.
        let farthest = (side as f64 - 1.0) / 2.0 + 0.375;
        farthest * self.of_a_texel * 1.001 + self.slopes / 262144.0
    }
}

/// Whether every step to the least gap of a piece gives a number, for every ray of a target: only then [`bound`]
/// can say which rays do not meet it.
///
/// No sum and no product comes near the largest `Float`: places go up to 2¹⁴, depths to 2²⁰, the parts
/// of a ray to 2⁶. What remains are the divisions. That by tt is one by the square of a ray whose part
/// along the view is about 1. The others are by ss and by ss·tt − st², only where these are above 0;
/// with l the length of the piece, at least 2⁻⁴⁰, and e that of the ray, both are differences of two
/// rounded numbers, so ss is at least 2⁻²⁴·l² and the second at least 2⁻⁴⁹·l²·e². What is divided is
/// at most 2²⁸·l in the first case, and 2¹⁹·l·e² or 2¹⁹·l²·e in the second, as half the growth of the
/// width is below l where ss is above 0. So no quotient reaches 2¹¹⁰. Two places that differ only in their last digits are
/// that far apart where the places are not below 2⁻¹⁶: as in a stroke whose points all lie in one place.
pub(super) fn is_certain(piece: &Piece, rays: &Rays) -> bool {
    let view = &rays.view;
    let [a, b] = piece.ends;
    let mut places = a.iter().chain(&b).chain(&view.eye).chain(&piece.widths);
    let sight = &rays.sight;
    if !places.all(|x| x.abs() <= PLACES)
        || ![view.near, view.far].iter().all(|x| x.abs() <= DEPTHS)
        || sight.slopes.is_nan()
        || sight.slopes > SLOPES
        || sight.dual.is_none()
    {
        return false;
    }
    let along = vector::minus(b, a);
    let square = vector::dot(along, along);
    square == 0.0 || square >= SQUARE
}

fn exact(of: V3) -> Exact {
    of.map(f64::from)
}

fn dot(a: Exact, b: Exact) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Exact, b: Exact) -> Exact {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length(of: Exact) -> f64 {
    dot(of, of).sqrt()
}

/// The next number of binary32 that is not below this one.
fn up(x: f64) -> f32 {
    let near = x as f32;
    if f64::from(near) < x {
        near.next_up()
    } else {
        near
    }
}

/// The sum of the sizes of the parts.
fn size(of: V3) -> f64 {
    of.iter().map(|x| f64::from(x.abs())).sum()
}

/// The columns and the rows of the texels outside of which no ray meets a piece, in spite of all
/// rounding: those of the two balls around its ends, both as wide as the wider one and a little wider,
/// and of all that lies between them. And what the middle of a texel says of its probes.
pub(super) fn bound(piece: &Piece, rays: &Rays) -> ([Range<usize>; 2], Bound) {
    let Some(lies) = Lies::of(piece, rays) else {
        return ([0..rays.width, 0..rays.height], Bound::NONE);
    };
    (lies.texels(rays), lies.bound(piece, rays, 1))
}

/// What the middle of a tile of so many texels to each side says of all probes in it.
pub(super) fn bound_of_a_tile(piece: &Piece, rays: &Rays, side: usize) -> Bound {
    let lies = Lies::of(piece, rays);
    lies.map_or(Bound::NONE, |lies| lies.bound(piece, rays, side))
}

/// Where a piece lies for a view, with all that the rounding of the steps to it can move.
struct Lies {
    /// Half its width where it is widest, and with what is lost.
    half: f64,
    wide: f64,
    /// The sizes of the places of its ends and the eye, all together.
    sizes: f64,
    /// Of each end how deep it lies, how far to the right and how far up.
    parts: [Exact; 2],
    /// How far the ball around an end reaches in each of these directions.
    reaches: Exact,
    /// The least and the greatest depth.
    near: f64,
    far: f64,
}

impl Lies {
    fn of(piece: &Piece, rays: &Rays) -> Option<Lies> {
        let (view, dual) = (&rays.view, rays.sight.dual?);
        let [a, b] = piece.ends;
        let half = f64::from(piece.widths[0].abs().max(piece.widths[1].abs())) / 2.0;
        let sizes = size(a) + size(b) + size(view.eye);
        // Each step is off by at most 2⁻²⁴ of what it computes with, and below 2⁻⁷⁵ a square is lost.
        let off = (sizes + half) * rays.sight.slopes / 262144.0 + 1e-21;
        let wide = half + off;
        let reaches = dual.map(|(_, length)| wide * length);
        let parts = piece.ends.map(|end| {
            let to = from_eye(view, end);
            dual.map(|(v, _)| dot(v, to))
        });
        Some(Lies {
            half,
            wide,
            sizes,
            parts,
            reaches,
            near: parts[0][0].min(parts[1][0]) - reaches[0],
            far: parts[0][0].max(parts[1][0]) + reaches[0],
        })
    }

    fn is_behind(&self, rays: &Rays) -> bool {
        self.far < f64::from(rays.view.near)
    }

    fn bound(&self, piece: &Piece, rays: &Rays, side: usize) -> Bound {
        if self.is_behind(rays) {
            return Bound::NOWHERE;
        }
        let view = &rays.view;
        let spread = rays.sight.apart(side);
        // A point of a ray is as deep as it is far along the ray, but for the rounding of its direction.
        let apart = spread * self.far * 1.001;
        let is_between =
            self.near > f64::from(view.near) * 1.001 && self.far * 1.001 < f64::from(view.far);
        Bound {
            beyond: up((self.wide + apart) * (self.wide + apart) * 1.000001),
            apart: up(apart),
            more: match is_between && spread <= NEAR_ONE_ANOTHER {
                true => up(2.0 * self.half * slack(piece, view, self.half, self.sizes)),
                false => f32::INFINITY,
            },
        }
    }

    fn texels(&self, rays: &Rays) -> [Range<usize>; 2] {
        if self.is_behind(rays) {
            return [0..0, 0..0];
        }
        let sides = [rays.width, rays.height];
        let k = f64::from(rays.view.k);
        let scales = [k * f64::from(rays.aspect), -k];
        if self.near <= 0.0 || scales.iter().any(|scale| scale.abs() < 1e-20) {
            return sides.map(|side| 0..side);
        }
        std::array::from_fn(|n| {
            let (mut least, mut greatest) = (f64::INFINITY, f64::NEG_INFINITY);
            let reach = self.reaches[n + 1];
            for part in &self.parts {
                for beside in [part[n + 1] - reach, part[n + 1] + reach] {
                    for deep in [part[0] - self.reaches[0], part[0] + self.reaches[0]] {
                        let place = 0.5 + beside / deep / scales[n];
                        (least, greatest) = (least.min(place), greatest.max(place));
                    }
                }
            }
            texels(least, greatest, sides[n])
        })
    }
}

/// A piece as its bound asks for it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stands {
    /// The way from the eye to its start, and from there to its end, with the square of the length of that.
    to: Exact,
    along: Exact,
    square: f64,
    widths: [f64; 2],
}

impl Stands {
    pub(super) fn of(piece: &Piece, view: &View) -> Stands {
        let [to, end] = piece.ends.map(|end| from_eye(view, end));
        let along: Exact = std::array::from_fn(|n| end[n] - to[n]);
        Stands {
            to,
            along,
            square: dot(along, along),
            widths: piece.widths.map(f64::from),
        }
    }
}

fn from_eye(view: &View, point: V3) -> Exact {
    std::array::from_fn(|n| f64::from(point[n]) - f64::from(view.eye[n]))
}

/// How much nearer to the centre line than half the width a ray must come somewhere on the piece, so that the least gap
/// that `tube.rs` computes for it is at most 0; infinite where this is not known.
///
/// Let u be 2⁻²⁴, A the way from the eye to the start of the piece, L the piece, d the ray, and g half the growth of
/// the width. With g² at most a quarter of L², ss is at least 3/4 of L². Of the middle ray m of the texel
/// [`Bound::certain`] asks that (L·m)² is at most 1/8 of L²m²; m is at least about 1 long, and d at most 1/20 from it,
/// so L·d is at most (0.354 + 0.05) / 0.95 of |L||d|, and st² at most a quarter of ss·tt. With half the width at most
/// as long as A, ss·tt − st² is at least 9/16 of L²d². The six numbers of the gap are off by at most
/// 8uL², 4u|L||d|, 3ud², 9u|A||L| and 4u|A||d|, so the hollow by at most 150u|A| + 86u|L| + 43u·half on its way along
/// the piece and the ray together. The gap is the least there: at a place so far away it is that of a distance and a
/// half width that are off by no more each. Where the hollow lies beyond an end of the piece, or seems to, the least on
/// the ray through this end is off by less, and `near` and `far` are not reached. The places themselves are off by
/// 4u of the sizes of the ends and the eye.
fn slack(piece: &Piece, view: &View, half: f64, sizes: f64) -> f64 {
    let [to, end] = piece.ends.map(|end| from_eye(view, end));
    let along: Exact = std::array::from_fn(|n| end[n] - to[n]);
    let grows = (f64::from(piece.widths[1]) - f64::from(piece.widths[0])) / 2.0;
    let is_known =
        4.01 * grows * grows <= dot(along, along) && dot(along, along) > 0.0 && half <= length(to);
    match is_known {
        true => (512.0 * (length(to) + length(along) + half) + 16.0 * sizes) / 16777216.0 + 1e-21,
        false => f64::INFINITY,
    }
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

impl Bound {
    /// Nothing is certain.
    pub(super) const NONE: Bound = Bound {
        beyond: f32::INFINITY,
        apart: f32::INFINITY,
        more: f32::INFINITY,
    };

    /// No ray meets the piece.
    const NOWHERE: Bound = Bound {
        beyond: -1.0,
        ..Bound::NONE
    };

    /// Whether there is one.
    pub(super) fn is_there(&self) -> bool {
        self.beyond.is_finite()
    }

    /// How far apart the rays of a texel are at most where the tube lies; 0 where no ray comes there.
    pub(super) fn apart(&self) -> f64 {
        match self.apart.is_finite() {
            true => f64::from(self.apart),
            false => 0.0,
        }
    }

    /// The same for one who computes [`Bound::certain`] in binary32: its steps move a place by less than `off` more, and
    /// half a width by less than 2⁻²² of itself. All three numbers are finite.
    pub(super) fn in_binary32(&self, piece: &Piece, view: &View) -> [f32; 3] {
        let [a, b] = piece.ends;
        let half = f64::from(piece.widths[0].abs().max(piece.widths[1].abs())) / 2.0;
        let off = (size(a) + size(b) + size(view.eye) + half) / 1048576.0;
        let beyond = match self.beyond < 0.0 {
            true => -1.0,
            false => (f64::from(self.beyond).sqrt() + off).powi(2) * 1.000001,
        };
        let more = f64::from(self.more) + 2.0 * half * off + half * half / 2097152.0;
        [beyond, f64::from(self.apart) + off, more].map(|of| up(of).min(f32::MAX))
    }

    /// What the ray through the middle of a texel says of all rays through it.
    ///
    /// Where one of these meets the tube, it comes as near to the centre line as `wide` in [`bound`], and the ray through
    /// the middle is at most `apart` farther away at that depth. Where the middle is nearer to a point of the centre line
    /// than half the width there by more than `apart` and the slack, so is each of the others by more than the slack.
    #[inline(always)]
    pub(super) fn certain(&self, piece: &Stands, [x, y, z]: V3) -> Option<Certain> {
        self.certain_along(piece, x, y, z)
    }

    /// The three numbers of the ray come one by one, so they stay in registers. From memory, where they have just been
    /// written, two of them would be read at once, and the processor waits for that: it takes half as long again.
    fn certain_along(&self, piece: &Stands, x: f32, y: f32, z: f32) -> Option<Certain> {
        if !self.is_there() {
            return None;
        }
        let ray = exact([x, y, z]);
        let square = dot(ray, ray);
        // The distances from the ray, as long as the ray.
        let (from, way) = (cross(piece.to, ray), cross(piece.along, ray));
        let ways = dot(way, way);
        let s = match ways > 0.0 {
            true => (-dot(from, way) / ways).clamp(0.0, 1.0),
            false => 0.0,
        };
        let nearest: Exact = std::array::from_fn(|n| from[n] + s * way[n]);
        let distance = dot(nearest, nearest) / square;
        if distance > f64::from(self.beyond) {
            return Some(Certain::Outside);
        }
        let [a, b] = piece.widths;
        let half = (a + (b - a) * s) / 2.0;
        let room = half * half - f64::from(self.more);
        // The piece stands across the ray, far from along it, and so it does across the others.
        let is_across = 8.0 * dot(piece.along, ray).powi(2) <= piece.square * square;
        if room > 0.0 && is_across {
            let within = room.sqrt() - f64::from(self.apart);
            if within > 0.0 && distance < within * within {
                return Some(Certain::Inside);
            }
        }
        None
    }
}
