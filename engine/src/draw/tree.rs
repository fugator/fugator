//! The straight pieces of a stroke, those that lie near one another together, so that who looks for one does not ask
//! each: the pieces that reach a texel, and the one whose centre line comes nearest to a point or to a ray.

use super::tube::Tube;
use super::vector::V3;
use super::view::View;

/// So many pieces lie together where no more are apart.
const TOGETHER: usize = 8;

/// All nodes, each before those that it holds, and these before what lies behind it.
#[derive(Clone, Debug)]
pub(super) struct Tree {
    nodes: Vec<Node>,
    /// How far the steps to a place on a piece are off, at most.
    off: f64,
}

#[derive(Clone, Debug)]
pub(super) struct Node {
    /// The next node that this one does not hold.
    behind: u32,
    /// From one piece to another, for one that holds no nodes; else none.
    pieces: [u32; 2],
    /// The box in which the centre lines lie.
    least: V3,
    greatest: V3,
    /// The texels outside of which no ray meets one of them.
    columns: [u32; 2],
    rows: [u32; 2],
}

/// What nodes and boxes a piece takes, in bytes.
pub(super) const OF_A_PIECE: usize = 2 * size_of::<Node>() / TOGETHER;

impl Tree {
    /// None where a step with one of them may give no number.
    pub(super) fn new(tubes: &[Tube]) -> Option<Tree> {
        if tubes.is_empty() || !tubes.iter().all(|tube| tube.ends().1) {
            return None;
        }
        let mut nodes = Vec::with_capacity(2 * tubes.len().div_ceil(TOGETHER));
        hold(&mut nodes, tubes, [0, tubes.len()]);
        let ends = nodes[0].least.iter().chain(&nodes[0].greatest);
        let farthest = ends.fold(0.0, |all, x| x.abs().max(all));
        Some(Tree {
            nodes,
            // A place on a piece takes four steps, each off by at most 2⁻²⁴ of what it computes with.
            off: f64::from(farthest) / 1048576.0 + 1e-21,
        })
    }

    /// The pieces that can cover something of a texel, in their order.
    pub(super) fn at<'t>(
        &'t self,
        tubes: &'t [Tube],
        [column, row]: [usize; 2],
    ) -> impl Iterator<Item = usize> + 't {
        let is_in = |[start, end]: [u32; 2], at: usize| start as usize <= at && at < end as usize;
        let leaves = self.leaves(move |node| is_in(node.columns, column) && is_in(node.rows, row));
        leaves.filter(move |&piece| {
            tubes[piece].columns().contains(&column) && tubes[piece].rows().contains(&row)
        })
    }

    /// The pieces in nodes for which this holds, and for all nodes that hold them.
    fn leaves(&self, holds: impl Fn(&Node) -> bool) -> impl Iterator<Item = usize> {
        let mut next = 0;
        let nodes = std::iter::from_fn(move || {
            loop {
                let node = self.nodes.get(next)?;
                if !holds(node) {
                    next = node.behind as usize;
                    continue;
                }
                next += 1;
                return Some(node.pieces);
            }
        });
        nodes.flat_map(|[start, end]| start as usize..end as usize)
    }

    /// The piece for which `of` gives the least number, of several the first, and what else it gives there. No piece
    /// in a node gives a number below that of `beyond`. It asks `first` at first.
    fn least<T>(
        &self,
        first: usize,
        beyond: impl Fn(&Node) -> f64,
        of: impl Fn(usize) -> (f32, T),
    ) -> (usize, T) {
        let (mut least, mut what) = of(first);
        let mut found = first;
        let mut next = 0;
        while let Some(node) = self.nodes.get(next) {
            if beyond(node) > f64::from(least) {
                next = node.behind as usize;
                continue;
            }
            for piece in node.pieces[0] as usize..node.pieces[1] as usize {
                let (number, other) = of(piece);
                if number < least || (number == least && piece < found) {
                    (least, what, found) = (number, other, piece);
                }
            }
            next += 1;
        }
        (found, what)
    }

    /// The piece whose centre line comes nearest to a point, and where on it that is (DRAW-66).
    pub(super) fn nearest_to(&self, tubes: &[Tube], first: usize, point: V3) -> (usize, f32) {
        let beyond = |node: &Node| {
            let mut square = 0.0;
            for (n, &at) in point.iter().enumerate() {
                let before = f64::from(node.least[n]) - f64::from(at);
                let behind = f64::from(at) - f64::from(node.greatest[n]);
                let apart = (before.max(behind) - self.off).max(0.0);
                square += apart * apart;
            }
            square * CERTAINLY
        };
        self.least(first, beyond, |piece| tubes[piece].nearest_to(point))
    }

    /// The piece whose centre line comes nearest to a ray, where on it that is and how deep on the ray (DRAW-68).
    pub(super) fn nearest_to_ray(
        &self,
        tubes: &[Tube],
        first: usize,
        (view, ray): (&View, V3),
    ) -> (usize, (f32, f32)) {
        let (eye, ray_exact) = (view.eye.map(f64::from), ray.map(f64::from));
        let [x, y, z] = ray_exact;
        let long = (x * x + y * y + z * z).sqrt();
        let farthest = eye.iter().fold(0.0, |all: f64, x| all.max(x.abs()));
        let off = 2.0 * self.off + farthest / 524288.0;
        let beyond = |node: &Node| {
            // The ball around the box.
            let (mut to, mut square) = ([0.0; 3], 0.0);
            for n in 0..3 {
                let [least, greatest] = [node.least[n], node.greatest[n]].map(f64::from);
                to[n] = (least + greatest) / 2.0 - eye[n];
                square += (greatest - least) * (greatest - least) / 4.0;
            }
            let [a, b, c] = to;
            let [p, q, r] = [b * z - c * y, c * x - a * z, a * y - b * x];
            let from_the_ray = (p * p + q * q + r * r).sqrt() / long;
            let apart = (from_the_ray - square.sqrt() - off).max(0.0);
            apart * apart * CERTAINLY
        };
        self.least(first, beyond, |piece| {
            let (square, s, depth) = tubes[piece].nearest_to_ray(view, ray);
            (square, (s, depth))
        })
    }
}

/// The square of a distance has at least so much of it after its steps.
const CERTAINLY: f64 = 1.0 - 1.0 / 1048576.0;

/// Adds the node that holds these pieces.
fn hold(nodes: &mut Vec<Node>, tubes: &[Tube], [start, end]: [usize; 2]) {
    let here = nodes.len();
    let of_all = |pick: fn(f32, f32) -> f32| -> V3 {
        let ends = tubes[start..end].iter().flat_map(|tube| tube.ends().0);
        let all = ends.reduce(|a, b| std::array::from_fn(|n| pick(a[n], b[n])));
        all.expect("it holds a piece")
    };
    let (mut columns, mut rows) = ([u32::MAX, 0], [u32::MAX, 0]);
    for tube in &tubes[start..end] {
        for (all, of) in [(&mut columns, tube.columns()), (&mut rows, tube.rows())] {
            *all = [all[0].min(of.start as u32), all[1].max(of.end as u32)];
        }
    }
    let is_a_leaf = end - start <= TOGETHER;
    nodes.push(Node {
        behind: 0,
        pieces: if is_a_leaf {
            [start as u32, end as u32]
        } else {
            [0, 0]
        },
        least: of_all(f32::min),
        greatest: of_all(f32::max),
        columns,
        rows,
    });
    if !is_a_leaf {
        let middle = start + (end - start).div_ceil(TOGETHER).div_ceil(2) * TOGETHER;
        hold(nodes, tubes, [start, middle]);
        hold(nodes, tubes, [middle, end]);
    }
    nodes[here].behind = nodes.len() as u32;
}

#[cfg(test)]
mod tests {
    use super::super::curve::Point;
    use super::super::vector;
    use super::super::view::Rays;
    use super::*;

    /// A stroke that passes the camera has pieces that no ray meets, and those before it are found as fast.
    #[test]
    fn a_piece_behind_the_camera_is_in_the_tree() {
        let rays = Rays::new(View::CANVAS, 320, 180);
        let behind = vector::minus(View::CANVAS.eye, View::CANVAS.forward);
        let points = [behind, View::CANVAS.eye, [0.0; 3]].map(|place| Point {
            place,
            width: 0.01,
            color: [1.0; 4],
            length: 0.0,
        });
        let tubes = [0, 1].map(|n| Tube::new(&points[n], &points[n + 1], &rays));
        assert!(tubes[0].columns().is_empty() && !tubes[1].columns().is_empty());
        assert!(Tree::new(&tubes).is_some());
    }
}
