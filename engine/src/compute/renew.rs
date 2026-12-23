//! `reset-when`, `every-when`, `pulse-every` and `(entered?)` (`42-reset-when`, `44-every-when`,
//! `46-entered`).
//!
//! An `every-when` runs its body in the lanes where its condition holds or where it has no value
//! to hold (EVERY-02, EVERY-05), and else gives the value of its last run. Where the condition of
//! a `reset-when` holds, the state whose place lies in its body is gone before the body is
//! computed (RESET-02, RESET-04, EVERY-06, ENTER-06, ENTER-07), as the body reads it in the same
//! tick.

use super::cells::Key;
use super::{Task, Walk, add, both, over, put};
use crate::column::{Column, Data};
use crate::part::FAULT;

/// The context of `(entered?)` on the top level, among the contexts: it lies in no body.
pub(super) const OUTERMOST: Key = (usize::MAX, usize::MAX);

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
        match self.has((instance, condition), active) {
            false => Task::each(instance, [condition], active),
            true => Task::each(instance, body.iter().copied(), active),
        }
    }

    /// Once the condition is computed, in which lanes the body runs, and for `(entered?)` in it
    /// whether its context was entered since the last run (ENTER-08). It runs once after a swap that
    /// changed it (EVERY-16).
    pub(super) fn begin_every_when(
        &mut self,
        at: Key,
        condition: usize,
        branch: Option<usize>,
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        let Some([holds, _]) = self.taken((instance, condition), active) else {
            return Ok(false);
        };
        let held = self.cells.held(at, active);
        let due: Vec<bool> = (0..active.len())
            .map(|lane| active[lane] && (holds[lane] || !held[lane]))
            .collect();
        let mut runs = due.clone();
        add(&mut runs, &self.cells.runs_after_a_swap(at, active)?);
        if runs.contains(&true) {
            let (branch, _) = self.context(instance, branch, None);
            let entries: Vec<u64> = match &branch {
                Some((branch, lanes)) => match self.cells.branches.get(branch) {
                    Some(bits) => over(bits, lanes).iter().map(|bit| bit.entries).collect(),
                    None => vec![0; active.len()],
                },
                None => vec![0; active.len()],
            };
            let context = branch.map_or(OUTERMOST, |(branch, _)| branch);
            let seen = self
                .cells
                .seen
                .entry((context, at))
                .or_insert_with(|| vec![None; active.len()]);
            let since: Vec<bool> = seen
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
            put(self.since.entry(at).or_default(), &since, active);
        }
        self.add_up(at, active, &due);
        add(self.runs.entry(at).or_default(), &runs);
        Ok(true)
    }

    pub(super) fn needs_of_every_when(
        &self,
        at: Key,
        condition: usize,
        body: &[usize],
        active: &[bool],
    ) -> Vec<Task> {
        let (instance, _) = at;
        match self.has_begun(at, active) {
            false => Task::each(instance, [condition], active),
            true => {
                let runs = both(&self.runs[&at], active);
                Task::each(instance, body.iter().copied(), &runs)
            }
        }
    }

    pub(super) fn compute_every_when(
        &mut self,
        at: Key,
        body: &[usize],
        active: &[bool],
    ) -> Column {
        let (instance, _) = at;
        let runs = both(&self.runs[&at], active);
        let last = *body.last().expect("a body has an expression");
        let value = Column::select(
            &runs,
            self.column((instance, last)),
            self.cells.values.get(&at),
            active,
        );
        if runs.contains(&true) {
            let held = Column {
                active: runs,
                ..value.clone()
            };
            self.written.push((at, held));
        }
        value
    }

    /// The beat of a `pulse-every` that counts to `n`.
    pub(super) fn compute_pulse(&mut self, at: Key, n: u32, active: Vec<bool>) -> Column {
        let counts = &mut self.cells.counts;
        let counts = counts.entry(at).or_insert_with(|| vec![0; active.len()]);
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
        &mut self,
        instance: usize,
        branch: Option<usize>,
        reader: Option<usize>,
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let entered = match self.context(instance, branch, reader) {
            (_, Some((reader, lanes))) => over(&self.since[&reader], &lanes),
            (Some((branch, lanes)), None) => over(&self.entering[&branch], &lanes),
            // Only the key of a `for-each` that has had no element yet is asked so late, and to
            // the model the first tick is then the one in which it is asked first.
            (None, None) if self.cells.ran && !self.cells.asked => return Err(FAULT),
            // True in the first tick (ENTER-03).
            (None, None) => vec![!self.cells.ran; active.len()],
        };
        self.asked = true;
        self.cells.entered = true;
        Ok(Column::new(Data::Bool(entered), active))
    }
}
