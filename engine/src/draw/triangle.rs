//! A triangle of a mesh (DRAW-41): cut where it leaves the view, seen in the space of the target, with
//! the depth of its plane (DRAW-47) and the shares of its corners in a value (DRAW-35).

use super::edge::Polygon;
use super::vector::{self, V3};
use super::view::{MIDDLE, Rays, View};

/// The plane that a shape lies in.
#[derive(Clone, Copy, Debug)]
pub(super) struct Plane {
    /// A point of it.
    at: V3,
    normal: V3,
}

impl Plane {
    pub(super) fn through([a, b, c]: [V3; 3]) -> Plane {
        let normal = vector::cross(vector::minus(b, a), vector::minus(c, a));
        Plane { at: a, normal }
    }

    /// Where a ray meets it.
    pub(super) fn depth(&self, view: &View, ray: V3) -> f32 {
        self.above(view) / vector::dot(self.normal, ray)
    }

    /// How far it lies before the eye along its normal, as long as that is.
    fn above(&self, view: &View) -> f32 {
        vector::dot(self.normal, vector::minus(self.at, view.eye))
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Triangle {
    corners: [V3; 3],
    pub(super) plane: Plane,
    /// What the camera sees of it; nothing where a corner is not finite (FINITE-20).
    pub(super) seen: Polygon,
}

impl Triangle {
    pub(crate) fn new(corners: [V3; 3], rays: &Rays) -> Triangle {
        let view = &rays.view;
        let plane = Plane::through(corners);
        let left = match corners.into_iter().all(vector::is_finite) {
            true => cut(&corners, view),
            false => Vec::new(),
        };
        let seen: Vec<_> = left
            .into_iter()
            .map(|q| view.project(q, rays.aspect))
            .collect();
        Triangle {
            corners,
            plane,
            seen: Polygon::new(&seen),
        }
    }

    /// What a device needs to compute [`Triangle::shares`] and [`Plane::depth`]: how far the plane lies before the eye, by
    /// its normal, the normal, the square of its length and the corners.
    pub(super) fn numbers(&self, view: &View) -> Vec<f32> {
        let normal = self.plane.normal;
        let both = [self.plane.above(view), vector::dot(normal, normal)];
        [&both[..1], &normal, &both[1..], self.corners.as_flattened()].concat()
    }

    /// Whether its corners span a plane, by the steps to its normal.
    pub(super) fn has_a_plane(&self) -> bool {
        let normal = self.plane.normal;
        vector::dot(normal, normal).is_normal()
    }

    /// The share of each corner in the value of a texel, where the ray through its middle meets the plane:
    /// that of the triangle opposite the corner (DRAW-35).
    pub(crate) fn shares(&self, texel: [usize; 2], rays: &Rays) -> [f32; 3] {
        let view = &rays.view;
        let ray = rays.ray(texel, MIDDLE);
        let at = view.point(ray, self.plane.depth(view, ray));
        let normal = self.plane.normal;
        let whole = vector::dot(normal, normal);
        let [a, b, c] = self.corners;
        [(b, c), (c, a), (a, b)].map(|(q, r)| {
            let opposite = vector::cross(vector::minus(q, at), vector::minus(r, at));
            vector::dot(normal, opposite) / whole
        })
    }
}

/// What is left between `near` and `far` of a triangle or of another shape in a plane, its corners in their order, each
/// once. An edge is cut from its corner that stays, so that two triangles that share it cut it at the same point.
pub(super) fn cut(corners: &[V3], view: &View) -> Vec<V3> {
    let mut left = corners.to_vec();
    for (bound, before) in [(view.near, false), (view.far, true)] {
        let stays = |depth: f32| {
            if before {
                depth <= bound
            } else {
                depth >= bound
            }
        };
        let mut out: Vec<V3> = Vec::with_capacity(left.len() + 2);
        for n in 0..left.len() {
            let (p, q) = (left[(n + left.len() - 1) % left.len()], left[n]);
            let (of_p, of_q) = (view.depth(p), view.depth(q));
            if stays(of_p) {
                out.push(p);
            }
            if stays(of_p) != stays(of_q) {
                let ((a, of_a), (b, of_b)) = if stays(of_p) {
                    ((p, of_p), (q, of_q))
                } else {
                    ((q, of_q), (p, of_p))
                };
                let share = (bound - of_a) / (of_b - of_a);
                out.push(vector::between(a, b, share));
            }
        }
        left = (0..out.len())
            .filter(|&n| out[n] != out[(n + out.len() - 1) % out.len()])
            .map(|n| out[n])
            .collect();
    }
    left
}
