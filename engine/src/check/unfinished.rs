//! What a hole leaves unfinished beyond its own place, once the types are known (`88-failure`): a call that lacks
//! what must stand in the text (HOLE-05), and one of a kernel, in which nothing can fail alone (GPU-20).

use std::collections::{HashMap, HashSet};

use super::Checker;
use crate::scope::Role;

impl Checker<'_, '_> {
    pub(super) fn find_what_is_unfinished(&mut self) {
        let scoped = self.scoped;
        self.unfinished.calls.clone_from(&scoped.unfinished);
        if scoped.blanks.is_empty() && self.lacking.is_empty() {
            return;
        }
        // Which way a cell takes, the text can say behind a name too (RASTER-78).
        let resizes = scoped.resizes.iter();
        let to_come = resizes.filter(|&(_, &how)| self.shown_behind(how).has_a_hole);
        let mut calls: Vec<usize> = to_come.map(|(&prev, _)| prev).collect();
        // How often a loop computes a raster stands in the text (GPU-46).
        for id in 0..scoped.roles.len() {
            if scoped.lacks_a_bound(self.tree, id) && self.is_over_a_raster(id) {
                calls.push(id);
            }
        }
        self.unfinished.calls.extend(calls);
        self.find_unfinished_kernels();
    }

    /// Whether the loop at this node stands on the top level and starts with a texture or a volume.
    fn is_over_a_raster(&self, id: usize) -> bool {
        let Role::Operation { args, .. } = &self.scoped.roles[id] else {
            return false;
        };
        let start = args.first();
        start.is_some_and(|&start| self.over_sides(start).is_some()) && self.places.is_on_top(id)
    }

    /// The calls with a GPU body in which a hole stands, or which reaches one, and so those that a value on the GPU
    /// lifts, and those where the library mixes texel by texel.
    fn find_unfinished_kernels(&mut self) {
        let scoped = self.scoped;
        let mut bodies: Vec<usize> = self.places.bodies.iter().map(|body| body.node).collect();
        if bodies.is_empty() {
            return;
        }
        let is_a_function =
            |id: &usize| matches!(scoped.roles[*id], Role::Fn { .. } | Role::Defop(_));
        bodies.extend((0..scoped.roles.len()).filter(is_a_function));
        bodies.sort_unstable();
        bodies.dedup();
        let holds_one = |body: &usize| {
            let inside = *body..scoped.ends[*body];
            let mut holes = scoped.blanks.range(inside.clone());
            holes.next().is_some() || self.lacking.range(inside).next().is_some()
        };
        let mut unfinished: HashSet<usize> = bodies.iter().copied().filter(holds_one).collect();
        if unfinished.is_empty() {
            return;
        }
        let calls = bodies.into_iter().map(|body| {
            let called = self.called_from(body).into_iter();
            (body, called.map(|of| of.node).collect())
        });
        let calls: HashMap<usize, Vec<usize>> = calls.collect();
        loop {
            let reaches = |(_, called): &(&usize, &Vec<usize>)| {
                called.iter().any(|body| unfinished.contains(body))
            };
            let more: Vec<usize> = calls
                .iter()
                .filter(reaches)
                .map(|(&body, _)| body)
                .collect();
            let before = unfinished.len();
            unfinished.extend(more);
            if unfinished.len() == before {
                break;
            }
        }
        let is_unfinished = |bodies: &[usize]| bodies.iter().any(|of| unfinished.contains(of));
        let written = scoped.written_kernels(&self.kinds).into_iter();
        let written = written.filter(|&(_, body)| is_unfinished(&[scoped.behind_names(body)]));
        let mut kernels: HashSet<usize> = written.map(|(call, _)| call).collect();
        for call in self.places.written.lifted(scoped) {
            let forms = self.ways.one(scoped, call, None);
            if forms.is_some_and(|forms| is_unfinished(&forms)) {
                kernels.insert(call);
            }
        }
        for node in self
            .ways
            .places()
            .filter(|&node| scoped.mixes(self.tree, node))
        {
            let forms = self.ways.one(scoped, node, Some(true));
            if forms.is_some_and(|forms| is_unfinished(&forms)) {
                kernels.insert(node);
            }
        }
        self.unfinished.kernels = kernels;
        unfinished.retain(is_a_function);
        self.unfinished.functions = unfinished;
    }
}
