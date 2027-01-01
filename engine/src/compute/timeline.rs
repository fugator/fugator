//! What a tick reads of a `Timeline` (`95-timeline`): the value of a track, the picture and the sound of its clips, and
//! the two forms that hold a place on it until the next tick.

use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use super::cells::Key;
use super::clips::Computing;
use super::composed::Steps;
use super::held::{Held, What};
use super::instances::TOP;
use super::kernel::{At, Builder, NO_KERNEL};
use super::lifted::LERP;
use super::medium::{Which, of_the_film, silence, stereo, time_of};
use super::operators::apply;
use super::vertex::numbers;
use super::{Task, Walk};
use crate::column::{Column, Data, Extent, Mask, Names, Piece, Raster};
use crate::half::half;
use crate::kernel::Scalar;
use crate::library::{Head as Name, Vector};
use crate::op::Op;
use crate::row::Row;
use crate::scope::{Reader, TimelineRead};
use crate::source::Sources;
use crate::time;
use crate::timeline::{Ease, Head, Showing, Timeline, Track, came_from};
use crate::{Lack, Step, Voice};

impl Ease {
    const ALL: [Ease; 3] = [Ease::In, Ease::Out, Ease::InOut];

    fn operator(self) -> Op {
        Op::Library(match self {
            Ease::In => Name::EaseIn,
            Ease::Out => Name::EaseOut,
            Ease::InOut => Name::EaseInOut,
        })
    }
}

/// Why nothing computes a track without its clips. Nobody sees it, as the checker looks there for findings alone.
const WITHOUT_ITS_CLIPS: &str = "a track without the functions of its clips";

/// So many texels of a blend at a time: what is read and written for them stays close to the processor.
const AT_A_TIME: usize = 1 << 11;

/// So many texels of a blend a thread takes at once: for fewer it takes longer to begin one than to compute them.
const A_PART: usize = 1 << 17;

/// So many pictures a device lays over each other at most. For each count it needs another shader, and the time that one takes
/// to come grows with it; no show has so many clips of one track at once.
const MOST_AT_ONCE: usize = 32;

/// The four channels of a picture that a clip shows, and the shares that count for it (LINE-34): times 1.0 a number stays
/// the same.
type Layer<'r> = (Vec<&'r [f32]>, [f32; 2]);

/// These pictures of one size over each other, the first at the back, each times the shares beside it (LINE-19, LINE-34),
/// computed by at most so many threads.
///
/// A raster of colours holds its channels in binary16 (RASTER-50), and only what comes out of all of them lies in one:
/// it is rounded once (LINE-17).
fn over_each_other(size: [u32; 2], pictures: &[(Raster, Vec<f32>)], threads: usize) -> Raster {
    let texels = size.iter().map(|&side| side as usize).product();
    let layers = pictures.iter().map(|(picture, shares)| {
        let channels = numbers(picture.texels()).expect("a picture has colours");
        let share = |k: usize| shares.get(k).copied().unwrap_or(1.0);
        (channels, [share(0), share(1)])
    });
    let layers: Vec<Layer<'_>> = layers.collect();
    let mut channels = [(); 4].map(|()| Row::any(0.0, texels));
    let [red, green, blue, cover] = channels.each_mut().map(|of| of.chunks_mut(A_PART));
    let parts = red.zip(green).zip(blue).zip(cover);
    let parts = parts.map(|(((red, green), blue), cover)| [red, green, blue, cover]);
    let count = texels.div_ceil(A_PART);
    let parts = Mutex::new(parts.enumerate());
    let next = || parts.lock().unwrap_or_else(PoisonError::into_inner).next();
    let work = || {
        while let Some((part, out)) = next() {
            blend(&layers, part * A_PART, out);
        }
    };
    thread::scope(|scope| {
        for _ in 1..threads.min(count) {
            // Without that thread the others do its work.
            let _ = thread::Builder::new().spawn_scoped(scope, work);
        }
        work();
    });
    let channels = channels.map(Data::Float).into();
    let texels = Data::record(&Vector::COLOR.names(), channels, texels);
    Raster::new(Extent::of(&size), Arc::new(texels))
}

/// The channels of what comes out, from this texel on. Each is computed by itself, so that the compiler takes several
/// texels at once.
fn blend(layers: &[Layer<'_>], first: usize, mut out: [&mut [f32]; 4]) {
    for begin in (0..out[0].len()).step_by(AT_A_TIME) {
        let end = out[0].len().min(begin + AT_A_TIME);
        let there = first + begin..first + end;
        let mut below = [[0.0; AT_A_TIME]; 4];
        let mut rest = [0.0; AT_A_TIME];
        for (channels, [one, other]) in layers {
            for (rest, cover) in rest.iter_mut().zip(&channels[3][there.clone()]) {
                *rest = 1.0 - cover * one * other;
            }
            for (below, channel) in below.iter_mut().zip(channels) {
                let texels = below.iter_mut().zip(&channel[there.clone()]).zip(&rest);
                for ((below, x), rest) in texels {
                    *below = x * one * other + *below * rest;
                }
            }
        }
        for (out, below) in out.iter_mut().zip(&below) {
            for (out, &x) in out[begin..end].iter_mut().zip(below) {
                *out = half(x);
            }
        }
    }
}

impl<'t> Walk<'t, '_, '_> {
    /// The `Timeline` that a form reads, and the number of the part of it that it names.
    fn read_there(&self, reading: &TimelineRead) -> (&'t Timeline, usize) {
        let (timeline, part) = reading.of.expect("the checker saw what it reads");
        (&self.scoped.outside.timelines[timeline], part)
    }

    pub(super) fn track(&self, reading: &TimelineRead) -> &'t Track {
        let (timeline, track) = self.read_there(reading);
        &timeline.tracks[track]
    }

    /// The place on the `Timeline` that each lane reads.
    pub(super) fn read_places(&self, instance: usize, reading: &TimelineRead) -> Vec<i128> {
        let places = &self.computed((instance, reading.args[0])).data;
        let lanes = 0..self.frames[&instance].lanes();
        lanes.map(|lane| time_of(places, lane)).collect()
    }

    /// Whether what a form reads in this lane is this expression: one of its own, or the value of a Key around its place.
    pub(super) fn reads_there(
        &self,
        instance: usize,
        reading: &TimelineRead,
        node: usize,
        lane: usize,
    ) -> bool {
        // What a clip does not need is not asked for.
        !reading.clips.is_empty() || reading.args.contains(&node) || {
            let track = self.track(reading);
            let place = time_of(&self.computed((instance, reading.args[0])).data, lane);
            let (key, next) = track.keys_at(place);
            let mut keys = [key].into_iter().chain(next);
            keys.any(|key| track.keys[key].value == node)
        }
    }

    /// The place that a form reads, and then for a `track` the values of the Keys around it, and of no others.
    pub(super) fn needs_of_a_reading(
        &self,
        at: Key,
        reading: &TimelineRead,
        active: &Mask,
    ) -> Vec<Task> {
        let (instance, _) = at;
        let args = reading.args.iter().copied();
        if !reading.clips.is_empty() && self.has_begun(at, active) {
            // LINE-47.
            let mut needs = Task::each(instance, args, active);
            needs.extend(self.needs_of_the_clips(instance, reading, active));
            return needs;
        }
        let gives_nothing = reading.by != Reader::Track || self.lacks_its_clips(reading);
        if gives_nothing || !self.has((instance, reading.args[0]), active) {
            return Task::each(instance, args, active);
        }
        let track = self.track(reading);
        let places = self.read_places(instance, reading).into_iter();
        let places = places.zip(&**active).filter(|(_, active)| **active);
        let places = places.map(|(place, _)| place);
        let mut keys: Vec<usize> = places
            .flat_map(|place| {
                let (key, next) = track.keys_at(place);
                [key].into_iter().chain(next)
            })
            .collect();
        keys.sort_unstable();
        keys.dedup();
        // A value there sees nothing of what stands around the reader (LINE-08).
        let values = keys.into_iter().map(|key| track.keys[key].value);
        Task::each(TOP, values, &[true].into())
    }

    pub(super) fn compute_a_reading(
        &mut self,
        at: Key,
        reading: &TimelineRead,
        active: Mask,
    ) -> Result<Column, &'static str> {
        self.more_steps(active.len())?;
        match reading.by {
            Reader::Track if !reading.clips.is_empty() => {
                self.compute_the_clips(at, reading, active)
            }
            Reader::Track if self.lacks_its_clips(reading) => Err(WITHOUT_ITS_CLIPS),
            Reader::Track => {
                let places = self.read_places(at.0, reading);
                Ok(self.track_at(self.track(reading), &places, active))
            }
            Reader::Texture => self.compute_pictures(at.0, reading, active),
            Reader::Audio => self.compute_voices(at, reading, active),
            Reader::Playhead => self.compute_playhead(at, reading, active),
            Reader::Passed => self.compute_passed(at, reading, active),
        }
    }

    /// Whether the `fn` of the clips of this track stand nowhere beside the form that reads it: so the checker looks at a
    /// program to count what is wrong in them once.
    fn lacks_its_clips(&self, reading: &TimelineRead) -> bool {
        reading.clips.is_empty() && self.track(reading).keys.is_empty()
    }

    /// What a track gives at the place of each lane, once the Keys around it have their values (LINE-11 to LINE-14,
    /// LINE-33).
    fn track_at(&self, track: &Track, places: &[i128], active: Mask) -> Column {
        let lanes = active.len();
        // The values of the Keys that some lane reads, one after the other, and where that of each Key stands.
        let mut values: Vec<Piece<'_>> = Vec::new();
        let mut row = vec![None; track.keys.len()];
        let mut rows = [vec![0; lanes], vec![0; lanes]];
        let (mut shares, mut eases) = (Row::all(0.0, lanes), vec![None; lanes]);
        let mut is_between = vec![false; lanes];
        for lane in (0..lanes).filter(|&lane| active[lane]) {
            let (key, next) = track.keys_at(places[lane]);
            let mut row_of = |key: usize| {
                *row[key].get_or_insert_with(|| {
                    let value = &self.computed((TOP, track.keys[key].value)).data;
                    values.push((value, 0, 1));
                    values.len() - 1
                })
            };
            rows[0][lane] = row_of(key);
            if let Some(next) = next {
                rows[1][lane] = row_of(next);
                shares[lane] = track.share(key, places[lane]);
                eases[lane] = track.keys[next].ease;
                is_between[lane] = true;
            }
        }
        let values = Data::joined(&values);
        let [before, after] = rows.map(|rows| Column::new(values.pick(&rows), active.clone()));
        if !is_between.contains(&true) || numbers(&values).is_none() {
            return before;
        }
        let mut share = Column::new(Data::Float(shares), active.clone());
        for ease in Ease::ALL {
            let has_it: Vec<bool> = eases.iter().map(|&of| of == Some(ease)).collect();
            if has_it.contains(&true) {
                let curved = apply(ease.operator(), &[&share], active.clone());
                share = Column::select(&has_it, Some(&curved), Some(&share), &active);
            }
        }
        let between = apply(LERP, &[&before, &after, &share], active.clone());
        Column::select(&is_between, Some(&between), Some(&before), &active)
    }

    /// The clips of a track that hold at this place, each with the number of its source among the devices; none where it
    /// computes.
    fn showing(&self, track: &Track, place: i128) -> Vec<(Option<usize>, Showing)> {
        let sources: &Sources = &self.scoped.outside.sources;
        let with_its_source = |of: Showing| {
            let clip = &track.clips[of.clip];
            let source = || {
                let name = self.tree.leaf(clip.source);
                let source = name.and_then(|name| sources.place(name));
                source.expect("the checker saw the source")
            };
            ((!clip.computes).then(source), of)
        };
        track
            .clips_at(place)
            .into_iter()
            .map(with_its_source)
            .collect()
    }

    /// The pictures of the clips over each other, each as large as that of `main` (LINE-17, LINE-31).
    fn compute_pictures(
        &mut self,
        instance: usize,
        reading: &TimelineRead,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let track = self.track(reading);
        let places = self.read_places(instance, reading);
        let given = self.given_by_clips(instance, reading, &active);
        let given = given.iter().map(|(of, given)| match &given.data {
            Data::Raster(rasters) => (of, rasters),
            _ => unreachable!("the checker saw a picture"),
        });
        let given: Vec<(&Computing, &Vec<Raster>)> = given.collect();
        let mut fits = active.to_vec();
        if !given.is_empty() {
            // LINE-51.
            let size = Extent::of(&self.size_of_reference()?);
            for (lane, fits) in fits.iter_mut().enumerate() {
                let mut here = given.iter().filter(|(of, _)| of.lanes[lane]);
                *fits &= here.all(|(_, rasters)| rasters[lane].size == size);
            }
            if fits != *active {
                let why = fits.iter().zip(&*active);
                let why = why.map(|(&fits, &on)| (on && !fits).then(|| Lack::of("size")));
                self.fails_so(why.collect());
            }
        }
        let of_a_lane = |((lane, place), &fits): ((usize, i128), &bool)| match fits {
            true => self.picture_at(track, place, |clip| {
                let given = given.iter().find(|(of, _)| of.clip == clip);
                given.expect("it is computed").1[lane].clone()
            }),
            false => Ok(Raster::none()),
        };
        let rasters = places.into_iter().enumerate().zip(&fits).map(of_a_lane);
        let rasters = rasters.collect::<Result<_, _>>()?;
        Ok(Column::new(Data::Raster(rasters), active))
    }

    /// The picture of a track at this place, for which these are the pictures of the clips that compute.
    fn picture_at(
        &self,
        track: &Track,
        place: i128,
        computed: impl Fn(usize) -> Raster,
    ) -> Result<Raster, &'static str> {
        let size = self.size_of_reference()?;
        let mut pictures = Vec::new();
        for (source, clip) in self.showing(track, place) {
            let shares: Vec<f32> = clip.shares().collect();
            let Some(source) = source else {
                pictures.push((computed(clip.clip), shares));
                continue;
            };
            let declared = &self.scoped.outside.sources.devices[source];
            let content = self.content_of(source);
            let content = content.as_ref();
            let which = match declared.kind.name {
                "Image" => content.map_or(Which::Missing, |_| Which::Of(1)),
                _ => {
                    let loops = declared.says(self.tree, ":loop", "true");
                    of_the_film(content, Some(clip.time), loops)?
                }
            };
            let shown = self.shown_as_large(source, content, which, Ok(size))?;
            pictures.push((self.picture(source, shown)?, shares));
        }
        match &pictures[..] {
            // Nothing lies below it.
            [(picture, shares)] if shares.is_empty() => Ok(picture.clone()),
            // The next tick, which most often shows none either, gets the same one.
            [] => self.no_picture(self.scoped.outside.sources.devices.len(), size),
            _ => {
                self.count(Extent::of(&size))?;
                if let Some(raster) = self.over_each_other_there(size, &pictures)? {
                    return Ok(raster);
                }
                for (picture, _) in &pictures {
                    picture.texels().bring()?;
                }
                let threads = self.turn.by.on_the_cpu().threads;
                Ok(over_each_other(size, &pictures, threads))
            }
        }
    }

    /// What [`over_each_other`] gives, computed by the device; none where there is none, where it cannot, or where they are
    /// too many.
    fn over_each_other_there(
        &self,
        size: [u32; 2],
        pictures: &[(Raster, Vec<f32>)],
    ) -> Result<Option<Raster>, &'static str> {
        if !self.turn.by.is_a_device() || pictures.len() > MOST_AT_ONCE {
            return Ok(None);
        }
        let built = self.built(|mut builder| {
            let one = builder.float(1.0)?;
            let mut below = vec![builder.float(0.0)?; 4];
            for (picture, shares) in pictures {
                let image = builder.image(picture.clone())?;
                let picture = builder.shape_of_image(image);
                let picture = builder.at_the_place(&picture)?;
                // They come from outside, so that the kernel stays the same while they change.
                let share = |k: usize| Scalar::Float(shares.get(k).copied().unwrap_or(1.0));
                let shares = [builder.outside(share(0))?, builder.outside(share(1))?];
                let mut layer = Vec::new();
                for channel in Steps::parts(&builder, &picture) {
                    let part = builder.times(&channel, &shares[0])?;
                    layer.push(builder.times(&part, &shares[1])?);
                }
                let rest = builder.minus(&one, &layer[3])?;
                for (below, layer) in below.iter_mut().zip(&layer) {
                    let shows = builder.times(below, &rest)?;
                    *below = builder.plus(layer, &shows)?;
                }
            }
            let color = builder.record(Vector::COLOR.names(), below)?;
            builder.for_a_raster(color)
        });
        let Ok(of) = built else {
            return Ok(None);
        };
        let size = Extent::of(&size);
        let texels = self.if_the_device_can(&of, size, true)?;
        Ok(texels.map(|texels| Raster::new(size, Arc::new(texels))))
    }

    /// The sounds of the clips, each a voice of its own (LINE-18, LINE-36), and on the sample clock their sum.
    fn compute_voices(
        &mut self,
        at: Key,
        reading: &TimelineRead,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let track = self.track(reading);
        let places = self.read_places(at.0, reading);
        // LINE-52.
        let given = self.given_by_clips(at.0, reading, &active).into_iter();
        let given = given.map(|(of, given)| (of.clip, of.faded(given)));
        let given: Vec<(usize, Column)> = given.collect();
        let computed = |clip: usize| {
            let given = given.iter().find(|of| of.0 == clip);
            &given.expect("it is computed").1.data
        };
        if self.turn.samples {
            let sample = |lane: usize| {
                let mut sum = [0.0; 2];
                for (source, clip) in self.showing(track, places[lane]) {
                    let Some(source) = source else {
                        let [Data::Float(left), Data::Float(right)] = computed(clip.clip).fields()
                        else {
                            unreachable!("a sample has two sides")
                        };
                        sum = [sum[0] + left[lane], sum[1] + right[lane]];
                        continue;
                    };
                    let content = self.content_of(source);
                    let sample = self.sample(source, content.as_ref(), clip.time);
                    let factor: f32 = clip.shares().product();
                    sum = [0, 1].map(|side| sum[side] + sample[side] * factor);
                }
                sum
            };
            return Ok(stereo(&active, sample));
        }
        let mut voices = silence(active.len());
        let calls = self.ways(at, active.len());
        for (lane, (voices, call)) in voices.iter_mut().zip(calls).enumerate() {
            if !active[lane] {
                continue;
            }
            let mut heard = Vec::new();
            for (source, clip) in self.showing(track, places[lane]) {
                let Some(source) = source else {
                    let Data::Audio(given) = computed(clip.clip) else {
                        unreachable!("the checker saw a sound")
                    };
                    heard.extend(given[lane].iter().cloned());
                    continue;
                };
                if self.content_of(source).is_none() {
                    continue;
                }
                let mut call = call.clone();
                call.push(Step::Clip(clip.clip));
                heard.push(Voice {
                    name: self.scoped.outside.sources.devices[source].name.clone(),
                    time: clip.time,
                    factor: clip.shares().fold(1.0, |factor, share| factor * share),
                    places: Vec::new(),
                    call,
                });
            }
            *voices = heard.into();
        }
        Ok(Column::new(Data::Audio(voices), active))
    }

    /// LINE-21 to LINE-24, LAG-18.
    fn compute_playhead(
        &mut self,
        at: Key,
        reading: &TimelineRead,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let (instance, id) = at;
        let (timeline, _) = self.read_there(reading);
        let lanes = active.len();
        self.more_steps(timeline.loops.len().saturating_mul(lanes))?;
        let given = |node: usize| &self.computed((instance, node)).data;
        let says = |node: Option<usize>, lane: usize| match node.map(given) {
            Some(Data::Bool(of)) => Some(of[lane]),
            Some(_) => unreachable!("the checker saw a Bool"),
            None => None,
        };
        let goes_to = |lane: usize| {
            let to = given(reading.to?);
            let case = to.cases().expect("the checker saw an Option")[lane];
            let payload = to.payload(case).1.first();
            payload.map(|place| time_of(place, lane))
        };
        let lapses = self.lapse(instance, id);
        let cell = self.cells.values.get(&at);
        let before = |lane: usize| {
            let cell = cell.filter(|cell| cell.active.get(lane) == Some(&true))?;
            let [at, says @ ..] = cell.data.fields() else {
                unreachable!("it holds a place")
            };
            let is = |k: usize| matches!(says.get(k), Some(Data::Bool(of)) if of[lane]);
            Some(Head {
                at: time_of(at, lane),
                leaves: is(0),
                runs: is(1),
                leave: is(2),
            })
        };
        let mut heads = Vec::with_capacity(lanes);
        for lane in 0..lanes {
            if !active[lane] {
                heads.push(Head::default());
                continue;
            }
            let leave = says(reading.leave, lane) == Some(true);
            let runs = says(reading.run, lane) != Some(false);
            let head = match (goes_to(lane), before(lane)) {
                (Some(place), _) => timeline.head_at(place, leave),
                (None, None) => timeline.head_at(0, leave),
                (None, Some(head)) if runs => {
                    let lapse = lapses[lane];
                    // One that begins to run in this tick saw no gap (LAG-15).
                    let head = match head.runs && lapse.gap() > 0 {
                        true => timeline.through(head, lapse, leave),
                        false => head,
                    };
                    timeline.moved(head, lapse.beat, leave)
                }
                (None, Some(head)) => timeline.moved(head, 0, leave),
            };
            heads.push(Head {
                runs,
                leave,
                ..head
            });
        }
        // TIME-49.
        let places = heads.iter().map(|head| time::bounded(head.at)).collect();
        let is = |of: fn(&Head) -> bool| Data::Bool(heads.iter().map(of).collect());
        let held = vec![
            Data::ShowTime(heads.iter().map(|head| head.at).collect()),
            is(|head| head.leaves),
            is(|head| head.runs),
            is(|head| head.leave),
        ];
        let held = Column::new(
            Data::record(&Names::of_a_head(), held, lanes),
            active.clone(),
        );
        self.write(at, held);
        Ok(Column::new(Data::Duration(places), active))
    }

    /// LINE-26, LINE-27.
    fn compute_passed(
        &mut self,
        at: Key,
        reading: &TimelineRead,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let (instance, id) = at;
        let (timeline, marker) = self.read_there(reading);
        let marker = timeline.marker(marker);
        let places = self.read_places(instance, reading);
        let lapses = self.lapse(instance, id);
        let cell = self.cells.values.get(&at);
        let is_passed = |lane: usize| {
            let before = cell.filter(|cell| cell.active.get(lane) == Some(&true));
            let before = before.map(|cell| time_of(&cell.data, lane));
            let from = came_from(before, places[lane], lapses[lane]);
            from < marker && marker <= places[lane]
        };
        let lanes = 0..active.len();
        let passed = lanes.map(|lane| active[lane] && is_passed(lane)).collect();
        let held = Column::new(Data::ShowTime(places), active.clone());
        self.write(at, held);
        Ok(Column::new(Data::Bool(passed), active))
    }
}

impl<'t> Builder<'_, 't, '_, '_> {
    /// What a `track` or a `texture` in a GPU body gives of a `Timeline`. Where its place is the same in all texels, or
    /// one of some that conditions choose, what it reads there comes from outside, so the kernel stays the same while
    /// the place moves. A place that each texel computes for itself has no kernel, as no `Duration` has one.
    pub(super) fn reads_a_timeline(
        &mut self,
        (body, node): At,
        reading: &TimelineRead,
    ) -> Result<Held, &'static str> {
        if !matches!(reading.by, Reader::Track | Reader::Texture) {
            return Err(NO_KERNEL);
        }
        let args: Vec<Held> = reading
            .args
            .iter()
            .map(|&arg| self.given((body, arg)))
            .collect();
        let of = self.type_of(node);
        let walk = self.walk.now();
        self.found_before(&args, &mut |builder, args, known| {
            if builder.are_late(args)? {
                // The place itself is not computed yet.
                let any = builder.any_outside(of)?.ok_or(NO_KERNEL)?;
                let mut held = builder.held_outside(&any, 0, of)?;
                for step in args.iter().filter_map(|arg| arg.step) {
                    held = builder.with_its_mark(&held, step)?;
                }
                return Ok(held);
            }
            let (track, place) = (walk.track(reading), time_of(known[0], 0));
            if reading.by == Reader::Texture {
                // Where there is none, only the walk finds out whether any texel needs it.
                let nothing = |_| unreachable!("no clip computes");
                let picture = walk
                    .picture_at(track, place, nothing)
                    .map_err(|_| NO_KERNEL)?;
                return Ok(What::Raster(builder.image(picture)?).into());
            }
            let (key, next) = track.keys_at(place);
            for key in [key].into_iter().chain(next) {
                let at = (TOP, track.keys[key].value);
                if !walk.has(at, &[true]) {
                    let active = vec![true].into();
                    return builder.not_there(Task { at, active }, of);
                }
            }
            let value = walk.track_at(track, &[place], [true].into());
            builder.held_outside(&value.data, 0, of)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// LINE-17, LINE-19, LINE-34: each texel is what lies over the others in it, and each channel its own, for as many
    /// layers with as many shares as there are, on several threads and at the ends of what one of them takes at once.
    #[test]
    fn each_channel_of_each_texel_is_blended_by_itself() {
        let mut state = 1u64;
        let mut any = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            half((state >> 40) as f32 / (1 << 24) as f32)
        };
        let shares: [&[f32]; 4] = [&[], &[1.0 / 3.0], &[0.7, 0.1], &[0.9]];
        for (width, height) in [(1, 1), (3, 5), (AT_A_TIME, 1), (683, 3), (521, 757)] {
            let size = [width, height].map(|side: usize| side as u32);
            let texels = width * height;
            for layers in 0..=shares.len() {
                let pictures = shares[..layers].iter().map(|shares| {
                    let channels =
                        [(); 4].map(|()| Data::Float((0..texels).map(|_| any()).collect()));
                    let texels = Data::record(&Vector::COLOR.names(), channels.into(), texels);
                    let picture = Raster::new(Extent::of(&size), Arc::new(texels));
                    (picture, shares.to_vec())
                });
                let pictures: Vec<(Raster, Vec<f32>)> = pictures.collect();
                let of = |picture: &Raster| -> Vec<Vec<f32>> {
                    let channels = numbers(picture.texels()).expect("a picture has colours");
                    channels.into_iter().map(<[f32]>::to_vec).collect()
                };
                let mut below = vec![vec![0.0; texels]; 4];
                for (picture, shares) in &pictures {
                    let share = |x: f32| shares.iter().fold(x, |x, share| x * share);
                    let channels = of(picture);
                    for (below, channel) in below.iter_mut().zip(&channels) {
                        for (k, below) in below.iter_mut().enumerate() {
                            *below = share(channel[k]) + *below * (1.0 - share(channels[3][k]));
                        }
                    }
                }
                let rounded = below.iter().map(|of| of.iter().map(|&x| half(x)).collect());
                let by_hand: Vec<Vec<f32>> = rounded.collect();
                for threads in [1, 3, 64] {
                    let given = of(&over_each_other(size, &pictures, threads));
                    // Without the texels in the message: they are many.
                    assert!(
                        given == by_hand,
                        "{size:?}, {layers} layers, {threads} threads"
                    );
                }
            }
        }
    }
}
