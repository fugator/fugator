//! What `draw-text`, `text` and `hud` draw (`96-lettering`): texts that are set, each in a plane of the world.

use std::rc::Rc;

use super::draw::ascending;
use super::spatial::placed;
use super::vertex::{numbers, places, vectors};
use crate::column::Data;
use crate::draw::{self, Hit, Letters, Rays, Shape, Steps, V3, Watched};
use crate::lettering::Layout;
use crate::library::{Spatial, Vector};
use crate::scope::Says;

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

pub(super) struct Texts {
    /// The elements in the order in which they are drawn, and how many they are.
    elements: Data,
    count: usize,
    /// How much of its colour a `text` takes (LETTER-42).
    opacity: f32,
    /// For each element where its zero point lies, its colour, and the boxes of its signs.
    places: Vec<V3>,
    colors: Vec<[f32; 4]>,
    boxes: Vec<Vec<Field>>,
    poses: Option<Data>,
}

impl Texts {
    pub(super) fn new(elements: Data, count: usize) -> Texts {
        Texts {
            elements,
            count,
            opacity: 1.0,
            places: Vec::new(),
            colors: Vec::new(),
            boxes: Vec::new(),
            poses: None,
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

    /// Boxes with their colours around one zero point, one group after the other.
    pub(super) fn of_boxes(at: V3, groups: Vec<(Vec<Field>, [f32; 4])>) -> Texts {
        let count = groups.len();
        let (boxes, colors) = groups.into_iter().unzip();
        Texts {
            places: vec![at; count],
            colors,
            boxes,
            ..Texts::new(Data::Unit(vec![(); count]), count)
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
                let boxes = self.boxes.iter().map(|boxes| 1 + boxes.len());
                let boxes = boxes.fold(0, usize::saturating_add);
                boxes.saturating_mul(draw::BOX + 4 * A_PLACED_POINT)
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
        self.boxes.truncate(self.count);
    }

    /// Goes on with what a slot gives or what stands there for each element, or without it. A field of the element of the
    /// same name stands where there is no slot (LETTER-31).
    pub(super) fn answered(&mut self, says: Says, answer: Option<Data>, steps: &Watched) {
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
                    steps.times(color.unwrap_or([1.0; 4]), self.opacity)
                };
                self.colors = (0..self.count).map(of).collect();
            }
            Says::Text => {
                let boxes = |text: &Rc<Layout>| {
                    let signs = text.signs.iter();
                    signs.map(|sign| [sign.across, sign.up]).collect()
                };
                self.boxes = match or_field("text") {
                    Some(Data::Layout(texts)) => texts.iter().map(boxes).collect(),
                    None => vec![Vec::new(); self.count],
                    _ => unreachable!("the checker gives it the type Layout"),
                };
            }
            _ => unreachable!("it has no other slot"),
        }
    }

    pub(super) fn shapes(&self, rays: &Rays, steps: &Watched) -> Vec<Shape> {
        let mut points: Vec<V3> = Vec::new();
        let mut of: Vec<usize> = Vec::new();
        for (element, (at, boxes)) in self.places.iter().zip(&self.boxes).enumerate() {
            // LETTER-34.
            let point = |x: f32, y: f32| steps.plus(*at, [x, y, 0.0]);
            // Of its plane.
            points.extend([point(0.0, 0.0), point(1.0, 0.0), point(0.0, 1.0)]);
            for &[[left, right], [low, high]] in boxes {
                points.extend([
                    point(left, low),
                    point(right, low),
                    point(right, high),
                    point(left, high),
                ]);
            }
            of.resize(points.len(), element);
        }
        // LETTER-35.
        if let Some(poses) = self.poses.as_ref().filter(|_| !points.is_empty()) {
            points = placed(poses.pick(&of), vectors(Vector::VEC3, &points), steps);
        }
        let mut rest = &points[..];
        let shape = |boxes: &Vec<Field>| {
            let (of_it, others) = rest.split_at(3 + 4 * boxes.len());
            rest = others;
            let (plane, corners) = of_it.split_at(3);
            let plane = [plane[0], plane[1], plane[2]];
            Shape::Letters(Letters::new(plane, corners.as_chunks::<4>().0, rays, steps))
        };
        self.boxes.iter().map(shape).collect()
    }

    /// The colours of these hits.
    pub(super) fn colors(&self, hits: &[Hit]) -> Data {
        let colors = hits.iter().map(|hit| self.colors[hit.shape as usize]);
        vectors(Vector::COLOR, &colors.collect::<Vec<_>>())
    }
}
