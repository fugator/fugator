//! What a hand does with the nodes that are chosen, as one change of the text that the graph was made from (`edit`).

use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::ops::Range;

use super::hand::written;
use super::{Entry, Graph, Kind, Node};
use crate::edit::{Change, Clip, Gesture, Refusal, declared_by_a_chain, without};

impl Graph {
    /// Whether one can choose a node with others: not `main`, which is only where the others stand, nor a line that
    /// divides the text, nor what is a part of its form, as a branch of a `match` and a method are.
    pub fn is_one_to_choose(&self, node: usize) -> bool {
        let of = &self.nodes[node];
        let is_a_method = of.kind == Kind::Definition && of.parent.is_some();
        !matches!(of.kind, Kind::Main | Kind::Divider | Kind::Branch) && !is_a_method
    }

    /// Copies these nodes, and says which node each copy is of. What stands in the text of one, or lies in it, goes with it.
    pub fn copy(&self, text: &str, nodes: &[usize]) -> Result<(Clip, Vec<usize>), Refusal> {
        let mut ranges = nodes.iter().map(|&node| &self.nodes[node].range);
        if let Some(head) = ranges.find_map(|at| declared_by_a_chain(text, at)) {
            return Err(Refusal::Stays(head));
        }
        let all = nodes.iter().map(|&node| {
            let of = &self.nodes[node];
            (of.range.clone(), of.named_at.clone())
        });
        let (clip, order) = Clip::of(text, all.collect())?;
        Ok((clip, order.into_iter().map(|k| nodes[k]).collect()))
    }

    /// Whether nodes can go into a region: not into an `if` beside its branches, for one.
    pub fn has_a_body(&self, region: usize) -> bool {
        self.inside(region).is_some()
    }

    /// Puts copied nodes into a region, and what stands on the sheet into the file in which that is, or into the first one.
    /// For the sheet any node says which file is meant; it needs no body.
    pub fn paste(&self, text: &str, region: Option<usize>, clip: &Clip) -> Result<Change, Refusal> {
        let inside = region.and_then(|region| self.inside(region));
        let begins = region.map(|region| &self.nodes[region].range);
        let module = inside.as_ref().or(begins).map_or(0, |of| of.start);
        clip.put(text, module, inside.as_ref())
    }

    /// The nodes of the graph after a change that are what it has put in, each behind its number in the clip.
    pub fn copies(&self, change: &Change) -> Vec<(usize, usize)> {
        let node = |(number, of): &(usize, Range<usize>)| {
            let nodes = || self.nodes.iter();
            let is_it =
                |node: &Node| node.range == *of && !matches!(node.kind, Kind::Main | Kind::Branch);
            // Of a chain that has a name the last stage is the node.
            let is_named = |node: &Node| {
                let is_in = of.start <= node.range.start && node.range.end <= of.end;
                is_in && node.named_at.iter().any(|at| at.end <= of.start)
            };
            let node = nodes().position(is_it);
            Some((*number, node.or_else(|| nodes().position(is_named))?))
        };
        change.put.iter().filter_map(node).collect()
    }

    /// Takes these nodes out of the text. Where one was read, a hole stays, or what came in at its first wire goes on to
    /// there. What is nested in one and is not among them stays, as a node that nobody reads, but what lies in a region
    /// goes with it. What stands on the sheet goes only where nothing reads it any more ([`without`]).
    pub fn delete(&self, text: &str, nodes: &[usize], goes_on: bool) -> Result<Change, Refusal> {
        let of = |node: &usize| &self.nodes[*node];
        let is_on_the_sheet = |node: &usize| of(node).parent.is_none();
        let all: BTreeSet<usize> = nodes.iter().copied().collect();
        let (forms, mut inner): (Vec<usize>, Vec<usize>) =
            all.into_iter().partition(is_on_the_sheet);
        // What lies in a form that goes does so, too.
        let is_in_one = |node: &usize| {
            let own = of(node).range.start;
            forms.iter().any(|form| of(form).range.contains(&own))
        };
        inner.retain(|node| !is_in_one(node));
        let mut ranges = inner.iter().map(|node| &of(node).range);
        if let Some(head) = ranges.find_map(|at| declared_by_a_chain(text, at)) {
            return Err(Refusal::Stays(head));
        }
        // The last first, and what is nested in another one before that.
        let from_the_end = |node: &usize| (Reverse(of(node).range.start), of(node).range.end);
        inner.sort_by_key(from_the_end);
        let mut change = Change::none(text);
        for node in inner {
            let Some(at) = now(&change, &of(&node).range) else {
                continue;
            };
            let next = self.goes(node, &change, &at, goes_on)?;
            change = change.then(next);
        }
        if !forms.is_empty() {
            let places = forms.iter().map(|node| now(&change, &of(node).range));
            let places = places.collect::<Option<Vec<_>>>().ok_or(Refusal::Place)?;
            let next = without(&change.text, &places)?;
            change = change.then(next);
        }
        Ok(change)
    }

    /// Takes one node out of the text after a change, in which it stands at these bytes.
    fn goes(
        &self,
        node: usize,
        before: &Change,
        at: &Range<usize>,
        goes_on: bool,
    ) -> Result<Change, Refusal> {
        if goes_on && let Some(change) = self.goes_through(node, before, at) {
            return Ok(change);
        }
        written(&before.text, at, |module| {
            let (node, through) = (module.place(at)?, None);
            Ok(Gesture::Delete { node, through })
        })
    }

    /// The same, and what came in at its first wire goes on; none where nothing can.
    fn goes_through(&self, node: usize, before: &Change, at: &Range<usize>) -> Option<Change> {
        if let Ok(change) = passed(&before.text, at) {
            return Some(change);
        }
        let wires = self.nodes[node].inputs.iter();
        let wires = wires.filter(|input| input.of == Entry::Wire);
        let wires = wires.filter_map(|input| now(before, &input.last));
        let mut wires = wires.filter(|of| &before.text[of.clone()] != "_");
        let mut wire = None;
        let change = written(&before.text, at, |module| {
            // At the head of a call stands what it calls.
            let first = wires.find_map(|of| {
                let number = module.input_of(at, &of).filter(|&number| number > 0)?;
                Some((of, number))
            });
            let (of, number) = first.ok_or(Refusal::Place)?;
            wire = Some(of);
            let (node, through) = (module.place(at)?, Some(number));
            Ok(Gesture::Delete { node, through })
        });
        let change = change.ok()?;
        // A name that would only stand for what goes on is one too many.
        let left = change.place_of(&wire?);
        Some(match left.map(|at| passed(&change.text, &at)) {
            Some(Ok(next)) => change.then(next),
            _ => change,
        })
    }
}

/// Where a piece of the text before a change stands behind it, or what stands there for it.
fn now(change: &Change, of: &Range<usize>) -> Option<Range<usize>> {
    change.place_of(of).or_else(|| change.instead_of(of))
}

/// Takes the name away that these bytes give another name.
fn passed(text: &str, at: &Range<usize>) -> Result<Change, Refusal> {
    written(text, at, |module| {
        let node = module.place(at)?;
        Ok(Gesture::Pass { node })
    })
}
