//! What a tick reads of the pictures, films, sounds and fonts of a program (`87-files`), and what it makes for a
//! `Folder`.

use std::sync::Arc;

use super::cells::Key;
use super::figure;
use super::held::{Held, What};
use super::instances::TOP;
use super::kept::Question;
use super::kernel::{At, Builder, NO_KERNEL};
use super::raster::{LARGE, MOST_TEXELS};
use super::{Task, Walk};
use crate::column::{Column, Data, Extent, Mask, Raster};
use crate::kernel::{Scalar, Step};
use crate::library::Vector;
use crate::medium::{Fit, Look, Medium, OnARaster, Onto, Shown};
use crate::op::Op;
use crate::part::FAULT;
use crate::row::Row;
use crate::scope::{OUTPUT_SIZE, Role};
use crate::{Size, Value, Voice};

/// Between how many pictures of a folder the texels of a kernel choose at most, and how many texels the pictures of all
/// such folders of a tick have together: all of them have to be there at once. Where they are more, the CPU loads those
/// that a texel shows.
const MOST_PICTURES: i32 = 1 << 8;
const MOST_TO_CHOOSE_FROM: u128 = 1 << 26;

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
pub(super) enum Which {
    /// That of this number.
    Of(usize),
    /// None before the first event: transparent, as large as one would be (FILE-18).
    NoneYet,
    /// There is none to show (FILE-24, FILE-35, FILE-36).
    Missing,
}

/// What a `texture` shows.
pub(super) struct ToShow {
    picture: Option<Shown>,
    /// Whether a picture stands behind `:else` for it, if the program names one.
    is_missing: bool,
    /// Nobody knows how large it is where the reason to stop stands here.
    onto: Result<Onto, &'static str>,
}

/// Which picture of a folder stands at the place or under the name of this lane.
fn in_the_folder(content: Option<&Arc<Medium>>, which: &Data, lane: usize) -> Which {
    let number = content.and_then(|content| match which {
        Data::Int(places) => content.at_the_place(places[lane]),
        Data::String(names) => content.of_the_name(&names[lane]),
        _ => unreachable!("the checker saw a place or a name"),
    });
    number.map_or(Which::Missing, Which::Of)
}

/// Which picture of a film stands so long after its beginning.
pub(super) fn of_the_film(
    content: Option<&Arc<Medium>>,
    time: Option<i128>,
    loops: bool,
) -> Result<Which, &'static str> {
    match (content, time) {
        (None, _) => Ok(Which::Missing),
        (_, None) => Ok(Which::NoneYet),
        (Some(content), Some(time)) => content.picture_at(time, loops).map(Which::Of),
    }
}

pub(super) fn duration(content: Option<&Arc<Medium>>) -> i64 {
    content.map_or(0, |content| content.duration())
}

fn count(content: Option<&Arc<Medium>>) -> Result<i32, &'static str> {
    let count = content.map_or(0, |content| content.count());
    i32::try_from(count).map_err(|_| LARGE)
}

/// The time that a program names, in this lane.
pub(super) fn time_of(data: &Data, lane: usize) -> i128 {
    match data {
        Data::ShowTime(times) => times[lane],
        Data::Duration(times) => times[lane].into(),
        _ => unreachable!("the checker saw a time"),
    }
}

/// A sample on the left and on the right in each lane that computes.
pub(super) fn stereo(active: &Mask, sample: impl Fn(usize) -> [f32; 2]) -> Column {
    let lanes = active.len();
    let samples = active.iter().enumerate();
    let samples = samples.map(|(lane, active)| if *active { sample(lane) } else { [0.0; 2] });
    let (left, right): (Vec<f32>, Vec<f32>) = samples.map(|[left, right]| (left, right)).unzip();
    let sides = [left, right].map(|side| Data::Float(side.into()));
    let names = Vector::STEREO.names();
    Column::new(Data::record(&names, sides.into(), lanes), active.clone())
}

/// No voices in so many lanes.
pub(super) fn silence(lanes: usize) -> Vec<Arc<[Voice]>> {
    (0..lanes).map(|_| Arc::default()).collect()
}

impl<'t> Walk<'t, '_, '_> {
    /// `(silence)` (FILE-21). In the start value of an output it is of the type of that output. To the model it is a sound
    /// there for whoever has no samples, also where the output has some.
    pub(super) fn compute_silence(&self, id: usize, active: Mask) -> Result<Column, &'static str> {
        if let Some(silent) = self.silent_sample(&active) {
            return Ok(silent);
        }
        let clocks = self.scoped.outside.clocks.get(&id);
        match clocks.is_some_and(|clocks| clocks.whole) {
            true => Ok(Column::new(Data::Audio(silence(active.len())), active)),
            false => Err(FAULT),
        }
    }

    /// What an island on the sample clock reads of a sound where nothing is heard (FILE-19).
    pub(super) fn silent_sample(&self, active: &Mask) -> Option<Column> {
        let silent = |_| [0.0; 2];
        self.turn.samples.then(|| stereo(active, silent))
    }

    /// Whether this source begins again at its end.
    pub(super) fn loops(&self, of: usize) -> bool {
        self.scoped.outside.sources.devices[of].says(self.tree, ":loop", "true")
    }

    /// The sample at this time since the beginning of a source that has this content, for an island on the sample clock
    /// (FILE-07). To the model that is always silent, and so it is wherever nobody has the file.
    pub(super) fn sample(&self, of: usize, content: Option<&Arc<Medium>>, time: i128) -> [f32; 2] {
        let declared = &self.scoped.outside.sources.devices[of];
        let loops = declared.says(self.tree, ":loop", "true");
        let rate = u32::try_from(self.turn.clock.rate).ok();
        let sample = content.zip(rate);
        let sample = sample.and_then(|(content, rate)| content.sample_at(time, loops, rate));
        sample.unwrap_or_default()
    }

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
        let content = match active.contains(&true) {
            true => self.content_of(of),
            false => self.turn.reads_content(self.scoped, of),
        };
        let content = content.as_ref();
        let lanes = active.len();
        let data = match reads.look {
            Look::Duration => Data::Duration(vec![duration(content); lanes]),
            Look::Count => Data::Int(Row::all(count(content)?, lanes)),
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
                if self.turn.samples {
                    let sample = |lane: usize| {
                        let sample = |time| self.sample(of, content, time);
                        times[lane].map(sample).unwrap_or_default()
                    };
                    return Ok(stereo(&active, sample));
                }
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
                                places: Vec::new(),
                                call,
                            }]
                            .into()
                        });
                    }
                }
                Data::Audio(voices)
            }
            Look::Texture => return self.compute_texture(at, reads, content, active),
            Look::Model => {
                let stands = self.turn.stands_in(self.scoped, of);
                if stands.is_none() {
                    self.turn.post.asked.lock().unwrap().insert(of);
                }
                figure::data(stands, &self.scoped.types).pick(&vec![0; lanes])
            }
            Look::File => unreachable!("it is read like a port"),
        };
        Ok(Column::new(data, active))
    }

    /// What stands in the file of this source. Where nothing does yet, someone is to open it.
    pub(super) fn content_of(&self, of: usize) -> Option<Arc<Medium>> {
        let content = self.turn.reads_content(self.scoped, of);
        if content.is_none() {
            self.turn.post.asked.lock().unwrap().insert(of);
        }
        content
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
            let lengths = self.whole_time(instance, id);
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
            let time = |lane: usize| match events[lane].values.is_empty() {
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
        let times = &self.computed((instance, time)).data;
        Ok((0..active.len())
            .map(|lane| Some(time_of(times, lane)))
            .collect())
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
                let shown = |lane: usize| match active[lane] {
                    true => in_the_folder(content, which, lane),
                    false => Which::Missing,
                };
                (0..lanes).map(shown).collect()
            }
            _ => {
                let times = self.times_since(at, reads, &active)?;
                let loops = declared.says(self.tree, ":loop", "true");
                let which = times
                    .into_iter()
                    .map(|time| of_the_film(content, time, loops));
                which.collect::<Result<_, _>>()?
            }
        };
        let mut rasters = vec![Raster::none(); lanes];
        for (lane, which) in which.into_iter().enumerate().filter(|of| active[of.0]) {
            let shown = self.shown(of, content, which)?;
            rasters[lane] = match reads.otherwise.filter(|_| shown.is_missing) {
                Some(otherwise) => {
                    let Data::Raster(others) = &self.computed((instance, otherwise)).data else {
                        unreachable!("the checker saw a picture behind `:else`")
                    };
                    others[lane].clone()
                }
                None => self.picture(of, shown)?,
            };
        }
        Ok(Column::new(Data::Raster(rasters), active))
    }

    /// What a `texture` of this source shows, and on which raster.
    fn shown(
        &self,
        of: usize,
        content: Option<&Arc<Medium>>,
        which: Which,
    ) -> Result<ToShow, &'static str> {
        let declared = &self.scoped.outside.sources.devices[of];
        let is_as_the_file = declared.says(self.tree, ":size", ":original");
        let size = match (which, content) {
            (Which::Of(number), Some(content)) if is_as_the_file => Ok(content.size_of(number)),
            (Which::NoneYet, Some(content)) if is_as_the_file => Ok(content.size()),
            _ => self.size_of_reference(),
        };
        self.shown_as_large(of, content, which, size)
    }

    /// The same as large as this, whatever its declaration says of that.
    pub(super) fn shown_as_large(
        &self,
        of: usize,
        content: Option<&Arc<Medium>>,
        which: Which,
        size: Result<[u32; 2], &'static str>,
    ) -> Result<ToShow, &'static str> {
        let declared = &self.scoped.outside.sources.devices[of];
        let fit = declared
            .option(":fit")
            .and_then(|node| self.tree.leaf(node));
        let fit = fit.and_then(Fit::of).unwrap_or_default();
        let onto = size.map(|size| Onto { size, fit });
        // One that is not there yet is as one that never is (FILE-24), but where another one of the film stands
        // (FILE-06).
        let picture = match (which, content) {
            (Which::Of(number), Some(content)) => {
                let (onto, every) = (onto?, self.turn.clock.ticks_of_show());
                let finds = || content.stands(number, onto, every);
                let stands = match content.names(number) {
                    Some(name) => {
                        let mut stands = self.turn.post.stands.lock().unwrap();
                        stands.instead_of(of, (name, number), finds)
                    }
                    None => finds(),
                };
                stands.map(|number| content.picture(number))
            }
            _ => None,
        };
        Ok(ToShow {
            is_missing: picture.is_none() && !matches!(which, Which::NoneYet),
            picture,
            onto,
        })
    }

    /// The size of reference (FILE-26); one texel where there is none, for a picture that is not there and would have its own
    /// (MEDIA-08).
    pub(super) fn size_of_reference(&self) -> Result<[u32; 2], &'static str> {
        match self.scoped.size {
            Size::Of(width, height) => Ok([width, height]),
            Size::Unknown => Err(OUTPUT_SIZE),
            Size::Without => Ok([1, 1]),
        }
    }

    /// The picture on its raster, or a transparent one. The one that a tick shows is there for the next, which most
    /// often shows the same.
    pub(super) fn picture(&self, of: usize, shown: ToShow) -> Result<Raster, &'static str> {
        self.counted_picture(of, shown, |size| self.count(size))
    }

    /// The same, where this counts the texels of one that was not there.
    fn counted_picture(
        &self,
        of: usize,
        shown: ToShow,
        count: impl Fn(Extent) -> Result<(), &'static str>,
    ) -> Result<Raster, &'static str> {
        let onto = shown.onto?;
        let picture = OnARaster {
            of: shown.picture,
            onto,
        };
        let now = self.turn.clock.time(self.turn.k);
        let mut pictures = self.turn.post.pictures.lock().unwrap();
        if let Some(raster) = pictures.shown(of, &picture, now) {
            return Ok(raster);
        }
        count(Extent::of(&onto.size))?;
        let raster = picture.raster(self.turn.by.takes_channels());
        pictures.shows(of, picture, now, &raster);
        Ok(raster)
    }

    /// The transparent picture of this size of a camera that has brought none yet (DEVICE-37).
    pub(super) fn no_picture(&self, of: usize, size: [u32; 2]) -> Result<Raster, &'static str> {
        let onto = Onto {
            size,
            fit: Fit::default(),
        };
        self.picture(
            of,
            ToShow {
                picture: None,
                is_missing: false,
                onto: Ok(onto),
            },
        )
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
        let made = |lane: usize| -> Arc<(String, Value)> {
            match name.value(lane) {
                Value::String(name) if active[lane] => Arc::new((name, content.value(lane))),
                _ => Arc::new((String::new(), Value::Unit)),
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
        let made = |lane: usize| -> Arc<(String, Vec<Value>)> {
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
            Arc::new((address, arguments))
        };
        let made = (0..active.len()).map(made).collect();
        Ok(Column::new(Data::OscMessage(made), active))
    }
}

impl Walk<'_, '_, '_> {
    /// The picture that a source shows now to one who reads it in a GPU body; none where what is missing has another value.
    pub(super) fn picture_now(&self, reads: Reads<'_>) -> Result<Option<Raster>, &'static str> {
        let of = reads.of.expect("the checker saw the source");
        let content = self.turn.reads_content(self.scoped, of);
        if content.is_none() {
            self.turn.post.asked.lock().unwrap().insert(of);
        }
        let content = content.as_ref();
        let declared = &self.scoped.outside.sources.devices[of];
        let which = match declared.kind.name {
            "Image" => content.map_or(Which::Missing, |_| Which::Of(1)),
            "Images" => return Err(NO_KERNEL),
            _ => {
                let loops = declared.says(self.tree, ":loop", "true");
                let now = self.turn.clock.time(self.turn.k);
                of_the_film(content, Some(now), loops)?
            }
        };
        // Where the size of reference is not known, only the walk finds out whether any texel needs it.
        let shown = self.shown(of, content, which);
        let shown = shown.map_err(|_| NO_KERNEL)?;
        if shown.is_missing && reads.otherwise.is_some() {
            return Ok(None);
        }
        shown.onto.map_err(|_| NO_KERNEL)?;
        self.picture(of, shown).map(Some)
    }
}

impl Builder<'_, '_, '_, '_> {
    /// What a read of a source gives in a GPU body: the CPU finds it out before, as it is the same in all texels, or it
    /// brings all pictures of a folder there. Another time of a film in each texel has no kernel.
    pub(super) fn looked_at(&mut self, (body, node): At) -> Result<Held, &'static str> {
        let reads = self.walk.look(node);
        if self.fed.is_some() {
            return self.looked_at_in_a_sample((body, node), reads);
        }
        // It counts the time since an event, and so has state.
        if reads.on.is_some() || matches!(reads.look, Look::Audio | Look::File | Look::Model) {
            return Err(NO_KERNEL);
        }
        if matches!(reads.look, Look::Texture)
            && reads.args.is_empty()
            && let Some(picture) = self.ask(Question::picture(node), (TOP, 0))?
        {
            let otherwise = reads.otherwise.map(|of| self.given((body, of)));
            return self.with(picture, otherwise.and_then(|otherwise| otherwise.step));
        }
        let walk = self.walk.now();
        let of = reads.of.expect("the checker saw the source");
        let content = walk.turn.reads_content(walk.scoped, of);
        if content.is_none() {
            walk.turn.post.asked.lock().unwrap().insert(of);
        }
        let content = content.as_ref();
        let declared = &walk.scoped.outside.sources.devices[of];
        let loops = declared.says(walk.tree, ":loop", "true");
        let given = |of: &usize| self.given((body, *of));
        let args: Vec<Held> = reads.args.iter().map(given).collect();
        let otherwise = reads.otherwise.as_ref().map(given);
        let now = walk.turn.clock.time(walk.turn.k);
        let time = |args: &[&Data]| args.first().map_or(now, |data| time_of(data, 0));
        if !matches!(reads.look, Look::Texture) {
            return self.computed_before(&args, &mut |_, args| {
                Ok(match reads.look {
                    Look::Duration => Data::Duration(vec![duration(content)]),
                    Look::Count => Data::Int(vec![count(content)?].into()),
                    _ => {
                        let is_over = |of: &Arc<Medium>| of.is_over(time(args), loops);
                        Data::Bool(vec![content.is_none_or(is_over)].into())
                    }
                })
            });
        }
        // While something else has to be computed first, no step is known, and this is asked again.
        if let ("Images", [place]) = (declared.kind.name, &args[..])
            && matches!(place.what, What::Value)
            && self.needs.is_empty()
            && place.step.is_some_and(|place| self.known(place).is_none())
        {
            let shown = self.one_of_the_folder(of, content, place, otherwise.as_ref())?;
            return self.with(shown, otherwise.and_then(|otherwise| otherwise.step));
        }
        let shown = self.found_before(&args, &mut |builder, args, known| {
            let which = match declared.kind.name {
                // What only stands for a place or a time that is not computed yet asks for no picture: whoever unpacks a
                // film would go there. And a loop would not know the one that stands here in its next round.
                _ if builder.are_late(args)? => {
                    if builder.round > 0 {
                        return Err(NO_KERNEL);
                    }
                    let onto = Onto {
                        size: [1, 1],
                        fit: Fit::default(),
                    };
                    let any = OnARaster { of: None, onto }.raster(false);
                    let mut held = What::Raster(builder.image(any)?).into();
                    for step in args.iter().filter_map(|arg| arg.step) {
                        held = builder.with_its_mark(&held, step)?;
                    }
                    return Ok(held);
                }
                "Image" => content.map_or(Which::Missing, |_| Which::Of(1)),
                "Images" => in_the_folder(content, known[0], 0),
                _ => of_the_film(content, Some(time(known)), loops)?,
            };
            // Where the size of reference is not known, only the walk finds out whether any texel needs it.
            let shown = walk.shown(of, content, which);
            let shown = shown.map_err(|_| NO_KERNEL)?;
            if let Some(otherwise) = otherwise.as_ref().filter(|_| shown.is_missing) {
                return Ok(otherwise.clone());
            }
            shown.onto.map_err(|_| NO_KERNEL)?;
            let picture = walk.picture(of, shown)?;
            Ok(What::Raster(builder.image(picture)?).into())
        })?;
        self.with(shown, otherwise.and_then(|otherwise| otherwise.step))
    }

    /// The picture of a folder at a place that a texel computes: all of them are there to choose from. So the host loads
    /// each, also one that no texel shows.
    fn one_of_the_folder(
        &mut self,
        of: usize,
        content: Option<&Arc<Medium>>,
        place: &Held,
        otherwise: Option<&Held>,
    ) -> Result<Held, &'static str> {
        let walk = self.walk.now();
        let declared = &walk.scoped.outside.sources.devices[of];
        let is_as_the_file = declared.says(walk.tree, ":size", ":original");
        let count = count(content)?;
        let which =
            (0..count).map(|place| in_the_folder(content, &Data::Int(vec![place].into()), 0));
        let which: Vec<Which> = match count {
            // An empty folder is as a picture that is not there (FILE-36).
            0 => vec![Which::Missing],
            _ if count > MOST_PICTURES => return Err(NO_KERNEL),
            _ => which.collect(),
        };
        let texels = |which: &Which| match (which, content) {
            (Which::Of(number), Some(content)) if is_as_the_file => {
                Extent::of(&content.size_of(*number)).texels()
            }
            _ => walk
                .size_of_reference()
                .map_or(0, |size| Extent::of(&size).texels()),
        };
        let texels: Vec<u128> = which.iter().map(texels).collect();
        if texels.iter().any(|&texels| texels > MOST_TEXELS as u128) {
            return Err(LARGE);
        }
        // They do not count for the rasters of the tick: a body that has no kernel in the end needs only some of them.
        let mut folders = walk.folders.borrow_mut();
        folders.insert(of, texels.iter().sum());
        if folders.values().sum::<u128>() > MOST_TO_CHOOSE_FROM {
            folders.remove(&of);
            return Err(NO_KERNEL);
        }
        // One raster stands for a picture that is not there; what a texel chooses itself does not.
        let is_plain = |of: &&Held| matches!(of.what, What::Raster(_)) && of.step.is_none();
        let plain = otherwise.filter(is_plain);
        let (mut options, mut are_there) = (Vec::new(), Vec::new());
        for (k, which) in which.into_iter().enumerate() {
            let shown = walk.shown(of, content, which).map_err(|_| NO_KERNEL)?;
            are_there.push(!shown.is_missing);
            if let Some(otherwise) = plain.filter(|_| shown.is_missing) {
                options.push(otherwise.clone());
                continue;
            }
            let image = match self.pictures.get(&(of, k)) {
                Some(image) => *image,
                None => {
                    shown.onto.map_err(|_| NO_KERNEL)?;
                    let picture = walk.counted_picture(of, shown, |_| Ok(()))?;
                    let image = self.image(picture)?;
                    self.pictures.insert((of, k), image);
                    image
                }
            };
            options.push(What::Raster(image).into());
        }
        // Counted in a circle, also from a place before the first one.
        let count = self.push(Step::Literal(Scalar::Int(count.max(1))))?;
        let mut place = self.number(place)?;
        for op in [Op::Modulo, Op::Add, Op::Modulo] {
            place = self.push(Step::Call(op, vec![place, count]))?;
        }
        let shown = match &options[..] {
            [one] => self.with(one.clone(), [place])?,
            _ => self.chosen(place, &options)?,
        };
        match otherwise.filter(|_| plain.is_none()) {
            None => Ok(shown),
            Some(otherwise) => {
                let are_there = self.row(Data::Bool(are_there.into()))?;
                let is_there = self.number_at(are_there, place)?;
                self.either(is_there, &shown, otherwise)
            }
        }
    }

    /// Whether one of these hangs on a value that is not there yet.
    pub(super) fn are_late(&self, args: &[Held]) -> Result<bool, &'static str> {
        let late = args.iter().map(|arg| self.is_late(arg));
        let late: Option<Vec<bool>> = late.collect();
        Ok(late.ok_or(NO_KERNEL)?.contains(&true))
    }
}
