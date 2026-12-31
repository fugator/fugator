//! Drawing (`76-camera`, `77-draw`), as far as it is computing with numbers: the camera, triangles,
//! strokes, texts (`96-lettering`), the probes they cover and how values mix there, and `fit-curve`. It knows neither the
//! program nor the tick; `compute/draw.rs` brings the values of the slots in and out.
//!
//! Every number is a `Float`, and every step of the rules is rounded for itself, in the order in which
//! they write it (`vector.rs`). What this module leaves out is only what cannot change a result: the
//! texels to which a shape does not reach.

pub(crate) mod angle;
mod bound;
mod changes;
mod curve;
mod edge;
mod fit;
mod flat;
mod letters;
mod light;
mod outline;
mod paint;
mod rows;
mod sheet;
mod stroke;
mod tree;
mod triangle;
mod tube;
mod turns;
mod vector;
mod view;

use crate::library::Vector;
use edge::Edge;
use edge::Polygon;
pub(crate) use edge::sign;
use outline::Region;
use tube::Tube;

pub(crate) use angle::double_tangent;
pub(crate) use changes::{Changes, Reach};
pub(crate) use curve::{
    Cuts, Point, grown, is_finite, length, measured, mixed, normal, pieces, share, weights,
};
pub(crate) use fit::{Piece, fit, handles};
pub(crate) use flat::{BESIDE, Room, contours};
pub(crate) use letters::{Letters, Seen};
pub(crate) use paint::{
    Band, Blend, Depths, Hit, MANY, ONE, Shape, Touched, cover, mean, rows_of_a_band,
};
pub(crate) use rows::ByRows;
pub use sheet::{Are, FOR_THE_DEVICE, HOLDS_BEFORE, MOST_ENTRIES, OF_A_TRIANGLE, Sheet, TILE};
pub(crate) use sheet::{Drawn, Values};
pub(crate) use stroke::{Passed, Stroke, one_color};
pub(crate) use triangle::Triangle;
pub(crate) use turns::each;
pub(crate) use vector::{V3, plus, times};
pub(crate) use view::{Camera, FAR, MIDDLE, NEAR, PROBES, Rays, View};

/// For how many of the elements of a tick a point of a stroke, a straight piece of one, a triangle, the box of a sign,
/// a picture of a font and a corner of it count: for one in every sixteen bytes that they take.
pub(crate) const POINT: usize = elements_in::<Point>();
pub(crate) const PIECE: usize = (size_of::<Tube>() + tree::OF_A_PIECE).div_ceil(16);
pub(crate) const TRIANGLE: usize = elements_in::<Triangle>() + 3 * elements_in::<Edge>();
pub(crate) const BOX: usize = elements_in::<Polygon>() + 4 * elements_in::<Edge>();
pub(crate) const OUTLINE: usize = elements_in::<Region>();
pub(crate) const CORNER: usize = elements_in::<outline::Piece>();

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
