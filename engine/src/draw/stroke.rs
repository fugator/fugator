//! A stroke as the camera sees it (DRAW-63): the tubes around its straight pieces, together one thing
//! with one depth (DRAW-72), and what `:fragment` learns of it where a ray passes (DRAW-65).

use super::curve::{Point, share};
use super::tree::Tree;
use super::tube::Tube;
use super::vector::{self, V3};
use super::view::{MIDDLE, Rays};

/// The points of a stroke in the world, after `:grow` and `:offset`, and their tubes.
#[derive(Clone, Debug)]
pub(crate) struct Stroke {
    points: Vec<Point>,
    pub(super) tubes: Vec<Tube>,
    /// Where they lie, if every step with them gives a number.
    tree: Option<Tree>,
    /// The length of the whole curve, before `:grow` ended it.
    whole: f32,
}

/// The place on the centre line of a stroke that belongs to a ray: the straight piece, where on it, and
/// the point of the ray towards which the normal stands (DRAW-66, DRAW-68).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Passed {
    piece: usize,
    s: f32,
    at: V3,
}

impl Stroke {
    pub(crate) fn new(points: Vec<Point>, whole: f32, rays: &Rays) -> Stroke {
        let pairs = points.windows(2);
        let tubes: Vec<Tube> = pairs
            .map(|pair| Tube::new(&pair[0], &pair[1], rays))
            .collect();
        let tree = Tree::new(&tubes);
        Stroke {
            points,
            tubes,
            tree,
            whole,
        }
    }

    /// The place on its centre line that belongs to the ray through the middle of a texel. None for a
    /// stroke without a piece.
    pub(super) fn passed(&self, texel: [usize; 2], rays: &Rays) -> Option<Passed> {
        let Some(tree) = &self.tree else {
            return self.passed_by_each(texel, rays);
        };
        let view = &rays.view;
        let ray = rays.ray(texel, MIDDLE);
        let (mut first, mut least) = (0, None);
        for piece in tree.at(&self.tubes, texel) {
            match self.tubes[piece].depth(view, ray) {
                Some(depth) if least.is_none_or(|least| depth < least) => {
                    (first, least) = (piece, Some(depth));
                }
                None if least.is_none() => first = piece,
                _ => {}
            }
        }
        Some(if let Some(depth) = least {
            let at = view.point(ray, depth);
            let (piece, s) = tree.nearest_to(&self.tubes, first, at);
            Passed { piece, s, at }
        } else {
            let (piece, (s, depth)) = tree.nearest_to_ray(&self.tubes, first, (view, ray));
            Passed {
                piece,
                s,
                at: view.point(ray, depth),
            }
        })
    }

    /// The same, asking each piece.
    pub(super) fn passed_by_each(&self, texel: [usize; 2], rays: &Rays) -> Option<Passed> {
        let view = &rays.view;
        let ray = rays.ray(texel, MIDDLE);
        let tubes = || self.tubes.iter().enumerate();
        let depths = tubes().filter_map(|(_, tube)| tube.depth(view, ray));
        // The depth where the ray meets the stroke is the least of its tubes (DRAW-72).
        if let Some(depth) = depths.reduce(|a, b| if b < a { b } else { a }) {
            let at = view.point(ray, depth);
            let near = tubes().map(|(piece, tube)| (tube.nearest_to(at), piece));
            let ((_, s), piece) = near.reduce(|a, b| if b.0.0 < a.0.0 { b } else { a })?;
            return Some(Passed { piece, s, at });
        }
        let near = tubes().map(|(piece, tube)| (tube.nearest_to_ray(view, ray), piece));
        let ((_, s, depth), piece) = near.reduce(|a, b| if b.0.0 < a.0.0 { b } else { a })?;
        Some(Passed {
            piece,
            s,
            at: view.point(ray, depth),
        })
    }

    /// Its colour, if it has only one.
    pub(super) fn one_color(&self) -> Option<[f32; 4]> {
        let first = self.points.first()?.color;
        let mut others = self
            .points
            .iter()
            .map(|point| point.color.map(f32::to_bits));
        let is_one = others.all(|other| other == first.map(f32::to_bits));
        (is_one && vector::is_finite(first)).then_some(first)
    }

    /// For each of its points the colour there and the length of the way to it; none where one is not finite.
    pub(super) fn colors_and_lengths(&self) -> Option<Vec<[f32; 5]>> {
        let points = self.points.iter().map(|point| {
            let [r, g, b, a] = point.color;
            let numbers = [r, g, b, a, point.length];
            vector::is_finite(numbers).then_some(numbers)
        });
        points.collect()
    }

    /// The length of the whole curve.
    pub(super) fn whole(&self) -> f32 {
        self.whole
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
