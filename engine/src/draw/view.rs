//! The camera of a drawing (`76-camera`): the view it gives, where a point of the world lies in the
//! space of the target, and the rays from the eye through its probes.

use super::angle::double_tangent;
use super::bound::Sight;
use super::outline::Along;
use super::vector::{self, V3};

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
    pub(crate) fn of(camera: &Camera) -> Option<View> {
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
        let toward = vector::minus(target, eye);
        if vector::cross(toward, up) == [0.0; 3]
            || fov <= 0.0
            || fov >= 180.0
            || near <= 0.0
            || near >= far
        {
            return None;
        }
        let forward = vector::unit(toward);
        let right = vector::unit(vector::cross(forward, up));
        let up = vector::unit(vector::cross(right, forward));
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
    pub(super) fn depth(&self, q: V3) -> f32 {
        vector::dot(vector::minus(q, self.eye), self.forward)
    }

    /// Where a point of the world lies in the space of a target with this ratio of its sides (CAM-06).
    pub(super) fn project(&self, q: V3, aspect: f32) -> [f32; 2] {
        let v = vector::minus(q, self.eye);
        let high = self.depth(q) * self.k;
        let x = vector::dot(v, self.right) / (high * aspect);
        let y = vector::dot(v, self.up) / high;
        [0.5 + x, 0.5 - y]
    }

    /// The point of a ray at this depth.
    pub(super) fn point(&self, ray: V3, depth: f32) -> V3 {
        vector::plus(self.eye, vector::times(ray, depth))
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
    /// What the bounds of tubes need of all that.
    pub(super) sight: Sight,
    /// For each column of probes its place, and what every ray through it has in common.
    across: Vec<(f32, V3)>,
    /// For each row of probes its place, and what is added there.
    down: Vec<(f32, V3)>,
}

impl Rays {
    pub(crate) fn new(view: View, width: usize, height: usize) -> Rays {
        let aspect = (width as f64 / height as f64) as f32;
        let across = places(width).map(|x| (x, of_a_column(&view, aspect, x)));
        let down = places(height).map(|y| (y, of_a_row(&view, y)));
        let (across, down) = (across.collect(), down.collect());
        Rays {
            view,
            width,
            height,
            aspect,
            sight: Sight::new(&view, [width, height], aspect),
            across,
            down,
        }
    }

    pub(crate) fn aspect(&self) -> f32 {
        self.aspect
    }

    /// The bits of all that the view says.
    pub(crate) fn bits_of_the_view(&self) -> [u32; 15] {
        let View {
            eye,
            forward,
            right,
            up,
            k,
            near,
            far,
        } = self.view;
        let mut all = [eye, forward, right, up].into_iter().flatten();
        std::array::from_fn(|n| match n {
            12 => k.to_bits(),
            13 => near.to_bits(),
            14 => far.to_bits(),
            _ => all.next().expect("twelve come first").to_bits(),
        })
    }

    /// How many texels of the target one unit is wide that lies in a plane from one of these points to the other, where it
    /// is seen as widest between these corners, if it lies across the view there. One that leads away from the camera at
    /// the edge of a wide view is wider.
    pub(crate) fn texels(&self, [zero, one]: [V3; 2], corners: &[V3]) -> f64 {
        let depths = corners.iter().map(|&corner| self.view.depth(corner));
        let near = depths.fold(f32::INFINITY, f32::min).max(self.view.near);
        let unit = vector::length(vector::minus(one, zero));
        f64::from(unit) * self.height as f64 / f64::from(near * self.view.k)
    }

    /// Whether one sees nothing of what lies between these points: they all lie before the view, behind it, or beyond the
    /// same side of the target, by a texel at least.
    pub(crate) fn passes_by(&self, points: &[V3]) -> bool {
        let View {
            eye,
            right,
            up,
            k,
            near,
            far,
            ..
        } = self.view;
        let sides = [self.width, self.height].map(|side| 0.5 + 1.0 / side as f64);
        let is_out = |&q: &V3| {
            let depth = self.view.depth(q);
            let high = f64::from(depth) * f64::from(k);
            let ends = [high * f64::from(self.aspect) * sides[0], high * sides[1]];
            let v = vector::minus(q, eye);
            let [x, y] = [right, up].map(|along| f64::from(vector::dot(v, along)));
            // Each of these is a half of space, so that what lies between points of it lies in it, too.
            [
                depth < near,
                depth > far,
                x > ends[0],
                -x > ends[0],
                y > ends[1],
                -y > ends[1],
            ]
        };
        let out = points.iter().map(is_out);
        let out = out.reduce(|a, b| std::array::from_fn(|n| a[n] && b[n]));
        out.is_some_and(|out| out.contains(&true))
    }

    /// The direction of the ray through the middle of a tile of so many texels to each side, given by its column and row.
    pub(super) fn through_a_tile(&self, tile: [usize; 2], side: usize) -> V3 {
        let middle = |n: usize, of: usize| (tile[n] as f64 + 0.5) * side as f64 / of as f64;
        let (x, y) = (middle(0, self.width) as f32, middle(1, self.height) as f32);
        vector::plus(
            of_a_column(&self.view, self.aspect, x),
            of_a_row(&self.view, y),
        )
    }

    /// For each texel to the right, and then for each one down, its four places and its middle, each with what the rays there
    /// have in common.
    pub(super) fn numbers(&self) -> impl Iterator<Item = [f32; 4]> {
        let both = self.across.iter().chain(&self.down);
        both.map(|&(place, [x, y, z])| [place, x, y, z])
    }

    /// The columns of the probes, and the rows of them: of each texel those of its field, or its middle.
    pub(super) fn across(&self, is_middle: bool) -> Along<'_, (f32, V3)> {
        Along::new(&self.across, |of| of.0, is_middle)
    }

    pub(super) fn down(&self, is_middle: bool) -> Along<'_, (f32, V3)> {
        Along::new(&self.down, |of| of.0, is_middle)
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
        self.between([texel; 2])
    }

    /// The same of all texels from the first of these to the last one.
    pub(super) fn between(&self, [first, last]: [[usize; 2]; 2]) -> [[f32; 2]; 2] {
        [self.place(first, 0), self.place(last, MIDDLE - 1)]
    }

    /// The direction of the ray through it: the eye plus t times it has the depth t.
    pub(super) fn ray(&self, [column, row]: [usize; 2], probe: usize) -> V3 {
        let (a, b) = in_texel(probe);
        vector::plus(
            self.across[column * PLACES + a].1,
            self.down[row * PLACES + b].1,
        )
    }
}

/// What the rays through all probes at this place to the right have in common.
fn of_a_column(view: &View, aspect: f32, x: f32) -> V3 {
    let slope = (x - 0.5) * view.k * aspect;
    vector::plus(view.forward, vector::times(view.right, slope))
}

/// What is added to it at this place down.
fn of_a_row(view: &View, y: f32) -> V3 {
    vector::times(view.up, (0.5 - y) * view.k)
}

/// The places of the probes along a side of a target, for each texel the four and its middle.
fn places(side: usize) -> impl Iterator<Item = f32> {
    let at = [0.125, 0.375, 0.625, 0.875, 0.5];
    (0..side).flat_map(move |n| at.map(|part| ((n as f64 + part) / side as f64) as f32))
}
