//! What `draw-strokes` draws (`77-draw`): the curves of the elements of a collection as strokes, those with the same
//! `id` as one (DRAW-58).

use std::ops::Range;
use std::sync::Arc;

use super::draw::ascending;
use super::fragment::Hits;
use super::spatial::placed;
use super::vertex::{between, in_the_plane, names_of_a_stroke_point, numbers, places, vectors};
use crate::column::Data;
use crate::draw::{self, Band, Changes, Cuts, Hit, Passed, Point, Rays, Reach, Shape, Stroke, V3};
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
    /// Whether some curve has more than one colour, where only a part of the strokes is built.
    has_colors: bool,
}

/// Strokes once all slots but `:fragment` have answered, to tell in a later tick which others are the same.
#[derive(Default)]
pub(super) struct Stroked {
    /// Of each shape the numbers of its curves.
    shapes: Vec<Range<usize>>,
    /// Of each curve the numbers of its points, and how long it is as a whole.
    curves: Vec<(Range<usize>, f32)>,
    points: Vec<Point>,
    /// What each shape reaches, once they are built.
    reach: Vec<Reach>,
}

/// Shapes of which most are as they were in the last tick.
pub(super) struct Partly {
    /// The others among those that are there now and among those of the last tick, by their numbers.
    now: Vec<usize>,
    then: Vec<usize>,
}

impl Stroked {
    /// Which of these strokes are others than here; none where most of them are.
    pub(super) fn beside(&self, strokes: &Strokes) -> Option<Partly> {
        let shapes = strokes.curves_of_the_shapes();
        let [before, there] = [self.shapes.len(), shapes.len()];
        let mut partly = Partly {
            now: (before.min(there)..there).collect(),
            then: (there.min(before)..before).collect(),
        };
        let most = before.max(there) / 2;
        for (number, (then, now)) in self.shapes.iter().zip(shapes).enumerate() {
            if !self.is(then, &strokes.points[now]) {
                partly.now.push(number);
                partly.then.push(number);
            }
            if partly.now.len().max(partly.then.len()) > most {
                return None;
            }
        }
        // Also where there is no pair of them.
        (partly.now.len().max(partly.then.len()) <= most).then_some(partly)
    }

    /// Whether these curves are those of the shape here.
    fn is(&self, shape: &Range<usize>, curves: &[(Vec<Point>, f32)]) -> bool {
        let here = &self.curves[shape.clone()];
        here.len() == curves.len()
            && here.iter().zip(curves).all(|((here, whole), curve)| {
                whole.to_bits() == curve.1.to_bits()
                    && here.len() == curve.0.len()
                    && (self.points[here.clone()].iter())
                        .zip(&curve.0)
                        .all(|(a, b)| a.is(b))
            })
    }

    /// All shapes.
    pub(super) fn all(&self, rays: &Rays, threads: usize) -> Vec<Shape> {
        let numbers: Vec<usize> = (0..self.shapes.len()).collect();
        self.shapes(&numbers, rays, threads)
    }

    /// The shapes with these numbers.
    fn shapes(&self, numbers: &[usize], rays: &Rays, threads: usize) -> Vec<Shape> {
        let of = numbers
            .iter()
            .map(|&number| &self.curves[self.shapes[number].clone()]);
        let points = of
            .clone()
            .flatten()
            .map(|(points, whole)| (self.points[points.clone()].to_vec(), *whole));
        let strokes = Stroke::all(points.collect(), rays, threads);
        in_shapes(strokes, of.map(<[_]>::len))
    }

    /// Takes note of what the shapes reach, now that they are built.
    pub(super) fn reach(&mut self, reach: Vec<Reach>) {
        self.reach = reach;
    }
}

impl Partly {
    /// Whether none of them is another one.
    pub(super) fn is_empty(&self) -> bool {
        self.now.is_empty() && self.then.is_empty()
    }
}

/// These strokes in shapes, each of so many as it says.
fn in_shapes(strokes: Vec<Stroke>, of_each: impl Iterator<Item = usize>) -> Vec<Shape> {
    let mut strokes = strokes.into_iter();
    of_each
        .map(|many| Shape::Strokes(strokes.by_ref().take(many).collect()))
        .collect()
}

impl Strokes {
    pub(super) fn stroked(&self) -> Stroked {
        let mut points =
            Vec::with_capacity(self.points.iter().map(|(points, _)| points.len()).sum());
        let mut curves = Vec::with_capacity(self.points.len());
        for (of_a_curve, whole) in &self.points {
            let begin = points.len();
            points.extend_from_slice(of_a_curve);
            curves.push((begin..points.len(), *whole));
        }
        Stroked {
            shapes: self.curves_of_the_shapes().collect(),
            curves,
            points,
            reach: Vec::new(),
        }
    }

    /// About how many plain values [`Self::stroked`] takes.
    pub(super) fn size(&self) -> usize {
        let points: usize = self.points.iter().map(|(points, _)| points.len()).sum();
        let of_a_stroke =
            size_of::<(Range<usize>, f32)>() + size_of::<Range<usize>>() + size_of::<Reach>();
        (points * size_of::<Point>() + self.count * of_a_stroke) / size_of::<f32>()
    }

    /// Lets go the curves that draw nothing, as a slot has moved one of their points to where none can lie.
    fn lets_go_what_is_not_there(&mut self) {
        let mut stay = self
            .points
            .iter()
            .map(|(points, _)| draw::is_finite(points))
            .collect::<Vec<_>>()
            .into_iter();
        self.whole.retain(|_| stay.next().expect("one for each"));
        self.points.retain(|(points, _)| draw::is_finite(points));
        // An element without a curve covers nothing.
        let whole = &self.whole;
        for group in &mut self.groups {
            group.retain(|lane| whole.binary_search(lane).is_ok());
        }
    }

    /// Of each shape the numbers of its curves. They lie in the order of the elements, and these in that of the shapes.
    fn curves_of_the_shapes(&self) -> impl ExactSizeIterator<Item = Range<usize>> + '_ {
        let mut end = 0;
        self.groups.iter().map(move |group| {
            let begin = end;
            end += group.len();
            begin..end
        })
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
            has_colors: false,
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
                self.lets_go_what_is_not_there();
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
        let vertices = between(&curves.of, &rows, 1);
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

    /// Whether some curve has more than one colour; asked only where a part of the strokes is built.
    pub(super) fn has_colors(&self) -> bool {
        self.has_colors
    }

    pub(super) fn shapes(&mut self, rays: &Rays, threads: usize) -> Vec<Shape> {
        let points = std::mem::take(&mut self.points);
        in_shapes(
            Stroke::all(points, rays, threads),
            self.groups.iter().map(Vec::len),
        )
    }

    /// The shapes beside a picture of the last tick, from which only these are others: where something changes, and of the
    /// shapes only those that can cover something there, the others without a stroke; and what each reaches.
    pub(super) fn shapes_beside(
        &mut self,
        (last, partly): (&Stroked, &Partly),
        (rays, threads): (&Rays, usize),
    ) -> (Vec<Shape>, Changes, Vec<Reach>) {
        let curves: Vec<Range<usize>> = self.curves_of_the_shapes().collect();
        let mut points = self.points.iter();
        self.has_colors = points.any(|(points, _)| draw::one_color(points).is_none());
        let mut points = std::mem::take(&mut self.points);
        let mut shapes = vec![Shape::Strokes(Vec::new()); curves.len()];
        let mut build = |numbers: &[usize], shapes: &mut [Shape]| {
            let of = numbers.iter().map(|&number| curves[number].clone());
            let points = of
                .clone()
                .flatten()
                .map(|curve| std::mem::take(&mut points[curve]));
            let strokes = Stroke::all(points.collect(), rays, threads);
            for (&number, shape) in numbers
                .iter()
                .zip(in_shapes(strokes, of.map(|of| of.len())))
            {
                shapes[number] = shape;
            }
        };
        build(&partly.now, &mut shapes);
        let then = last.shapes(&partly.then, rays, threads);
        let changes = Changes::by(shapes.iter().chain(&then), rays);
        let mut reach: Vec<Reach> = last.reach.iter().take(shapes.len()).cloned().collect();
        reach.resize(shapes.len(), Reach::default());
        for &number in &partly.now {
            reach[number] = Reach::of(&shapes[number]);
        }
        let mut is_there = vec![false; shapes.len()];
        partly
            .now
            .iter()
            .for_each(|&number| is_there[number] = true);
        let others =
            (0..shapes.len()).filter(|&number| !is_there[number] && changes.meet(&reach[number]));
        build(&others.collect::<Vec<_>>(), &mut shapes);
        (shapes, changes, reach)
    }

    /// What `:fragment` gets for the texels of these bands: the point of the stroke and the element (DRAW-65). So many
    /// threads share them.
    pub(super) fn fragments(&self, bands: &[&Band], shapes: &[Shape], threads: usize) -> Vec<Data> {
        let elements: Vec<usize> = bands.iter().flat_map(|of| self.elements_of(of)).collect();
        vec![
            points(bands, shapes, threads),
            self.elements.pick(&elements),
        ]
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
        let points = points(&[band], shapes, 1);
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

    /// The values of the texels of these bands without `:fragment` (DRAW-69). So many threads share them.
    pub(super) fn without_a_slot(bands: &[&Band], shapes: &[Shape], threads: usize) -> Data {
        let colors = of_each_hit(bands, shapes, threads, |stroke, at| stroke.color(at));
        vectors(Vector::COLOR, &colors)
    }
}

/// What this gives for each hit from its stroke and the place on it.
fn of_each_hit<T: Send>(
    bands: &[&Band],
    shapes: &[Shape],
    threads: usize,
    give: impl Fn(&Stroke, &Passed) -> T + Sync,
) -> Vec<T> {
    let given = draw::each(bands.to_vec(), threads, |band| {
        let of = |(hit, passed): (&Hit, &Passed)| {
            let Shape::Strokes(strokes) = &shapes[hit.shape as usize] else {
                unreachable!("it draws strokes")
            };
            give(&strokes[hit.part as usize], passed)
        };
        Some(
            band.hits
                .iter()
                .zip(&band.passed)
                .map(of)
                .collect::<Vec<T>>(),
        )
    });
    let given = given.expect("each gives something");
    given.into_iter().flatten().collect()
}

/// The points of strokes in the texels of these bands (DRAW-65).
fn points(bands: &[&Band], shapes: &[Shape], threads: usize) -> Data {
    let points = of_each_hit(bands, shapes, threads, |stroke, at| {
        (stroke.color(at), stroke.share(at), stroke.normal(at))
    });
    let colors: Vec<[f32; 4]> = points.iter().map(|&(color, _, _)| color).collect();
    let normals: Vec<V3> = points.iter().map(|&(_, _, normal)| normal).collect();
    let fields = vec![
        vectors(Vector::COLOR, &colors),
        Data::Float(points.iter().map(|&(_, share, _)| share).collect()),
        vectors(Vector::VEC3, &normals),
    ];
    Data::record(&Arc::new(names_of_a_stroke_point()), fields, points.len())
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
