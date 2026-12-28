//! A triangle of a mesh (DRAW-41): cut where it leaves the view, seen in the space of the target, with
//! the depth of its plane (DRAW-47) and the shares of its corners in a value (DRAW-35).

use super::edge::Polygon;
use super::vector::{self, V3};
use super::view::{MIDDLE, Rays, View};

#[derive(Clone, Debug)]
pub(crate) struct Triangle {
    corners: [V3; 3],
    normal: V3,
    /// What the camera sees of it; nothing where a corner is not finite (FINITE-20).
    pub(super) seen: Polygon,
}

impl Triangle {
    pub(crate) fn new(corners: [V3; 3], rays: &Rays) -> Triangle {
        let view = &rays.view;
        let [a, b, c] = corners;
        let normal = vector::cross(vector::minus(b, a), vector::minus(c, a));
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
            normal,
            seen: Polygon::new(&seen),
        }
    }

    /// Where a ray meets its plane.
    pub(super) fn depth(&self, view: &View, ray: V3) -> f32 {
        let above = vector::dot(self.normal, vector::minus(self.corners[0], view.eye));
        above / vector::dot(self.normal, ray)
    }

    /// The share of each corner in the value of a texel, where the ray through its middle meets the plane:
    /// that of the triangle opposite the corner (DRAW-35).
    pub(crate) fn shares(&self, texel: [usize; 2], rays: &Rays) -> [f32; 3] {
        let view = &rays.view;
        let ray = rays.ray(texel, MIDDLE);
        let at = view.point(ray, self.depth(view, ray));
        let whole = vector::dot(self.normal, self.normal);
        let [a, b, c] = self.corners;
        [(b, c), (c, a), (a, b)].map(|(q, r)| {
            let opposite = vector::cross(vector::minus(q, at), vector::minus(r, at));
            vector::dot(self.normal, opposite) / whole
        })
    }
}

/// What is left of a triangle between `near` and `far`, its corners in their order, each once. An edge
/// is cut from its corner that stays, so that two triangles that share it cut it at the same point.
fn cut(corners: &[V3], view: &View) -> Vec<V3> {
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
