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
use crate::column::{Column, Data, Mask};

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
        active: &Mask,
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
        let held = self.cells.holds_a_value(at, active);
        let due: Vec<bool> = (0..active.len())
            .map(|lane| active[lane] && (holds[lane] || !held[lane]))
            .collect();
        let mut runs = due.clone();
        self.cells.run_after_a_swap(at, &mut runs, active);
        if runs.contains(&true) {
            let (branch, _) = self.context(instance, branch, None);
            let context = branch.map(|(branch, lanes)| (branch, Some(lanes)));
            let since = self.cells.run(at, context, &runs);
            put(self.since.entry(at).or_default(), &since, active);
        }
        let around = self.length(instance, at.1);
        self.add_up(at, &around, active, &due);
        add(self.runs.entry(at).or_default(), &runs);
        Ok(true)
    }

    pub(super) fn needs_of_every_when(
        &self,
        at: Key,
        condition: usize,
        body: &[usize],
        active: &Mask,
    ) -> Vec<Task> {
        let (instance, _) = at;
        match self.has_begun(at, active) {
            false => Task::each(instance, [condition], active),
            true => {
                let runs = both(&self.runs[&at], active);
                Task::each(instance, body.iter().copied(), &runs.into())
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
        let held = self
            .cells
            .values
            .get(&at)
            .map(|cell| self.of_a_cell(at, cell));
        let value = self.column((instance, last));
        let value = Column::select(&runs, value, held.as_deref(), active);
        if runs.contains(&true) {
            let held = Column {
                active: runs.into(),
                ..value.clone()
            };
            self.write(at, held);
        }
        value
    }

    /// The beat of a `pulse-every` that counts to `every`.
    pub(super) fn compute_pulse(
        &mut self,
        at: Key,
        every: usize,
        first: usize,
        active: Mask,
    ) -> Column {
        let counts = &mut self.cells.counts;
        let counts = counts.entry(at).or_insert_with(|| vec![0; active.len()]);
        let beats = counts
            .iter_mut()
            .zip(&*active)
            .map(|(count, &a)| {
                if a {
                    *count += 1;
                }
                // So many activations lie before this one (EVERY-14, EVERY-23).
                a && (*count - 1) % every as u64 == first as u64
            })
            .collect();
        Column::new(Data::Bool(beats), active)
    }

    pub(super) fn compute_entered(
        &self,
        instance: usize,
        branch: Option<usize>,
        reader: Option<usize>,
        active: Mask,
    ) -> Column {
        let entered = match self.context(instance, branch, reader) {
            (_, Some((reader, lanes))) => over(&self.since[&reader], &lanes),
            (Some((branch, lanes)), None) => over(&self.entering[&branch], &lanes),
            // True in the first tick (ENTER-03).
            (None, None) => vec![!self.cells.ran(); active.len()],
        };
        Column::new(Data::Bool(entered.into()), active)
    }
}
