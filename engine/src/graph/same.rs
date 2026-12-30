//! Which node is which after a gesture has changed the text (`edit`), so that it stays where someone has put it and
//! open as it was, although it is called something else now.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use super::layout::Point;
use super::places::Places;
use super::{Graph, Kind, Opened, face, names};
use crate::edit::Change;

/// For each node of the graph of a changed text the number that it had in the graph of the one before, if it was there.
pub fn same(before: &Graph, after: &Graph, change: &Change) -> Vec<Option<usize>> {
    let mut same = vec![None; after.nodes.len()];
    // First what the new text holds, wherever that stands now, then what stands in the place of something else, such as
    // another name in a node that only passes one on.
    pair(before, after, &mut same, |of| change.place_of(of));
    pair(before, after, &mut same, |of| change.instead_of(of));
    same
}

/// Pairs the nodes that have none yet, by where the text of an old one is in the new one.
fn pair(
    before: &Graph,
    after: &Graph,
    same: &mut [Option<usize>],
    place: impl Fn(&Range<usize>) -> Option<Range<usize>>,
) {
    // Several nodes can stand for the same bytes, such as `main` and the only expression in it: they are told apart by
    // what they are, and those of one kind by their order.
    let mut there: HashMap<(Range<usize>, Kind), Vec<usize>> = HashMap::new();
    let has_one: HashSet<usize> = same.iter().flatten().copied().collect();
    for (old, of) in before.nodes.iter().enumerate().rev() {
        if !has_one.contains(&old)
            && let Some(range) = place(&of.range)
        {
            there.entry((range, of.kind)).or_default().push(old);
        }
    }
    for (new, of) in after.nodes.iter().enumerate() {
        if same[new].is_none()
            && let Some(old) = there.get_mut(&(of.range.clone(), of.kind))
        {
            same[new] = old.pop();
        }
    }
}

impl Places {
    /// The places for the graph after a gesture, by which of its nodes was [which](same) before: one that is called
    /// something else now stays where it was, as far as its region has places. New ones that someone has put
    /// somewhere have the middle of their upper edges at these points of the layout with all closed, and so does what one
    /// takes something from stay where it was.
    pub fn follow(
        &self,
        (before, layout): (&Graph, &Opened),
        after: &Graph,
        same: &[Option<usize>],
        put: &[(usize, Point)],
    ) -> Places {
        let mut out = self.clone();
        let (was, is) = (names(before), names(after));
        let layout = layout.closed();
        let put = put.iter().map(|&(new, at)| {
            let width = face::of(&after.nodes[new]).width;
            let at = Point {
                x: at.x - width / 2.0,
                ..at
            };
            (new, at)
        });
        let put: HashMap<usize, Point> = put.collect();
        // Where one lies that has a place: a new one only if someone has put it somewhere.
        let corner = |new: usize| match same[new] {
            Some(old) => Some(layout.boxes[old].corner()),
            None => put.get(&new).copied(),
        };
        let from = |new: usize, region: Option<usize>| match after.nodes[new].with {
            Some(other) => corner(other),
            None => layout.point_of(region),
        };
        let counted = |at: Point, from: Point| [at.x - from.x, at.y - from.y].map(rounded);
        let renamed = same.iter().enumerate();
        let renamed = renamed.filter_map(|(new, old)| Some((new, (*old)?)));
        let renamed: Vec<_> = renamed.filter(|&(new, old)| was[old] != is[new]).collect();
        for &(_, old) in &renamed {
            out.forget(&was[old]);
        }
        for (new, old) in renamed {
            let region = |new: usize| after.nodes[new].parent.map(|k| same[k]);
            if region(new) != before.nodes[old].parent.map(Some) {
                continue;
            }
            if let Some(from) = from(new, before.nodes[old].parent) {
                let at = counted(layout.boxes[old].corner(), from);
                out.call(self, &was[old], &is[new], at);
            }
        }
        for (&new, &at) in &put {
            if let Some(from) = from(new, after.nodes[new].parent.and_then(|k| same[k])) {
                out.put(&is[new], counted(at, from));
            }
        }
        out
    }
}

fn rounded(of: f64) -> i64 {
    of.round() as i64
}
