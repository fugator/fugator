//! Readers of ports, `count` over events (`61-ports`) and `fired?` (`72-sources`).

use super::cells::Key;
use super::held::{Held, What};
use super::instances::TOP;
use super::kernel::{Around, At, Builder, Caller, NO_KERNEL};
use super::outside::Type;
use super::{Task, Walk};
use crate::Value;
use crate::column::{Column, Data};
use crate::kernel::{Scalar, Step};
use crate::port::{Read, Route};
use crate::scope::Role;

/// The reason to stop where a tick reads more events than an `Int` counts.
const MANY_EVENTS: &str = "more events than an Int counts";

/// A reader in a kernel. The kernel has its value for every texel, also where none of them needs it, and
/// there the CPU would neither read nor stop.
pub(super) struct Reader {
    route: Route,
    read: usize,
    /// The start value where the tick reads that, or the reason to stop; none where a message is there.
    start: Option<Result<Column, &'static str>>,
    /// The mark that each texel needs which needs the reader.
    pub(super) mark: usize,
    /// Whether every texel does; else the kernel says whether one of them does.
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
                let route = self.route_to(instance, Route::default());
                self.turn.begin(self.scoped, (route, read), &start)?;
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

    /// Does what the CPU does at the readers in a kernel, once a device has computed it and said what
    /// the kernel asks for: only at those which a texel needs.
    pub(super) fn read_in(
        &mut self,
        readers: &[Reader],
        needed: &[bool],
    ) -> Result<(), &'static str> {
        for reader in those_needed(readers, needed) {
            let Some(start) = &reader.start else {
                continue;
            };
            let start = start.as_ref().map_err(|&reason| reason)?;
            let read = &self.scoped.outside.reads[reader.read];
            self.turn
                .begin(self.scoped, (reader.route.clone(), read), start)?;
        }
        Ok(())
    }
}

/// Those of these readers that a texel needs, by what the kernel says of the ones that not every texel
/// does.
fn those_needed<'r>(readers: &'r [Reader], needed: &[bool]) -> impl Iterator<Item = &'r Reader> {
    let mut needed = needed.iter();
    let is_needed = move |reader: &&Reader| {
        reader.always || *needed.next().expect("the kernel says it of each other one")
    };
    readers.iter().filter(is_needed)
}

/// The reason to stop at the first of these readers that a texel needs and that has one.
pub(super) fn without_a_value(readers: &[Reader], needed: &[bool]) -> Option<&'static str> {
    let mut reasons = those_needed(readers, needed).filter_map(|reader| match reader.start {
        Some(Err(reason)) => Some(reason),
        _ => None,
    });
    reasons.next()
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
    pub(super) fn read_a_port(&mut self, at: At, read: usize) -> Result<Held, &'static str> {
        let (body, node) = at;
        let walk = self.walk;
        let of = &walk.scoped.outside.reads[read];
        let init = of.init.map(|init| self.given((body, init)));
        let (there, start) = match walk.turn.read(walk.tree, walk.scoped, of, &[true]) {
            Ok(Some(there)) => (Some(there.data), None),
            Err(reason) => (None, Some(Err(reason))),
            Ok(None) => match self.start_of(of, init.as_ref()) {
                Ok(None) => return Ok(What::Unknown.into()),
                Ok(Some(start)) => (Some(start.data.clone()), Some(Ok(start))),
                Err(reason) => (None, Some(Err(reason))),
            },
        };
        let there = match there {
            // Any value, for the texels that do not need it.
            None => self.any_at(node, of)?,
            there => there,
        };
        let held = match (there, &init) {
            (Some(there), _) => self.held_outside(&there, 0, self.type_of(node))?,
            (None, Some(init)) if self.fits(of, init)? => init.clone(),
            // Only the port could say of which type it is, and nobody knows that of the port.
            (None, _) => return Err(NO_KERNEL),
        };
        // Whether there are events or none, the kernel is the same.
        if of.events && start.is_none() {
            return Ok(held);
        }
        let mark = self.mark()?;
        let behind = match &init {
            Some(init) => self.behind(init, start.is_some())?,
            None => None,
        };
        self.readers.push(Reader {
            route: self.route_to(body),
            read,
            start,
            mark,
            always: false,
        });
        self.with(held, [mark].into_iter().chain(behind))
    }

    /// A step for the texels that need a reader with this `:init`: where the tick reads the start value,
    /// they need what the kernel tells about the way to it; none where it tells nothing. Whether the
    /// tick does comes from outside, so a message makes no other kernel.
    fn behind(&mut self, init: &Held, starts: bool) -> Result<Option<usize>, &'static str> {
        let steps = match self.leaves_that_count(init) {
            Ok(Some((leaves, more))) => [leaves, more].concat(),
            // Then it is no start value of a kernel either.
            Ok(None) | Err(NO_KERNEL) => return Ok(None),
            Err(reason) => return Err(reason),
        };
        if !self.has_marks(&steps) {
            return Ok(None);
        }
        let starts = self.outside(Scalar::Bool(starts))?;
        let starts = self.number(&starts)?;
        let nothing = self.push(Step::Literal(Scalar::Bool(true)))?;
        let behind = self.push(Step::With(nothing, steps))?;
        Ok(Some(self.push(Step::If(starts, behind, nothing))?))
    }

    /// The start value of a reader, or why there is none that a kernel can read; none where something
    /// must be computed before.
    fn start_of(
        &mut self,
        read: &Read,
        init: Option<&Held>,
    ) -> Result<Option<Column>, &'static str> {
        let walk = self.walk;
        let start = match init {
            Some(init) => self.alike(init)?,
            None => {
                let start = read.start(walk.scoped, TOP);
                let there = walk.column(start).filter(|column| column.active[0]);
                if there.is_none() {
                    let active = vec![true];
                    self.needs.push(Task { at: start, active });
                }
                there.map(|there| there.data.clone())
            }
        };
        let start = start.map(|start| Column::new(start, vec![true]));
        if let Some(start) = &start {
            walk.turn.starts_with(walk.scoped, read, start)?;
        }
        Ok(start)
    }

    /// Whether what this start value gives in some texel has the type of the port.
    fn fits(&mut self, read: &Read, init: &Held) -> Result<bool, &'static str> {
        let element = self.walk.turn.element_of(read);
        let any = self.anything_like(init)?;
        Ok(any.is_some_and(|any| element.holds(&any, self.walk.scoped)))
    }

    /// Any value that this reader can give, as a column of one lane; none where nobody knows its type.
    fn any_at(&mut self, node: usize, read: &Read) -> Result<Option<Data>, &'static str> {
        if read.events {
            return Ok(Some(Data::Events(vec![Vec::new()])));
        }
        match (
            self.walk.turn.element_of(read).declared(),
            self.type_of(node),
        ) {
            (Some(of), _) => self.anything(&of, 0),
            (None, Type::Of(of)) => self.anything(of, 0),
            (None, _) => Ok(None),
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

    /// The way to this body, as [`Walk::route_to`].
    fn route_to(&self, mut body: usize) -> Route {
        let mut route = Route::default();
        let roles = &self.walk.scoped.roles;
        let is_a_call = |call: usize| matches!(roles[call], Role::Call { .. });
        loop {
            let of = &self.bodies[body];
            route.passes(&roles[of.code.start]);
            let instance = match (of.call, of.around) {
                (Some(Caller::Body((caller, call))), _) if is_a_call(call) => {
                    route.calls.push(call);
                    body = caller;
                    continue;
                }
                (Some(Caller::Outside((instance, call))), _) => {
                    route.calls.push(call);
                    instance
                }
                (_, Around::Body(around)) => {
                    body = around;
                    continue;
                }
                (_, Around::Outside(instance, _)) => instance,
            };
            return self.walk.route_to(instance, route);
        }
    }
}
