//! How the voices of a program become the samples of a device (`87-files`). A sound goes on by itself, at the pace of the
//! device; a tick says only when a voice begins, ends or goes elsewhere, and how loud it is.
//!
//! Everything sounds a fixed short time after its tick, so that a tick has mostly come before what it says is mixed.

use std::collections::VecDeque;
use std::sync::Arc;

use fugator::media::Does;

use crate::resample::Kernel;
use crate::sound::{BLOCK, Block, Sound};
use crate::stream::{Asked, Samples, Stream};

/// How many samples are mixed at once: a tick begins at the first of them.
const STEP: usize = 64;
/// How long a voice fades in or out, in seconds. That is less than a block of 256 samples at 48 000 of them in a second
/// (FILE-09, FILE-12, DEVICE-64).
pub(crate) const FADE: f64 = 0.005;
/// How far a voice may be from where its tick has it, in seconds, and still goes on (FILE-08).
pub(crate) const NEAR: f64 = 0.04;
/// How long before a tick has come it is not missed, in seconds, beside what the device takes at once.
const SPARE: f64 = 0.012;
/// How far ahead of what is heard the samples are unpacked, in seconds.
pub(crate) const AHEAD: f64 = 0.5;
/// For how long, in seconds, the ticks may come later than [`NEAR`] without catching up, and the sound goes on without
/// them (FILE-11). After that it goes back to where the program is.
const STAYS: f64 = 0.25;
/// How many times as long they may take at most to catch up: slower, the sound would be apart from the pictures for long.
const TURNS: f64 = 16.0;

/// A sound as a voice plays it.
#[derive(Clone, Debug)]
pub(crate) struct Source {
    pub(crate) sound: Arc<Sound>,
    pub(crate) kernel: Arc<Kernel>,
    /// How many of its samples there are until it ends or begins again. A film may be shorter than its sound.
    lasts: f64,
    loops: bool,
}

/// With which factors the left and the right of a file play on the left and on the right.
type Sides = [[f32; 2]; 2];

/// A voice in a tick.
#[derive(Clone, Debug)]
pub(crate) struct Sounding {
    pub(crate) voice: u64,
    /// None while its file is gone.
    pub(crate) source: Option<Source>,
    pub(crate) does: Does,
    /// Which time the program names for it, in seconds. Of a sound that begins again that is one of its first turn.
    pub(crate) time: f64,
    /// How far before that time the tick has it.
    pub(crate) behind: f64,
    pub(crate) factor: [f32; 2],
    pub(crate) sides: [Sides; 2],
}

impl Sounding {
    /// Has the samples unpacked that it plays next.
    pub(crate) fn wants(&self) {
        let Some(source) = &self.source else { return };
        let rate = f64::from(source.sound.shape.rate);
        source.wants(source.within((self.time - self.behind) * rate));
    }
}

/// What a tick gives, with its times in seconds.
#[derive(Clone, Debug)]
pub(crate) struct Tick {
    /// When it came, by the clock of the computer.
    pub(crate) came: f64,
    /// When it lies, since the begin of the run, and how long it lasts.
    pub(crate) at: f64,
    pub(crate) lasts: f64,
    pub(crate) voices: Vec<Sounding>,
}

/// Mixes what the ticks say.
pub(crate) struct Mixer {
    /// How many samples the device plays in a second.
    rate: f64,
    clock: Clock,
    /// Ticks whose time has not come.
    coming: VecDeque<Tick>,
    voices: Vec<Voice>,
    /// Voices that fade out.
    leaving: Vec<Voice>,
    /// What islands compute for it, one after the other: samples still come for the last one.
    streams: Vec<Stream>,
    /// The samples of a file around those that are mixed.
    around: Vec<[f32; 2]>,
}

/// Which time of the program is mixed now.
struct Clock {
    /// When the run began, by the clock of the computer. A tick comes late, never early, so the earliest one says it, as
    /// long as those behind it catch up.
    begun: Option<f64>,
    /// Since when they come late, and how late the first of them was.
    late: Option<[f64; 2]>,
    /// Up to which time of the program it is mixed, as soon as there is one.
    is_set: bool,
    shown: f64,
    /// How much the device takes at once, at most.
    most: f64,
    /// How far the time that is mixed lies behind, without what comes and goes.
    off: f64,
    /// By which part it goes faster, so that this gets less: a device has a clock of its own.
    faster: f64,
}

/// How loud a voice is, on the whole and on each side.
#[derive(Clone, Copy, Debug)]
struct Loud {
    factor: f32,
    sides: Sides,
}

/// A voice that sounds or waits.
struct Voice {
    voice: u64,
    source: Option<Source>,
    sounds: bool,
    /// Which sample of its file comes next.
    place: f64,
    fade: f32,
    /// How loud it was at last.
    loud: Option<Loud>,
    /// How loud the tick has it at its begin and at its end, and when that is by the time of the program.
    goes: [Loud; 2],
    at: f64,
    lasts: f64,
    /// Blocks that it read last.
    near: [Option<(u64, Arc<Block>)>; 2],
    /// In which block it was when it asked for what comes next.
    asked: Option<u64>,
}

impl Mixer {
    pub(crate) fn new(rate: u32) -> Mixer {
        Mixer {
            rate: f64::from(rate),
            clock: Clock {
                begun: None,
                late: None,
                is_set: false,
                shown: 0.0,
                most: 0.0,
                off: 0.0,
                faster: 0.0,
            },
            coming: VecDeque::new(),
            voices: Vec::new(),
            leaving: Vec::new(),
            streams: Vec::new(),
            around: Vec::new(),
        }
    }

    /// Takes a tick. They come in their order.
    pub(crate) fn takes(&mut self, tick: Tick) {
        self.clock.hears(tick.came, tick.at);
        self.coming.push_back(tick);
    }

    /// Takes the samples that an island has computed. They come in their order.
    pub(crate) fn takes_samples(&mut self, samples: Samples) {
        self.clock.hears(samples.came, samples.given);
        for stream in &mut self.streams {
            stream.ends(samples.at);
        }
        let goes_on = |stream: &&mut Stream| stream.goes_on_in(&samples);
        if let Some(stream) = self.streams.last_mut().filter(goes_on) {
            return stream.takes(samples, false);
        }
        let is_beside = self.streams.iter().any(Stream::is_heard);
        let mut stream = Stream::of(&samples, self.rate);
        stream.takes(samples, is_beside);
        self.streams.push(stream);
    }

    /// How many samples of islands wait.
    #[cfg(test)]
    pub(crate) fn waits(&self) -> usize {
        self.streams.iter().map(Stream::waits).sum()
    }

    /// Lets all that sounds end.
    pub(crate) fn ends(&mut self) {
        self.coming.clear();
        let sounds = self.voices.drain(..).filter(|voice| voice.sounds);
        self.leaving.extend(sounds);
        for stream in &mut self.streams {
            stream.ends(f64::NEG_INFINITY);
        }
    }

    /// The next samples, for the left and the right, asked for at this time by the clock of the computer.
    pub(crate) fn mixes(&mut self, now: f64, samples: &mut [[f32; 2]]) {
        samples.fill([0.0; 2]);
        let is_silent = self.leaving.is_empty()
            && self.voices.iter().all(|voice| !voice.sounds)
            && self.streams.iter().all(Stream::is_quiet);
        let lasts = samples.len() as f64 / self.rate;
        if !self.clock.goes_on(now, lasts, is_silent) {
            return;
        }
        for samples in samples.chunks_mut(STEP) {
            while let Some(tick) = self.coming.pop_front_if(|tick| tick.at <= self.clock.shown) {
                self.begins(tick);
            }
            let from = self.clock.shown;
            let to = from + samples.len() as f64 / self.rate * (1.0 + self.clock.faster);
            let pace = (1.0 + self.clock.faster) / self.rate;
            let fade = (1.0 / (FADE * self.rate)) as f32;
            for voice in self.voices.iter_mut().filter(|voice| voice.sounds) {
                voice.adds(samples, [from, to], pace, fade, &mut self.around);
            }
            self.leaving.retain_mut(|voice| {
                voice.adds(samples, [from, to], pace, -fade, &mut self.around);
                voice.fade > 0.0
            });
            for stream in &mut self.streams {
                // The next one begins once this one has played what came late, too.
                let was_played = stream.is_played();
                stream.adds(samples, Asked { from, pace }, &mut self.around);
                if !was_played {
                    break;
                }
            }
            self.clock.shown = to;
        }
        while self.streams.len() > 1 && self.streams[0].is_over() {
            self.streams.remove(0);
        }
    }

    /// The time of a tick has come.
    fn begins(&mut self, tick: Tick) {
        // How late it is, as its time was over or what is mixed at once had begun.
        let late = self.clock.shown - tick.at;
        let mut before = std::mem::take(&mut self.voices);
        for of in tick.voices {
            let run = before.iter().position(|voice| voice.voice == of.voice);
            let run = run.map(|run| before.swap_remove(run));
            let sounds = run.filter(|run| run.sounds);
            let mut voice = Voice {
                voice: of.voice,
                source: of.source,
                sounds: false,
                place: 0.0,
                fade: 0.0,
                loud: None,
                goes: [0, 1].map(|end| Loud {
                    factor: of.factor[end],
                    sides: of.sides[end],
                }),
                at: tick.at,
                lasts: tick.lasts,
                near: [None, None],
                asked: None,
            };
            if let Some(source) = &voice.source
                && of.does != Does::Waits
            {
                let rate = f64::from(source.sound.shape.rate);
                let there = |seconds: f64| source.within(seconds * rate);
                let is_same = |run: &&Voice| {
                    let run = run.source.as_ref();
                    run.is_some_and(|of| Arc::ptr_eq(&of.sound, &source.sound))
                };
                let same = sounds.as_ref().filter(is_same);
                let goes_on = same.filter(|run| {
                    // Within a sample, as places are rounded.
                    let far = source.between(run.place, there(of.time + late));
                    far <= NEAR * rate + 1.0
                });
                voice.sounds = true;
                if let Some(run) = goes_on {
                    (voice.place, voice.fade) = (run.place, run.fade);
                    voice.loud = run.loud;
                    (voice.near, voice.asked) = (run.near.clone(), run.asked);
                    self.voices.push(voice);
                    continue;
                }
                // One that begins does so where the tick has it, as near as that may be to the time of the program, also
                // if the tick comes a little late: a stroke is not to lack its begin.
                let behind = (of.behind + late).clamp(-NEAR, NEAR);
                let behind = if same.is_some() { 0.0 } else { behind };
                voice.place = there(of.time + late - behind);
                if rate == self.rate {
                    voice.place = voice.place.round();
                }
                // At the begin of a sound there is nothing to fade in.
                voice.fade = if voice.place < 1.0 { 1.0 } else { 0.0 };
            }
            self.leaving.extend(sounds);
            self.voices.push(voice);
        }
        self.leaving
            .extend(before.into_iter().filter(|voice| voice.sounds));
    }
}

impl Clock {
    /// Learns from a tick when the run began: when it came, and when it lies.
    fn hears(&mut self, came: f64, at: f64) {
        let begun = came - at;
        let late = begun - *self.begun.get_or_insert(begun);
        if late <= NEAR {
            self.late = None;
            self.begun = self.begun.map(|before| before.min(begun));
            return;
        }
        let [since, was] = *self.late.get_or_insert([came, late]);
        if came - since > STAYS {
            if late > was - (was / TURNS).min(NEAR) {
                self.begun = Some(begun);
            }
            self.late = None;
        }
    }

    /// Goes on by so many seconds; false as long as there was no tick.
    fn goes_on(&mut self, now: f64, lasts: f64, is_silent: bool) -> bool {
        let Some(begun) = self.begun else {
            return false;
        };
        self.most = self.most.max(lasts);
        let there = now - begun - self.most - SPARE;
        if !std::mem::replace(&mut self.is_set, true) {
            self.shown = there;
        }
        let off = there - self.shown;
        // A device mostly asks at uneven times, and at its begin several times at once.
        self.off += (off - self.off) * (1.0 - (-lasts).exp());
        let far = NEAR.max(1.5 * self.most);
        if off.abs() > 2.0 * far || self.off.abs() > far || is_silent && self.off.abs() > 0.001 {
            // Behind so much, or where no one hears it, it goes there at once.
            self.shown += if off.abs() > 2.0 * far { off } else { self.off };
            (self.off, self.faster) = (0.0, 0.0);
        }
        let is_far = self.off.abs() > if self.faster == 0.0 { 0.003 } else { 0.0005 };
        self.faster = match is_far {
            true => (self.off / 4.0).clamp(-0.001, 0.001),
            false => 0.0,
        };
        true
    }
}

impl Source {
    /// `lasts`: how many of its samples there are until it ends or begins again.
    pub(crate) fn of(sound: Arc<Sound>, kernel: Arc<Kernel>, lasts: f64, loops: bool) -> Source {
        // One that begins again does so with a whole sample.
        let lasts = if loops { lasts.round().max(1.0) } else { lasts };
        Source {
            sound,
            kernel,
            lasts,
            loops,
        }
    }

    /// Has the samples unpacked that sound from this place on.
    fn wants(&self, place: f64) {
        for block in self.ahead(place) {
            self.sound.wants(block);
        }
    }

    /// The place of a sound that begins again at its end.
    pub(crate) fn within(&self, place: f64) -> f64 {
        match self.loops {
            true => place.rem_euclid(self.lasts),
            false => place,
        }
    }

    /// The blocks that sound from this place on, the nearest first.
    fn ahead(&self, mut place: f64) -> Vec<u64> {
        let mut left = AHEAD * f64::from(self.sound.shape.rate);
        let mut blocks = Vec::new();
        while left > 0.0 && place < self.lasts {
            let block = place.max(0.0) as u64 / BLOCK as u64;
            blocks.push(block);
            let end = ((block + 1) * BLOCK as u64) as f64;
            left -= end.min(self.lasts) - place;
            place = end;
            if self.loops && place >= self.lasts {
                place = 0.0;
            }
        }
        blocks
    }

    /// How many samples lie between two places.
    fn between(&self, one: f64, other: f64) -> f64 {
        let far = (one - other).abs();
        match self.loops {
            true => far.min((self.lasts - far).abs()),
            false => far,
        }
    }
}

impl Loud {
    /// This part of the way to another one, in a straight line (FILE-23, STEREO-54).
    fn toward(self, other: Loud, on: f32) -> Loud {
        let between = |from: f32, to: f32| from + (to - from) * on;
        let side = |k: usize, side: usize| between(self.sides[k][side], other.sides[k][side]);
        Loud {
            factor: between(self.factor, other.factor),
            sides: [0, 1].map(|k| [0, 1].map(|of| side(k, of))),
        }
    }
}

impl Voice {
    /// Adds what it plays between two times of the program. Its samples follow each other by so many seconds, and it
    /// fades by so much with each.
    fn adds(
        &mut self,
        samples: &mut [[f32; 2]],
        [from, to]: [f64; 2],
        pace: f64,
        fade: f32,
        around: &mut Vec<[f32; 2]>,
    ) {
        let Some(source) = &self.source else { return };
        let by = pace * f64::from(source.sound.shape.rate);
        // A device of the same rate gets the samples as they are.
        let by = if (by - 1.0).abs() < 1e-9 { 1.0 } else { by };
        let half = source.kernel.half;
        let count = (by * samples.len() as f64) as usize + 2 * half + 2;
        let first = self.place.floor() as i64 + 1 - half as i64;
        around.clear();
        // A tick that comes late has not asked for what comes next.
        let block = Some(self.place.max(0.0) as u64 / BLOCK as u64);
        if self.asked != block {
            source.wants(self.place);
            self.asked = block;
        }
        let near = &mut self.near;
        if !source.reads(first, count, around, |block| source.block(block, near)) {
            // It comes back as soon as that is unpacked.
            self.asked = None;
            self.fade = 0.0;
            self.place = source.within(self.place + samples.len() as f64 * by);
            return;
        }
        let loud = |time: f64| {
            let on = ((time - self.at) / self.lasts).clamp(0.0, 1.0) as f32;
            self.goes[0].toward(self.goes[1], on)
        };
        // Also where a tick comes late, it goes on from where it was.
        let begins = self.loud.unwrap_or_else(|| loud(from));
        let ends = loud(to);
        self.loud = Some(ends);
        let step = 1.0 / samples.len() as f32;
        for (k, sample) in samples.iter_mut().enumerate() {
            let place = self.place + k as f64 * by;
            let at = (place.floor() as i64 - first) as usize + 1 - half;
            let played = match source.kernel.keeps && place.fract() == 0.0 {
                true => around[at + half - 1],
                false => source.kernel.at(&around[at..], place.fract()),
            };
            let loud = begins.toward(ends, k as f32 * step);
            let factor = loud.factor * self.fade;
            for (side, sample) in sample.iter_mut().enumerate() {
                let [left, right] = loud.sides.map(|of| of[side]);
                *sample += (played[0] * left + played[1] * right) * factor;
            }
            self.fade = (self.fade + fade).clamp(0.0, 1.0);
        }
        self.place = source.within(self.place + samples.len() as f64 * by);
    }
}

impl Source {
    /// Samples of the file that follow each other, silence where there are none; false where they are not unpacked.
    pub(crate) fn reads(
        &self,
        first: i64,
        count: usize,
        into: &mut Vec<[f32; 2]>,
        mut unpacked: impl FnMut(u64) -> Option<Arc<Block>>,
    ) -> bool {
        // Before its begin a sound that begins again has its end.
        let turns = self.loops.then_some(self.lasts as i64);
        let whole = self.lasts.ceil().min(self.sound.shape.count as f64) as i64;
        let mut place = first;
        let end = first + count as i64;
        let mut is_there = true;
        while place < end {
            let at = turns.map_or(place, |turns| place.rem_euclid(turns));
            let left = end - place;
            let silent = match at {
                ..0 => left.min(-at),
                _ if at >= whole => turns.map_or(left, |turns| left.min(turns - at)),
                _ => 0,
            };
            if silent > 0 {
                into.extend(std::iter::repeat_n([0.0; 2], silent as usize));
                place += silent;
                continue;
            }
            let (block, within) = (at as u64 / BLOCK as u64, at as usize % BLOCK);
            let many = left.min(whole - at).min((BLOCK - within) as i64) as usize;
            match unpacked(block) {
                Some(of) => into.extend_from_slice(&of[within..within + many]),
                None => {
                    is_there = false;
                    into.extend(std::iter::repeat_n([0.0; 2], many));
                }
            }
            place += many as i64;
        }
        is_there
    }

    fn block(&self, block: u64, near: &mut [Option<(u64, Arc<Block>)>; 2]) -> Option<Arc<Block>> {
        let is_it = |of: &Option<(u64, Arc<Block>)>| of.as_ref().is_some_and(|of| of.0 == block);
        if !near.iter().any(is_it) {
            let new = self.sound.block(block)?;
            near.swap(0, 1);
            near[0] = Some((block, new));
        }
        near.iter()
            .flatten()
            .find(|of| of.0 == block)
            .map(|of| Arc::clone(&of.1))
    }

    /// The block with this number, which may lie before the first one or behind the last; none where nothing is there.
    pub(crate) fn turned(&self, block: i64) -> Option<u64> {
        let count = (self.lasts.ceil() as u64).div_ceil(BLOCK as u64).max(1) as i64;
        let block = if self.loops {
            block.rem_euclid(count)
        } else {
            block
        };
        u64::try_from(block).ok().filter(|_| block < count)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::f32::consts::TAU;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;
    use crate::container::Cut;

    pub(crate) const RATE: u32 = 48_000;
    /// A tick of `main`.
    const TICK: f64 = 1.0 / 60.0;

    /// A file with these samples, one for each channel after the other.
    pub(crate) fn file(channels: u16, rate: u32, samples: &[f32]) -> PathBuf {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let of_all = 4 * u32::from(channels);
        let mut file = b"RIFF\xff\xff\xff\x7fWAVEfmt \x10\0\0\0\x03\0".to_vec();
        file.extend(channels.to_le_bytes());
        file.extend(rate.to_le_bytes());
        file.extend((of_all * rate).to_le_bytes());
        file.extend((of_all as u16).to_le_bytes());
        file.extend(b"\x20\0data");
        file.extend((4 * samples.len() as u32).to_le_bytes());
        file.extend(samples.iter().flat_map(|sample| sample.to_le_bytes()));
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("fugator-mixer-{}-{count}.wav", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::write(&path, file).unwrap();
        path
    }

    pub(crate) fn sound(channels: u16, rate: u32, samples: &[f32]) -> Arc<Sound> {
        let path = file(channels, rate, samples);
        let sound = Sound::of(&(Arc::new(path.clone()) as _), Cut::default());
        let _ = fs::remove_file(&path);
        sound.unwrap()
    }

    /// A sound with these samples for the left, and their negatives for the right.
    fn source(rate: u32, loops: bool, samples: &[f32]) -> Source {
        let both: Vec<f32> = samples.iter().flat_map(|&of| [of, -of]).collect();
        let kernel = Arc::new(Kernel::of(rate, RATE));
        Source::of(sound(2, rate, &both), kernel, samples.len() as f64, loops)
    }

    pub(crate) fn sine(count: usize, hertz: f32, rate: u32) -> Vec<f32> {
        let sample = |k: usize| (TAU * ((k as f32 * hertz / rate as f32) % 1.0)).sin() * 0.5;
        (0..count).map(sample).collect()
    }

    /// Plays ticks at a device that takes so many samples at once, and whose clock runs faster by a part.
    pub(crate) struct Run {
        pub(crate) mixer: Mixer,
        pub(crate) played: Vec<[f32; 2]>,
        pub(crate) block: usize,
        pub(crate) faster: f64,
    }

    impl Run {
        pub(crate) fn new() -> Run {
            Run {
                mixer: Mixer::new(RATE),
                played: Vec::new(),
                block: 480,
                faster: 0.0,
            }
        }

        /// How late it is by the clock of the computer.
        fn now(&self) -> f64 {
            self.played.len() as f64 / f64::from(RATE) * (1.0 - self.faster)
        }

        /// The tick `k`, which comes so many seconds after its time.
        fn tick(&mut self, k: u32, late: f64, voices: Vec<Sounding>) {
            let at = f64::from(k) * TICK;
            self.until(at + late);
            for voice in &voices {
                voice.wants();
                let source = voice.source.as_ref().unwrap();
                let is_there = |block: &u64| source.sound.block(*block).is_some();
                let place = (voice.time - voice.behind) * f64::from(source.sound.shape.rate);
                while !source.ahead(source.within(place)).iter().all(is_there) {
                    std::thread::yield_now();
                }
            }
            self.mixer.takes(Tick {
                came: at + late,
                at,
                lasts: TICK,
                voices,
            });
        }

        pub(crate) fn until(&mut self, time: f64) {
            while self.now() < time {
                let mut samples = vec![[0.0; 2]; self.block];
                self.mixer.mixes(self.now(), &mut samples);
                self.played.extend(samples);
                // Here the time passes much faster than what the mixer asks for is unpacked.
                for voice in self.mixer.voices.iter().filter(|voice| voice.sounds) {
                    let source = voice.source.as_ref().unwrap();
                    let is_there = |block: &u64| source.sound.block(*block).is_some();
                    let begun = std::time::Instant::now();
                    while !source.ahead(voice.place).iter().take(2).all(is_there) {
                        assert!(begun.elapsed().as_secs() < 60, "no one asked for it");
                        std::thread::yield_now();
                    }
                }
            }
        }

        pub(crate) fn left(&self) -> Vec<f32> {
            self.played.iter().map(|sample| sample[0]).collect()
        }
    }

    fn voice(source: &Source, does: Does, time: f64, behind: f64) -> Sounding {
        Sounding {
            voice: 1,
            source: Some(source.clone()),
            does,
            time,
            behind,
            factor: [1.0; 2],
            sides: [[[1.0, 0.0], [0.0, 1.0]]; 2],
        }
    }

    /// The voice of a sound that begins in the tick 1, where the program names already the time of a tick.
    fn plays(source: &Source, k: u32) -> Vec<Sounding> {
        let (does, behind) = match k {
            0 => (Does::Waits, 0.0),
            _ => (Does::Plays, TICK),
        };
        vec![voice(source, does, f64::from(k) * TICK, behind)]
    }

    /// The greatest step from one sample to the next.
    pub(crate) fn step(of: &[f32]) -> f32 {
        let steps = of.windows(2).map(|two| (two[1] - two[0]).abs());
        steps.fold(0.0, f32::max)
    }

    #[test]
    fn a_sound_of_the_same_rate_comes_out_as_it_is() {
        let samples: Vec<f32> = (1..=30_000).map(|k| k as f32 / 30_000.0).collect();
        let source = source(RATE, false, &samples);
        let mut run = Run::new();
        for k in 0..60 {
            // Ticks come a little late, some of them much, and some not at all.
            let late = [0.0, 0.004, 0.03, 0.001][k as usize % 4];
            if !(20..30).contains(&k) {
                run.tick(k, late, plays(&source, k));
            }
        }
        let first = run.played.iter().position(|of| of[0] != 0.0).unwrap();
        // It begins with the tick 1, later by what the device takes at once and a little more.
        let begins = first as f64 / f64::from(RATE) - TICK;
        assert!((0.01..0.035).contains(&begins), "{begins}");
        let left = run.left();
        let other = (0..samples.len()).find(|&k| left[first + k] != samples[k]);
        assert_eq!(other, None);
        assert!(run.played.iter().all(|of| of[1] == -of[0]));
        assert!(left[first + 30_000..].iter().all(|of| *of == 0.0));
    }

    #[test]
    fn a_sound_that_goes_elsewhere_or_ends_does_not_crack() {
        let source = source(RATE, false, &sine(200_000, 200.0, RATE));
        let smooth = step(&sine(1_000, 200.0, RATE)) * 1.5;
        let mut run = Run::new();
        for k in 0..30 {
            run.tick(k, 0.0, plays(&source, k));
        }
        run.tick(30, 0.0, vec![voice(&source, Does::Jumps, 2.0034, 0.0)]);
        for k in 31..45 {
            let time = 2.0034 + f64::from(k - 30) * TICK;
            run.tick(k, 0.0, vec![voice(&source, Does::Plays, time, 0.0)]);
        }
        run.tick(45, 0.0, Vec::new());
        run.until(1.0);
        let left = run.left();
        assert!(step(&left) < smooth, "{} {smooth}", step(&left));
        let last = left.iter().rposition(|of| *of != 0.0).unwrap();
        let end = last as f64 / f64::from(RATE) - 45.0 * TICK;
        // It has ended a block after its last tick.
        assert!((0.01..0.035).contains(&end), "{end}");
    }

    #[test]
    fn a_sound_begins_again_without_a_seam() {
        let source = source(44_100, true, &sine(4_410, 100.0, 44_100));
        let mut run = Run::new();
        for k in 0..120 {
            let mut voices = plays(&source, k);
            voices[0].time %= 0.1;
            run.tick(k, 0.002, voices);
        }
        let left = run.left();
        let first = left.iter().position(|of| *of != 0.0).unwrap();
        let expected = sine(80_000, 100.0, RATE);
        let far = left[first..].iter().zip(&expected[1..]);
        let far = far.map(|(is, was)| (is - was).abs()).fold(0.0, f32::max);
        assert!(far < 0.01, "{far}");
    }

    /// What lies above half the rate of the device would come back as another tone, also where each of its samples lies at
    /// one of the file.
    #[test]
    fn a_tone_too_high_for_the_device_is_not_heard() {
        let source = source(96_000, false, &sine(16, 30_000.0, 96_000).repeat(6_000));
        let mut run = Run::new();
        for k in 0..45 {
            run.tick(k, 0.002, plays(&source, k));
        }
        // Its begin is a stroke, which has every tone in it.
        let left = &run.left()[9_600..];
        let loud = left.iter().fold(0.0_f32, |loud, of| loud.max(of.abs()));
        assert!(loud < 0.001, "{loud}");
    }

    #[test]
    fn a_device_with_another_clock_stays_with_the_pictures() {
        for faster in [5e-4, -5e-4] {
            let source = source(RATE, true, &sine(48_000, 100.0, RATE));
            let mut run = Run::new();
            run.faster = faster;
            let mut k = 0;
            while k < 60 * 80 {
                let mut voices = plays(&source, k);
                voices[0].time %= 1.0;
                run.tick(k, f64::from(k * 7 % 5) * 0.001, voices);
                k += 1;
            }
            // Alone it would be 40 milliseconds away by now.
            let off = run.now() - run.mixer.clock.shown;
            assert!((0.018..0.026).contains(&off), "{off}");
            let left = run.left();
            let smooth = step(&sine(1_000, 100.0, RATE)) * 1.05;
            assert!(step(&left) < smooth, "{} {smooth}", step(&left));
        }
    }

    /// How many samples in a row are silent at most, from the first one on that is not.
    pub(crate) fn silence(of: &[f32]) -> usize {
        let sounds = of.iter().skip_while(|of| **of == 0.0);
        let (mut most, mut now) = (0, 0);
        for sample in sounds {
            now = if *sample == 0.0 { now + 1 } else { 0 };
            most = most.max(now);
        }
        most
    }

    #[test]
    fn a_sound_goes_on_where_a_tick_takes_long() {
        let source = source(RATE, false, &vec![0.5; 300_000]);
        let mut run = Run::new();
        for k in 0..150 {
            // The tick 30 takes 1.2 seconds, and those behind it catch up.
            let late = (1.2 - 0.012 * (f64::from(k) - 30.0)).max(0.0);
            run.tick(k, if k < 30 { 0.0 } else { late }, plays(&source, k));
        }
        assert_eq!(silence(&run.left()), 0);
    }

    #[test]
    fn a_sound_goes_on_where_ticks_catch_up_slowly() {
        let samples: Vec<f32> = (1..=300_000).map(|k| k as f32 / 300_000.0).collect();
        let source = source(RATE, false, &samples);
        let mut run = Run::new();
        for k in 0..300 {
            // The tick 30 takes 0.3 seconds, and those behind it regain a tenth of a second in each.
            let late = (0.3 - 0.1 * TICK * (f64::from(k) - 30.0)).max(0.0);
            run.tick(k, if k < 30 { 0.0 } else { late }, plays(&source, k));
        }
        let left = run.left();
        let first = left.iter().position(|of| *of != 0.0).unwrap();
        // Nothing is heard twice, nothing is left out, and nothing fades.
        let other = (first..left.len()).find(|&k| left[k] != samples[k - first]);
        assert_eq!(other, None);
    }

    #[test]
    fn a_sound_stays_with_a_program_that_is_too_slow() {
        let source = source(RATE, false, &vec![0.5; 300_000]);
        let mut run = Run::new();
        for k in 0..100 {
            // Each tick takes four times as long as it has.
            run.tick(k, f64::from(k) * 3.0 * TICK, plays(&source, k));
            if let Some(voice) = run.mixer.voices.first().filter(|_| k > 0) {
                let far = voice.place / f64::from(RATE) - f64::from(k) * TICK;
                assert!((-0.05..0.4).contains(&far), "{k} {far}");
            }
        }
        // It goes back again and again, but is never silent for longer than it fades.
        let silence = silence(&run.left());
        assert!(silence < 10, "{silence}");
    }

    #[test]
    fn a_sound_that_begins_late_is_no_further_away_than_it_may_be() {
        for late in [0.0, 0.03, 0.05, 0.06] {
            let samples: Vec<f32> = (1..=30_000).map(|k| k as f32 / 30_000.0).collect();
            let source = source(RATE, false, &samples);
            let mut run = Run::new();
            for k in 0..30 {
                run.tick(k, if k == 1 { late } else { 0.0 }, plays(&source, k));
            }
            let place = run.mixer.voices[0].place / f64::from(RATE);
            let far = run.mixer.clock.shown - place;
            assert!(far <= NEAR + 0.001, "{late} {far}");
            // Nothing of its begin is lost as long as that is so.
            let first = run.left().into_iter().find(|of| *of != 0.0);
            assert!(late > 0.04 || first == Some(samples[0]), "{late} {first:?}");
        }
    }

    #[test]
    fn a_film_that_begins_again_has_no_gap_in_its_sound() {
        let whole = source(RATE, true, &vec![0.5; 9_000]);
        // As long as pictures last, which is no whole number of samples.
        let source = Source::of(whole.sound, whole.kernel, 8_008.4, true);
        let mut run = Run::new();
        for k in 0..120 {
            let mut voices = plays(&source, k);
            voices[0].time %= 8_008.4 / f64::from(RATE);
            run.tick(k, 0.0, voices);
        }
        let left = run.left();
        let first = left.iter().position(|of| *of != 0.0).unwrap();
        assert!(left[first..].iter().all(|of| *of == 0.5));
    }

    /// STEREO-54, STEREO-62.
    #[test]
    fn where_it_is_changes_in_a_line() {
        let source = source(RATE, false, &vec![1.0; 48_000]);
        // From the tick 10 on it goes from one place to another, for so many ticks.
        let played = |ticks: u32, late: f64| {
            let mut run = Run::new();
            for k in 0..40 {
                let sides = |k: u32| {
                    let on = (k.max(9) - 9).min(ticks) as f32 / ticks as f32;
                    [[1.0 - 0.75 * on, 0.5 * on], [0.0, 1.0]]
                };
                let mut voices = plays(&source, k);
                voices[0].sides = [sides(k.max(1) - 1), sides(k)];
                run.tick(k, if k % 2 == 1 { late } else { 0.0 }, voices);
            }
            let first = run.left().iter().position(|of| *of > 0.0).unwrap();
            run.played.split_off(first)
        };
        let slow = played(20, 0.0);
        for (k, sample) in slow[..24_000].iter().enumerate() {
            // The first tick waits, and the right of the file is the negative of its left.
            let on = ((k as f32 - 9.0 * 800.0) / (20.0 * 800.0)).clamp(0.0, 1.0);
            for (sample, expected) in sample.iter().zip([1.0 - 0.75 * on, 0.5 * on - 1.0]) {
                assert!(
                    (sample - expected).abs() < 0.003,
                    "{k}: {sample} {expected}"
                );
            }
        }
        for (ticks, late, most) in [(1, 0.0, 0.003), (4, 0.75 * TICK, 0.01)] {
            for side in [0, 1] {
                let samples = played(ticks, late);
                let samples: Vec<f32> = samples.iter().map(|of| of[side]).collect();
                assert!(step(&samples) < most, "{ticks}: {}", step(&samples));
                assert_eq!(samples[24_000], [0.25, -0.5][side]);
            }
        }
    }

    #[test]
    fn how_loud_it_is_changes_in_a_line() {
        let source = source(RATE, false, &vec![1.0; 48_000]);
        let mut run = Run::new();
        for k in 0..32 {
            let mut voices = plays(&source, k);
            voices[0].factor = [k as f32 - 1.0, k as f32].map(|of| (of / 30.0).clamp(0.0, 1.0));
            run.tick(k, 0.0, voices);
        }
        let left = run.left();
        let first = left.iter().position(|of| *of > 0.0).unwrap();
        let line = 1.0 / (30.0 * 800.0);
        for k in 0..20_000 {
            let expected = k as f32 * line;
            assert!((left[first + k] - expected).abs() < 0.003, "{k}");
        }
    }
}
