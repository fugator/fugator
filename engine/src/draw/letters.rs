//! A text that is set, as a camera sees it (LETTER-36 to LETTER-38): in a plane of the world a box for each of its signs.

use super::edge::Polygon;
use super::steps::{Steps, V3};
use super::triangle::{Plane, cut};
use super::view::Rays;

#[derive(Clone, Debug)]
pub(crate) struct Letters {
    pub(super) plane: Plane,
    /// What the camera sees of each box, as far as it covers something.
    pub(super) seen: Vec<Polygon>,
}

impl Letters {
    /// The boxes with these corners, each going round, in the plane through three points.
    pub(crate) fn new(
        plane: [V3; 3],
        boxes: &[[V3; 4]],
        rays: &Rays,
        steps: &impl Steps,
    ) -> Letters {
        let plane = Plane::through(plane, steps);
        let seen = |corners: &[V3; 4]| {
            let left = cut(corners, &rays.view, steps).into_iter();
            let left = left.map(|q| rays.view.project(steps, q, rays.aspect));
            Polygon::new(&left.collect::<Vec<_>>())
        };
        Letters {
            plane,
            seen: boxes.iter().map(seen).collect(),
        }
    }
}
