//! What is to be drawn of a graph, one mark over the other, for whatever draws it: the picture (`svg`) and
//! the window. How each mark looks says `look`.

use super::face::Role;
use super::layout::{Path, Point, Rect};
use super::look::{self, Ink, Letters};
use super::{Entry, Graph, Layout};

/// How far a corner is rounded: of a box, of the head of a region, and of a wire that leads back.
const BOX: f64 = 7.0;
const HEAD: f64 = 6.0;
const CORNER: f64 = 6.0;

/// A step of the drawing, in its order.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// What follows belongs to this node or lies in it, and none of it leaves its box but for a pin and a
    /// number at its edge.
    Into(usize),
    /// Something is drawn over all that was drawn before.
    Mark(Mark),
    /// The node of the last `Into` that is still open ends.
    Out,
}

/// Something that is drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// The box of the node it stands in.
    Box(Rect, f64, Ink),
    /// Any other rectangle, with how far its corners are rounded.
    Plate(Rect, f64, Ink),
    /// A circle, with its radius.
    Dot(Point, f64, Ink),
    /// A wire, with its number.
    Wire(usize, Way, Ink),
    Word(Word),
}

/// The way of a wire.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub from: Point,
    pub pieces: Vec<Piece>,
}

/// A piece of a way, from the end of the one before.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Piece {
    /// Straight to a point.
    To(Point),
    /// Around a corner to a point.
    Around(Point, Point),
    /// In a curve that leaves toward the first of these points and arrives from the second.
    Curve(Point, Point, Point),
}

/// A word in one line.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    /// The left end of the line on which its letters stand, or its right end.
    pub at: Point,
    pub is_the_end: bool,
    pub letters: Letters,
    pub text: String,
}

/// What is to be drawn of a graph.
pub fn drawing(graph: &Graph, layout: &Layout) -> Vec<Step> {
    let mut out = Vec::new();
    let mut wires = vec![Vec::new(); graph.nodes.len()];
    for (k, wire) in graph.wires.iter().enumerate() {
        if let Some(region) = graph.region_of(wire) {
            wires[region].push(k);
        }
    }
    let tops = (0..graph.nodes.len()).filter(|&k| graph.nodes[k].parent.is_none());
    // The nodes still to draw, or to close.
    let mut todo: Vec<(usize, bool)> = tops.map(|node| (node, false)).collect();
    todo.reverse();
    while let Some((node, is_open)) = todo.pop() {
        if is_open {
            // Its words lie over the wires in it.
            over(&mut out, graph, layout, node);
            out.push(Step::Out);
            continue;
        }
        let of = &graph.nodes[node];
        out.push(Step::Into(node));
        let ink = look::of_a_box(of);
        out.push(Step::Mark(Mark::Box(layout.boxes[node], BOX, ink)));
        for &k in &wires[node] {
            if let Some(way) = way(&layout.paths[k]) {
                let ink = look::of_a_wire(graph.wires[k].carries);
                out.push(Step::Mark(Mark::Wire(k, way, ink)));
            }
        }
        todo.push((node, true));
        todo.extend(of.inner.iter().rev().map(|&inner| (inner, false)));
    }
    out
}

/// The words of a node and the points at its edges.
fn over(out: &mut Vec<Step>, graph: &Graph, layout: &Layout, node: usize) {
    let of = &graph.nodes[node];
    let (at, face) = (layout.boxes[node], &layout.faces[node]);
    let mut put = |mark| out.push(Step::Mark(mark));
    if of.region {
        let head = Rect {
            x: at.x + 1.0,
            y: at.y + 1.0,
            width: at.width - 2.0,
            height: face.height - 2.0,
        };
        put(Mark::Plate(head, HEAD, look::of_a_head()));
    }
    for word in &face.words {
        let place = Point {
            x: at.x + word.x,
            y: at.y + word.y,
        };
        put(match word.role {
            Role::Point => Mark::Dot(place, 3.0, look::of_a_point(false)),
            Role::Hole => Mark::Dot(place, 3.5, look::of_a_point(true)),
            role => Mark::Word(Word {
                at: place,
                is_the_end: false,
                letters: look::of_a_word(role, of.kind),
                text: word.text.clone(),
            }),
        });
    }
    if let Some(number) = of.effect {
        put(Mark::Word(Word {
            at: Point {
                x: at.x + at.width - 4.0,
                y: at.y - 3.0,
            },
            is_the_end: true,
            letters: look::of_a_number(),
            text: number.to_string(),
        }));
    }
    let pins = of.inputs.iter().zip(&layout.pins[node]);
    let pins = pins.map(|(input, point)| (Some(input.of), point));
    for (input, point) in pins.chain([(None, &layout.outputs[node])]) {
        if let Some(point) = point {
            let place = Rect {
                x: point.x - 3.5,
                y: point.y - 2.0,
                width: 7.0,
                height: 4.0,
            };
            put(Mark::Plate(place, 1.0, look::of_a_pin(input)));
        }
    }
    for (input, point) in of.inputs.iter().zip(&layout.pins[node]) {
        let is_inside = matches!(input.of, Entry::Named | Entry::Through);
        let (true, Some(point)) = (of.region && is_inside, point) else {
            continue;
        };
        let name = input.name.as_deref().unwrap_or_default();
        let quiet = look::of_a_word(Role::Caption, of.kind);
        let lines = [
            (name, look::of_an_input(input.of), 11.0),
            (&input.written, quiet, 26.0),
        ];
        for (text, letters, down) in lines {
            if !text.is_empty() {
                put(Mark::Word(Word {
                    at: Point {
                        x: point.x - 5.0,
                        y: at.y + face.height + down,
                    },
                    is_the_end: false,
                    letters,
                    text: text.to_string(),
                }));
            }
        }
    }
}

/// The way of a wire: straight down, and over to the side in a curve; back up with round corners.
fn way(path: &Path) -> Option<Way> {
    let points = &path.points;
    let mut pieces = Vec::new();
    for (k, pair) in points.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        if !path.back {
            let y = (a.y + b.y) / 2.0;
            pieces.push(match (a.x - b.x).abs() < 0.05 {
                true => Piece::To(b),
                false => Piece::Curve(Point { x: a.x, y }, Point { x: b.x, y }, b),
            });
            continue;
        }
        match points.get(k + 2) {
            Some(&next) => {
                pieces.extend([Piece::To(toward(b, a)), Piece::Around(b, toward(b, next))])
            }
            None => pieces.push(Piece::To(b)),
        }
    }
    let from = *points.first()?;
    Some(Way { from, pieces })
}

/// The place a corner's rounding away from a point, on the way to another; the two lie straight
/// below or beside one another.
fn toward(point: Point, other: Point) -> Point {
    let step = |from: f64, to: f64| {
        let far = (to - from).abs().min(2.0 * CORNER) / 2.0;
        if to < from { from - far } else { from + far }
    };
    Point {
        x: step(point.x, other.x),
        y: step(point.y, other.y),
    }
}
