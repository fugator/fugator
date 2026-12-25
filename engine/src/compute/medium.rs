//! What a tick reads of the pictures, films and sounds of a program (`87-files`), and what it makes for a `Folder`.

use std::rc::Rc;

use std::sync::Arc;

use super::cells::Key;
use super::raster::LARGE;
use super::{Task, Walk};
use crate::column::{Column, Data, Extent, Mask, Raster};
use crate::medium::{Fit, Look, Medium, OnARaster, Onto, Shown};
use crate::part::FAULT;
use crate::row::Row;
use crate::scope::{OUTPUT_SIZE, Role};
use crate::{Size, Value, Voice};

/// A read of a source, as its role has it.
#[derive(Clone, Copy)]
pub(super) struct Reads<'t> {
    pub(super) look: Look,
    pub(super) of: Option<usize>,
    pub(super) args: &'t [usize],
    pub(super) on: Option<usize>,
    pub(super) otherwise: Option<usize>,
}

impl Reads<'_> {
    /// What it needs before it is computed.
    pub(super) fn nodes(&self) -> impl Iterator<Item = usize> {
        self.args
            .iter()
            .copied()
            .chain(self.on)
            .chain(self.otherwise)
    }
}

/// Which picture of a source a lane shows.
#[derive(Clone, Copy)]
enum Which {
    /// That of this number.
    Of(usize),
    /// None before the first event: transparent, as large as one would be (FILE-18).
    NoneYet,
    /// There is none to show (FILE-24, FILE-35, FILE-36).
    Missing,
}

/// No voices in so many lanes.
pub(super) fn silence(lanes: usize) -> Vec<Rc<[Voice]>> {
    (0..lanes).map(|_| Rc::default()).collect()
}

impl<'t> Walk<'t, '_, '_> {
    /// The read of a source at this node.
    pub(super) fn look(&self, id: usize) -> Reads<'t> {
        let scoped = self.scoped;
        let Role::Look {
            look,
            of,
            args,
            on,
            otherwise,
        } = &scoped.roles[id]
        else {
            unreachable!("it reads a source")
        };
        Reads {
            look: *look,
            of: *of,
            args,
            on: *on,
            otherwise: *otherwise,
        }
    }

    pub(super) fn needs_of_look(&self, at: Key, reads: Reads<'_>, active: &Mask) -> Vec<Task> {
        Task::each(at.0, reads.nodes(), active)
    }

    pub(super) fn compute_look(
        &mut self,
        at: Key,
        reads: Reads<'_>,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let of = reads.of.expect("the checker saw the source");
        let declared = &self.scoped.outside.sources.devices[of];
        let loops = declared.says(self.tree, ":loop", "true");
        let content = self.turn.content(self.scoped, of);
        if content.is_none() && active.contains(&true) {
            self.turn.post.asked.insert(of);
        }
        let content = content.as_ref();
        let lanes = active.len();
        let data = match reads.look {
            Look::Duration => {
                Data::Duration(vec![content.map_or(0, |content| content.duration()); lanes])
            }
            Look::Count => {
                let count = content.map_or(0, |content| content.count());
                Data::Int(Row::all(i32::try_from(count).map_err(|_| LARGE)?, lanes))
            }
            Look::Ended => {
                let times = self.times_since(at, reads, &active)?.into_iter();
                let is_over = |time: Option<i128>| {
                    let time = time.expect("nothing else is read with `:on`");
                    content.is_none_or(|content| content.is_over(time, loops))
                };
                Data::Bool(times.map(is_over).collect())
            }
            Look::Audio => {
                let times = self.times_since(at, reads, &active)?;
                let mut voices = silence(lanes);
                if content.is_some() {
                    let calls = self.ways(at, lanes);
                    let lanes = times.into_iter().zip(calls).zip(&*active).enumerate();
                    for (lane, ((time, call), _)) in lanes.filter(|of| *of.1.1) {
                        // Silence before the first event (FILE-18).
                        voices[lane] = time.map_or_else(Default::default, |time| {
                            let name = declared.name.clone();
                            let factor = 1.0;
                            [Voice {
                                name,
                                time,
                                factor,
                                call,
                            }]
                            .into()
                        });
                    }
                }
                Data::Audio(voices)
            }
            Look::Texture => return self.compute_texture(at, reads, content, active),
            Look::File => unreachable!("it is read like a port"),
        };
        Ok(Column::new(data, active))
    }

    /// In each lane the time since the beginning of a film or a sound that a read asks for: the one it names, else that
    /// since the last event behind its `:on` (FILE-17), and none before the first, else `now` (FILE-02).
    fn times_since(
        &mut self,
        at @ (instance, id): Key,
        reads: Reads<'_>,
        active: &[bool],
    ) -> Result<Vec<Option<i128>>, &'static str> {
        if let Some(events) = reads.on {
            let lengths = self.length(instance, id);
            let Data::Events(events) = &self.computed((instance, events)).data else {
                unreachable!("the checker saw events behind `:on`")
            };
            let cell = self.cells.values.get(&at).map(|cell| &**cell);
            let before = |lane: usize| match cell {
                Some(Column {
                    data: Data::ShowTime(sums),
                    active,
                    ..
                }) if active.get(lane) == Some(&true) => Some(sums[lane]),
                _ => None,
            };
            let time = |lane: usize| match events[lane].is_empty() {
                false => Some(0),
                true => Some(before(lane)? + lengths[lane]),
            };
            let times = (0..active.len()).map(|lane| active[lane].then(|| time(lane))?);
            let times: Vec<Option<i128>> = times.collect();
            let sums = times.iter().map(|time| time.unwrap_or(0)).collect();
            let begun: Mask = times.iter().map(Option::is_some).collect();
            let sums = Column::new(Data::ShowTime(sums), begun);
            self.write(at, sums);
            return Ok(times);
        }
        let Some(&time) = reads.args.first() else {
            return Ok(vec![Some(self.turn.clock.time(self.turn.k)); active.len()]);
        };
        Ok(match &self.computed((instance, time)).data {
            Data::ShowTime(times) => times.iter().map(|&time| Some(time)).collect(),
            Data::Duration(times) => times.iter().map(|&time| Some(time.into())).collect(),
            _ => unreachable!("the checker saw a time"),
        })
    }

    fn compute_texture(
        &mut self,
        at @ (instance, _): Key,
        reads: Reads<'_>,
        content: Option<&Arc<Medium>>,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let of = reads.of.expect("the checker saw the source");
        let declared = &self.scoped.outside.sources.devices[of];
        let lanes = active.len();
        let missing = || vec![Which::Missing; lanes];
        let which: Vec<Which> = match declared.kind.name {
            "Image" => match content {
                Some(_) => vec![Which::Of(1); lanes],
                None => missing(),
            },
            "Images" => {
                let which = &self.computed((instance, reads.args[0])).data;
                let shown = |lane: usize| {
                    let content = content.filter(|_| active[lane])?;
                    let number = match which {
                        Data::Int(places) => content.at_the_place(places[lane]),
                        Data::String(names) => content.of_the_name(&names[lane]),
                        _ => unreachable!("the checker saw a place or a name"),
                    };
                    Some(Which::Of(number?))
                };
                (0..lanes)
                    .map(|lane| shown(lane).unwrap_or(Which::Missing))
                    .collect()
            }
            _ => {
                let times = self.times_since(at, reads, &active)?;
                let loops = declared.says(self.tree, ":loop", "true");
                let which = times.into_iter().map(|time| match (content, time) {
                    (None, _) => Ok(Which::Missing),
                    (_, None) => Ok(Which::NoneYet),
                    (Some(content), Some(time)) => content.picture_at(time, loops).map(Which::Of),
                });
                which.collect::<Result<_, _>>()?
            }
        };
        let fit = declared
            .option(":fit")
            .and_then(|node| self.tree.leaf(node));
        let fit = fit.and_then(Fit::of).unwrap_or_default();
        let is_as_the_file = declared.says(self.tree, ":size", ":original");
        let every = self.turn.clock.ticks_of_show();
        let mut rasters = vec![Raster::none(); lanes];
        for (lane, which) in which.into_iter().enumerate().filter(|of| active[of.0]) {
            let size = match (which, content) {
                (Which::Of(number), Some(content)) if is_as_the_file => Ok(content.size_of(number)),
                (Which::NoneYet, Some(content)) if is_as_the_file => Ok(content.size()),
                _ => self.size_of_reference(),
            };
            let onto = |size| Onto { size, fit };
            // One that is not unpacked yet is as one that is not there (FILE-06, FILE-24).
            let shown = match (which, content) {
                (Which::Of(number), Some(content)) => content.picture(number, onto(size?), every),
                _ => None,
            };
            let is_missing = shown.is_none() && !matches!(which, Which::NoneYet);
            rasters[lane] = match reads.otherwise.filter(|_| is_missing) {
                Some(otherwise) => {
                    let Data::Raster(others) = &self.computed((instance, otherwise)).data else {
                        unreachable!("the checker saw a picture behind `:else`")
                    };
                    others[lane].clone()
                }
                None => self.picture(of, shown, onto(size?))?,
            };
        }
        Ok(Column::new(Data::Raster(rasters), active))
    }

    /// The size of reference (FILE-26).
    fn size_of_reference(&self) -> Result<[u32; 2], &'static str> {
        match self.scoped.size {
            Size::Of(width, height) => Ok([width, height]),
            Size::Unknown => Err(OUTPUT_SIZE),
            // The model gives a value on the GPU there, or fails.
            Size::Without => Err(FAULT),
        }
    }

    /// This picture of a source on a raster of this size, or a transparent one. The one that a tick shows is there for
    /// the next, which most often shows the same.
    fn picture(
        &mut self,
        of: usize,
        shown: Option<Shown>,
        onto: Onto,
    ) -> Result<Raster, &'static str> {
        let picture = OnARaster { of: shown, onto };
        let now = self.turn.clock.time(self.turn.k);
        if let Some(raster) = self.turn.post.pictures.shown(of, &picture, now) {
            return Ok(raster);
        }
        self.count(Extent::of(&onto.size))?;
        let raster = picture.raster();
        self.turn.post.pictures.shows(of, picture, now, &raster);
        Ok(raster)
    }

    /// What a `Folder` is to write (FILE-88).
    pub(super) fn compute_to_write(
        &mut self,
        instance: usize,
        args: &[usize],
        active: Mask,
    ) -> Result<Column, &'static str> {
        let &[name, content] = args else {
            unreachable!("the checker counted the arguments")
        };
        let [name, content] = [name, content].map(|k| self.computed((instance, k)));
        content.data.bring_in(&active)?;
        let made = |lane: usize| -> Rc<(String, Value)> {
            match name.value(lane) {
                Value::String(name) if active[lane] => Rc::new((name, content.value(lane))),
                _ => Rc::new((String::new(), Value::Unit)),
            }
        };
        let made = (0..active.len()).map(made).collect();
        Ok(Column::new(Data::ToWrite(made), active))
    }

    /// A message for the network (DEVICE-91): a vector gives an argument for each direction, and a colour its four
    /// channels.
    pub(super) fn compute_osc(
        &mut self,
        instance: usize,
        args: &[usize],
        active: Mask,
    ) -> Result<Column, &'static str> {
        let args: Vec<&Column> = args.iter().map(|&k| self.computed((instance, k))).collect();
        let made = |lane: usize| -> Rc<(String, Vec<Value>)> {
            let (mut address, mut arguments) = (String::new(), Vec::new());
            if active[lane] {
                let mut values = args.iter().map(|of| of.value(lane));
                if let Some(Value::String(text)) = values.next() {
                    address = text;
                }
                for value in values {
                    match value {
                        Value::Vector(components) => arguments.extend(components),
                        value => arguments.push(value),
                    }
                }
            }
            Rc::new((address, arguments))
        };
        let made = (0..active.len()).map(made).collect();
        Ok(Column::new(Data::OscMessage(made), active))
    }
}
