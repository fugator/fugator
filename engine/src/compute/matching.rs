//! `match` (`58-match`): each lane takes the first branch whose pattern fits its value (MATCH-03),
//! and the names in that pattern get the parts of the value (MATCH-02).

use super::cells::Key;
use super::{Task, Walk};
use crate::column::Column;
use crate::scope::Role;

impl Walk<'_, '_> {
    /// Once the value is computed, each lane takes its branch, and the names of the pattern there
    /// have their values.
    pub(super) fn begin_match(
        &mut self,
        at: Key,
        value: usize,
        branches: &[usize],
        active: &[bool],
    ) -> bool {
        let (instance, _) = at;
        let Some(value) = self.column((instance, value)) else {
            return false;
        };
        let value = value.data.clone();
        let mut free = active.to_vec();
        let mut taken = Vec::new();
        for &branch in branches {
            let Role::Branch { pattern, .. } = self.scoped.roles[branch] else {
                unreachable!("a branch")
            };
            let mut lanes = free.clone();
            let mut caught = Vec::new();
            let mut todo = vec![(pattern, &value)];
            while let Some((node, of)) = todo.pop() {
                match &self.scoped.roles[node] {
                    Role::Caught => caught.push((node, of.clone())),
                    Role::Pattern { case, parts, .. } => {
                        let (cases, payload) = of.payload(*case);
                        for (lane, has) in lanes.iter_mut().zip(cases) {
                            *lane &= has == case;
                        }
                        // No lane has a payload that is not there.
                        todo.extend(parts.iter().copied().zip(payload));
                    }
                    _ => {}
                }
            }
            if lanes.contains(&true) {
                let frame = self.frames.get_mut(&instance).expect("it computes");
                for (leaf, data) in caught {
                    frame.set(leaf, Column::new(data, lanes.clone()));
                }
            }
            for (free, &took) in free.iter_mut().zip(&lanes) {
                *free &= !took;
            }
            taken.push(lanes);
        }
        self.taken.insert(at, taken);
        true
    }

    pub(super) fn needs_of_match(
        &self,
        at: Key,
        value: usize,
        branches: &[usize],
        active: &[bool],
    ) -> Vec<Task> {
        let (instance, _) = at;
        let Some(taken) = self.taken.get(&at) else {
            return Task::each(instance, [value], active);
        };
        let tasks = branches.iter().zip(taken);
        tasks
            .map(|(&branch, active)| Task {
                at: (instance, self.expression_of(branch)),
                active: active.clone(),
            })
            .collect()
    }

    /// The value of the branch that each lane takes. The cell of a name in its pattern runs with
    /// the branch (PREV-03, PREV-04).
    pub(super) fn compute_match(&mut self, at: Key, branches: &[usize], active: &[bool]) -> Column {
        let (instance, _) = at;
        let taken = &self.taken[&at];
        let mut all: Option<Column> = None;
        for (&branch, lanes) in branches.iter().zip(taken).rev() {
            let expression = self.column((instance, self.expression_of(branch)));
            if expression.is_some() || all.is_some() {
                all = Some(Column::select(lanes, expression, all.as_ref(), active));
            }
        }
        for (&branch, lanes) in branches.iter().zip(taken) {
            if !lanes.contains(&true) {
                continue;
            }
            let Role::Branch { pattern, .. } = self.scoped.roles[branch] else {
                unreachable!("a branch")
            };
            for leaf in pattern..self.scoped.ends[pattern] {
                if let Some(name) = self.scoped.cell_of(leaf) {
                    let written = self.computed((instance, leaf)).clone();
                    self.written.push(((instance, name), written));
                }
            }
        }
        all.expect("the checker passes only a match with a branch for every value")
    }

    fn expression_of(&self, branch: usize) -> usize {
        match self.scoped.roles[branch] {
            Role::Branch { expression, .. } => expression,
            _ => unreachable!("a branch"),
        }
    }
}
