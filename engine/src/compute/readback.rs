//! `readback` (`66-gpu`): it gives what the value it reads was so many ticks ago, and its start value
//! until there is one (GPU-53, GPU-55, GPU-57, GPU-59). No tick waits for a device here: the value is
//! there when its time has come, so no deadline is missed (GPU-50).

use super::cells::Key;
use super::{Task, Walk};
use crate::column::Column;
use crate::scope::{RASTER_TYPES, Target};

/// What a `readback` holds between two ticks beside the cell of what it reads.
#[derive(Default)]
pub(super) struct Held {
    /// Its start value, computed in the first tick of its context (GPU-59).
    pub(super) start: Option<Column>,
    /// What it read two ticks ago, then what it read three ticks ago, and so on.
    pub(super) older: Vec<Option<Column>>,
}

/// What a tick writes there.
pub(super) struct Written {
    place: Key,
    start: Column,
    older: Vec<Option<Column>>,
}

impl Held {
    pub(super) fn columns(&mut self) -> impl Iterator<Item = &mut Column> {
        self.start.iter_mut().chain(self.older.iter_mut().flatten())
    }

    /// Takes over what a tick wrote.
    fn keep(&mut self, start: Column, older: Vec<Option<Column>>) {
        Column::keep(&mut self.start, start);
        if self.older.len() < older.len() {
            self.older.resize_with(older.len(), || None);
        }
        for (held, new) in self.older.iter_mut().zip(older) {
            if let Some(new) = new {
                Column::keep(held, new);
            }
        }
    }
}

impl Walk<'_, '_, '_> {
    pub(super) fn needs_of_readback(
        &self,
        at: Key,
        target: Target,
        start: Option<usize>,
        active: &[bool],
    ) -> Vec<Task> {
        let (instance, _) = at;
        let mut needs = match target {
            Target::Name(_) => Vec::new(),
            Target::Expression(k) | Target::Given(k) => Task::each(instance, [k], active),
        };
        if let Some(start) = start {
            let held = self.cells.readbacks.get(&at);
            let active = match held.and_then(|held| held.start.as_ref()) {
                Some(held) => without(active, &held.active),
                None => active.to_vec(),
            };
            needs.push(Task {
                at: (instance, start),
                active,
            });
        }
        needs
    }

    pub(super) fn compute_readback(
        &mut self,
        at: Key,
        target: Target,
        start: Option<usize>,
        delay: usize,
        active: &[bool],
    ) -> Result<Column, &'static str> {
        let (instance, id) = at;
        // What comes back of anything but a value of no dimension, the library or an open question
        // says, and of a value of the CPU the types (GPU-51).
        if !self.typed.readbacks.contains(&id) {
            return Err(RASTER_TYPES);
        }
        let read = match target {
            Target::Name(used) => self.cell(&self.cell_of_name(instance, used)),
            Target::Expression(k) | Target::Given(k) => {
                let written = self.computed((instance, k)).clone();
                self.written.push((at, written));
                self.cells.values.get(&at).cloned()
            }
        };
        let start = start.expect("the checker passes no readback without a start value");
        let start = self.column((instance, start));
        let held = self.cells.readbacks.get(&at);
        let start = match held.and_then(|held| held.start.as_ref()) {
            Some(held) => Column::select(&held.active, Some(held), start, active),
            None => start.expect("computed before").clone(),
        };
        // What it read one tick ago, then two ticks ago, and so on.
        let mut ago = vec![read];
        ago.extend(held.into_iter().flat_map(|held| held.older.iter().cloned()));
        let value = ago.get(delay - 1).cloned().flatten();
        // Each is a tick older with the next one.
        ago.truncate(delay - 1);
        self.more_steps(ago.len() * active.len())?;
        for column in ago.iter_mut().flatten() {
            for (of, &active) in column.active.iter_mut().zip(active) {
                *of &= active;
            }
        }
        let given = match value {
            Some(value) => Column::select(&value.active, Some(&value), Some(&start), active),
            None => start.clone(),
        };
        self.read_back.push(Written {
            place: at,
            start,
            older: ago,
        });
        Ok(given)
    }

    /// The tick has ended: each `readback` holds what is now a tick older.
    pub(super) fn keep_readbacks(&mut self) {
        for Written {
            place,
            start,
            older,
        } in std::mem::take(&mut self.read_back)
        {
            let held = self.cells.readbacks.entry(place).or_default();
            held.keep(start, older);
        }
    }
}

/// The lanes of `active` that are none of `held`.
fn without(active: &[bool], held: &[bool]) -> Vec<bool> {
    let lanes = active.iter().zip(held);
    lanes.map(|(&a, &held)| a && !held).collect()
}
