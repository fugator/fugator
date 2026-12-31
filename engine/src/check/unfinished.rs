//! What a hole leaves unfinished beyond its own place, once the types are known (`88-failure`): a call that lacks
//! what must stand in the text (HOLE-05), and one of a kernel, in which nothing can fail alone (GPU-20).

use std::collections::HashSet;

use super::{Checker, shown_behind};
use crate::scope::Role;

impl Checker<'_, '_> {
    pub(super) fn find_what_is_unfinished(&mut self) {
        let scoped = self.scoped;
        self.unfinished.calls.clone_from(&scoped.unfinished);
        self.find_unfinished_kernels();
        if scoped.blanks.is_empty() && self.lacking.is_empty() {
            return;
        }
        // Which way a cell takes, the text can say behind a name too (RASTER-78).
        let resizes = scoped.resizes.iter();
        let to_come = resizes.filter(|&(_, &how)| shown_behind(self.tree, scoped, how).has_a_hole);
        let mut calls: Vec<usize> = to_come.map(|(&prev, _)| prev).collect();
        // How often a loop computes a raster stands in the text (GPU-46).
        for id in 0..scoped.roles.len() {
            if scoped.lacks_a_bound(self.tree, id) && self.is_over_a_raster(id) {
                calls.push(id);
            }
        }
        self.unfinished.calls.extend(calls);
    }

    /// Whether the loop at this node stands on the top level and starts with a texture or a volume.
    fn is_over_a_raster(&self, id: usize) -> bool {
        let Role::Operation { args, .. } = &self.scoped.roles[id] else {
            return false;
        };
        let start = args.first();
        start.is_some_and(|&start| self.over_sides(start).is_some()) && self.places.is_on_top(id)
    }

    /// The calls with a GPU body in which a hole stands, or which reaches one, those that a value on the GPU lifts and
    /// those where the library mixes texel by texel among them; the functions of which that holds; and what brings such
    /// a function to a GPU body as a value (GPU-20).
    fn find_unfinished_kernels(&mut self) {
        let scoped = self.scoped;
        if self.sides.is_empty() && !self.has_a_gpu
            || scoped.blanks.is_empty() && self.lacking.is_empty()
        {
            return;
        }
        let pools = self.loops_over_pools_there();
        let written = scoped.written_kernels(|pool| pools.contains(&pool));
        let lifted: Vec<usize> = self.places.written.lifted(scoped).collect();
        let found = self.with_a_hole(&written, &lifted);
        let is_a_function =
            |id: &usize| matches!(scoped.roles[*id], Role::Fn { .. } | Role::Defop(_));
        if !found.keys().any(is_a_function) {
            self.unfinished.kernels = found;
            return;
        }
        let functions =
            (0..scoped.roles.len()).filter(|&id| matches!(scoped.roles[id], Role::Fn { .. }));
        let loops = written.iter().map(|&(call, _)| call);
        let loops = loops.filter(|&call| matches!(scoped.roles[call], Role::ForEach { .. }));
        for place in functions.chain(loops) {
            let read = self.functions_from_outside(place);
            if !read.is_empty() {
                self.unfinished.reads.insert(place, read);
            }
        }
        self.unfinished.kernels = found;
    }

    /// Whether a hole stands in this body, or a case is missing.
    pub(super) fn is_unfinished(&self, body: usize) -> bool {
        let inside = body..self.scoped.ends[body];
        let mut holes = self.scoped.blanks.range(inside.clone());
        holes.next().is_some() || self.lacking.range(inside).next().is_some()
    }

    /// The names of functions that stand in what is at this place and are bound outside it, each once by its first use.
    fn functions_from_outside(&self, place: usize) -> Vec<usize> {
        let scoped = self.scoped;
        let mut seen = HashSet::new();
        let inside = place..scoped.ends[place];
        let used = inside.clone().filter_map(|id| match scoped.roles[id] {
            Role::Apply(used) => Some(used),
            Role::Name(used) if self.types.is_function(self.typ(id)) => Some(used),
            _ => None,
        });
        used.filter(|&used| {
            let binding = scoped.uses[used].binding;
            !inside.contains(&scoped.bindings[binding].form()) && seen.insert(binding)
        })
        .collect()
    }
}
