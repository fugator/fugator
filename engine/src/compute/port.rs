//! Readers of ports, `count` over events (`61-ports`) and `fired?` (`72-sources`), also in a kernel.

use super::cells::Key;
use super::held::{Held, What};
use super::instances::TOP;
use super::kept::Question;
use super::kernel::{At, Builder, NO_KERNEL};
use super::outside::Type;
use super::taken::{as_a_start, is_finite};
use super::{Task, Walk};
use crate::carried;
use crate::column::{Column, Data, Mask};
use crate::device::Before;
use crate::effect::SIGNATURES;
use crate::port::{Owner, Read};
use crate::row::Row;
use crate::scope::Status;
use crate::{Events, Value};

/// The reason to stop where a tick reads more events than an `Int` counts.
const MANY_EVENTS: &str = "more events than an Int counts";
/// How many elements of a column take about as much memory as a number in an event does, which is a value of its own
/// and has its place beside it.
const AN_EVENT: usize = 16;

/// A reader in a kernel for which there is no value. The kernel computes it for every texel, also where
/// none of them needs it, and there the CPU would not stop.
pub(super) struct Reader {
    /// The reason to stop.
    reason: &'static str,
    /// The mark that each texel needs which needs the reader.
    pub(super) mark: usize,
    /// Whether every texel does; else the kernel says whether one of them does.
    pub(super) always: bool,
}

impl Walk<'_, '_, '_> {
    /// What the tick learns of a device, one value for all lanes.
    pub(super) fn status(&self, of: Option<usize>, status: Status) -> Result<Value, &'static str> {
        let of = of.expect("the checker saw the device");
        self.turn.status(self.tree, self.scoped, of, status)
    }

    /// What the tick reads from a port, none where that is the start value.
    pub(super) fn read_from(
        &self,
        read: &Read,
        active: &[bool],
    ) -> Result<Option<Column>, &'static str> {
        let there = self.turn.read(self.tree, self.scoped, read, active)?;
        let of = &self.scoped.outside.outputs[read.output.expect("the checker saw the output")];
        match (&of.before, of.owner) {
            (Some(Before::NoPicture(size)), Owner::Device(device))
                if there.is_none() && read.init.is_none() =>
            {
                let raster = self.no_picture(device, *size)?;
                let rasters = Data::Raster(vec![raster; active.len()]);
                Ok(Some(Column::new(rasters, active.to_vec())))
            }
            _ => Ok(there),
        }
    }

    /// Looks what the tick reads.
    pub(super) fn begin_read(
        &mut self,
        at: Key,
        read: usize,
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let read = &self.scoped.outside.reads[read];
        self.turn.has_run(self.scoped, read);
        let read = self.read_from(read, active)?;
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
    pub(super) fn needs_of_read(&self, at: Key, read: usize, active: &Mask) -> Vec<Task> {
        if self.read[&at].is_some() {
            return Vec::new();
        }
        let start = self.scoped.outside.reads[read].start(self.scoped, at.0);
        let active = match start.0 == at.0 {
            true => active.to_vec(),
            // The top level has one lane.
            false => vec![true],
        };
        vec![Task {
            at: start,
            active: active.into(),
        }]
    }

    pub(super) fn compute_read(
        &mut self,
        at: Key,
        read: usize,
        active: Mask,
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
                start.bring()?;
                self.turn.hears(self.scoped, read, &start)?;
                let stays = is_finite(&start.data, &start.active) || !read.has_a_guard(self.scoped);
                let start = match stays {
                    true => start,
                    false => Column {
                        data: as_a_start(&start.data),
                        ..start
                    },
                };
                self.turn.begins_with(self.scoped, read, &start)?;
                start
            }
        };
        // The cell of an input runs in every tick (PREV-03).
        if let Some(name) = self.scoped.cell_of(id).filter(|_| read.is_input) {
            self.write((instance, name), value.clone());
        }
        Ok(value)
    }

    /// `(fired? t)`: whether the tick reads an event of the trigger (SRC-20).
    pub(super) fn compute_fired(&self, at: Key, active: Mask) -> Column {
        let Some(Data::Events(events)) = self.read[&at].as_ref().map(|read| &read.data) else {
            unreachable!("a trigger gives events")
        };
        let fired = events.iter().map(|events| !events.values.is_empty());
        Column::new(Data::Bool(fired.collect()), active)
    }

    /// `(merge a b)`: the events of all arguments in the order of their messages (EACH-33).
    pub(super) fn compute_merge(
        &mut self,
        instance: usize,
        args: &[usize],
        active: Mask,
    ) -> Result<Column, &'static str> {
        let mut size = 0;
        for &arg in args {
            let Data::Events(events) = &self.computed((instance, arg)).data else {
                return Err(SIGNATURES);
            };
            let lanes = events.iter().zip(&*active).filter(|&(_, &active)| active);
            let values = lanes.flat_map(|(events, _)| &events.values);
            size += values.map(carried::size).sum::<usize>();
        }
        self.more_elements(size)?;
        let lanes = active.iter().enumerate().map(|(lane, &active)| {
            let args = args.iter().filter(|_| active);
            merged(args.map(|&arg| (&self.computed((instance, arg)).data, lane)))
        });
        let events = lanes.collect::<Result<_, _>>()?;
        Ok(Column::new(Data::Events(events), active))
    }
}

/// These values of the arguments of a `merge` in one place, one behind the other as EACH-33 says. What an argument
/// gives that is no events, the model does not say.
fn merged<'d>(args: impl Iterator<Item = (&'d Data, usize)>) -> Result<Events, &'static str> {
    let events = args.map(|(data, lane)| match data {
        Data::Events(events) => Ok(&events[lane]),
        _ => Err(SIGNATURES),
    });
    Ok(Events::merged(&events.collect::<Result<Vec<_>, _>>()?))
}

/// The reason to stop at the first of these readers that a texel needs, by what the kernel says of the ones
/// that not every texel does.
pub(super) fn without_a_value(readers: &[Reader], needed: &[bool]) -> Option<&'static str> {
    let mut needed = needed.iter();
    let mut readers = readers.iter();
    let is_needed = |reader: &&Reader| {
        reader.always || *needed.next().expect("the kernel says it of each other one")
    };
    readers.find(is_needed).map(|reader| reader.reason)
}

/// How many events each lane has.
pub(super) fn count(events: &[Events]) -> Result<Data, &'static str> {
    let count = |events: &Events| i32::try_from(events.values.len()).ok();
    let counts = events.iter().map(count).collect::<Option<Row<i32>>>();
    Ok(Data::Int(counts.ok_or(MANY_EVENTS)?))
}

impl Walk<'_, '_, '_> {
    /// The start value that stands at the port of the reader of this number, once it is computed.
    pub(super) fn at_the_port(&self, read: usize) -> Option<Data> {
        let read = &self.scoped.outside.reads[read];
        let there = self.column(read.start(self.scoped, TOP));
        let there = there.filter(|column| column.active[0])?;
        Some(match read.has_a_guard(self.scoped) {
            true => as_a_start(&there.data),
            false => there.data.clone(),
        })
    }

    /// Whether the port of this reader takes such a start value.
    pub(super) fn begins_with(&self, read: usize, any: &Column) -> Result<(), &'static str> {
        let read = &self.scoped.outside.reads[read];
        self.turn.begins_with(self.scoped, read, any)
    }
}

/// All texels are of one tick, so what a message brings comes from outside. A start value that the reader
/// names is computed at every read (PORT-40), and so for each texel.
impl Builder<'_, '_, '_, '_> {
    /// What the tick of a sample reads there; none where that is the start value.
    fn message_of_a_sample(
        &mut self,
        read: usize,
        node: usize,
    ) -> Result<Option<Held>, &'static str> {
        // Only the kernel of the sample says whether it runs the read.
        let of = &self.walk.scoped.outside.reads[read];
        let Some(there) = self.walk.now().read_from(of, &[true])? else {
            return Ok(None);
        };
        match self.port_of_a_sample(read, &there.data)? {
            Some(held) => Ok(Some(held)),
            None => self
                .held_outside(&there.data, 0, self.type_of(node))
                .map(Some),
        }
    }

    pub(super) fn read_a_port(&mut self, at: At, read: usize) -> Result<Held, &'static str> {
        let (body, node) = at;
        let of = &self.walk.scoped.outside.reads[read];
        let message = match self.fed.is_some() {
            true => self.message_of_a_sample(read, node),
            false => self.ask(Question::message(node, read), (TOP, 0)),
        };
        let reason = match message {
            Ok(Some(there)) => return Ok(there),
            Ok(None) => {
                let start = match of.init {
                    Some(init) => {
                        let start = self.given((body, init));
                        self.is_heard_as_it_is(of, &start)?;
                        self.start_of_its_own(start)?
                    }
                    None => self.start_at_the_port(read, node)?,
                };
                if let What::Unknown = start.what {
                    return Ok(start);
                }
                let any = self.any_of(&start)?;
                let any = Column::new(any, vec![true]);
                any.bring()?;
                match self.begins_with(read, any) {
                    Ok(()) => return Ok(start),
                    Err(reason) => reason,
                }
            }
            Err(reason) => reason,
        };
        // Any value, for the texels that do not need it. Only the port could say of which type it is where
        // nobody knows that at the reader.
        let any = self.any_at(node, of)?.ok_or(NO_KERNEL)?;
        let held = self.held_outside(&any, 0, self.type_of(node))?;
        self.stops(&held, reason)
    }

    /// What stands where nothing has a value: a texel that needs it stops the engine for this reason.
    pub(super) fn stops(&mut self, any: &Held, reason: &'static str) -> Result<Held, &'static str> {
        let mark = self.mark()?;
        self.readers.push(Reader {
            reason,
            mark,
            always: false,
        });
        self.with_its_mark(any, mark)
    }

    /// A start value that stands at the reader. One that all texels have alike comes from outside, as what a
    /// message brings: so the kernel stays the same when that comes.
    fn start_of_its_own(&mut self, start: Held) -> Result<Held, &'static str> {
        if self.is_marked(&start) {
            return self.as_a_start(&start);
        }
        match self.alike(&start) {
            Ok(Some(there)) => self.held_outside(&as_a_start(&there), 0, Type::Unknown),
            Ok(None) => Ok(What::Unknown.into()),
            Err(_) => self.as_a_start(&start),
        }
    }

    /// A microphone begins only with some values ([`Turn::hears`]), and which one this is, the texels do not say.
    fn is_heard_as_it_is(&mut self, read: &Read, start: &Held) -> Result<(), &'static str> {
        if !self.walk.beside().turn.is_heard(self.walk.scoped, read)
            || matches!(start.what, What::Unknown)
        {
            return Ok(());
        }
        let there = self.alike(start)?.ok_or(NO_KERNEL)?;
        let there = Column::new(there, vec![true]);
        self.walk.now().turn.hears(self.walk.scoped, read, &there)
    }

    /// The start value that stands at the port, or what stands for it.
    fn start_at_the_port(&mut self, read: usize, node: usize) -> Result<Held, &'static str> {
        if let Some(there) = self.ask(Question::at_the_port(node, read), (TOP, 0))? {
            return Ok(there);
        }
        let start = self.walk.scoped.outside.reads[read].start(self.walk.scoped, TOP);
        let active = vec![true];
        let task = Task {
            at: start,
            active: active.into(),
        };
        self.not_there(task, self.type_of(node))
    }

    /// Some value of the type of this one, as a column of one lane.
    fn any_of(&mut self, held: &Held) -> Result<Data, &'static str> {
        match &held.what {
            What::Same(of) => Ok(Data::clone(of.read())),
            What::Either(_, two) => self.any_of(&two[0]),
            _ => self.anything_like(held)?.ok_or(NO_KERNEL),
        }
    }

    /// Any value that this reader can give, as a column of one lane; none where nobody knows its type.
    fn any_at(&mut self, node: usize, read: &Read) -> Result<Option<Data>, &'static str> {
        match self.type_of(node) {
            _ if read.events => Ok(Some(Data::Events(vec![Events::default()]))),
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
            Ok(Data::Bool(vec![!events[0].values.is_empty()].into()))
        })
    }

    /// `(merge a b)` (EACH-33).
    pub(super) fn merge(&mut self, args: &[Held]) -> Result<Held, &'static str> {
        self.computed_before(args, &mut |builder, args| {
            let held = args.iter().filter_map(|data| match data {
                Data::Events(events) => Some(&events[0].values),
                _ => None,
            });
            builder.more_copied(AN_EVENT * held.flatten().map(carried::size).sum::<usize>())?;
            let events = merged(args.iter().map(|&data| (data, 0)))?;
            Ok(Data::Events(vec![events]))
        })
    }

    /// `count` over events (COLL-18).
    pub(super) fn counted(&mut self, events: Held) -> Result<Held, &'static str> {
        self.computed_before(&[events], &mut |_, args| match args[0] {
            Data::Events(events) => count(events),
            _ => unreachable!("both are events"),
        })
    }
}

pub(super) fn shows_events(held: &Held) -> bool {
    match &held.what {
        What::Same(of) => matches!(**of.read(), Data::Events(_)),
        What::Either(_, two) => two.iter().any(shows_events),
        _ => false,
    }
}
