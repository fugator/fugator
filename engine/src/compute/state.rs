//! `prev` (`40-state`): it reads what its cell held when the tick began, and what a tick writes
//! comes to the cells at its end (TICK-02).

use super::cells::Key;
use super::{Task, Walk};
use crate::column::{Column, Data};
use crate::port::CARRIED;
use crate::scope::Target;

impl Walk<'_, '_, '_> {
    /// The leaf of the name that the cell of a `prev` on a name belongs to.
    fn cell_name(&self, used: usize) -> usize {
        self.scoped.bindings[self.scoped.uses[used].binding].name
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
            Target::Name(used) => {
                let name = self.cell_name(used);
                ((self.owner(instance, name), name), Vec::new())
            }
            Target::Expression(k) | Target::Given(k) => (at, Task::each(instance, [k], active)),
        };
        // The start value only where no value is held (PREV-06).
        if let Some(start) = start {
            let held = self.cells.held(place, active);
            needs.push(Task {
                at: (instance, start),
                active: active.iter().zip(held).map(|(&a, h)| a && !h).collect(),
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
        let place = match target {
            Target::Name(used) => {
                let name = self.cell_name(used);
                (self.owner(instance, name), name)
            }
            Target::Expression(k) | Target::Given(k) => {
                let written = self.computed((instance, k)).clone();
                self.written.push((at, written));
                at
            }
        };
        let start = start.expect("the checker passes no prev without a start value");
        let cell = self.cells.values.get(&place);
        if matches!(cell, Some(cell) if matches!(cell.data, Data::Events(_))) {
            return Err(CARRIED);
        }
        Ok(Column::select(
            &self.cells.held(place, active),
            cell,
            self.column((instance, start)),
            active,
        ))
    }
}
