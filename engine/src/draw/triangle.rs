//! A triangle of a mesh (DRAW-41): cut where it leaves the view, seen in the space of the target, with
//! the depth of its plane (DRAW-47) and the shares of its corners in a value (DRAW-35).

use super::edge::Polygon;
use super::steps::{Steps, V3};
use super::view::{MIDDLE, Rays, View};

/// The plane that a shape lies in.
#[derive(Clone, Copy, Debug)]
pub(super) struct Plane {
    /// A point of it.
    at: V3,
    normal: V3,
}

impl Plane {
    pub(super) fn through([a, b, c]: [V3; 3], steps: &impl Steps) -> Plane {
        let normal = steps.cross(steps.minus(b, a), steps.minus(c, a));
        Plane { at: a, normal }
    }

    /// Where a ray meets it.
    pub(super) fn depth(&self, view: &View, ray: V3, steps: &impl Steps) -> f32 {
        let above = steps.dot(self.normal, steps.minus(self.at, view.eye));
        steps.div(above, steps.dot(self.normal, ray))
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Triangle {
    corners: [V3; 3],
    pub(super) plane: Plane,
    /// What the camera sees of it.
    pub(super) seen: Polygon,
}

impl Triangle {
    pub(crate) fn new(corners: [V3; 3], rays: &Rays, steps: &impl Steps) -> Triangle {
        let view = &rays.view;
        let plane = Plane::through(corners, steps);
        let left = cut(&corners, view, steps);
        let seen: Vec<_> = left
            .into_iter()
            .map(|q| view.project(steps, q, rays.aspect))
            .collect();
        Triangle {
            corners,
            plane,
            seen: Polygon::new(&seen),
        }
    }

    /// The share of each corner in the value of a texel, where the ray through its middle meets the plane:
    /// that of the triangle opposite the corner (DRAW-35).
    pub(crate) fn shares(&self, texel: [usize; 2], rays: &Rays, steps: &impl Steps) -> [f32; 3] {
        let view = &rays.view;
        let ray = rays.ray(steps, texel, MIDDLE);
        let at = view.point(steps, ray, self.plane.depth(view, ray, steps));
        let normal = self.plane.normal;
        let whole = steps.dot(normal, normal);
        let [a, b, c] = self.corners;
        [(b, c), (c, a), (a, b)].map(|(q, r)| {
            let opposite = steps.cross(steps.minus(q, at), steps.minus(r, at));
            steps.div(steps.dot(normal, opposite), whole)
        })
    }
}

/// What is left between `near` and `far` of a triangle or of another shape in a plane, its corners in their order, each
/// once. An edge is cut from its corner that stays, so that two triangles that share it cut it at the same point.
pub(super) fn cut(corners: &[V3], view: &View, steps: &impl Steps) -> Vec<V3> {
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
            let (of_p, of_q) = (view.depth(steps, p), view.depth(steps, q));
            if stays(of_p) {
                out.push(p);
            }
            if stays(of_p) != stays(of_q) {
                let ((a, of_a), (b, of_b)) = if stays(of_p) {
                    ((p, of_p), (q, of_q))
                } else {
                    ((q, of_q), (p, of_p))
                };
                let share = steps.div(steps.sub(bound, of_a), steps.sub(of_b, of_a));
                out.push(steps.between(a, b, share));
            }
        }
        left = (0..out.len())
            .filter(|&n| out[n] != out[(n + out.len() - 1) % out.len()])
            .map(|n| out[n])
            .collect();
    }
    left
}
