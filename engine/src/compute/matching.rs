//! `match` (`58-match`): each lane takes the first branch whose pattern fits its value (MATCH-03),
//! and the names in that pattern get the parts of the value (MATCH-02).

use std::sync::Arc as Rc;

use super::cells::Key;
use super::{Task, Walk, add, both};
use crate::Lack;
use crate::column::{Column, Data, Mask};
use crate::scope::Role;

/// The lanes in which a pattern fits, and what each of its names gets there.
type Fitting = (Vec<bool>, Vec<(usize, Data)>);

impl Walk<'_, '_, '_> {
    /// Once the value is computed, each lane takes its branch, and the names of the pattern there
    /// have their values.
    pub(super) fn begin_match(
        &mut self,
        at: Key,
        value: usize,
        branches: &[usize],
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        if !self.has((instance, value), active) {
            return Ok(false);
        }
        let value = self.computed((instance, value)).data.clone();
        let now = self.branches_of(instance, &value, branches, active)?;
        // Each branch is a context for `(entered?)`, whatever its pattern catches (ENTER-16); without state
        // none reads it.
        if !self.frames[&instance].is_stateless() {
            for &branch in branches {
                let taking = now.iter().find(|(of, _)| *of == branch);
                let taking =
                    taking.map_or_else(|| vec![false; active.len()], |(_, lanes)| lanes.clone());
                self.enter_a_branch((instance, branch), &taking, active);
            }
        }
        let mut taken = self.taken.remove(&at).unwrap_or_default();
        for (branch, lanes) in now {
            match taken.iter_mut().find(|(of, _)| *of == branch) {
                Some((_, taking)) => add(taking, &lanes),
                None => taken.push((branch, lanes)),
            }
        }
        self.taken.insert(at, taken);
        Ok(true)
    }

    /// The first of these branches whose pattern fits the value in each of these lanes, each with the
    /// lanes that take it; the names in the pattern get the parts of the value there.
    pub(super) fn branches_of(
        &mut self,
        instance: usize,
        value: &Data,
        branches: &[usize],
        active: &[bool],
    ) -> Result<Vec<(usize, Vec<bool>)>, &'static str> {
        let mut free = active.to_vec();
        let mut taken = Vec::new();
        for &branch in branches {
            if !free.contains(&true) {
                break;
            }
            let Role::Branch { pattern, .. } = self.scoped.roles[branch] else {
                unreachable!("a branch")
            };
            let Some((lanes, caught)) = self.fitting(pattern, value, &free) else {
                continue;
            };
            for (leaf, data) in caught {
                let column = Rc::new(Column::new(data, lanes.clone()));
                let column = self.shows((instance, leaf), column)?;
                let frame = self.frames.get_mut(&instance).expect("it computes");
                frame.set(leaf, column);
            }
            for (free, &took) in free.iter_mut().zip(&lanes) {
                *free &= !took;
            }
            taken.push((branch, lanes));
        }
        Ok(taken)
    }

    /// Those of these lanes in which the pattern fits the value, if there are any, and what its names get there.
    pub(super) fn fitting(&self, pattern: usize, value: &Data, lanes: &[bool]) -> Option<Fitting> {
        let mut lanes = lanes.to_vec();
        let mut caught = Vec::new();
        let mut todo = vec![(pattern, value)];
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
        lanes.contains(&true).then_some((lanes, caught))
    }

    pub(super) fn needs_of_match(&self, at: Key, value: usize, active: &Mask) -> Vec<Task> {
        let (instance, _) = at;
        if !self.has_begun(at, active) {
            return Task::each(instance, [value], active);
        }
        let tasks = self.taken[&at].iter();
        tasks
            .map(|(branch, taking)| Task {
                at: (instance, self.expression_of(*branch)),
                active: both(taking, active).into(),
            })
            .collect()
    }

    /// The value of the branch that each lane takes. The cell of a name in its pattern runs with
    /// the branch (PREV-03, PREV-04). The reason to stop where no branch takes a value: the checker
    /// computes the numbers of a declaration before the engine stops for that.
    pub(super) fn compute_match(&mut self, at: Key, active: &[bool]) -> Column {
        let (instance, _) = at;
        let taken = self.taken[&at].iter();
        let taken = taken.map(|(branch, taking)| (*branch, both(taking, active)));
        let taken: Vec<_> = taken.filter(|(_, on)| on.contains(&true)).collect();
        // No branch takes the value there: a case is missing (MATCH-06).
        let is_taken = |lane: usize| taken.iter().any(|(_, lanes)| lanes[lane]);
        let lost = (0..active.len()).map(|lane| active[lane] && !is_taken(lane));
        let lost: Vec<bool> = lost.collect();
        let lost = self.fails(&lost, &Lack::hole());
        let mut all: Option<Column> = None;
        for (branch, lanes) in taken.iter().rev() {
            let expression = self.column((instance, self.expression_of(*branch)));
            all = Some(Column::select(lanes, expression, all.as_ref(), active));
        }
        for (branch, _) in taken {
            self.write_the_names(instance, branch);
        }
        all.unwrap_or(lost)
    }

    /// In each lane whether the value is of this case (LIB-56).
    pub(super) fn compute_is(
        &self,
        value: Key,
        case: Option<(usize, usize)>,
        active: Mask,
    ) -> Column {
        let (_, case) = case.expect("the engine stops at a case that nobody knows");
        let (cases, _) = self.computed(value).data.payload(case);
        let of = cases.iter().map(|&of| of == case).collect();
        Column::new(Data::Bool(of), active)
    }

    /// The names in the pattern of a branch that runs write their cells.
    pub(super) fn write_the_names(&mut self, instance: usize, branch: usize) {
        let Role::Branch { pattern, .. } = self.scoped.roles[branch] else {
            unreachable!("a branch")
        };
        for leaf in pattern..self.scoped.ends[pattern] {
            if let Some(name) = self.scoped.cell_of(leaf) {
                self.write_the_value((instance, name), (instance, leaf));
            }
        }
    }

    pub(super) fn expression_of(&self, branch: usize) -> usize {
        match self.scoped.roles[branch] {
            Role::Branch { expression, .. } => expression,
            _ => unreachable!("a branch"),
        }
    }
}
