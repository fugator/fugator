//! `if` (`35-if`): it computes its condition and then each branch under the lanes that take it
//! (IF-02); a branch that no lane takes is not computed. It keeps the bit of each branch for
//! `(entered?)` (`46-entered`).

use super::cells::{Branch, Key};
use super::{Task, Walk, add};
use crate::column::{Column, Data, Mask};

impl Walk<'_, '_, '_> {
    /// Once the condition is computed, the bits of the branches are set, and which lanes enter
    /// one (ENTER-01, ENTER-04). A later case of a `cond` is no branch, but an `if` with some of its own.
    pub(super) fn begin_if(
        &mut self,
        (instance, node): Key,
        condition: usize,
        branches: [usize; 2],
        active: &[bool],
    ) -> bool {
        let Some(taken) = self.taken((instance, condition), active) else {
            return false;
        };
        // No `(entered?)` reads a branch there.
        if self.frames[&instance].is_stateless() {
            return true;
        }
        let [then, otherwise] = branches;
        let [taking, others] = taken;
        // The cases of a `cond` lie side by side (COND-03): this one is not run in the lanes that took one before it.
        let is_later = self.tree.goes_on(node);
        let served = is_later.then(|| self.served.remove(&(instance, node)));
        let all = served.flatten().map(|mut lanes| {
            add(&mut lanes, active);
            lanes
        });
        let all = all.as_deref().unwrap_or(active);
        self.enter_a_branch((instance, then), &taking, all);
        if !self.tree.goes_on(otherwise) {
            self.enter_a_branch((instance, otherwise), &others, all);
            return true;
        }
        let served = all.iter().zip(&others);
        let served: Vec<bool> = served.map(|(&all, &other)| all && !other).collect();
        if others.contains(&true) {
            add(
                self.served.entry((instance, otherwise)).or_default(),
                &served,
            );
            return true;
        }
        // Nobody comes to the later cases.
        let none = vec![false; served.len()];
        for later in self.scoped.cases(self.tree, otherwise).values {
            self.enter_a_branch((instance, later), &none, &served);
        }
        true
    }

    /// Of these lanes that are active, those that are `taking` a branch run it: its bit is set, and
    /// the lanes that enter it are given.
    pub(super) fn enter_a_branch(
        &mut self,
        branch: Key,
        taking: &[bool],
        active: &[bool],
    ) -> Vec<bool> {
        let now = self.cells.ticks + 1;
        let bits = self.cells.branches.entry(branch);
        let bits = bits.or_insert_with(|| vec![Branch::default(); active.len()]);
        let entering: Vec<bool> = bits
            .iter_mut()
            .enumerate()
            .map(|(lane, bit)| {
                let entering = taking[lane] && !bit.was;
                if active[lane] {
                    (bit.was, bit.known) = (taking[lane], true);
                }
                if entering {
                    bit.entered = now;
                }
                entering
            })
            .collect();
        add(self.entering.entry(branch).or_default(), &entering);
        entering
    }

    pub(super) fn needs_of_if(
        &self,
        (instance, _): Key,
        condition: usize,
        branches: [usize; 2],
        active: &Mask,
    ) -> Vec<Task> {
        let Some(taken) = self.taken((instance, condition), active) else {
            return Task::each(instance, [condition], active);
        };
        let tasks = branches.into_iter().zip(taken);
        tasks
            .map(|(branch, active)| Task {
                at: (instance, branch),
                active: active.into(),
            })
            .collect()
    }

    pub(super) fn compute_if(
        &self,
        (instance, _): Key,
        condition: usize,
        [then, otherwise]: [usize; 2],
        active: &[bool],
    ) -> Column {
        let Data::Bool(condition) = &self.computed((instance, condition)).data else {
            unreachable!("the checker gives a condition the type Bool")
        };
        Column::select(
            condition,
            self.column((instance, then)),
            self.column((instance, otherwise)),
            active,
        )
    }
}
