//! The camera of a drawing (`76-camera`): the view it gives, where a point of the world lies in the
//! space of the target, and the rays from the eye through its probes.

use super::angle::double_tangent;
use super::steps::{Steps, V3};

/// The columns, or the rows, of the probes of a texel, and with them its middle (DRAW-40).
const PLACES: usize = 5;

/// The probes of a texel, row by row, and after them its middle.
pub(crate) const PROBES: usize = 17;

/// The place of the middle of a texel among its probes.
pub(crate) const MIDDLE: usize = 16;

/// The column and the row of a probe in its texel.
fn in_texel(probe: usize) -> (usize, usize) {
    if probe == MIDDLE {
        (4, 4)
    } else {
        (probe % 4, probe / 4)
    }
}

/// A value of the type `Camera` (CAM-03).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Camera {
    pub(crate) eye: V3,
    pub(crate) target: V3,
    pub(crate) up: V3,
    pub(crate) fov: f32,
    pub(crate) near: f32,
    pub(crate) far: f32,
}

/// `near` and `far` of a camera that does not name them (CAM-05).
pub(crate) const NEAR: f32 = 0.01;
pub(crate) const FAR: f32 = 1000.0;

/// What a drawing computes with: the eye, the directions of the view, to the right and up, each with
/// length 1, `k` and the bounds (CAM-06).
#[derive(Clone, Copy, Debug)]
pub(crate) struct View {
    pub(crate) eye: V3,
    pub(crate) forward: V3,
    pub(crate) right: V3,
    pub(crate) up: V3,
    pub(crate) k: f32,
    pub(crate) near: f32,
    pub(crate) far: f32,
}

impl View {
    /// The view without a camera (CAM-08).
    pub(crate) const CANVAS: View = View {
        eye: [0.0, 0.0, 8.0],
        forward: [0.0, 0.0, -1.0],
        right: [1.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
        k: 0.25,
        near: NEAR,
        far: FAR,
    };

    /// The view of a camera (CAM-06); none where it draws nothing (CAM-09).
    pub(crate) fn of(camera: &Camera, steps: &impl Steps) -> Option<View> {
        let Camera {
            eye,
            target,
            up,
            fov,
            near,
            far,
        } = *camera;
        if eye == target {
            return None;
        }
        let toward = steps.minus(target, eye);
        if steps.cross(toward, up) == [0.0; 3]
            || fov <= 0.0
            || fov >= 180.0
            || near <= 0.0
            || near >= far
        {
            return None;
        }
        let forward = steps.unit(toward);
        let right = steps.unit(steps.cross(forward, up));
        let up = steps.unit(steps.cross(right, forward));
        Some(View {
            eye,
            forward,
            right,
            up,
            k: double_tangent(fov),
            near,
            far,
        })
    }

    /// The depth of a point (CAM-07).
    pub(super) fn depth(&self, steps: &impl Steps, q: V3) -> f32 {
        steps.dot(steps.minus(q, self.eye), self.forward)
    }

    /// Where a point of the world lies in the space of a target with this ratio of its sides (CAM-06).
    pub(super) fn project(&self, steps: &impl Steps, q: V3, aspect: f32) -> [f32; 2] {
        let v = steps.minus(q, self.eye);
        let high = steps.mul(self.depth(steps, q), self.k);
        let x = steps.div(steps.dot(v, self.right), steps.mul(high, aspect));
        let y = steps.div(steps.dot(v, self.up), high);
        [steps.add(0.5, x), steps.sub(0.5, y)]
    }

    /// The point of a ray at this depth.
    pub(super) fn point(&self, steps: &impl Steps, ray: V3, depth: f32) -> V3 {
        steps.plus(self.eye, steps.times(ray, depth))
    }
}

/// The places of all probes of a target in its space (DRAW-40), and the rays from the eye through them
/// (CAM-06).
#[derive(Clone, Debug)]
pub(crate) struct Rays {
    pub(super) view: View,
    pub(super) width: usize,
    pub(super) height: usize,
    /// Width by height.
    pub(super) aspect: f32,
    /// For each column of probes its place, and what every ray through it has in common.
    across: Vec<(f32, V3)>,
    /// For each row of probes its place, and what is added there.
    down: Vec<(f32, V3)>,
}

impl Rays {
    pub(crate) fn new(view: View, width: usize, height: usize, steps: &impl Steps) -> Rays {
        let aspect = steps.seen((width as f64 / height as f64) as f32);
        let across = places(width).map(|x| {
            let slope = steps.mul(steps.mul(steps.sub(x, 0.5), view.k), aspect);
            (x, steps.plus(view.forward, steps.times(view.right, slope)))
        });
        let down = places(height).map(|y| {
            let slope = steps.mul(steps.sub(0.5, y), view.k);
            (y, steps.times(view.up, slope))
        });
        let (across, down) = (across.collect(), down.collect());
        Rays {
            view,
            width,
            height,
            aspect,
            across,
            down,
        }
    }

    pub(crate) fn aspect(&self) -> f32 {
        self.aspect
    }

    /// Where a probe of a texel, given by its column and row, lies.
    pub(super) fn place(&self, [column, row]: [usize; 2], probe: usize) -> [f32; 2] {
        let (a, b) = in_texel(probe);
        [
            self.across[column * PLACES + a].0,
            self.down[row * PLACES + b].0,
        ]
    }

    /// The first and the last place of the probes of a texel.
    pub(super) fn texel(&self, texel: [usize; 2]) -> [[f32; 2]; 2] {
        [self.place(texel, 0), self.place(texel, MIDDLE - 1)]
    }

    /// The direction of the ray through it: the eye plus t times it has the depth t.
    pub(super) fn ray(&self, steps: &impl Steps, [column, row]: [usize; 2], probe: usize) -> V3 {
        let (a, b) = in_texel(probe);
        steps.plus(
            self.across[column * PLACES + a].1,
            self.down[row * PLACES + b].1,
        )
    }
}

/// The places of the probes along a side of a target, for each texel the four and its middle.
fn places(side: usize) -> impl Iterator<Item = f32> {
    let at = [0.125, 0.375, 0.625, 0.875, 0.5];
    (0..side).flat_map(move |n| at.map(|part| ((n as f64 + part) / side as f64) as f32))
}
