//! Readers of ports, `count` over events (`61-ports`) and `fired?` (`72-sources`), also in a kernel.

use std::rc::Rc;

use super::cells::Key;
use super::held::{Held, What};
use super::instances::TOP;
use super::kernel::{At, Builder, NO_KERNEL};
use super::outside::Type;
use super::{Task, Walk};
use crate::Value;
use crate::collection::Operation;
use crate::column::{Column, Data};
use crate::port::Read;

/// The reason to stop where a tick reads more events than an `Int` counts.
const MANY_EVENTS: &str = "more events than an Int counts";

/// A reader in a kernel for which there is no value. The kernel computes it for every texel, also where
/// none of them needs it, and there the CPU would not stop.
pub(super) struct Reader {
    /// The reason to stop.
    reason: &'static str,
    /// The mark that each texel needs which needs the reader.
    pub(super) mark: usize,
    /// Whether every texel does; else a note of the kernel says which ones.
    pub(super) always: bool,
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
        let counts = match &self.computed(of).data {
            Data::Events(events) => count(events)?,
            _ => {
                let lists = self.elements_in(of);
                let count = |lane| i32::try_from(lists.length(lane)).ok();
                let counts: Option<Vec<i32>> = (0..active.len()).map(count).collect();
                Data::Int(counts.ok_or(MANY_EVENTS)?)
            }
        };
        Ok(Column::new(counts, active))
    }

    /// Stops where a texel needs a reader without a value, once the kernel has computed these values.
    pub(super) fn has_read(readers: &[Reader], texels: &[Rc<Data>]) -> Result<(), &'static str> {
        // The notes of the readers come last.
        let notes = readers.iter().filter(|reader| !reader.always).count();
        let mut notes = texels[texels.len() - notes..].iter();
        for reader in readers {
            let is_needed = reader.always || {
                let Data::Bool(of) = &**notes.next().expect("the kernel gives it") else {
                    unreachable!("a note says whether a texel needs it")
                };
                of.contains(&true)
            };
            if is_needed {
                return Err(reader.reason);
            }
        }
        Ok(())
    }
}

/// The reason to stop at the first of these readers.
pub(super) fn without_a_value(readers: &[Reader]) -> Option<&'static str> {
    readers.first().map(|reader| reader.reason)
}

/// How many events each lane has.
fn count(events: &[Vec<Value>]) -> Result<Data, &'static str> {
    let count = |events: &Vec<Value>| i32::try_from(events.len()).ok();
    let counts = events.iter().map(count).collect::<Option<Vec<i32>>>();
    Ok(Data::Int(counts.ok_or(MANY_EVENTS)?))
}

/// All texels are of one tick, so what a message brings comes from outside. A start value that the reader
/// names is computed at every read (PORT-40), and so for each texel.
impl Builder<'_, '_, '_, '_> {
    /// What the tick reads there; none where that is the start value.
    fn message(&self, read: &Read) -> Result<Option<Data>, &'static str> {
        let walk = self.walk;
        let read = walk.turn.read(walk.tree, walk.scoped, read, &[true])?;
        Ok(read.map(|column| column.data))
    }

    pub(super) fn read_a_port(&mut self, at: At, read: usize) -> Result<Held, &'static str> {
        let (body, node) = at;
        let of = &self.walk.scoped.outside.reads[read];
        let reason = match self.message(of) {
            Ok(Some(there)) => return self.held_outside(&there, 0, self.type_of(node)),
            Ok(None) => {
                let start = match of.init {
                    Some(init) => self.start_of_its_own(self.given((body, init)))?,
                    None => self.start_at_the_port(of, node)?,
                };
                if let What::Unknown = start.what {
                    return Ok(start);
                }
                let any = self.any_of(&start)?;
                let any = Column::new(any, vec![true]);
                match self.walk.turn.begins_with(self.walk.scoped, of, &any) {
                    Ok(()) => return Ok(start),
                    Err(reason) => reason,
                }
            }
            Err(reason) => reason,
        };
        let any = self.any_at(node, of)?.ok_or(reason)?;
        let held = self.held_outside(&any, 0, self.type_of(node))?;
        let mark = self.mark()?;
        self.readers.push(Reader {
            reason,
            mark,
            always: false,
        });
        self.with(held, [mark])
    }

    /// A start value that stands at the reader. One that all texels have alike comes from outside, as what a
    /// message brings: so the kernel stays the same when that comes.
    fn start_of_its_own(&mut self, start: Held) -> Result<Held, &'static str> {
        if self.is_marked(&start) {
            return Ok(start);
        }
        match self.alike(&start) {
            Ok(Some(there)) => self.held_outside(&there, 0, Type::Unknown),
            Ok(None) => Ok(What::Unknown.into()),
            Err(_) => Ok(start),
        }
    }

    /// The start value that stands at the port, or [`What::Unknown`] where it must be computed before.
    fn start_at_the_port(&mut self, read: &Read, node: usize) -> Result<Held, &'static str> {
        let walk = self.walk;
        let start = read.start(walk.scoped, TOP);
        match walk.column(start).filter(|column| column.active[0]) {
            Some(there) => self.held_outside(&there.data.clone(), 0, self.type_of(node)),
            None => {
                let active = vec![true];
                self.needs.push(Task { at: start, active });
                Ok(What::Unknown.into())
            }
        }
    }

    /// Some value of the type of this one, as a column of one lane.
    fn any_of(&mut self, held: &Held) -> Result<Data, &'static str> {
        match &held.what {
            What::Same(data) => Ok(Data::clone(data)),
            What::Either(_, two) => self.any_of(&two[0]),
            _ => self.anything_like(held)?.ok_or(NO_KERNEL),
        }
    }

    /// Any value that this reader can give, as a column of one lane; none where nobody knows its type.
    fn any_at(&mut self, node: usize, read: &Read) -> Result<Option<Data>, &'static str> {
        match self.type_of(node) {
            _ if read.events => Ok(Some(Data::Events(vec![Vec::new()]))),
            Type::Of(of) => self.anything(of, 0),
            _ => Ok(None),
        }
    }

    pub(super) fn fired(&mut self, at: At, read: usize) -> Result<Held, &'static str> {
        let events = self.read_a_port(at, read)?;
        self.computed_before(&[events], &mut |_, args| {
            let Data::Events(events) = args[0] else {
                unreachable!("a trigger gives events")
            };
            Ok(Data::Bool(vec![!events[0].is_empty()]))
        })
    }

    /// `count` over events or over a list.
    pub(super) fn counted(&mut self, at: At, of: usize) -> Result<Held, &'static str> {
        let held = self.given((at.0, of));
        if !shows_events(&held) {
            let count = self.operation(at, Operation::Count, &[held], None)?;
            return Ok(count.expect("it has a value"));
        }
        self.computed_before(&[held], &mut |_, args| match args[0] {
            Data::Events(events) => count(events),
            _ => unreachable!("both are events"),
        })
    }
}

fn shows_events(held: &Held) -> bool {
    match &held.what {
        What::Same(data) => matches!(**data, Data::Events(_)),
        What::Either(_, two) => two.iter().any(shows_events),
        _ => false,
    }
}
