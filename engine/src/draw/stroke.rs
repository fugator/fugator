//! A stroke as the camera sees it (DRAW-63): the tubes around its straight pieces, together one thing
//! with one depth (DRAW-72), and what `:fragment` learns of it where a ray passes (DRAW-65).

use std::sync::OnceLock;

use super::curve::{Point, share};
use super::tree::Tree;
use super::tube::Tube;
use super::turns::{each, parts};
use super::vector::{self, V3};
use super::view::{MIDDLE, Rays};

/// The points of a stroke in the world, after `:grow` and `:offset`, and their tubes.
#[derive(Clone, Debug)]
pub(crate) struct Stroke {
    points: Vec<Point>,
    pub(super) tubes: Vec<Tube>,
    /// Where they lie, if every step with them gives a number. It is there once somebody has asked for it: where a device
    /// draws, nobody does.
    tree: OnceLock<Option<Tree>>,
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

/// So many pieces are worth a thread.
const FOR_A_THREAD: usize = 256;

/// So many pieces of a stroke one thread builds at once: all of most strokes.
const AT_ONCE: usize = 1024;

/// The colour of all these points, if they have only one.
pub(crate) fn one_color(points: &[Point]) -> Option<[f32; 4]> {
    let first = points.first()?.color;
    let mut others = points.iter().map(|point| point.color.map(f32::to_bits));
    let is_one = others.all(|other| other == first.map(f32::to_bits));
    (is_one && vector::is_finite(first)).then_some(first)
}

impl Stroke {
    /// The stroke through these points, on a curve as long as this.
    #[cfg(test)]
    pub(super) fn new(points: Vec<Point>, whole: f32, rays: &Rays) -> Stroke {
        let mut one = Stroke::all(vec![(points, whole)], rays, 1);
        one.pop().expect("it is there")
    }

    /// The strokes through these points, each on a curve as long as this, with so many threads at most.
    pub(crate) fn all(of: Vec<(Vec<Point>, f32)>, rays: &Rays, threads: usize) -> Vec<Stroke> {
        let pieces = |points: &[Point]| points.len().saturating_sub(1);
        let turns = of.iter().flat_map(|(points, _)| {
            let parts = parts(pieces(points), AT_ONCE);
            parts.map(|part| &points[part.start..=part.end])
        });
        let turns: Vec<&[Point]> = turns.collect();
        let all: usize = of.iter().map(|(points, _)| pieces(points)).sum();
        let tubes = |points: &[Point]| -> Option<Vec<Tube>> {
            let pairs = points.windows(2);
            Some(pairs.map(|of| Tube::new(&of[0], &of[1], rays)).collect())
        };
        let tubes = each(turns, threads.min(all / FOR_A_THREAD + 1), tubes);
        let mut tubes = tubes.expect("each has its pieces").into_iter();
        let strokes = of.into_iter().map(|(points, whole)| {
            let parts = pieces(&points).div_ceil(AT_ONCE);
            let mut of_it = tubes.by_ref().take(parts);
            let mut first = of_it.next().unwrap_or_default();
            of_it.for_each(|others| first.extend(others));
            Stroke {
                points,
                tubes: first,
                tree: OnceLock::new(),
                whole,
            }
        });
        strokes.collect()
    }

    /// The place on its centre line that belongs to the ray through the middle of a texel. None for a
    /// stroke without a piece.
    pub(super) fn passed(&self, texel: [usize; 2], rays: &Rays) -> Option<Passed> {
        let Some(tree) = self.tree.get_or_init(|| Tree::new(&self.tubes)) else {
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
        one_color(&self.points)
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

#[cfg(test)]
mod tests {
    use super::super::paint::{Blend, Shape};
    use super::super::sheet::{Drawn, FOR_THE_DEVICE, Values};
    use super::super::view::View;
    use super::*;

    /// Also where a stroke has so many pieces that several threads share them, and where it changes its colour.
    #[test]
    fn several_threads_build_as_one_does() {
        let rays = Rays::new(View::CANVAS, 640, 360);
        let point = |n: usize| {
            let angle = n as f32 * 0.7;
            Point {
                place: [angle.sin(), (1.3 * angle).cos(), 0.0],
                width: 0.03,
                color: [1.0, 0.5, 0.0, 1.0],
                length: 0.0,
            }
        };
        let lengths = [2, AT_ONCE + 1, 1, 3 * AT_ONCE, 0, 5];
        let mut points = lengths.map(|length| {
            let points: Vec<Point> = (0..length).map(point).collect();
            (points, length as f32)
        });
        points[1].0[0].color[2] = 1.0;
        let built = |threads: usize| Stroke::all(points.to_vec(), &rays, threads);
        let strokes = built(1);
        let pieces = strokes.iter().map(|of| of.tubes.len());
        assert_eq!(
            pieces.collect::<Vec<_>>(),
            [1, AT_ONCE, 0, 3 * AT_ONCE - 1, 0, 4]
        );
        let whole: Vec<f32> = strokes.iter().map(Stroke::whole).collect();
        assert_eq!(whole, lengths.map(|length| length as f32));
        let sheet = |strokes: Vec<Stroke>, threads: usize| {
            let shapes: Vec<Shape> = strokes
                .into_iter()
                .map(|stroke| Shape::Strokes(vec![stroke]))
                .collect();
            let drawn = Drawn {
                rays: &rays,
                shapes: &shapes,
                values: Values::OfTheStrokes,
                blend: Blend::Over,
                before: &[Some(0); 4],
                has_depths: false,
                asks_the_middle: false,
                changes: None,
                has_colors: false,
                there: 0,
            };
            let sheet = drawn.sheet(threads).expect("it is not too much");
            // The words before those of the device say where the lists begin and end: they are so long that several
            // threads write them.
            let long = sheet.words[FOR_THE_DEVICE - 1] - sheet.words[FOR_THE_DEVICE - 2];
            assert!(long > 1 << 17, "{long}");
            sheet.words
        };
        assert_eq!(format!("{strokes:?}"), format!("{:?}", built(4)));
        assert_eq!(sheet(strokes, 1), sheet(built(4), 4));
    }
}
