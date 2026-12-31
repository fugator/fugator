//! What a `Pen` delivers, as far as the engine knows it: no tablet yet, but what the mouse draws on the picture of a
//! window, for each `Pen` of the program that performs (SRC-30 to SRC-32).

use std::time::Duration;

use crate::draw;
use crate::inlet::Inlet;
use crate::play::Peripheral;
use crate::read;
use crate::touch::Place;

/// How long the mouse draws before that is a piece (SRC-05), as in SZ-16: a stroke stands on the picture so soon.
const PIECE: Duration = Duration::from_millis(100);
/// How far the curve of a `Pen` without `:fit` may lie from the points of the mouse, in the world: half a texel of a
/// picture that is 1080 of them high.
const TOLERANCE: f32 = 0.001;
/// How wide a stroke of the mouse is, in the world: about four texels of such a picture.
const WIDTH: f32 = 0.008;
/// How hard the mouse presses (SRC-31).
const PRESSURE: f32 = 0.5;

/// What the mouse does with the button held with which it draws.
#[derive(Clone, Debug, PartialEq)]
pub enum Drawn {
    /// It begins a stroke here.
    Down(Place),
    /// It is there now, or beside the picture.
    Moves(Place),
    Up,
}

/// The mouse of a window. Whoever has the window says here what it draws on the picture, and a project that has it
/// ([`crate::project::Project::with_mouse`]) hears that when it performs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mouse(pub(crate) Inlet<Drawn>);

impl Mouse {
    /// The mouse does this. Says whether the program that performs has a `Pen` that hears it.
    pub fn draws(&self, drawn: Drawn) -> bool {
        let lets_go = drawn == Drawn::Up;
        self.0.takes(drawn, lets_go)
    }
}

/// A piece of a stroke (SRC-05).
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// The number of the stroke, which all its pieces have.
    pub(crate) stroke: i32,
    /// The vertices of its curve, as `curve` takes them.
    pub(crate) vertices: Vec<Sample>,
    pub(crate) width: f32,
}

/// Where a pen is, in the world, and how it stands there (SRC-04, SRC-26).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sample {
    pub(crate) at: [f32; 2],
    pub(crate) pressure: f32,
    pub(crate) tilt: [f32; 2],
}

/// The hand that draws for one `Pen` with the mouse.
#[derive(Debug)]
pub(crate) struct Hand {
    /// How far the curve may lie from the points.
    tolerance: f32,
    stroke: Option<Stroke>,
}

/// A stroke that the mouse is drawing.
#[derive(Debug)]
struct Stroke {
    number: i32,
    /// Where it was since the last piece, whose end is the first of them: no two in a row are the same.
    places: Vec<[f32; 2]>,
    /// When that piece came, or when the stroke began.
    since: Duration,
    has_a_piece: bool,
}

impl Hand {
    pub(crate) fn of(pen: &Peripheral) -> Hand {
        Hand {
            tolerance: fits(pen).unwrap_or(TOLERANCE),
            stroke: None,
        }
    }

    /// The same hand, once the program has another `Pen` of this name: the stroke that the mouse is drawing goes on.
    pub(crate) fn goes_on(self, pen: &Peripheral) -> Hand {
        Hand {
            stroke: self.stroke,
            ..Hand::of(pen)
        }
    }

    /// The pieces that are done, now that the mouse has done this since the last tick. The first stroke that it began has
    /// this number.
    pub(crate) fn hears(&mut self, drawn: &[Drawn], first: i32, now: Duration) -> Vec<Piece> {
        let mut pieces = Vec::new();
        let mut number = first;
        for of in drawn {
            match of {
                Drawn::Down(place) => {
                    pieces.extend(self.ends());
                    self.stroke = in_world(place).map(|place| Stroke {
                        number,
                        places: vec![place],
                        since: now,
                        has_a_piece: false,
                    });
                    number = after(number);
                }
                Drawn::Moves(place) => {
                    if let Some(stroke) = &mut self.stroke
                        && let Some(place) = in_world(place)
                        && stroke.places.last() != Some(&place)
                    {
                        stroke.places.push(place);
                    }
                }
                Drawn::Up => pieces.extend(self.ends()),
            }
        }
        let tolerance = self.tolerance;
        let due = self.stroke.as_mut();
        let due = due.filter(|of| of.places.len() > 1 && now >= of.since + PIECE);
        pieces.extend(due.map(|stroke| {
            stroke.since = now;
            stroke.piece(tolerance)
        }));
        pieces
    }

    /// The mouse lets go: what it has drawn since the last piece is one, and so is a place where it only pressed.
    fn ends(&mut self) -> Option<Piece> {
        let mut stroke = self.stroke.take()?;
        let is_drawn = stroke.places.len() > 1 || !stroke.has_a_piece;
        is_drawn.then(|| stroke.piece(self.tolerance))
    }
}

impl Stroke {
    /// The piece up to now (SRC-27). The next one begins where it ends, so that no gap lies between them.
    fn piece(&mut self, tolerance: f32) -> Piece {
        let end = self.places[self.places.len() - 1];
        let places = std::mem::replace(&mut self.places, vec![end]);
        self.has_a_piece = true;
        let vertices = match places[..] {
            // DRAW-75.
            [only] => vec![only; 4],
            _ => {
                let pieces = draw::fit(&places, tolerance);
                let behind = pieces.iter().flat_map(|of| {
                    let [first, second] = of.handles;
                    [first, second, places[of.last]]
                });
                std::iter::once(places[0]).chain(behind).collect()
            }
        };
        let vertices = vertices.into_iter().map(|at| Sample {
            at,
            pressure: PRESSURE,
            tilt: [0.0; 2],
        });
        Piece {
            stroke: self.number,
            vertices: vertices.collect(),
            width: WIDTH,
        }
    }
}

/// Where this is in the world, unless that is nowhere (DRAW-74).
fn in_world(place: &Place) -> Option<[f32; 2]> {
    let at = place.in_world();
    at.iter().all(|of| of.is_finite()).then_some(at)
}

/// The number of the stroke after the one with this number.
pub(crate) fn after(number: i32) -> i32 {
    number.wrapping_add(1) & i32::MAX
}

/// How far the curve of a `Pen` may lie from the points, where it says so with a number.
fn fits(pen: &Peripheral) -> Option<f32> {
    pen.options.get(":fit").and_then(|fit| tolerance(fit))
}

/// Whether a `Pen` says how far its curve may lie from the points in a way that is not read here.
pub(crate) fn is_misread(pen: &Peripheral) -> bool {
    pen.options.contains_key(":fit") && fits(pen).is_none()
}

/// The number behind `:tolerance` in the `(FitCurve :tolerance e)` that a `Pen` names (SRC-27); none where another
/// expression stands there.
fn tolerance(fit: &str) -> Option<f32> {
    let tree = read::read(fit).ok()?;
    let &[top] = tree.tops() else {
        return None;
    };
    let [_, options @ ..] = tree.call_of(top)? else {
        return None;
    };
    let pairs = tree.pairs(options)?;
    let (_, value) = pairs.into_iter().find(|&(word, _)| word == ":tolerance")?;
    let tolerance: f32 = tree.leaf(value)?.parse().ok()?;
    tolerance.is_finite().then_some(tolerance)
}
