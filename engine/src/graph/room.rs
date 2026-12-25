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

/// How often it looks at most for the place of a node that others push to where one has put it.
const TRIES: usize = 8;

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

    fn closed(&self) -> &Layout {
        self.closed.as_ref().unwrap_or(&self.seen)
    }

    /// The places after the graph was laid out by these. What is open changes nothing there.
    pub fn after(&self, graph: &Graph, places: &Places) -> Places {
        places.after(graph, self.closed())
    }

    /// The places after someone has put this node where it lies in this layout, which is the one that is seen but for
    /// that.
    pub fn put(&self, graph: &Graph, places: &Places, held: &Layout, node: usize) -> Places {
        let Some(closed) = &self.closed else {
            return places.moved(graph, held, node);
        };
        let region = graph.nodes[node].parent;
        let beside = (0..graph.nodes.len()).filter(|&k| graph.nodes[k].parent == region);
        let beside: Vec<usize> = beside.collect();
        let sizes = beside.iter().map(|&k| held.boxes[k]);
        let sizes: Vec<[f64; 2]> = sizes.map(|of| [of.width, of.height]).collect();
        let (was, is) = (point(held, region), point(closed, region));
        let at = held.boxes[node];
        let at = [at.x - was.x + is.x, at.y - was.y + is.y];
        // Where it is to lie with all closed, so that the others push it to where it is now.
        let from = closed.boxes[node];
        let mut by = [at[0] - from.x, at[1] - from.y];
        let mut best = (f64::INFINITY, by);
        for _ in 0..TRIES {
            let mut small: Vec<Rect> = beside.iter().map(|&k| closed.boxes[k]).collect();
            let goes = beside.iter().zip(&mut small);
            for (_, of) in goes.filter(|(k, _)| goes_with(graph, **k, node)) {
                (of.x, of.y) = (of.x + by[0], of.y + by[1]);
            }
            let made = made(&small, &sizes);
            let lies = beside.iter().zip(made).find(|(k, _)| **k == node);
            let lies = lies.expect("it is one of them").1;
            let off = [lies.x - at[0], lies.y - at[1]];
            let far = off[0].abs() + off[1].abs();
            if far < best.0 {
                best = (far, by);
            }
            if far < NEAR {
                break;
            }
            by = [by[0] - off[0], by[1] - off[1]];
        }
        let [x, y] = best.1;
        places.moved(graph, &closed.moved(graph, node, Point { x, y }), node)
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
