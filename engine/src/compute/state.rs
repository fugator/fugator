//! `prev` (`40-state`): it reads what its cell held when the tick began, and what a tick writes
//! comes to the cells at its end (TICK-02).

use super::cells::Key;
use super::instances::Lanes;
use super::{Task, Walk};
use crate::column::{Column, Data};
use crate::effect::SIGNATURES;
use crate::scope::Target;

impl Walk<'_, '_, '_> {
    /// The place of the cell that a `prev` on this name reads, at the leaf of the name, and the
    /// lanes there where it is bound in an instance around.
    pub(super) fn cell_of_name(&self, instance: usize, used: usize) -> (Key, Option<Lanes>) {
        let name = self.scoped.bindings[self.scoped.uses[used].binding].name;
        let (owner, lanes) = self.owner(instance, name);
        ((owner, name), lanes)
    }

    /// What the cell holds, seen from these lanes.
    pub(super) fn cell(&self, (place, lanes): &(Key, Option<Lanes>)) -> Option<Column> {
        let cell = self.cells.values.get(place)?;
        Some(match lanes {
            None => cell.clone(),
            Some(lanes) => cell.over(lanes),
        })
    }

    pub(super) fn needs_of_prev(
        &self,
        at: Key,
        target: Target,
        start: Option<usize>,
        active: &[bool],
    ) -> Vec<Task> {
        let (instance, _) = at;
        let (place, mut needs) = match target {
            Target::Name(used) => (self.cell_of_name(instance, used), Vec::new()),
            Target::Expression(k) | Target::Unsaid(k) => {
                ((at, None), Task::each(instance, [k], active))
            }
        };
        // The start value only where no value is held (PREV-06).
        if let Some(start) = start {
            let active = match self.cell(&place) {
                Some(cell) => active
                    .iter()
                    .zip(&cell.active)
                    .map(|(&a, &held)| a && !held)
                    .collect(),
                None => active.to_vec(),
            };
            needs.push(Task {
                at: (instance, start),
                active,
            });
        }
        needs
    }

    pub(super) fn compute_prev(
        &mut self,
        at: Key,
        target: Target,
        start: Option<usize>,
        active: &[bool],
    ) -> Result<Column, &'static str> {
        let (instance, _) = at;
        // Behind a name can stand the fields of what its cell holds.
        let mut path = None;
        let place = match target {
            Target::Name(used) => {
                path = self.tree.leaf(self.scoped.uses[used].node);
                self.cell_of_name(instance, used)
            }
            Target::Expression(k) | Target::Unsaid(k) => {
                let written = self.computed((instance, k)).clone();
                self.written.push((at, written));
                (at, None)
            }
        };
        let start = start.expect("the checker passes no prev without a start value");
        let start = self.column((instance, start));
        Ok(match self.cell(&place) {
            Some(cell) if matches!(cell.data, Data::Events(_)) => return Err(SIGNATURES),
            Some(mut cell) => {
                if let Some(path) = path {
                    let fields = path.split('.').skip(1);
                    cell.data = fields.fold(cell.data, |data, name| data.field(name).clone());
                }
                if let Data::Raster(rasters) = &mut cell.data {
                    rasters.iter_mut().for_each(|raster| raster.held = true);
                }
                Column::select(&cell.active, Some(&cell), start, active)
            }
            None => start.expect("computed before").clone(),
        })
    }
}
