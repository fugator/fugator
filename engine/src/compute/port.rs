//! Readers of ports, `count` over events (`61-ports`) and `fired?` (`72-sources`).

use super::cells::Key;
use super::held::{Held, What};
use super::instances::TOP;
use super::kernel::{Around, At, Builder, Caller};
use super::{Task, Walk};
use crate::Value;
use crate::column::{Column, Data};
use crate::kernel::Scalar;
use crate::port::Read;
use crate::scope::Role;

/// The reason to stop where a tick reads more events than an `Int` counts.
const MANY_EVENTS: &str = "more events than an Int counts";

/// A start value that a reader in a kernel reads.
pub(super) struct Start {
    /// The calls that lead to the reader, as [`Walk::calls_to`].
    calls: Vec<usize>,
    read: usize,
    value: Column,
}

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
                let calls = self.calls_to(instance);
                self.turn.begin(self.scoped, (calls, read), &start)?;
                start
            }
        };
        // The cell of an input runs in every tick (PREV-03).
        if let Some(name) = self.scoped.cell_of(id).filter(|_| read.input.is_some()) {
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
        Ok(Column::new(count(&self.computed(of).data)?, active))
    }

    /// Takes down the start values that a kernel reads. All its texels compute the reader, so it
    /// is one more where none of them needed it.
    pub(super) fn begin_starts(&mut self, starts: &[Start]) -> Result<(), &'static str> {
        for start in starts {
            let read = &self.scoped.outside.reads[start.read];
            let reader = (start.calls.clone(), read);
            self.turn.begin(self.scoped, reader, &start.value)?;
        }
        Ok(())
    }
}

/// How many events each lane has.
pub(super) fn count(of: &Data) -> Result<Data, &'static str> {
    let Data::Events(events) = of else {
        unreachable!("the checker lets it count events")
    };
    let count = |events: &Vec<Value>| i32::try_from(events.len()).ok();
    let counts = events.iter().map(count).collect::<Option<Vec<i32>>>();
    Ok(Data::Int(counts.ok_or(MANY_EVENTS)?))
}

/// All texels are of one tick, so what a reader in a kernel reads comes from outside.
impl Builder<'_, '_, '_, '_> {
    /// What the tick reads there, none where that is the start value.
    fn arrived(&self, read: &Read) -> Result<Option<Column>, &'static str> {
        let walk = self.walk;
        walk.turn.read(walk.tree, walk.scoped, read, &[true])
    }

    pub(super) fn read_a_port(
        &mut self,
        (body, node): At,
        read: usize,
    ) -> Result<Held, &'static str> {
        let walk = self.walk;
        let of = &walk.scoped.outside.reads[read];
        if let Some(there) = self.arrived(of)? {
            return self.held_outside(&there.data, 0, self.type_of(node));
        }
        let start = match of.init {
            Some(init) => {
                let held = self.given((body, init));
                match self.alike(&held)? {
                    Some(start) => start,
                    None => return Ok(What::Unknown.into()),
                }
            }
            None => {
                let start = of.start(walk.scoped, TOP);
                let there = walk.column(start).filter(|column| column.active[0]);
                let Some(there) = there else {
                    let active = vec![true];
                    self.needs.push(Task { at: start, active });
                    return Ok(What::Unknown.into());
                };
                there.data.clone()
            }
        };
        let value = Column::new(start, vec![true]);
        walk.turn.starts_with(walk.scoped, of, &value)?;
        let held = self.held_outside(&value.data, 0, self.type_of(node))?;
        let calls = self.calls_to(body);
        self.starts.push(Start { calls, read, value });
        Ok(held)
    }

    pub(super) fn fired(&mut self, read: usize) -> Result<Held, &'static str> {
        let there = self.arrived(&self.walk.scoped.outside.reads[read])?;
        let Some(Data::Events(events)) = there.map(|there| there.data) else {
            unreachable!("a trigger gives events")
        };
        self.outside(Scalar::Bool(!events[0].is_empty()))
    }

    /// The calls of operators that lead to this body, as [`Walk::calls_to`].
    fn calls_to(&self, mut body: usize) -> Vec<usize> {
        let mut calls = Vec::new();
        let is_a_call = |call: usize| matches!(self.walk.scoped.roles[call], Role::Call { .. });
        loop {
            let of = &self.bodies[body];
            let instance = match (of.call, of.around) {
                (Some(Caller::Body((caller, call))), _) if is_a_call(call) => {
                    calls.push(call);
                    body = caller;
                    continue;
                }
                (Some(Caller::Outside((instance, call))), _) => {
                    calls.push(call);
                    instance
                }
                (_, Around::Body(around)) => {
                    body = around;
                    continue;
                }
                (_, Around::Outside(instance, _)) => instance,
            };
            calls.extend(self.walk.calls_to(instance));
            return calls;
        }
    }
}
