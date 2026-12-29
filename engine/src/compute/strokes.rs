//! What `draw-strokes` draws (`77-draw`): the curves of the elements of a collection as strokes, those with the same
//! `id` as one (DRAW-58).

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use super::draw::ascending;
use super::fragment::Hits;
use super::spatial::placed;
use super::vertex::{between, in_the_plane, names_of_a_stroke_point, numbers, places, vectors};
use crate::column::Data;
use crate::draw::{self, Band, Cuts, Hit, Passed, Point, Rays, Shape, Stroke};
use crate::library::Vector;
use crate::scope::Says;

/// The slots, in the order in which one needs what the others give; last that of a pixel.
pub(super) const SLOTS: [Says; 9] = [
    Says::Order,
    Says::Id,
    Says::Curve,
    Says::Width,
    Says::Color,
    Says::Grow,
    Says::Offset,
    Says::Pose,
    Says::Fragment,
];

/// How many plain values it takes to place a point, beside what stands for its element: the point, the pose and
/// where it lies then.
const A_PLACED_POINT: usize = 3 + 8 + 3;

pub(super) struct Strokes {
    /// The elements in the order in which they are drawn, and how many they are.
    elements: Data,
    count: usize,
    /// The elements of each stroke, by their numbers.
    groups: Vec<Vec<usize>>,
    curves: Option<Data>,
    widths: Option<Data>,
    /// Those elements that have a curve with a full piece whose points are finite; the others draw nothing (DRAW-11,
    /// FINITE-21).
    whole: Vec<usize>,
    /// The points of each of these, and the length of its whole curve.
    points: Vec<(Vec<Point>, f32)>,
}

/// Strokes once all slots but `:fragment` have answered, to tell whether others are the same.
pub(super) struct Stroked {
    groups: Vec<Vec<usize>>,
    whole: Vec<usize>,
    /// Of each curve how many points it has, and the bits of its length.
    curves: Vec<(usize, u32)>,
    points: Vec<Point>,
}

impl Stroked {
    pub(super) fn is_of(&self, strokes: &Strokes) -> bool {
        let points = strokes.points.iter().flat_map(|(points, _)| points);
        self.whole == strokes.whole
            && self.curves.iter().copied().eq(strokes.curves_cut_up())
            && self.groups == strokes.groups
            && self.points.iter().zip(points).all(|(a, b)| a.is(b))
    }
}

impl Strokes {
    pub(super) fn stroked(&self) -> Stroked {
        let points = self.points.iter().map(|(points, _)| &points[..]);
        Stroked {
            groups: self.groups.clone(),
            whole: self.whole.clone(),
            curves: self.curves_cut_up().collect(),
            points: points.collect::<Vec<_>>().concat(),
        }
    }

    /// About how many plain values [`Self::stroked`] takes.
    pub(super) fn size(&self) -> usize {
        let points: usize = self.points.iter().map(|(points, _)| points.len()).sum();
        let of_an_element = 14;
        points * (size_of::<Point>() / size_of::<f32>()) + self.count * of_an_element
    }

    fn curves_cut_up(&self) -> impl Iterator<Item = (usize, u32)> + '_ {
        let curves = self.points.iter();
        curves.map(|(points, length)| (points.len(), length.to_bits()))
    }

    pub(super) fn new(elements: Data, count: usize) -> Strokes {
        Strokes {
            elements,
            count,
            groups: Vec::new(),
            curves: None,
            widths: None,
            whole: Vec::new(),
            points: Vec::new(),
        }
    }

    /// How many plain values arise before this slot computes and of what it gives, beside that itself.
    pub(super) fn makes(&self, says: Says) -> usize {
        let of_an_element = self.elements.size();
        let points = || self.points.iter().map(|(points, _)| points.len()).sum();
        let (many, size) = match says {
            Says::Color => match &self.curves {
                Some(curves) if self.count > 0 => {
                    let curves = curves.vertices();
                    let lengths = (0..self.count).map(|lane| curves.piece(lane).2);
                    let points = lengths.map(Cuts::count);
                    let size = curves.of.size() + draw::POINT;
                    (points.fold(0, usize::saturating_add), size)
                }
                _ => (0, 0),
            },
            Says::Grow => (self.whole.len(), of_an_element),
            Says::Pose => (points(), of_an_element + A_PLACED_POINT),
            // The place, the share and the way.
            Says::Offset => (points(), of_an_element + 5),
            Says::Fragment => (points(), draw::PIECE),
            _ => (self.count, of_an_element),
        };
        many.saturating_mul(size)
    }

    /// How many plain values `:fragment` gets for each hit: the colour, the share and the normal, and the
    /// element.
    pub(super) fn of_a_hit(&self) -> usize {
        4 + 1 + 3 + self.elements.size()
    }

    /// Each point of each curve: the number of the curve and its own.
    fn each_point(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let curves = self.points.iter().enumerate();
        curves.flat_map(|(curve, (points, _))| (0..points.len()).map(move |n| (curve, n)))
    }

    /// What a slot gets, and in how many lanes.
    pub(super) fn asks(&self, says: Says) -> (Vec<Data>, usize) {
        match says {
            Says::Grow | Says::Pose => (vec![self.elements.pick(&self.whole)], self.whole.len()),
            Says::Offset => {
                let of: Vec<usize> = self
                    .each_point()
                    .map(|(curve, _)| self.whole[curve])
                    .collect();
                let points = self
                    .each_point()
                    .map(|(curve, n)| self.points[curve].0[n].place);
                let shares = self.each_point().map(|(curve, n)| {
                    let (points, whole) = &self.points[curve];
                    draw::share(points[n].length, *whole)
                });
                let shares = Data::Float(shares.collect());
                let points = in_the_plane(&points.collect::<Vec<_>>());
                (vec![self.elements.pick(&of), points, shares], of.len())
            }
            _ => (vec![self.elements.clone()], self.count),
        }
    }

    /// Draws only the elements before the one for which this slot has no value in this lane: none where the order or an
    /// `id` has none, as these are there before the first is drawn (DRAW-27, DRAW-58).
    pub(super) fn ends_before(&mut self, says: Says, lane: usize) {
        let (count, whole) = match says {
            Says::Order | Says::Id => (0, 0),
            Says::Curve | Says::Width | Says::Color => (lane, 0),
            Says::Grow | Says::Pose => (self.whole[lane], lane),
            _ => unreachable!("no other slot is on the CPU"),
        };
        self.count = count;
        self.elements = self.elements.part(0..self.count);
        for group in &mut self.groups {
            group.retain(|&lane| lane < self.count);
        }
        self.whole.truncate(whole);
        self.points.truncate(whole);
    }

    /// Goes on with what a slot gives, or without it, or gives the reason to stop. A field of the element of
    /// the same name stands where there is no slot (DRAW-55).
    pub(super) fn answered(
        &mut self,
        says: Says,
        answer: Option<Data>,
    ) -> Result<(), &'static str> {
        let or_field = |name| {
            answer
                .clone()
                .or_else(|| self.elements.field(name).cloned())
        };
        match says {
            Says::Order => {
                if let Some(numbers) = &answer {
                    self.elements = self.elements.pick(&ascending(numbers));
                }
            }
            Says::Id => {
                self.groups = groups(or_field("id").as_ref(), self.count);
                let order = self.groups.concat();
                if !order.is_sorted() {
                    // The strokes of a group are drawn one after the other (DRAW-58).
                    self.elements = self.elements.pick(&order);
                    for (number, lane) in self.groups.iter_mut().flatten().enumerate() {
                        *lane = number;
                    }
                }
            }
            Says::Curve => self.curves = or_field("curve"),
            Says::Width => self.widths = or_field("width"),
            Says::Color => {
                let colors = or_field("color");
                self.cut_up(colors.as_ref());
            }
            Says::Grow => {
                for (lane, (points, _)) in self.points.iter_mut().enumerate() {
                    let share = answer.as_ref().map_or(1.0, |of| floats(of)[lane]);
                    *points = draw::grown(points, share);
                }
            }
            Says::Offset => {
                if let Some(ways) = &answer {
                    let mut ways = floats(ways).iter();
                    for (points, _) in &mut self.points {
                        let normals: Vec<_> =
                            (0..points.len()).map(|n| draw::normal(points, n)).collect();
                        for (point, (normal, &way)) in points
                            .iter_mut()
                            .zip(normals.into_iter().zip(ways.by_ref()))
                        {
                            point.place = draw::plus(point.place, draw::times(normal, way));
                        }
                    }
                }
            }
            Says::Pose => {
                let of_the_whole = |name| self.elements.field(name).map(|of| of.pick(&self.whole));
                if let Some(poses) = answer.or_else(|| of_the_whole("pose")) {
                    self.place(&poses);
                }
            }
            _ => unreachable!("it has no other slot"),
        }
        Ok(())
    }

    /// Lays each point of each curve into the world with the pose of its element (POSE-24).
    fn place(&mut self, poses: &Data) {
        let of: Vec<usize> = self.each_point().map(|(curve, _)| curve).collect();
        if of.is_empty() {
            return;
        }
        let points = self
            .each_point()
            .map(|(curve, n)| self.points[curve].0[n].place);
        let points = vectors(Vector::VEC3, &points.collect::<Vec<_>>());
        let mut placed = placed(poses.pick(&of), points).into_iter();
        for point in self.points.iter_mut().flat_map(|(points, _)| points) {
            point.place = placed.next().expect("one for each point");
        }
    }

    /// Cuts each curve up into straight pieces (DRAW-15): where their points lie, how wide the stroke is there and
    /// its colour (DRAW-14), and how long the way to them.
    fn cut_up(&mut self, colors: Option<&Data>) {
        let Some(curves) = self.curves.as_ref().filter(|_| self.count > 0) else {
            return;
        };
        let curves = curves.vertices();
        let mut whole = Vec::new();
        let (cuts, mut rows, mut spans) = (Cuts::new(), Vec::new(), Vec::<Range<usize>>::new());
        for lane in 0..self.count {
            let (_, begin, length) = curves.piece(lane);
            let start = rows.len();
            rows.extend(
                cuts.points(length)
                    .map(|(first, weights)| (begin + first, weights)),
            );
            if rows.len() > start {
                whole.push(lane);
                spans.push(start..rows.len());
            }
        }
        if rows.is_empty() {
            return;
        }
        let vertices = between(&curves.of, &rows);
        let places = places(&vertices);
        let along = |name| vertices.field(name).and_then(numbers);
        let (widths_there, colors_there) = (along("width"), along("color"));
        let widths = self.widths.as_ref().map(floats);
        let colors = colors.and_then(numbers);
        for (lane, span) in whole.into_iter().zip(spans) {
            let point = |n: usize| {
                let both = |element: Option<f32>, vertex: Option<f32>| match (element, vertex) {
                    (Some(a), Some(b)) => a * b,
                    (one, other) => one
                        .or(other)
                        .expect("the checker sees one of them (DRAW-57)"),
                };
                let there =
                    |of: &Option<Vec<&[f32]>>, k: usize, at: usize| of.as_ref().map(|of| of[k][at]);
                Point {
                    place: places[n],
                    width: both(widths.map(|of| of[lane]), there(&widths_there, 0, n)),
                    color: std::array::from_fn(|k| {
                        both(there(&colors, k, lane), there(&colors_there, k, n))
                    }),
                    length: 0.0,
                }
            };
            let mut points: Vec<Point> = span.map(point).collect();
            if !draw::is_finite(&points) {
                continue;
            }
            draw::measured(&mut points);
            let length = points[points.len() - 1].length;
            self.whole.push(lane);
            self.points.push((points, length));
        }
    }

    pub(super) fn shapes(&mut self, rays: &Rays, threads: usize) -> Vec<Shape> {
        let points = std::mem::take(&mut self.points);
        // What a slot has moved can lie there no more.
        let there = self.whole.iter().zip(points);
        let there = there.filter(|(_, (points, _))| draw::is_finite(points));
        let (lanes, points): (Vec<usize>, Vec<_>) = there.unzip();
        let strokes = Stroke::all(points, rays, threads);
        let mut strokes: HashMap<usize, Stroke> = lanes.into_iter().zip(strokes).collect();
        // An element without such a stroke covers nothing.
        for group in &mut self.groups {
            group.retain(|lane| strokes.contains_key(lane));
        }
        let mut stroke = |lane| strokes.remove(lane).expect("each element is in one group");
        let mut shapes = Vec::with_capacity(self.groups.len());
        for group in &self.groups {
            shapes.push(Shape::Strokes(group.iter().map(&mut stroke).collect()));
        }
        shapes
    }

    /// What `:fragment` gets for these texels: the point of the stroke and the element (DRAW-65).
    pub(super) fn fragments(&self, band: &Band, shapes: &[Shape]) -> Vec<Data> {
        let elements = self.elements.pick(&self.elements_of(band));
        vec![points(&passed(band, shapes)), elements]
    }

    fn elements_of(&self, band: &Band) -> Vec<usize> {
        let of = |hit: &Hit| self.groups[hit.shape as usize][hit.part as usize];
        band.hits.iter().map(of).collect()
    }

    /// The number of the element for each part of each shape, and the elements.
    pub(super) fn for_a_device(&self) -> (&[Vec<usize>], &Data) {
        (&self.groups, &self.elements)
    }

    pub(super) fn hits(&self, band: &Band, shapes: &[Shape]) -> Hits {
        let points = points(&passed(band, shapes));
        let parts = points.fields().iter().flat_map(|field| match field {
            Data::Record(_) => field.fields(),
            number => std::slice::from_ref(number),
        });
        Hits {
            corners: Vec::new(),
            points: parts.cloned().collect(),
            elements: self.elements_of(band),
        }
    }

    /// The values of texels without `:fragment` (DRAW-69).
    pub(super) fn without_a_slot(band: &Band, shapes: &[Shape]) -> Data {
        colors(&passed(band, shapes))
    }
}

/// For each hit its stroke, and the place on it.
fn passed<'s>(band: &'s Band, shapes: &'s [Shape]) -> Vec<(&'s Stroke, &'s Passed)> {
    let of = |(hit, passed): (&Hit, &'s Passed)| {
        let Shape::Strokes(strokes) = &shapes[hit.shape as usize] else {
            unreachable!("it draws strokes")
        };
        (&strokes[hit.part as usize], passed)
    };
    band.hits.iter().zip(&band.passed).map(of).collect()
}

/// The points of strokes at these places (DRAW-65).
fn points(passed: &[(&Stroke, &Passed)]) -> Data {
    let shares = passed.iter().map(|(stroke, at)| stroke.share(at));
    let normals = passed.iter().map(|(stroke, at)| stroke.normal(at));
    let fields = vec![
        colors(passed),
        Data::Float(shares.collect()),
        vectors(Vector::VEC3, &normals.collect::<Vec<_>>()),
    ];
    Data::record(&Arc::new(names_of_a_stroke_point()), fields, passed.len())
}

fn colors(passed: &[(&Stroke, &Passed)]) -> Data {
    let colors = passed.iter().map(|(stroke, at)| stroke.color(at));
    vectors(Vector::COLOR, &colors.collect::<Vec<_>>())
}

fn floats(of: &Data) -> &[f32] {
    match of {
        Data::Float(of) => of,
        // What a slot gives that nothing asks says nothing of its type.
        _ if of.len() == 0 => &[],
        _ => unreachable!("the checker gives it the type Float"),
    }
}

/// The elements with the same `id` together, at the place of the first (DRAW-58); without an `id` each alone.
fn groups(ids: Option<&Data>, count: usize) -> Vec<Vec<usize>> {
    let each = 0..count;
    let Some(ids) = ids.filter(|_| count > 0) else {
        return each.map(|lane| vec![lane]).collect();
    };
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut numbers = vec![0; count];
    for (lane, first) in each.zip(ids.first_equals()) {
        if first == lane {
            numbers[lane] = groups.len();
            groups.push(Vec::new());
        }
        groups[numbers[first]].push(lane);
    }
    groups
}
