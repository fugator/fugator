//! Room for the nodes that are open. Where the nodes lie is kept for when all are closed (ADR-0158), and nothing of that
//! changes because one looks into one of them: as long as it is open, what lies beside it goes to the right and what lies
//! below it goes down, as far as it has grown there. All else stays, and none comes to lie on another that did not before.

use super::Graph;
use super::layout::{Layout, Point, Rect};
use super::places::{Places, goes_with, ground};

/// How near two boxes may come that lie beside one another, or one below the other.
const TIGHT: f64 = 5.0;
const BESIDE: f64 = 11.0;

/// How far a place on the sheet may be from another one that is the same.
const NEAR: f64 = 0.001;

/// How many places it looks at, at most, for a node that others push to where one has put it.
const TRIES: usize = 12;

/// How far this one is pushed by those that lie above it, where they share a column.
fn pushed_down<'r>(at: &Rect, others: impl Iterator<Item = (&'r Rect, &'r f64)>) -> f64 {
    let pushes = others.filter(|(of, _)| {
        of.bottom() <= at.y + NEAR && of.x < at.right() + BESIDE && at.x < of.right() + BESIDE
    });
    pushes.fold(0.0, |most, (_, by)| most.max(*by))
}

/// How far this one is pushed by those that lie left of it, where they share a row.
fn pushed_aside<'r>(at: &Rect, others: impl Iterator<Item = (&'r Rect, &'r f64)>) -> f64 {
    let pushes = others.filter(|(of, _)| {
        of.right() <= at.x + NEAR && of.y < at.bottom() + TIGHT && at.y < of.bottom() + TIGHT
    });
    pushes.fold(0.0, |most, (_, by)| most.max(*by))
}

/// Where boxes lie once they have these sizes: first they go aside, and then down.
pub(super) fn made(small: &[Rect], sizes: &[[f64; 2]]) -> Vec<Rect> {
    let mut large = small.to_vec();
    // The column of each reaches from where it was to where it is to be.
    let mut columns = small.to_vec();
    let mut order: Vec<usize> = (0..small.len()).collect();
    order.sort_by(|&a, &b| small[a].x.total_cmp(&small[b].x));
    // How far each pushes others: as far as it goes itself, and grows.
    let mut pushes = vec![0.0; small.len()];
    for (count, &k) in order.iter().enumerate() {
        let before = order[..count].iter().map(|&k| (&small[k], &pushes[k]));
        let by = pushed_aside(&small[k], before);
        let [width, _] = sizes[k];
        large[k].x += by;
        columns[k].width = (by + width).max(small[k].width);
        pushes[k] = by + (width - small[k].width).max(0.0);
    }
    order.sort_by(|&a, &b| small[a].y.total_cmp(&small[b].y));
    for (count, &k) in order.iter().enumerate() {
        let before = order[..count].iter().map(|&k| (&columns[k], &pushes[k]));
        let by = pushed_down(&columns[k], before);
        let [width, height] = sizes[k];
        large[k] = Rect {
            y: small[k].y + by,
            width,
            height,
            ..large[k]
        };
        pushes[k] = by + (height - small[k].height).max(0.0);
    }
    large
}

/// How far boxes are pushed aside and down once they have these sizes, each distance once.
fn pushes(small: &[Rect], sizes: &[[f64; 2]]) -> [Vec<f64>; 2] {
    let large = made(small, sizes);
    let by = |of: &dyn Fn(&Rect, &Rect) -> [f64; 2]| {
        let mut all: Vec<f64> = small
            .iter()
            .zip(&large)
            .flat_map(|(was, is)| of(was, is))
            .collect();
        all.push(0.0);
        all.sort_by(f64::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() < NEAR);
        all
    };
    [
        by(&|was, is| [is.x - was.x, is.right() - was.right()]),
        by(&|was, is| [is.y - was.y, is.bottom() - was.bottom()]),
    ]
}

/// How far apart two places are, along the edges of the sheet.
fn far(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs()
}

/// A point of a region, or of the sheet, from which the places there are counted, whether or not one has put a node there
/// somewhere.
pub(super) fn point(layout: &Layout, region: Option<usize>) -> Point {
    let edge = || region.map_or(Point::default(), |region| layout.boxes[region].corner());
    layout.point_of(region).unwrap_or_else(edge)
}

/// A graph laid out with the nodes open that are, and as it is with all closed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Opened {
    /// None where none is open.
    closed: Option<Layout>,
    pub seen: Layout,
}

impl Opened {
    /// The graph, whose nodes lie where these places say it once all are closed.
    pub fn of(graph: &Graph, places: &Places) -> Opened {
        if !graph.nodes.iter().any(|node| node.is_open) {
            let (closed, seen) = (None, Layout::with(graph, places));
            return Opened { closed, seen };
        }
        let mut shut = graph.clone();
        shut.nodes.iter_mut().for_each(|node| node.is_open = false);
        let closed = Layout::with(&shut, places);
        let seen = Layout::opened(graph, &closed);
        let closed = Some(closed);
        Opened { closed, seen }
    }

    /// How it is laid out with all closed.
    pub fn closed(&self) -> &Layout {
        self.closed.as_ref().unwrap_or(&self.seen)
    }

    /// The places after the graph was laid out by these. What is open changes nothing there.
    pub fn after(&self, graph: &Graph, places: &Places) -> Places {
        places.after(graph, self.closed())
    }

    /// The places as all in the region of this node lie by now, whether or not someone has put one there somewhere.
    pub fn held(&self, graph: &Graph, places: &Places, node: usize) -> Places {
        places.held(graph, self.closed(), node)
    }

    /// The places after someone has put this node where it lies in this layout, which is the one that is seen but for
    /// that, and is seen from now on until the graph is laid out again. Where the node cannot lie there, because what is
    /// open pushes it away wherever it lies with all closed, its place is as near to that as one is found.
    pub fn put(&mut self, graph: &Graph, places: &Places, mut held: Layout, node: usize) -> Places {
        let Some(closed) = &self.closed else {
            let places = places.moved(graph, &held, node);
            self.seen = held;
            return places;
        };
        let from = |of: &Layout, ground: Point| {
            let at = of.boxes[node];
            [at.x - ground.x, at.y - ground.y]
        };
        let ground = self.ground(graph, node);
        let wanted = from(&held, ground);
        let mut best = None;
        let mut nearest = f64::INFINITY;
        for beside_others in [false, true] {
            // A place is a whole number.
            let is_there = |nearest: f64| nearest <= 1.0 + NEAR;
            let ways = self.ways(graph, closed, node, (&held, beside_others));
            for [x, y] in ways.into_iter().take(TRIES) {
                if is_there(nearest) {
                    break;
                }
                let by = Point { x, y };
                let places = places.moved(graph, &closed.moved(graph, node, by), node);
                let after = Opened::of(graph, &places);
                let far = far(from(&after.seen, after.ground(graph, node)), wanted);
                if far < nearest {
                    (nearest, best) = (far, Some((places, after.closed)));
                }
            }
        }
        // From here the places are counted now, there as with all closed.
        held.counts_from(graph.nodes[node].parent, ground);
        self.seen = held;
        match best {
            Some((places, closed)) => {
                self.closed = closed;
                places
            }
            None => places.clone(),
        }
    }

    /// How far this node may go from where it lies with all closed so that the others push it to where it is held, or
    /// near that: what brings it nearest comes first. Those that push it go as far as some of them do now; to find more,
    /// it may also go close beside another one, above or below it, where that one pushes it no longer, or only just.
    fn ways(
        &self,
        graph: &Graph,
        closed: &Layout,
        node: usize,
        (held, beside_others): (&Layout, bool),
    ) -> Vec<[f64; 2]> {
        let region = graph.nodes[node].parent;
        let beside = (0..graph.nodes.len()).filter(|&k| graph.nodes[k].parent == region);
        let beside: Vec<usize> = beside.collect();
        let sizes = beside.iter().map(|&k| held.boxes[k]);
        let sizes: Vec<[f64; 2]> = sizes.map(|of| [of.width, of.height]).collect();
        let small: Vec<Rect> = beside.iter().map(|&k| closed.boxes[k]).collect();
        let (was, is) = (point(held, region), point(closed, region));
        let (at, start) = (held.boxes[node], closed.boxes[node]);
        let at = [at.x - was.x + is.x, at.y - was.y + is.y];
        let lies_after = |[x, y]: [f64; 2]| {
            let mut small = small.clone();
            for (of, &k) in small.iter_mut().zip(&beside) {
                if goes_with(graph, k, node) {
                    (of.x, of.y) = (of.x + x, of.y + y);
                }
            }
            let mut made = beside.iter().zip(made(&small, &sizes));
            let lies = made.find(|(k, _)| **k == node).expect("it is one of them");
            [lies.1.x, lies.1.y]
        };
        let [aside, down] = pushes(&small, &sizes);
        let mut aside: Vec<f64> = aside.iter().map(|by| at[0] - start.x - by).collect();
        let mut down: Vec<f64> = down.iter().map(|by| at[1] - start.y - by).collect();
        let (few, some) = (aside.len(), down.len());
        if beside_others {
            let others = beside.iter().filter(|&&k| !goes_with(graph, k, node));
            for of in others.map(|&k| closed.boxes[k]) {
                // A place is rounded and may not come nearer by that.
                aside.push(of.x - BESIDE - 1.0 - start.right());
                aside.push(of.right() + BESIDE + 1.0 - start.x);
                down.push(of.y - TIGHT - 1.0 - start.bottom());
                down.push(of.bottom() + 1.0 - start.y);
                down.push(of.bottom() + TIGHT + 1.0 - start.y);
            }
        }
        let mut ways: Vec<(f64, [f64; 2])> = Vec::new();
        for (a, &x) in aside.iter().enumerate() {
            for (b, &y) in down.iter().enumerate() {
                // Close beside one and close above another at once would take too long.
                if a < few || b < some {
                    ways.push((far(lies_after([x, y]), at), [x, y]));
                }
            }
        }
        ways.sort_by(|a, b| a.0.total_cmp(&b.0));
        ways.into_iter().map(|(_, by)| by).collect()
    }

    /// The point on which a node lies, where it is seen: the same as long as nobody puts anything but this node anywhere.
    pub fn ground(&self, graph: &Graph, node: usize) -> Point {
        let region = graph.nodes[node].parent;
        let ground = ground(graph, self.closed(), node);
        let (is, was) = (point(&self.seen, region), point(self.closed(), region));
        Point {
            x: ground.x - was.x + is.x,
            y: ground.y - was.y + is.y,
        }
    }
}
