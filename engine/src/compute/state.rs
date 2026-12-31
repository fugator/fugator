//! `prev` (`40-state`): it reads what its cell held when the tick began, and what a tick writes
//! comes to the cells at its end (TICK-02).

use std::borrow::Cow;
use std::sync::Arc;

use super::cells::Key;
use super::civil::civil_on;
use super::collections::{begun, has_room};
use super::instances::Lanes;
use super::kernel::fields_of;
use super::taken::{has_never, lanes_with_never, settled};
use super::{Task, Walk, both};
use crate::column::{Column, Data, Mask};
use crate::effect::SIGNATURES;
use crate::scope::{Role, Target};

/// Whether a place of the pool in this lane waits for what the start value has there.
fn awaits(cell: &Column, lane: usize) -> bool {
    matches!(&cell.data, Data::Pool(pools) if pools.awaits(lane))
}

impl Walk<'_, '_, '_> {
    /// The place of the cell that a `prev` on this name reads, at the leaf of the name, and the
    /// lanes there where it is bound in an instance around.
    pub(super) fn cell_of_name(&self, instance: usize, used: usize) -> (Key, Option<Lanes>) {
        let name = self.scoped.bindings[self.scoped.uses[used].binding].name;
        let (owner, lanes) = self.owner(instance, name);
        ((owner, name), lanes)
    }

    /// The lanes in which something lies in this cell behind this path that was never finite there: a `prev` reads it from
    /// its start value (FINITE-13). None where that is so in no lane of the cell.
    fn waits_for_a_part(
        &self,
        cell: &(Key, Option<Lanes>),
        path: &str,
        active: &[bool],
    ) -> Option<Vec<bool>> {
        let is_partly = self.cells.partly.contains(&cell.0);
        let held = is_partly.then(|| self.cell(cell)).flatten()?;
        let active = both(&held.active, active);
        Some(lanes_with_never(
            &held.data.behind(fields_of(path)),
            &active,
        ))
    }

    /// What the cell holds, seen from these lanes.
    pub(super) fn cell(&self, (place, lanes): &(Key, Option<Lanes>)) -> Option<Column> {
        let cell = self.cells.values.get(place)?;
        Some(match lanes {
            None => Column::clone(cell),
            Some(lanes) => cell.over(lanes),
        })
    }

    pub(super) fn needs_of_prev(
        &self,
        at: Key,
        target: Target,
        start: Option<usize>,
        active: &Mask,
    ) -> Vec<Task> {
        let (instance, _) = at;
        let ((place, lanes), mut needs) = match target {
            Target::Name(used) => (self.cell_of_name(instance, used), Vec::new()),
            Target::Expression(k) | Target::Unsaid(k) => {
                ((at, None), Task::each(instance, [k], active))
            }
        };
        // The start value only where no value is held (PREV-06), where a pool has new places (SWAP-32), and where a raster
        // gets its size anew (SWAP-64).
        if let Some(start) = start {
            let cell = (place, lanes);
            let waits = self.waits_for_a_size(&cell, self.path_behind(target), active);
            let without_a_part = self.waits_for_a_part(&cell, self.path_behind(target), active);
            let (place, lanes) = &cell;
            let held = |lane: usize| {
                let there = lanes.as_ref().map_or(lane, |lanes| lanes[lane]);
                let cell = self.cells.values.get(place);
                cell.is_some_and(|cell| cell.active[there] && !awaits(cell, there))
            };
            let lanes = active.iter().enumerate();
            let without_a_part = |lane: usize| without_a_part.as_ref().is_some_and(|of| of[lane]);
            let needs_it = |lane: usize| !held(lane) || waits[lane] || without_a_part(lane);
            let begins = lanes.map(|(lane, &on)| on && needs_it(lane));
            needs.push(Task {
                at: (instance, start),
                active: begins.collect(),
            });
            // What stands behind `:resize` where a raster is converted, which the size of the start value says, and in every
            // tick where a cell or an effect stands in it (INCR-01).
            if let Some(how) = self.resize_of(at.1) {
                let lanes = active.iter().enumerate();
                let asks = lanes.map(|(lane, &on)| {
                    on && (self.scoped.eager[how] || waits[lane] && self.asks_how(at, lane))
                });
                needs.push(Task {
                    at: (instance, how),
                    active: asks.collect(),
                });
            }
        }
        needs
    }

    /// The field path behind which a `prev` over this reads its cell.
    pub(super) fn path_behind(&self, target: Target) -> &str {
        match target {
            Target::Name(used) => self.tree.fields(self.scoped.uses[used].node),
            Target::Expression(_) | Target::Unsaid(_) => "",
        }
    }

    /// What the cell of this name holds, or the fields behind it that stand there. What they give of a point of the
    /// wall clock rests on the time zone, which matters only in these lanes. Beside it, whether it is a field of the texels
    /// of a raster.
    pub(super) fn held_by_name(
        &self,
        instance: usize,
        used: usize,
        active: &[bool],
    ) -> Result<Option<(Column, bool)>, &'static str> {
        let held = self.cell(&self.cell_of_name(instance, used));
        held.map(|held| self.behind_a_path(held, used, active))
            .transpose()
    }

    /// The same of a value that the cell of the name holds or has held.
    pub(super) fn behind_a_path(
        &self,
        mut held: Column,
        used: usize,
        active: &[bool],
    ) -> Result<(Column, bool), &'static str> {
        let path = self.tree.fields(self.scoped.uses[used].node);
        let (data, is_of_texels) = match civil_on(&held.data, path) {
            Some((time, names)) => {
                let lanes = held.active.iter().zip(active);
                let lanes: Vec<bool> = lanes.map(|(&there, &on)| there && on).collect();
                (self.parts_of_a_time(time.clone(), names, &lanes)?, false)
            }
            None => match held.data.behind(fields_of(path)) {
                Cow::Borrowed(data) => (data.clone(), false),
                Cow::Owned(data) => (data, true),
            },
        };
        held.data = data;
        Ok((held, is_of_texels))
    }

    /// The cell itself, where that is the value of a `prev` on the name in just these lanes.
    pub(super) fn held_as_it_is(
        &self,
        (instance, node): Key,
        used: usize,
        active: &Mask,
    ) -> Option<Arc<Column>> {
        let name = &self.scoped.uses[used];
        let ((owner, place), None) = self.cell_of_name(instance, used) else {
            return None;
        };
        // What stands behind its `:resize` runs in every tick.
        if self
            .resize_of(node)
            .is_some_and(|how| self.scoped.eager[how])
        {
            return None;
        }
        let cell = self.cells.values.get(&(owner, place))?;
        let is_one = self.tree.fields(name.node).is_empty() && cell.active == *active;
        // The places of a pool may wait for their start value, a raster for its size.
        let is_one = is_one && !matches!(cell.data, Data::Pool(_));
        let is_one = is_one && !self.cells.resized.contains(&(owner, place));
        let is_one = is_one && !self.cells.partly.contains(&(owner, place));
        let is_one = is_one && !self.typed.gpu_values.contains_key(&node);
        is_one.then(|| Arc::clone(cell))
    }

    pub(super) fn compute_prev(
        &mut self,
        at: Key,
        target: Target,
        start: Option<usize>,
        active: &[bool],
    ) -> Result<Column, &'static str> {
        let (instance, _) = at;
        let mut is_of_texels = false;
        let cell = match target {
            Target::Name(used) => {
                let (place, lanes) = self.cell_of_name(instance, used);
                if let (Some(cell), Some(lanes)) = (self.cells.values.get(&place), lanes) {
                    has_room(&cell.data, lanes.len())?;
                }
                let held = self.held_by_name(instance, used, active)?;
                held.map(|(held, of_texels)| {
                    is_of_texels = of_texels;
                    held
                })
            }
            Target::Expression(k) | Target::Unsaid(k) => {
                self.write_the_value(at, (instance, k));
                self.cell(&(at, None))
            }
        };
        let begin = start.expect("the checker passes no prev without a start value");
        // `:resize` names what a new size of the island changes (RASTER-70), which no tick brings (RASTER-76), but a swap
        // does.
        let resized = (!self.cells.resized.is_empty()).then(|| match target {
            Target::Name(used) => self.cell_of_name(instance, used),
            Target::Expression(_) | Target::Unsaid(_) => (at, None),
        });
        let resized = resized.filter(|(place, _)| self.cells.resized.contains(place));
        let Some(mut cell) = cell else {
            self.begins(at, target, begin, active.iter().copied());
            let start = self.column((instance, begin)).expect("computed before");
            return self.as_the_guard_has_it(start);
        };
        let mut is_anew = false;
        if let Some(place) = resized {
            let path = self.path_behind(target).to_string();
            is_anew = self.read_after_a_swap(at, begin, &place, &path, &mut cell, active)?;
        }
        if let Some(others) = is_of_texels.then(|| cell.data.as_others()).flatten() {
            // Each read of a field gives it anew (RASTER-08).
            cell.data = others;
        }
        let start = self.column((instance, begin));
        let new: Vec<bool> = (0..active.len())
            .map(|lane| active[lane] && cell.active[lane] && awaits(&cell, lane))
            .collect();
        if new.contains(&true) {
            let (Data::Pool(pools), Some(Data::Pool(first))) =
                (&cell.data, start.map(|of| &of.data))
            else {
                unreachable!("the start value of a pool is a pool, and it is computed")
            };
            let begun = Data::Pool(begun(pools, first, &new));
            cell.data = Data::select(&new, &begun, &cell.data);
        }
        let begins = active.iter().zip(&*cell.active);
        let begins: Vec<bool> = begins.map(|(&on, &there)| on && !there).collect();
        let begun = start.filter(|_| begins.contains(&true));
        let begun = begun.map(|start| self.as_the_guard_has_it(start));
        let begun = begun.transpose()?;
        let mut read = Column::select(&cell.active, Some(&cell), begun.as_ref().or(start), active);
        // A start value that a raster gives way to may have such parts, too (RASTER-72).
        let may_be_partly = is_anew || !self.cells.partly.is_empty();
        let is_partly = may_be_partly && has_never(&read.data, active);
        if let Some(start) = start.filter(|_| is_partly) {
            read.data = settled(self.filled_in(&read.data, start));
        }
        self.begins(at, target, begin, begins.into_iter());
        Ok(read)
    }

    /// At the start of a tick no cell that a `prev` reads, whether it runs or not, may hold events of an
    /// earlier one (PREV-13), which the types do not show everywhere.
    pub(super) fn no_events_from_before(&self) -> Result<(), &'static str> {
        let holds = |(&(_, node), cell): (&Key, &Arc<Column>)| {
            let is_read = || match self.scoped.roles[node] {
                Role::Prev { .. } => true,
                _ => self.scoped.is_read_back(node),
            };
            matches!(cell.data, Data::Events(_)) && cell.active.contains(&true) && is_read()
        };
        match self.cells.values.iter().any(holds) {
            true => Err(SIGNATURES),
            false => Ok(()),
        }
    }
}
