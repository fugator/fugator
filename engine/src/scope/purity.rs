//! Where state arises over the calls (`53-purity`): what a `defop` brings to the places that name
//! it (DEFOP-17 to DEFOP-19, PURE-09, PURE-16, PURE-25).
//!
//! The reasons to stop here alone are [`INSTANCES`] and [`READING_METHOD`]. Beside them stand here,
//! over the calls, those that other files explain: [`RENEWED`] (`check/renew.rs`), [`MANY_FINDINGS`]
//! (`scope/state.rs`), [`FN_FINDINGS`] (`scope/function.rs`) and [`GPU_BODIES`] (`scope/raster.rs`).

use std::collections::HashSet;

use super::effect::Place;
use super::names::circles;
use super::raster::GPU_BODIES;
use super::state::MOST_IN_STARTS;
use super::{Context, FN_FINDINGS, MANY_FINDINGS, RECORD_FINDINGS, Role, Target, Walk, finding};
use crate::check::RENEWED;

/// The reason to stop where the model does not compute an operator with state at several places
/// (box `instances` of `52-defop`).
const INSTANCES: &str = "instances";

/// The reason to stop at a method of an instance that reads a port, a Control, a trigger, the time or
/// its place: PURE-22 wants `E-FREI-01` there, and the model of `spec-commit` does not give it
/// (#371).
const READING_METHOD: &str = "method that reads";

/// A place that names a `defop` and may bring its state or what it reads.
pub(super) struct Named {
    node: usize,
    starts: Vec<usize>,
    fns: Vec<usize>,
    through: Option<usize>,
}

impl<'t, 'a> Walk<'t, 'a> {
    pub(super) fn name_of_defop(&mut self, node: usize, context: Context) {
        self.out.effects.names.push(Place {
            node,
            in_fn: !self.fns.is_empty(),
            in_start: !self.starts.is_empty(),
        });
        if self.starts.len() + self.fns.len() > MOST_IN_STARTS - self.in_fns {
            self.unstated(MANY_FINDINGS);
            return;
        }
        self.in_fns += self.starts.len() + self.fns.len();
        self.named.push(Named {
            node,
            starts: self.starts.clone(),
            fns: self.fns.clone(),
            through: context.through,
        });
    }

    /// What the calls of the `defop` bring, once every body is read: which of them has state
    /// (DEFOP-19), which reads `(entered?)` at its call (DEFOP-17), and the findings of purity.
    pub(super) fn purity(&mut self) -> Result<(), &'static str> {
        let count = self.out.defops.len();
        // The calls in each body, and in the whole program the calls of each `defop`.
        let mut calls = vec![Vec::new(); count];
        let mut callers = vec![0usize; count];
        for (node, role) in self.out.roles.iter().enumerate() {
            if let Role::Call { defop, .. } | Role::Bare { defop, .. } = *role {
                callers[defop] += 1;
                if let Some(of) = self.lies_in(node) {
                    calls[of].push(defop);
                }
            }
        }
        // A `defop` on a circle of calls is recursive (PURE-25).
        for (defop, circle) in circles(&calls).iter().enumerate() {
            self.out.defops[defop].circle = *circle;
        }
        // Each after those it calls.
        let mut order = Vec::with_capacity(count);
        let mut seen = vec![false; count];
        for start in 0..count {
            if std::mem::replace(&mut seen[start], true) {
                continue;
            }
            let mut path = vec![(start, 0)];
            while let Some(&(defop, edge)) = path.last() {
                if let Some(&to) = calls[defop].get(edge) {
                    path.last_mut().expect("the defop").1 += 1;
                    if !std::mem::replace(&mut seen[to], true) {
                        path.push((to, 0));
                    }
                    continue;
                }
                order.push(defop);
                path.pop();
            }
        }
        // Who calls each, to look again where what a callee brings has grown.
        let mut callers_of = vec![Vec::new(); count];
        for (caller, callees) in calls.iter().enumerate() {
            for &callee in callees {
                callers_of[callee].push(caller);
            }
        }
        let mut queued = vec![true; count];
        let mut queue: std::collections::VecDeque<usize> = order.into_iter().collect();
        // Each of the three facts of a `defop` only ever grows, so this ends.
        while let Some(defop) = queue.pop_front() {
            queued[defop] = false;
            let (first, end) = (self.out.defops[defop].node, self.out.defops[defop].node);
            let end = self.ends_of(end);
            let (mut stateful, mut reads, mut cells) = (false, false, false);
            let mut reads_itself = false;
            // The innermost branch around each `fn` of this body, looking through the `fn`.
            let mut around: Vec<(usize, Option<usize>)> = Vec::new();
            for node in first..end {
                around.retain(|&(f, _)| node < self.out.ends[f]);
                let outside = around.last().and_then(|&(_, branch)| branch);
                match self.out.roles[node] {
                    // Where its cell is, the model does not know.
                    Role::Prev {
                        target: Target::Given(_),
                        ..
                    } => {}
                    Role::Prev { .. } | Role::EveryWhen { .. } => cells = true,
                    ref role if role.cells() > 0 => cells = true,
                    Role::Fn { branch, .. } => around.push((node, branch.or(outside))),
                    // DEFOP-19: in an own branch it is state, also behind a `fn` (FN-02).
                    Role::Entered { branch, .. } => {
                        let own = branch.or(outside).is_some();
                        cells |= own;
                        reads |= !own;
                        reads_itself |= !own;
                    }
                    // A bare name reads where it stands (FN-16). Whether that in an own branch
                    // is state of this operator, DEFOP-18 does not say.
                    Role::Bare { defop, branch, .. } => {
                        let callee = &self.out.defops[defop];
                        if callee.reads && branch.or(outside).is_some() {
                            self.out.unstated.get_or_insert(FN_FINDINGS);
                        }
                        reads |= callee.reads;
                    }
                    Role::Call { defop, branch, .. } => {
                        let callee = &self.out.defops[defop];
                        // DEFOP-18: the bit of an own branch is state of this operator. It says
                        // so of a call without a `fn` in between.
                        if callee.reads && branch.is_none() && outside.is_some() {
                            self.out.unstated.get_or_insert(FN_FINDINGS);
                        }
                        stateful |= callee.stateful || callee.reads && branch.is_some();
                        reads |= callee.reads && branch.is_none();
                        reads_itself |= callee.reads_itself && branch.is_none();
                    }
                    _ => {}
                }
            }
            let of = &mut self.out.defops[defop];
            of.cells = cells;
            stateful |= cells;
            let facts = (stateful, reads, reads_itself);
            if (of.stateful, of.reads, of.reads_itself) != facts {
                (of.stateful, of.reads, of.reads_itself) = facts;
                for &caller in &callers_of[defop] {
                    if !std::mem::replace(&mut queued[caller], true) {
                        queue.push_back(caller);
                    }
                }
            }
        }
        // Whether the bit of an own branch is state of this operator where what it calls there reads
        // only through a bare name (FN-16), DEFOP-18 does not say.
        let by_a_name = self.out.defops.iter().any(|of| {
            self.out.roles[of.node..self.out.ends[of.node]]
                .iter()
                .any(|role| {
                    matches!(role, Role::Call { defop, branch: Some(_), .. }
                    if self.out.defops[*defop].reads_by_a_name())
                })
        });
        if by_a_name {
            self.out.unstated.get_or_insert(FN_FINDINGS);
        }
        // DEFOP-04: an operator with state that is called at more than one place, one of them in a
        // branch, is what the model does not compute (box `instances`).
        let defops = self.out.defops.iter().zip(&callers);
        if defops
            .into_iter()
            .any(|(d, &callers)| d.stateful && callers > 1 && d.rests)
        {
            self.out.boxed = Some(INSTANCES);
        }
        self.named_places();
        self.places_of_a_defop();
        Ok(())
    }

    /// PREV-09, DEFOP-18, FN-12, FN-13, FN-15: what a call or a bare name of a `defop` brings
    /// into the start values and the `fn` around it, once for each it lies in (PURE-09,
    /// PURE-57).
    fn named_places(&mut self) {
        for named in std::mem::take(&mut self.named) {
            let node = named.node;
            let (defop, branch, called) = match self.out.roles[node] {
                Role::Call { defop, branch, .. } => (defop, branch, true),
                Role::Bare { defop, branch, .. } => (defop, branch, false),
                _ => continue,
            };
            let callee = &self.out.defops[defop];
            let (stateful, reads) = (callee.stateful, callee.reads);
            let by_name = callee.reads_by_a_name();
            // The starts and the `fn` that the branch stands in, from the branch around the
            // node, also behind a `fn`.
            let through = |places: &[usize]| {
                let branch = named.through;
                branch.map_or(0, |branch| places.partition_point(|&p| p < branch))
            };
            if !called {
                // FN-15: a finding at the name itself.
                if stateful {
                    self.out
                        .findings
                        .push(finding("E-REIN-01", self.line(node)));
                    // Whether a start value, a `fn` or a `:pure` body around the name has a
                    // finding of its own for it, no rule says.
                    if !named.starts.is_empty() || !named.fns.is_empty() {
                        self.unstated(FN_FINDINGS);
                    }
                } else if reads && (through(&named.starts) > 0 || through(&named.fns) > 0) {
                    self.unstated(FN_FINDINGS);
                }
                continue;
            }
            let places = |around: &[usize], sure: bool| {
                if stateful {
                    (around.len(), true)
                } else if reads {
                    // DEFOP-18 speaks of a call in a start value without a `fn` in between.
                    let own = branch.map_or(0, |b| around.partition_point(|&p| p < b));
                    (own, sure || through(around) == own)
                } else {
                    (0, true)
                }
            };
            let (in_starts, mut sure) = places(&named.starts, false);
            let (in_fns, _) = places(&named.fns, true);
            // FN-12 reaches through an inner `fn`: the bit of a branch around it.
            let in_fns = if reads && !stateful {
                through(&named.fns)
            } else {
                in_fns
            };
            sure &= in_starts == 0 || in_fns == 0 || stateful;
            // DEFOP-18 and FN-12 say of no bare name in the operator that its call reads.
            sure &= !by_name || stateful || in_starts == 0 && in_fns == 0;
            if !sure {
                self.unstated(FN_FINDINGS);
            }
            self.state_in_a_start(node, in_starts, true);
            // The `fn` around this place, as they were in the walk.
            self.fns = named.fns;
            // RASTER-14 holds for the bit of a branch in the delegate too; the model finds it there
            // only where the branch reads it itself.
            if !stateful && self.delegates_around(in_fns) > 0 {
                self.unstated(GPU_BODIES);
            }
            self.state_in_a_fn(node, in_fns, true);
        }
    }

    /// The `defop` in whose body a node lies, if it lies in one.
    pub(super) fn lies_in(&self, node: usize) -> Option<usize> {
        let after = self.out.defops.partition_point(|d| d.node < node);
        let defop = after.checked_sub(1)?;
        (node < self.ends_of(self.out.defops[defop].node)).then_some(defop)
    }

    /// The place after the last node in a node.
    fn ends_of(&self, node: usize) -> usize {
        self.out.ends[node]
    }

    /// Stops where a method of an instance, or an operator that it names, reads what comes from
    /// outside of the program or belongs to its place.
    pub(super) fn reading_methods(&mut self) {
        let defops = &self.out.defops;
        let mut seen: Vec<bool> = defops.iter().map(|defop| defop.free).collect();
        let mut todo: Vec<usize> = (0..defops.len()).filter(|&k| seen[k]).collect();
        while let Some(defop) = todo.pop() {
            let node = defops[defop].node;
            for role in &self.out.roles[node..self.out.ends[node]] {
                match *role {
                    Role::Read(_) | Role::Fired(_) | Role::Moment(_) | Role::Content { .. } => {}
                    Role::Make(maker) if maker.reads_its_place() => {}
                    Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                        if !std::mem::replace(&mut seen[defop], true) {
                            todo.push(defop);
                        }
                        continue;
                    }
                    _ => continue,
                }
                self.out.unstated.get_or_insert(READING_METHOD);
                return;
            }
        }
    }

    /// PURE-19, PURE-10: what is not pure in the body of a `defop` that promises to be, at the
    /// cell or at the call that leads to one. PURE-27, PURE-24: the same places in a recursive
    /// operator with state. A body that is both has a finding for each (PURE-56), a call one of
    /// each (PURE-57). PURE-22, PURE-45: the same places in a method of an instance, and what
    /// reads something of its surroundings there.
    fn places_of_a_defop(&mut self) {
        let mut found = Vec::new();
        for defop in &self.out.defops {
            let recursive = defop.circle.is_some() && defop.stateful;
            if !defop.pure && !recursive && !defop.free {
                continue;
            }
            let mut names = HashSet::new();
            let mut unsure = false;
            // The innermost branch around each `fn` of this body, looking through the `fn`.
            let mut around: Vec<(usize, Option<usize>)> = Vec::new();
            for node in defop.node..self.ends_of(defop.node) {
                around.retain(|&(f, _)| node < self.out.ends[f]);
                let outside = around.last().and_then(|&(_, branch)| branch);
                let impure = match self.out.roles[node] {
                    Role::Prev {
                        target: Target::Name(used),
                        delay: None,
                        ..
                    } => {
                        // Whether two `prev` of one name are one place or two, no rule says.
                        if !names.insert(self.out.uses[used].binding) {
                            self.out.unstated.get_or_insert(FN_FINDINGS);
                        }
                        true
                    }
                    // The beat of an `every` stands at the place of its `n`. In which of two lines
                    // its finding stands, no rule says.
                    Role::EveryWhen { condition, .. } => {
                        if self.leaf(condition).is_some()
                            && matches!(self.out.roles[condition], Role::Pulse(_))
                            && self.line(condition) != self.line(node)
                        {
                            self.out.unstated.get_or_insert(RENEWED);
                        }
                        true
                    }
                    Role::Prev { target, .. } => !matches!(target, Target::Given(_)),
                    Role::Fn { branch, .. } => {
                        around.push((node, branch.or(outside)));
                        false
                    }
                    // DEFOP-19: in an own branch it is state, also behind a `fn` (FN-02).
                    Role::Entered { branch, .. } => defop.free || branch.or(outside).is_some(),
                    // Whether a bare name that reads where it stands (FN-16) is what a method may
                    // not have, no rule says; nor whether one in a `defop` that it calls is.
                    Role::Bare { defop: named, .. } => {
                        if defop.free && self.out.defops[named].reads {
                            self.out.unstated.get_or_insert(RECORD_FINDINGS);
                        }
                        false
                    }
                    Role::Call {
                        defop: called,
                        branch,
                        ..
                    } => {
                        let callee = &self.out.defops[called];
                        // A call that stays on the circle leads to a cell where the callee holds
                        // one itself. Where its state is only that of this operator, it is no
                        // place of its own; where it may be that of a third, no rule says.
                        let stays = defop.circle.is_some() && callee.circle == defop.circle;
                        let state = if stays && callee.node != defop.node {
                            unsure |= callee.stateful && !callee.cells;
                            callee.cells
                        } else {
                            !stays && callee.stateful
                        };
                        if defop.free && callee.reads_by_a_name() && !state {
                            self.out.unstated.get_or_insert(RECORD_FINDINGS);
                        }
                        state || callee.reads && (defop.free || branch.is_some())
                    }
                    _ => false,
                };
                // An `xfade` can hold two cells.
                for _ in 0..usize::from(impure) + self.out.roles[node].cells() {
                    let line = self.line(node);
                    found.extend(defop.pure.then_some(("E-REIN-06", line)));
                    found.extend(recursive.then_some(("E-REKURSION-01", line)));
                    found.extend(defop.free.then_some(("E-FREI-01", line)));
                }
            }
            if unsure {
                self.out.unstated.get_or_insert(FN_FINDINGS);
            }
        }
        found.sort_unstable();
        for (k, &(code, line)) in found.iter().enumerate() {
            if k > 0 && found[k - 1] == (code, line) {
                self.out.repeated.push(finding(code, line));
            } else {
                self.out.findings.push(finding(code, line));
            }
        }
    }
}
