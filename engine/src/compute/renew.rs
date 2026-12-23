//! `reset-when`, `every-when`, `pulse-every` and `(entered?)` (`42-reset-when`, `44-every-when`,
//! `46-entered`).
//!
//! An `every-when` runs its body in the lanes where its condition holds or where it has no value
//! to hold (EVERY-02, EVERY-05), and else gives the value of its last run. Where the condition of
//! a `reset-when` holds, the state whose place lies in its body is gone before the body is
//! computed (RESET-02, RESET-04, EVERY-06, ENTER-06, ENTER-07), as the body reads it in the same
//! tick.

use super::cells::Key;
use super::{LANES, Task, Walk};
use crate::column::{Column, Data};

/// The context of `(entered?)` on the top level, among the contexts: it lies in no body.
const OUTERMOST: Key = (usize::MAX, usize::MAX);

impl Walk<'_, '_, '_> {
    /// Once the condition is computed, the state in the body is taken away where it holds.
    pub(super) fn begin_reset_when(
        &mut self,
        (instance, id): Key,
        condition: usize,
        body: &[usize],
        active: &[bool],
    ) -> bool {
        let Some([holds, _]) = self.taken((instance, condition), active) else {
            return false;
        };
        let range = body[0]..self.scoped.ends[id];
        self.cells.begin_anew(instance, range, &holds);
        true
    }

    pub(super) fn needs_of_reset_when(
        &self,
        (instance, _): Key,
        condition: usize,
        body: &[usize],
        active: &[bool],
    ) -> Vec<Task> {
        match self.column((instance, condition)) {
            None => Task::each(instance, [condition], active),
            Some(_) => Task::each(instance, body.iter().copied(), active),
        }
    }

    /// Once the condition is computed, in which lanes the body runs, and for `(entered?)` in it
    /// whether its context was entered since the last run (ENTER-08).
    pub(super) fn begin_every_when(
        &mut self,
        at: Key,
        condition: usize,
        branch: Option<usize>,
        active: &[bool],
    ) -> bool {
        let (instance, _) = at;
        let Some([holds, _]) = self.taken((instance, condition), active) else {
            return false;
        };
        let held = self.cells.held(at, active);
        let runs: Vec<bool> = (0..active.len())
            .map(|lane| active[lane] && (holds[lane] || !held[lane]))
            .collect();
        if runs.contains(&true) {
            let (branch, _) = self.context(instance, branch, None);
            let context = branch.unwrap_or(OUTERMOST);
            let entries: Vec<u64> = match branch.and_then(|b| self.cells.branches.get(&b)) {
                Some(bits) => bits.iter().map(|bit| bit.entries).collect(),
                None => vec![0; active.len()],
            };
            let seen = self
                .cells
                .seen
                .entry((context, at))
                .or_insert_with(|| vec![None; active.len()]);
            let since = seen
                .iter_mut()
                .enumerate()
                .map(|(lane, seen)| {
                    let since = runs[lane] && *seen != Some(entries[lane]);
                    if runs[lane] {
                        *seen = Some(entries[lane]);
                    }
                    since
                })
                .collect();
            self.since.insert(at, since);
        }
        self.add_up(at, active, &runs);
        self.runs.insert(at, runs);
        true
    }

    pub(super) fn needs_of_every_when(
        &self,
        at: Key,
        condition: usize,
        body: &[usize],
        active: &[bool],
    ) -> Vec<Task> {
        let (instance, _) = at;
        match self.runs.get(&at) {
            None => Task::each(instance, [condition], active),
            Some(runs) => Task::each(instance, body.iter().copied(), runs),
        }
    }

    pub(super) fn compute_every_when(
        &mut self,
        at: Key,
        body: &[usize],
        active: &[bool],
    ) -> Column {
        let (instance, _) = at;
        let runs = &self.runs[&at];
        let last = *body.last().expect("a body has an expression");
        let value = Column::select(
            runs,
            self.column((instance, last)),
            self.cells.values.get(&at),
            active,
        );
        if runs.contains(&true) {
            let held = Column {
                active: runs.clone(),
                ..value.clone()
            };
            self.written.push((at, held));
        }
        value
    }

    /// The beat of a `pulse-every` that counts to `n`.
    pub(super) fn compute_pulse(&mut self, at: Key, n: u32, active: Vec<bool>) -> Column {
        let counts = &mut self.cells.counts;
        let counts = counts.entry(at).or_insert_with(|| vec![0; LANES]);
        let beats = counts
            .iter_mut()
            .zip(&active)
            .map(|(count, &a)| {
                if a {
                    *count += 1;
                }
                // The number of the activation less 1 is divisible by n (EVERY-14).
                a && (*count - 1) % u64::from(n) == 0
            })
            .collect();
        Column::new(Data::Bool(beats), active)
    }

    pub(super) fn compute_entered(
        &self,
        instance: usize,
        branch: Option<usize>,
        reader: Option<usize>,
        active: Vec<bool>,
    ) -> Column {
        let entered = match self.context(instance, branch, reader) {
            (_, Some(reader)) => self.since[&reader].clone(),
            (Some(branch), None) => self.entering[&branch].clone(),
            // True in the first tick (ENTER-03).
            (None, None) => vec![!self.cells.ran; LANES],
        };
        Column::new(Data::Bool(entered), active)
    }
}
