//! What `draw-text`, `text` and `hud` draw (`96-lettering`): texts that are set, each in a plane of the world.
//!
//! The curves of a font are drawn as lines, so many that nowhere one lies farther from its curve than a sixteenth of a
//! texel, a quarter of the way between two probes.

use std::rc::Rc;
use std::sync::Arc;

use super::draw::ascending;
use super::spatial::placed;
use super::vertex::{numbers, places, vectors};
use crate::column::Data;
use crate::draw::{self, Hit, Letters, Rays, Seen, Shape, V3};
use crate::lettering::{Layout, Sign};
use crate::library::{Spatial, Vector};
use crate::scope::Says;
use crate::typeface::{Face, Outline, Part};

/// The slots, in the order in which one needs what the others give; last that of a pixel, which a text does not have.
pub(super) const SLOTS: [Says; 6] = [
    Says::Order,
    Says::At,
    Says::Pose,
    Says::Color,
    Says::Text,
    Says::Fragment,
];

/// How many plain values it takes to place a point, beside what stands for its element: the point, the pose and
/// where it lies then.
const A_PLACED_POINT: usize = 3 + 8 + 3;

/// The box of a sign around the zero point of its text: from left to right, and up.
pub(super) type Field = [[f32; 2]; 2];

/// The corners of a box, in their order around it.
fn corners([[left, right], [low, high]]: Field) -> [[f32; 2]; 4] {
    [[left, low], [right, low], [right, high], [left, high]]
}

/// How many lines stand for a curve at most: enough for one as long as a large target.
const LINES_OF_A_CURVE: f64 = 64.0;

/// How far a line may lie from its curve, in texels.
const BESIDE: f64 = 1.0 / 16.0;

/// What one sees of a sign.
enum Mark {
    Box(Field),
    Picture {
        outline: Arc<Outline>,
        /// Where its zero point lies around that of the text.
        at: [f32; 2],
        /// How large a unit of its font is.
        unit: f64,
    },
}

pub(super) struct Texts {
    /// The elements in the order in which they are drawn, and how many they are.
    elements: Data,
    count: usize,
    /// How much of its colour a `text` takes (LETTER-42).
    opacity: f32,
    /// For each element where its zero point lies, its colour, and what one sees of its signs.
    places: Vec<V3>,
    colors: Vec<[f32; 4]>,
    marks: Vec<Vec<Mark>>,
    /// The field around them.
    fields: Vec<Field>,
    poses: Option<Data>,
    /// How many texels one unit of its plane is wide, where that is most.
    texels: Vec<f64>,
}

impl Texts {
    pub(super) fn new(elements: Data, count: usize) -> Texts {
        Texts {
            elements,
            count,
            opacity: 1.0,
            places: Vec::new(),
            colors: Vec::new(),
            marks: Vec::new(),
            fields: Vec::new(),
            poses: None,
            texels: Vec::new(),
        }
    }

    /// One text alone (LETTER-32, LETTER-41).
    pub(super) fn of_one(text: Rc<Layout>, opacity: f32) -> Texts {
        let element = Data::record(&Spatial::Text.names(), vec![Data::Layout(vec![text])], 1);
        Texts {
            opacity,
            ..Texts::new(element, 1)
        }
    }

    /// A text and behind it a field, both around this zero point and each in its colour.
    pub(super) fn before_a_field(
        at: V3,
        (text, color): (&Layout, [f32; 4]),
        (field, behind): (Field, [f32; 4]),
    ) -> Texts {
        Texts {
            places: vec![at; 2],
            colors: vec![behind, color],
            marks: vec![vec![Mark::Box(field)], marks(text)],
            fields: vec![field, around(text)],
            ..Texts::new(Data::Unit(vec![(); 2]), 2)
        }
    }

    pub(super) fn count(&self) -> usize {
        self.count
    }

    /// How many plain values arise before this slot computes and of what it gives, beside that itself.
    pub(super) fn makes(&self, says: Says) -> usize {
        let of_an_element = self.elements.size();
        match says {
            Says::Fragment => {
                let of_a_mark = |mark: &Mark, texels: f64| match mark {
                    Mark::Box(_) => draw::BOX + 4 * A_PLACED_POINT,
                    Mark::Picture { outline, unit, .. } => {
                        let corners = lines(outline, unit * texels).map(|(_, count)| count);
                        let corners = corners.fold(0, usize::saturating_add);
                        draw::OUTLINE + corners.saturating_mul(draw::CORNER + A_PLACED_POINT)
                    }
                };
                let of_a_plane = draw::BOX + 4 * A_PLACED_POINT;
                let texts = self.marks.iter().zip(&self.texels);
                let texts = texts.map(|(marks, &texels)| {
                    let marks = marks.iter().map(|mark| of_a_mark(mark, texels));
                    marks.fold(of_a_plane, usize::saturating_add)
                });
                texts.fold(0, usize::saturating_add)
            }
            _ => self.count.saturating_mul(of_an_element),
        }
    }

    /// How many plain values there are for each hit: its colour.
    pub(super) fn of_a_hit(&self) -> usize {
        4
    }

    /// What a slot gets: the elements.
    pub(super) fn asks(&self) -> (Vec<Data>, usize) {
        (vec![self.elements.clone()], self.count)
    }

    /// Draws only the elements before the one for which this slot has no value in this lane: none where the order has
    /// none, as that is there before the first is drawn (DRAW-27).
    pub(super) fn ends_before(&mut self, says: Says, lane: usize) {
        self.count = if says == Says::Order { 0 } else { lane };
        self.elements = self.elements.part(0..self.count);
        self.places.truncate(self.count);
        self.colors.truncate(self.count);
        self.marks.truncate(self.count);
        self.fields.truncate(self.count);
    }

    /// Goes on with what a slot gives or what stands there for each element, or without it. A field of the element of the
    /// same name stands where there is no slot (LETTER-31).
    pub(super) fn answered(&mut self, says: Says, answer: Option<Data>) {
        let or_field = |name| {
            answer
                .clone()
                .or_else(|| self.elements.field(name).cloned())
                .filter(|_| self.count > 0)
        };
        match says {
            Says::Order => {
                if let Some(numbers) = &answer {
                    self.elements = self.elements.pick(&ascending(numbers));
                }
            }
            Says::At => {
                let at = or_field("at").map(|at| places(&at));
                self.places = at.unwrap_or_else(|| vec![[0.0; 3]; self.count]);
            }
            Says::Pose => self.poses = or_field("pose"),
            Says::Color => {
                let colors = or_field("color");
                let components = colors
                    .as_ref()
                    .map(|of| numbers(of).expect("the checker gives it the type Color"));
                let of = |lane: usize| {
                    let color = components
                        .as_ref()
                        .map(|of| [0, 1, 2, 3].map(|k| of[k][lane]));
                    // LETTER-42.
                    draw::times(color.unwrap_or([1.0; 4]), self.opacity)
                };
                self.colors = (0..self.count).map(of).collect();
            }
            Says::Text => {
                let empty = Rc::new(Layout::empty());
                let texts = match or_field("text") {
                    Some(Data::Layout(texts)) => texts,
                    None => vec![empty; self.count],
                    _ => unreachable!("the checker gives it the type Layout"),
                };
                self.marks = texts.iter().map(|text| marks(text)).collect();
                self.fields = texts.iter().map(|text| around(text)).collect();
            }
            _ => unreachable!("it has no other slot"),
        }
    }

    /// Where points of the planes lie, each with the number of its element and its place around the zero point of that.
    fn placed(&self, points: &[(usize, [f32; 2])]) -> Vec<V3> {
        // LETTER-34, LETTER-35.
        let places = points
            .iter()
            .map(|&(element, [x, y])| draw::plus(self.places[element], [x, y, 0.0]));
        let places: Vec<V3> = places.collect();
        match self.poses.as_ref().filter(|_| !places.is_empty()) {
            Some(poses) => {
                let of: Vec<usize> = points.iter().map(|&(element, _)| element).collect();
                placed(poses.pick(&of), vectors(Vector::VEC3, &places))
            }
            None => places,
        }
    }

    /// Looks how large each text is seen, on which it depends with how many lines its curves are drawn.
    pub(super) fn is_seen_by(&mut self, rays: &Rays) {
        let elements = self.fields.iter().enumerate();
        let points = elements.flat_map(|(element, &field)| {
            let plane = [[0.0; 2], [1.0, 0.0]].into_iter();
            plane
                .chain(corners(field))
                .map(move |point| (element, point))
        });
        let points = self.placed(&points.collect::<Vec<_>>());
        let of_a_text = |[zero, one, corners @ ..]: &[V3; 6]| rays.texels([*zero, *one], corners);
        self.texels = points.as_chunks().0.iter().map(of_a_text).collect();
    }

    pub(super) fn shapes(&self, rays: &Rays) -> Vec<Shape> {
        // Of each text its plane, and then the corners of its marks: of each contour how many they are.
        let mut points: Vec<(usize, [f32; 2])> = Vec::new();
        let mut contours: Vec<usize> = Vec::new();
        for (element, (marks, &texels)) in self.marks.iter().zip(&self.texels).enumerate() {
            let mut goes_round = |corners: &mut dyn Iterator<Item = [f32; 2]>| {
                let before = points.len();
                points.extend(corners.map(|corner| (element, corner)));
                points.len() - before
            };
            goes_round(&mut [[0.0; 2], [1.0, 0.0], [0.0, 1.0]].into_iter());
            for mark in marks {
                match mark {
                    Mark::Box(field) => _ = goes_round(&mut corners(*field).into_iter()),
                    Mark::Picture { outline, at, unit } => {
                        for (contour, _) in lines(outline, unit * texels) {
                            let corners = contour.map(|corner| {
                                let along = |k: usize| f64::from(at[k]) + unit * corner[k];
                                [0, 1].map(|k| along(k) as f32)
                            });
                            contours.push(goes_round(&mut { corners }));
                        }
                    }
                }
            }
        }
        let points = self.placed(&points);
        let mut points = &points[..];
        let mut next = |count: usize| points.split_off(..count).expect("they are there");
        let mut contours = contours.into_iter();
        let shape = |marks: &Vec<Mark>| {
            let plane = next(3).try_into().expect("three points");
            let seen = marks.iter().map(|mark| match mark {
                Mark::Box(_) => Seen::of_a_box(next(4).try_into().expect("four corners"), rays),
                Mark::Picture { outline, .. } => {
                    let counts = contours.by_ref().take(outline.contours.len());
                    Seen::of_a_picture(counts.map(&mut next), rays)
                }
            });
            Shape::Letters(Letters::new(plane, seen.collect()))
        };
        self.marks.iter().map(shape).collect()
    }

    /// The colours of these hits.
    pub(super) fn colors(&self, hits: &[Hit]) -> Data {
        let colors = hits.iter().map(|hit| self.colors[hit.shape as usize]);
        vectors(Vector::COLOR, &colors.collect::<Vec<_>>())
    }
}

/// What one sees of the signs of a text.
fn marks(text: &Layout) -> Vec<Mark> {
    let boxes = text.signs.iter().filter(|sign| sign.is_filled);
    let boxes = boxes.map(|sign| Mark::Box([sign.across, sign.up]));
    let pictures = text.pictures.iter().map(|picture| {
        let Face(face) = &picture.of;
        Mark::Picture {
            outline: face.outline(picture.number),
            at: picture.at,
            unit: f64::from(text.size) / f64::from(face.measures().units),
        }
    });
    boxes.chain(pictures).collect()
}

/// The field around the signs of a text.
fn around(text: &Layout) -> Field {
    let all = |ends: fn(&Sign) -> [f32; 2]| {
        let ends = text.signs.iter().map(ends);
        let both = ends.reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])]);
        both.unwrap_or_default()
    };
    [all(|sign| sign.across), all(|sign| sign.up)]
}

/// The corners of each contour of a picture whose unit is so many texels wide, in units, with how many they are.
fn lines(
    outline: &Outline,
    texels: f64,
) -> impl Iterator<Item = (impl Iterator<Item = [f64; 2]>, usize)> {
    outline.contours.iter().map(move |contour| {
        let begins = contour.parts.iter().scan(contour.begin, |begin, part| {
            let end = match part {
                Part::Line(end) | Part::Quadratic([.., end]) | Part::Cubic([.., end]) => *end,
            };
            Some(std::mem::replace(begin, end))
        });
        let parts = begins.zip(&contour.parts).map(move |(begin, part)| {
            let points = [begin].into_iter().chain(match part {
                Part::Line(end) => vec![*end],
                Part::Quadratic(points) => points.to_vec(),
                Part::Cubic(points) => points.to_vec(),
            });
            let points: Vec<[f64; 2]> = points.map(|point| point.map(f64::from)).collect();
            let count = lines_of(&points, texels);
            (points, count)
        });
        let count = parts.clone().map(|(_, count)| count).sum();
        let corners = parts.flat_map(|(points, count)| {
            (1..=count).map(move |k| on_the_curve(&points, k as f64 / count as f64))
        });
        (corners, count)
    })
}

/// How many lines stand for a curve with these points: from a line of the length 1/n it lies away by at most the greatest
/// second derivative times 1/8n².
fn lines_of(points: &[[f64; 2]], texels: f64) -> usize {
    let bends = points.windows(3).map(|of| {
        let [x, y] = [0, 1].map(|k| of[0][k] - 2.0 * of[1][k] + of[2][k]);
        x.hypot(y)
    });
    let grade = (points.len() - 1) as f64;
    let bend = grade * (grade - 1.0) * bends.fold(0.0, f64::max);
    let count = (bend * texels / (8.0 * BESIDE)).sqrt().ceil();
    count.clamp(1.0, LINES_OF_A_CURVE) as usize
}

/// The point of a curve at this share of it: between each two points the one at the share, until one is left.
fn on_the_curve(points: &[[f64; 2]], share: f64) -> [f64; 2] {
    let mut points = points.to_vec();
    while points.len() > 1 {
        points = points
            .windows(2)
            .map(|of| [0, 1].map(|k| of[0][k] + (of[1][k] - of[0][k]) * share))
            .collect();
    }
    points[0]
}
