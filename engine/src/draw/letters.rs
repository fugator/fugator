//! A text that is set, as a camera sees it (LETTER-36 to LETTER-38): in a plane of the world the pictures of its signs, or
//! a box for each where the font is the test font.

use std::ops::Range;

use super::edge::Polygon;
use super::outline::Region;
use super::paint::{covered, shared};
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

    /// The columns and those of these rows in which all signs of the text lie.
    pub(super) fn reach(&self, rays: &Rays, rows: &Range<usize>) -> [Range<usize>; 2] {
        let here = self.seen.iter().map(|seen| {
            let [columns, down] = seen.reach(rays);
            [columns, shared(&down, rows)]
        });
        let here = here.filter(|sides| sides.iter().all(|side| !side.is_empty()));
        let both = |a: Range<usize>, b: Range<usize>| a.start.min(b.start)..a.end.max(b.end);
        let all = here.reduce(|[a, b], [c, d]| [both(a, c), both(b, d)]);
        all.unwrap_or([0..0, 0..0])
    }

    /// Those of the wanted probes that some sign covers, for each texel of these columns and rows, row by row.
    pub(super) fn cover(
        &self,
        rays: &Rays,
        [across, down]: [&Range<usize>; 2],
        wanted: u32,
    ) -> Vec<u32> {
        let mut there = vec![0; across.len() * down.len()];
        for seen in &self.seen {
            let seen = match seen {
                Seen::Box(seen) => seen,
                Seen::Picture(seen) => {
                    seen.cover(rays, [across, down], wanted, &mut there);
                    continue;
                }
            };
            let [columns, rows] = seen.reach(rays);
            for row in shared(&rows, down) {
                for column in columns.clone() {
                    let place = (row - down.start) * across.len() + column - across.start;
                    let probes = &mut there[place];
                    *probes |= covered(seen, rays, [column, row], wanted & !*probes);
                }
            }
        }
        there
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

#[cfg(test)]
mod tests {
    use super::super::vector::plus;
    use super::super::view::{Camera, PROBES, View};
    use super::*;

    const SIDES: [usize; 2] = [8, 5];

    /// CAM-07, LETTER-36: what lies wholly beside all that a camera sees covers no probe, and most of what covers none
    /// lies so.
    #[test]
    fn what_passes_by_covers_nothing() {
        let camera = Camera {
            eye: [0.5, -1.0, 3.0],
            target: [0.0, 0.5, 0.0],
            up: [0.0, 1.0, 0.0],
            fov: 50.0,
            near: 1.0,
            far: 6.0,
        };
        let rays = Rays::new(View::of(&camera).unwrap(), SIDES[0], SIDES[1]);
        let [mut seen, mut by, mut neither] = [0; 3];
        for n in 0..12 * 12 * 12 {
            let at = [n % 12, n / 12 % 12, n / 144].map(|k| k as f32 * 1.3 - 7.0);
            let around = [[0.0; 3], [1.5, 0.2, 0.4], [1.3, 1.4, 1.1], [-0.2, 1.2, 0.7]];
            let corners = around.map(|corner| plus(at, corner));
            let Seen::Box(polygon) = Seen::of_a_box(&corners, &rays) else {
                unreachable!("it is one");
            };
            let mut texels = (0..SIDES[0] * SIDES[1]).map(|n| [n % SIDES[0], n / SIDES[0]]);
            let is_seen = texels
                .any(|texel| (0..PROBES).any(|probe| polygon.covers(rays.place(texel, probe))));
            match (is_seen, rays.passes_by(&corners)) {
                (true, passes_by) => {
                    assert!(!passes_by, "{at:?}");
                    seen += 1;
                }
                (false, true) => by += 1,
                (false, false) => neither += 1,
            }
        }
        assert!(seen > 50 && by > 10 * neither, "{seen} {by} {neither}");
    }
}
