//! What `draw-text`, `text` and `hud` draw (`96-lettering`): texts that are set, each in a plane of the world.
//!
//! A sign that one does not see is left out before its picture has lines, and how many lines each one has depends on how
//! large one sees it alone: so a long text costs what is seen of it, however near the camera passes by a part of it.

use std::rc::Rc;
use std::sync::Arc;

use super::draw::ascending;
use super::spatial::placed;
use super::vertex::{numbers, places, vectors};
use crate::column::Data;
use crate::draw::{self, Band, Letters, Rays, Room, Seen, Shape, V3};
use crate::lettering::Layout;
use crate::library::{Spatial, Vector};
use crate::scope::Says;
use crate::typeface::{Face, Outline};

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

/// How many plain values a corner of a picture takes.
pub(super) const A_CORNER: usize = draw::CORNER + A_PLACED_POINT;

/// What stands for a sign.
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

/// What one sees of a sign, by its corners.
enum Look {
    Box(Field),
    Contours(Vec<Vec<[f32; 2]>>),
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
    poses: Option<Data>,
    /// For each of the signs how many texels one unit of its plane is wide there, if one sees it, and what one sees of it.
    sizes: Vec<Vec<Option<f64>>>,
    looks: Vec<Vec<Look>>,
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
            poses: None,
            sizes: Vec::new(),
            looks: Vec::new(),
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
                let of_a_plane = draw::BOX + 3 * A_PLACED_POINT;
                let planes = self.looks.len().saturating_mul(of_a_plane);
                let looks = self.looks.iter().flatten().map(|look| match look {
                    Look::Box(_) => draw::BOX + 4 * A_PLACED_POINT,
                    Look::Contours(contours) => {
                        let corners: usize = contours.iter().map(Vec::len).sum();
                        draw::OUTLINE + corners * A_CORNER
                    }
                });
                looks.fold(planes, usize::saturating_add)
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

    /// How many plain values arise when one looks how large each sign is seen.
    pub(super) fn sizes_make(&self) -> usize {
        let points = self.marks.iter().map(|marks| 2 + 4 * marks.len());
        points.sum::<usize>().saturating_mul(A_PLACED_POINT)
    }

    /// Looks which signs one sees, and how large.
    pub(super) fn is_seen_by(&mut self, rays: &Rays) {
        let elements = self.marks.iter().enumerate();
        let points = elements.flat_map(|(element, marks)| {
            let fields = marks.iter().flat_map(|mark| corners(mark.around()));
            let unit = [[0.0; 2], [1.0, 0.0]].into_iter();
            unit.chain(fields).map(move |point| (element, point))
        });
        let points = self.placed(&points.collect::<Vec<_>>());
        let mut points = points.as_chunks::<2>().0.iter();
        let sizes = self.marks.iter().map(|marks| {
            let unit = *points.next().expect("a unit of its plane");
            let of_a_mark = |_: &Mark| {
                let [low, high] = [(); 2].map(|()| points.next().expect("two corners"));
                let corners = [low[0], low[1], high[0], high[1]];
                let is_seen = !rays.passes_by(&corners);
                is_seen.then(|| rays.texels(unit, &corners))
            };
            marks.iter().map(of_a_mark).collect()
        });
        self.sizes = sizes.collect();
    }

    /// Draws the curves of each sign that one sees as lines, so far beside them in texels, if there is room for that.
    pub(super) fn has_lines(&mut self, beside: f64, room: &mut Room) -> bool {
        let mut look = |(mark, &texels): (&Mark, &Option<f64>)| {
            texels.map(|texels| mark.look(beside / texels, room))
        };
        let texts = self.marks.iter().zip(&self.sizes);
        let looks =
            texts.map(|(marks, sizes)| marks.iter().zip(sizes).filter_map(&mut look).collect());
        let looks: Option<_> = looks.collect();
        self.looks = looks.unwrap_or_default();
        self.looks.len() == self.marks.len()
    }

    pub(super) fn shapes(&self, rays: &Rays) -> Vec<Shape> {
        // Of each text its plane, and then the corners of its signs.
        let mut points: Vec<(usize, [f32; 2])> = Vec::new();
        for (element, looks) in self.looks.iter().enumerate() {
            let mut goes_round = |corners: &[[f32; 2]]| {
                points.extend(corners.iter().map(|&corner| (element, corner)));
            };
            goes_round(&[[0.0; 2], [1.0, 0.0], [0.0, 1.0]]);
            for look in looks {
                match look {
                    Look::Box(field) => goes_round(&corners(*field)),
                    Look::Contours(contours) => contours.iter().for_each(|of| goes_round(of)),
                }
            }
        }
        let points = self.placed(&points);
        let mut points = &points[..];
        let mut next = |count: usize| points.split_off(..count).expect("they are there");
        let shape = |looks: &Vec<Look>| {
            let plane = next(3).try_into().expect("three points");
            let seen = looks.iter().map(|look| match look {
                Look::Box(_) => Seen::of_a_box(next(4).try_into().expect("four corners"), rays),
                Look::Contours(contours) => {
                    Seen::of_a_picture(contours.iter().map(|of| next(of.len())), rays)
                }
            });
            Shape::Letters(Letters::new(plane, seen.collect()))
        };
        self.looks.iter().map(shape).collect()
    }

    /// The colours of all texts, as [`Texts::shapes`] gives their shapes.
    pub(super) fn colors_of_all(&self) -> &[[f32; 4]] {
        &self.colors
    }

    /// The colours of the hits of these bands.
    pub(super) fn colors(&self, bands: &[&Band]) -> Data {
        let hits = bands.iter().flat_map(|band| &band.hits);
        let colors = hits.map(|hit| self.colors[hit.shape as usize]);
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

impl Mark {
    /// The field between whose corners it lies.
    fn around(&self) -> Field {
        match self {
            Mark::Box(field) => *field,
            Mark::Picture { outline, at, unit } => {
                let around = outline.around();
                [0, 1].map(|n| around[n].map(|x| moved(at[n], unit * f64::from(x))))
            }
        }
    }

    /// What one sees of it with lines that lie so far beside its curves, if there is room for that.
    fn look(&self, beside: f64, room: &mut Room) -> Option<Look> {
        match self {
            Mark::Box(field) => Some(Look::Box(*field)),
            Mark::Picture { outline, at, unit } => {
                let contours = draw::contours(outline, beside / unit, room)?;
                let placed = |of: Vec<[f64; 2]>| {
                    let of = of.into_iter();
                    of.map(|x| [0, 1].map(|n| moved(at[n], unit * x[n])))
                        .collect()
                };
                Some(Look::Contours(contours.into_iter().map(placed).collect()))
            }
        }
    }
}

fn moved(from: f32, by: f64) -> f32 {
    (f64::from(from) + by) as f32
}
