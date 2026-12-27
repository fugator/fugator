//! What a hole leaves unfinished beyond its own place, once the types are known (`88-failure`): a call that lacks
//! what must stand in the text (HOLE-05), and one of a kernel, in which nothing can fail alone (GPU-20).

use std::collections::HashSet;

use super::failing::fails;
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

    /// The calls with a GPU body in which a hole stands, or which reaches one, and so those that a value on the GPU
    /// lifts, and those where the library mixes texel by texel. What fails in a function that such a body gets as a
    /// value, or a hole there, the model does not see, against GPU-18 and GPU-20.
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
        let can_fail = |body: &usize| scoped.roles[*body..scoped.ends[*body]].iter().any(fails);
        let unfinished: HashSet<usize> = bodies.iter().copied().filter(holds_one).collect();
        let failing = bodies
            .iter()
            .copied()
            .filter(is_a_function)
            .filter(can_fail);
        let failing: HashSet<usize> = failing.collect();
        if unfinished.is_empty() && failing.is_empty() {
            return;
        }
        let given = bodies.iter().copied();
        let given = given.filter(|&body| self.uses_a_function_it_gets(body));
        let given: HashSet<usize> = given.collect();
        let calls = bodies.into_iter().map(|body| {
            let called = self.called_from(body).into_iter();
            (body, called.map(|of| of.node).collect())
        });
        let calls: Vec<(usize, Vec<usize>)> = calls.collect();
        let [unfinished, given] = [unfinished, given].map(|of| with_all_that_call(of, &calls));
        let can_get_one = !failing.is_empty() || unfinished.iter().any(is_a_function);
        let pools = self.loops_over_pools_there();
        let written = scoped
            .written_kernels(|pool| pools.contains(&pool))
            .into_iter();
        let mut kernels: Vec<(usize, Vec<usize>)> = written
            .map(|(call, body)| (call, vec![scoped.behind_names(body)]))
            .collect();
        for call in self.places.written.lifted(scoped) {
            let forms = self.ways.one(scoped, call, None);
            kernels.extend(forms.map(|forms| (call, forms.into_iter().collect())));
        }
        for node in self.ways.places() {
            if scoped.mixes(self.tree, node) {
                let forms = self.ways.one(scoped, node, Some(true));
                kernels.extend(forms.map(|forms| (node, forms.into_iter().collect())));
            }
        }
        for (call, bodies) in kernels {
            if bodies.iter().any(|of| unfinished.contains(of)) {
                self.unfinished.kernels.insert(call);
            } else if can_get_one && bodies.iter().any(|of| given.contains(of)) {
                self.unfinished.doubtful.insert(call);
            }
        }
    }

    /// Whether something in this body reads a function of which the text does not show which one it is, or the body is
    /// one.
    fn uses_a_function_it_gets(&self, body: usize) -> bool {
        let scoped = self.scoped;
        (body..scoped.ends[body]).any(|id| {
            let used = match scoped.roles[id] {
                Role::Apply(used) => used,
                Role::Name(used) if self.types.is_function(self.typ(id)) => used,
                _ => return false,
            };
            let of = &scoped.roles[scoped.behind_a_use(used)];
            !matches!(of, Role::Fn { .. } | Role::Bare { .. })
        })
    }
}

/// These bodies, and all that call one of them, also through others.
fn with_all_that_call(mut found: HashSet<usize>, calls: &[(usize, Vec<usize>)]) -> HashSet<usize> {
    loop {
        let calls_one =
            |(_, called): &&(usize, Vec<usize>)| called.iter().any(|body| found.contains(body));
        let more: Vec<usize> = calls
            .iter()
            .filter(calls_one)
            .map(|&(body, _)| body)
            .collect();
        let before = found.len();
        found.extend(more);
        if found.len() == before {
            return found;
        }
    }
}
