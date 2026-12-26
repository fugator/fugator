//! Drawing (`76-camera`, `77-draw`), as far as it is computing with numbers: the camera, triangles,
//! strokes, texts (`96-lettering`), the probes they cover and how values mix there, and `fit-curve`. It knows neither the
//! program nor the tick; `compute/draw.rs` brings the values of the slots in and out.
//!
//! Every number is a `Float`, and every step of the rules is rounded for itself, in the order in which
//! they write it (`steps.rs`). What this module leaves out is only what cannot change a result: the
//! texels to which a shape does not reach.

mod angle;
mod curve;
mod edge;
mod fit;
mod letters;
mod paint;
mod steps;
mod stroke;
mod triangle;
mod tube;
mod view;

use crate::library::Vector;
use edge::Edge;
use edge::Polygon;
pub(crate) use edge::exact_sum;
use tube::Tube;

pub(crate) use angle::double_tangent;
pub(crate) use curve::{
    Cuts, Point, grown, length, measured, mixed, normal, pieces, share, weights,
};
pub(crate) use fit::{Piece, fit, handles};
pub(crate) use letters::Letters;
pub(crate) use paint::{Band, Blend, Hit, MANY, ONE, Shape, least, mean};
pub(crate) use steps::{Steps, Unwatched, V3, Watched};
pub(crate) use stroke::{Passed, Stroke};
pub(crate) use triangle::Triangle;
pub(crate) use view::{Camera, FAR, MIDDLE, NEAR, PROBES, Rays, View};

/// For how many of the elements of a tick a point of a stroke, a straight piece of one, a triangle and the box of a
/// sign count: for one in every sixteen bytes that they take.
pub(crate) const POINT: usize = elements_in::<Point>();
pub(crate) const PIECE: usize = elements_in::<Tube>();
pub(crate) const TRIANGLE: usize = elements_in::<Triangle>() + 3 * elements_in::<Edge>();
pub(crate) const BOX: usize = elements_in::<Polygon>() + 4 * elements_in::<Edge>();

const fn elements_in<T>() -> usize {
    size_of::<T>().div_ceil(16)
}

/// What a field of a target holds (DRAW-37, DRAW-84).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Float,
    Int,
    Bool,
    Vector(Vector),
    /// This enum of the program.
    Enum(usize),
}

impl Kind {
    /// Whether a texel of it has one probe, its middle, for its values do not mix (DRAW-44, DRAW-98).
    pub(crate) fn has_one_probe(self) -> bool {
        match self {
            Kind::Float => false,
            Kind::Vector(of) => of.of_int,
            Kind::Int | Kind::Bool | Kind::Enum(_) => true,
        }
    }
}

/// A field that a value gives a target: its name, none for the one of a value that is no record, and its kind,
/// none where no raster holds it.
pub(crate) type FieldDrawn = (Option<String>, Option<Kind>);
