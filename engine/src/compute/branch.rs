//! `if` (`35-if`): it computes its condition and then each branch under the lanes that take it
//! (IF-02); a branch that no lane takes is not computed. It keeps the bit of each branch for
//! `(entered?)` (`46-entered`).

use super::cells::{Branch, Key};
use super::{Task, Walk, add};
use crate::column::{Column, Data, Mask};

impl Walk<'_, '_, '_> {
    /// Once the condition is computed, the bits of the branches are set, and which lanes enter
    /// one (ENTER-01, ENTER-04). The cases of a `cond` lie side by side (COND-03): its bits are set where a lane takes one
    /// of them, and so not where a later condition has no value (FAIL-06).
    pub(super) fn begin_if(
        &mut self,
        (instance, node): Key,
        condition: usize,
        [then, otherwise]: [usize; 2],
        active: &[bool],
    ) -> bool {
        let Some([taking, others]) = self.taken((instance, condition), active) else {
            return false;
        };
        // No `(entered?)` reads a branch there.
        if self.frames[&instance].is_stateless() {
            return true;
        }
        let tree = self.tree;
        let others = (!tree.goes_on(otherwise)).then_some(others);
        let mut settled = taking.clone();
        if let Some(others) = &others {
            add(&mut settled, others);
        }
        if !settled.contains(&true) {
            return true;
        }
        let around = std::iter::successors(Some(node), |&later| {
            tree.around(later).filter(|_| tree.goes_on(later))
        });
        let whole = around.last().expect("itself");
        let none = vec![false; settled.len()];
        for case in self.scoped.cases(tree, whole).values {
            let taking = match &others {
                _ if case == then => &taking,
                Some(others) if case == otherwise => others,
                _ => &none,
            };
            self.enter_a_branch((instance, case), taking, &settled);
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
        &mut self,
        (instance, _): Key,
        condition: usize,
        [then, otherwise]: [usize; 2],
        active: &[bool],
    ) -> Column {
        let Data::Bool(condition) = &self.computed((instance, condition)).data else {
            unreachable!("the checker gives a condition the type Bool")
        };
        if active == [true] {
            let taken = if condition[0] { then } else { otherwise };
            if let Some(late) = self.frames[&instance].late(taken).cloned() {
                return self.comes_late(late);
            }
        }
        Column::select(
            condition,
            self.column((instance, then)),
            self.column((instance, otherwise)),
            active,
        )
    }
}
