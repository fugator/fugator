//! Readers of ports, `count` over events (`61-ports`) and `fired?` (`72-sources`).

use super::cells::Key;
use super::{Task, Walk};
use crate::Value;
use crate::column::{Column, Data};

/// The reason to stop where a tick reads more events than an `Int` counts.
const MANY_EVENTS: &str = "more events than an Int counts";

impl Walk<'_, '_, '_> {
    /// Looks what the tick reads.
    pub(super) fn begin_read(
        &mut self,
        at: Key,
        read: usize,
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let read = &self.scoped.outside.reads[read];
        let read = self.turn.read(self.tree, self.scoped, read, active)?;
        match (self.read.get_mut(&at), read) {
            (Some(held), Some(more)) => Column::keep(held, more),
            (Some(_), None) => {}
            (None, read) => {
                self.read.insert(at, read);
            }
        }
        Ok(true)
    }

    /// The start value, where the tick reads that.
    pub(super) fn needs_of_read(&self, at: Key, read: usize, active: &[bool]) -> Vec<Task> {
        if self.read[&at].is_some() {
            return Vec::new();
        }
        let start = self.scoped.outside.reads[read].start(self.scoped, at.0);
        let active = match start.0 == at.0 {
            true => active.to_vec(),
            // The top level has one lane.
            false => vec![true],
        };
        vec![Task { at: start, active }]
    }

    pub(super) fn compute_read(
        &mut self,
        at: Key,
        read: usize,
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let (instance, id) = at;
        let read = &self.scoped.outside.reads[read];
        let value = match &self.read[&at] {
            Some(value) => value.clone(),
            None => {
                let start = read.start(self.scoped, instance);
                let of = self.computed(start);
                let start = match start.0 == instance {
                    true => of.clone(),
                    false => of.over(&vec![0; active.len()]),
                };
                let start = Column { active, ..start };
                self.turn.begins_with(self.scoped, read, &start)?;
                start
            }
        };
        // The cell of an input runs in every tick (PREV-03).
        if let Some(name) = self.scoped.cell_of(id).filter(|_| read.is_input) {
            self.written.push(((instance, name), value.clone()));
        }
        Ok(value)
    }

    /// `(fired? t)`: whether the tick reads an event of the trigger (SRC-20).
    pub(super) fn compute_fired(&self, at: Key, active: Vec<bool>) -> Column {
        let Some(Data::Events(events)) = self.read[&at].as_ref().map(|read| &read.data) else {
            unreachable!("a trigger gives events")
        };
        let fired = events.iter().map(|events| !events.is_empty()).collect();
        Column::new(Data::Bool(fired), active)
    }

    pub(super) fn compute_count(&self, of: Key, active: Vec<bool>) -> Result<Column, &'static str> {
        let counts: Option<Vec<i32>> = match &self.computed(of).data {
            Data::Events(events) => {
                let count = |events: &Vec<Value>| i32::try_from(events.len()).ok();
                events.iter().map(count).collect()
            }
            _ => {
                let lists = self.elements_in(of);
                let count = |lane| i32::try_from(lists.length(lane)).ok();
                (0..active.len()).map(count).collect()
            }
        };
        Ok(Column::new(Data::Int(counts.ok_or(MANY_EVENTS)?), active))
    }
}
