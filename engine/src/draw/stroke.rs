//! A stroke as the camera sees it (DRAW-63): the tubes around its straight pieces, together one thing
//! with one depth (DRAW-72), and what `:fragment` learns of it where a ray passes (DRAW-65).

use super::curve::{Point, share};
use super::tube::Tube;
use super::vector::{self, V3};
use super::view::{MIDDLE, Rays, View};

/// The points of a stroke in the world, after `:grow` and `:offset`, and their tubes.
#[derive(Clone, Debug)]
pub(crate) struct Stroke {
    points: Vec<Point>,
    pub(super) tubes: Vec<Tube>,
    /// The length of the whole curve, before `:grow` ended it.
    whole: f32,
}

/// The place on the centre line of a stroke that belongs to a ray: the straight piece, where on it, and
/// the point of the ray towards which the normal stands (DRAW-66, DRAW-68).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Passed {
    piece: usize,
    s: f32,
    at: V3,
}

impl Stroke {
    pub(crate) fn new(points: Vec<Point>, whole: f32, rays: &Rays) -> Stroke {
        let tubes = points
            .windows(2)
            .map(|pair| Tube::new(&pair[0], &pair[1], rays))
            .collect();
        Stroke {
            points,
            tubes,
            whole,
        }
    }

    /// The depth where the ray through a probe of a texel meets it, the least of its tubes.
    pub(super) fn depth(&self, texel: [usize; 2], view: &View, ray: V3) -> Option<f32> {
        let [column, row] = texel;
        let there = self
            .tubes
            .iter()
            .filter(|t| t.columns.contains(&column) && t.rows.contains(&row));
        there
            .filter_map(|tube| tube.depth(view, ray))
            .reduce(|a, b| if b < a { b } else { a })
    }

    /// The place on its centre line that belongs to the ray through the middle of a texel. None for a
    /// stroke without a piece.
    pub(crate) fn passed(&self, texel: [usize; 2], rays: &Rays) -> Option<Passed> {
        let view = &rays.view;
        let ray = rays.ray(texel, MIDDLE);
        let tubes = self.tubes.iter().enumerate();
        if let Some(depth) = self.depth(texel, view, ray) {
            let at = view.point(ray, depth);
            let near = tubes.map(|(piece, tube)| (tube.nearest_to(at), piece));
            let ((_, s), piece) = near.reduce(|a, b| if b.0.0 < a.0.0 { b } else { a })?;
            return Some(Passed { piece, s, at });
        }
        let near = tubes.map(|(piece, tube)| (tube.nearest_to_ray(view, ray), piece));
        let ((_, s, depth), piece) = near.reduce(|a, b| if b.0.0 < a.0.0 { b } else { a })?;
        Some(Passed {
            piece,
            s,
            at: view.point(ray, depth),
        })
    }

    fn point(&self, passed: &Passed) -> Point {
        self.points[passed.piece].toward(&self.points[passed.piece + 1], passed.s)
    }

    /// The colour of the stroke there (DRAW-65).
    pub(crate) fn color(&self, passed: &Passed) -> [f32; 4] {
        self.point(passed).color
    }

    /// The share of the length of the whole curve up to there (DRAW-66).
    pub(crate) fn share(&self, passed: &Passed) -> f32 {
        share(self.point(passed).length, self.whole)
    }

    /// The direction from the centre line to the point of the ray (DRAW-67).
    pub(crate) fn normal(&self, passed: &Passed) -> V3 {
        let on_line = self.point(passed).place;
        vector::unit_or_zero(vector::minus(passed.at, on_line))
    }
}
