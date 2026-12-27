//! A text that is set, as a camera sees it (LETTER-36 to LETTER-38): in a plane of the world the pictures of its signs, or
//! a box for each where the font is the test font.

use std::ops::Range;

use super::edge::Polygon;
use super::outline::Region;
use super::triangle::{Plane, cut};
use super::vector::V3;
use super::view::Rays;

#[derive(Clone, Debug)]
pub(crate) struct Letters {
    pub(super) plane: Plane,
    pub(super) seen: Vec<Seen>,
}

/// What the camera sees of a sign, as far as it covers something.
#[derive(Clone, Debug)]
pub(crate) enum Seen {
    Box(Polygon),
    Picture(Region),
}

impl Letters {
    /// These signs in the plane through three points.
    pub(crate) fn new(plane: [V3; 3], seen: Vec<Seen>) -> Letters {
        Letters {
            plane: Plane::through(plane),
            seen,
        }
    }
}

impl Seen {
    /// The box with these corners, which go round.
    pub(crate) fn of_a_box(corners: &[V3; 4], rays: &Rays) -> Seen {
        Seen::Box(Polygon::new(&projected(corners, rays)))
    }

    /// The picture with these contours, each with its corners.
    pub(crate) fn of_a_picture<'c>(contours: impl Iterator<Item = &'c [V3]>, rays: &Rays) -> Seen {
        let contours = contours.map(|corners| projected(corners, rays));
        Seen::Picture(Region::new(&contours.collect::<Vec<_>>()))
    }

    /// The columns and the rows of the texels that it can cover.
    pub(super) fn reach(&self, rays: &Rays) -> [Range<usize>; 2] {
        match self {
            Seen::Box(polygon) => polygon.reach(rays),
            Seen::Picture(region) => region.reach(rays),
        }
    }
}

/// Where the corners lie in the space of the target, cut where they leave the view.
fn projected(corners: &[V3], rays: &Rays) -> Vec<[f32; 2]> {
    let left = cut(corners, &rays.view).into_iter();
    left.map(|q| rays.view.project(q, rays.aspect)).collect()
}
