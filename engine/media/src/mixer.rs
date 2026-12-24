//! How the voices of a program become the samples of a device (`87-files`). A sound goes on by itself, at the pace of the
//! device; a tick says only when a voice begins, ends or goes elsewhere, and how loud it is.
//!
//! Everything sounds a fixed short time after its tick, so that a tick has mostly come before what it says is mixed.

use std::collections::VecDeque;
use std::sync::Arc;

use fugator::media::Does;

use crate::resample::Kernel;
use crate::sound::{BLOCK, Block, Sound};

/// How many samples are mixed at once: a tick begins at the first of them.
const STEP: usize = 64;
/// How long a voice fades in or out, in seconds. That is less than a block of 256 samples at 48 000 of them in a second
/// (FILE-09, FILE-12, DEVICE-64).
const FADE: f64 = 0.005;
/// How far a voice may be from where its tick has it, in seconds, and still goes on (FILE-08).
const NEAR: f64 = 0.04;
/// How long before a tick has come it is not missed, in seconds, beside what the device takes at once.
const SPARE: f64 = 0.012;
/// How far ahead of what is heard the samples are unpacked, in seconds.
const AHEAD: f64 = 0.5;

/// A sound as a voice plays it.
#[derive(Clone, Debug)]
pub(crate) struct Source {
    pub(crate) sound: Arc<Sound>,
    pub(crate) kernel: Arc<Kernel>,
    /// How many of its samples there are until it ends or begins again. A film may be shorter than its sound.
    pub(crate) lasts: f64,
    pub(crate) loops: bool,
}

/// A voice in a tick.
#[derive(Clone, Debug)]
pub(crate) struct Sounding {
    pub(crate) voice: u64,
    /// None while its file is gone.
    pub(crate) source: Option<Source>,
    pub(crate) does: Does,
    /// Where the tick has it, in seconds.
    pub(crate) place: f64,
    pub(crate) factor: [f32; 2],
}

impl Sounding {
    /// Has the samples unpacked that it plays next.
    pub(crate) fn wants(&self) {
        let Some(source) = &self.source else { return };
        for block in source.ahead(self.place) {
            source.sound.wants(block);
        }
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
    /// The samples of a file around those that are mixed.
    around: Vec<[f32; 2]>,
}

/// Which time of the program is mixed now.
struct Clock {
    /// When the run began, by the clock of the computer. A tick comes late, never early, so the earliest one says it.
    begun: Option<f64>,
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

/// A voice that sounds or waits.
struct Voice {
    voice: u64,
    source: Option<Source>,
    sounds: bool,
    /// Which sample of its file comes next.
    place: f64,
    fade: f32,
    /// How loud it was at last.
    loud: Option<f32>,
    factor: [f32; 2],
    /// Between which times of the program the factor changes.
    at: f64,
    lasts: f64,
    /// Blocks that it read last.
    near: [Option<(u64, Arc<Block>)>; 2],
}

impl Mixer {
    pub(crate) fn new(rate: u32) -> Mixer {
        Mixer {
            rate: f64::from(rate),
            clock: Clock {
                begun: None,
                is_set: false,
                shown: 0.0,
                most: 0.0,
                off: 0.0,
                faster: 0.0,
            },
            coming: VecDeque::new(),
            voices: Vec::new(),
            leaving: Vec::new(),
            around: Vec::new(),
        }
    }

    /// Takes a tick. They come in their order.
    pub(crate) fn takes(&mut self, tick: Tick) {
        let begun = tick.came - tick.at;
        let before = self.clock.begun.unwrap_or(f64::INFINITY);
        self.clock.begun = Some(before.min(begun));
        self.coming.push_back(tick);
    }

    /// Lets all that sounds end.
    pub(crate) fn ends(&mut self) {
        self.coming.clear();
        let sounds = self.voices.drain(..).filter(|voice| voice.sounds);
        self.leaving.extend(sounds);
    }

    /// The next samples, for the left and the right, asked for at this time by the clock of the computer.
    pub(crate) fn mixes(&mut self, now: f64, samples: &mut [[f32; 2]]) {
        samples.fill([0.0; 2]);
        let is_silent = self.leaving.is_empty() && self.voices.iter().all(|voice| !voice.sounds);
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
            self.clock.shown = to;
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
                factor: of.factor,
                at: tick.at,
                lasts: tick.lasts,
                near: [None, None],
            };
            if let Some(source) = &voice.source
                && of.does != Does::Waits
            {
                let rate = f64::from(source.sound.shape.rate);
                let there = |seconds: f64| source.within(seconds * rate);
                let goes_on = sounds.as_ref().filter(|run| {
                    let is_same = run.source.as_ref();
                    let is_same = is_same.is_some_and(|of| Arc::ptr_eq(&of.sound, &source.sound));
                    let far = source.between(run.place, there(of.place + late));
                    is_same && of.does == Does::Plays && far <= NEAR * rate
                });
                voice.sounds = true;
                if let Some(run) = goes_on {
                    (voice.place, voice.fade) = (run.place, run.fade);
                    voice.loud = run.loud;
                    voice.near = run.near.clone();
                    self.voices.push(voice);
                    continue;
                }
                // It begins where the tick has it, also if that comes a little late: a stroke is not to lack its begin.
                voice.place = there(of.place + if late <= NEAR { 0.0 } else { late });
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
    /// The place of a sound that begins again at its end.
    fn within(&self, place: f64) -> f64 {
        match self.loops {
            true => place.rem_euclid(self.lasts),
            false => place,
        }
    }

    /// The blocks that sound from this place on, in seconds, the nearest first.
    fn ahead(&self, place: f64) -> Vec<u64> {
        let rate = f64::from(self.sound.shape.rate);
        let mut place = self.within(place * rate);
        let mut left = AHEAD * rate;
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
        if !source.reads(first, count, &mut self.near, around) {
            // It comes back as soon as that is unpacked.
            self.fade = 0.0;
            self.place = source.within(self.place + samples.len() as f64 * by);
            return;
        }
        let factor = |time: f64| {
            let on = ((time - self.at) / self.lasts).clamp(0.0, 1.0) as f32;
            self.factor[0] + (self.factor[1] - self.factor[0]) * on
        };
        // Also where a tick comes late, it goes on from where it was.
        let begins = self.loud.unwrap_or_else(|| factor(from));
        let ends = factor(to);
        self.loud = Some(ends);
        let change = (ends - begins) / samples.len() as f32;
        for (k, sample) in samples.iter_mut().enumerate() {
            let place = self.place + k as f64 * by;
            let at = (place.floor() as i64 - first) as usize + 1 - half;
            let played = match place.fract() {
                0.0 => around[at + half - 1],
                on => source.kernel.at(&around[at..], on),
            };
            let factor = (begins + change * k as f32) * self.fade;
            sample[0] += played[0] * factor;
            sample[1] += played[1] * factor;
            self.fade = (self.fade + fade).clamp(0.0, 1.0);
        }
        self.place = source.within(self.place + samples.len() as f64 * by);
    }
}

impl Source {
    /// Samples of the file that follow each other, silence where there are none; false where they are not unpacked.
    fn reads(
        &self,
        first: i64,
        count: usize,
        near: &mut [Option<(u64, Arc<Block>)>; 2],
        into: &mut Vec<[f32; 2]>,
    ) -> bool {
        // Before its begin a sound that begins again has its end. The seam of a film lies between two samples.
        let whole = self.lasts.ceil().min(self.sound.shape.count as f64) as i64;
        let turns = (self.loops && self.lasts == whole as f64).then_some(whole);
        let mut place = first;
        let end = first + count as i64;
        let mut is_there = true;
        while place < end {
            let at = turns.map_or(place, |turns| place.rem_euclid(turns));
            let left = end - place;
            let silent = match at {
                ..0 => left.min(-at),
                _ if at >= whole => left,
                _ => 0,
            };
            if silent > 0 {
                into.extend(std::iter::repeat_n([0.0; 2], silent as usize));
                place += silent;
                continue;
            }
            let (block, within) = (at as u64 / BLOCK as u64, at as usize % BLOCK);
            let many = left.min(whole - at).min((BLOCK - within) as i64) as usize;
            match self.block(block, near) {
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

    fn block<'n>(
        &self,
        block: u64,
        near: &'n mut [Option<(u64, Arc<Block>)>; 2],
    ) -> Option<&'n Block> {
        let is_it = |of: &Option<(u64, Arc<Block>)>| of.as_ref().is_some_and(|of| of.0 == block);
        if !near.iter().any(is_it) {
            let new = self.sound.block(block)?;
            near.swap(0, 1);
            near[0] = Some((block, new));
        }
        near.iter()
            .flatten()
            .find(|of| of.0 == block)
            .map(|of| &*of.1)
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;
    use std::fs;
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;
    use crate::container::Cut;

    const RATE: u32 = 48_000;
    /// A tick of `main`.
    const TICK: f64 = 1.0 / 60.0;

    /// A sound with these samples for the left, and their negatives for the right.
    fn source(rate: u32, loops: bool, samples: &[f32]) -> Source {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let mut file = b"RIFF\xff\xff\xff\x7fWAVEfmt \x10\0\0\0\x03\0\x02\0".to_vec();
        file.extend(rate.to_le_bytes());
        file.extend((8 * rate).to_le_bytes());
        file.extend(b"\x08\0\x20\0data");
        file.extend((8 * samples.len() as u32).to_le_bytes());
        for sample in samples {
            file.extend(sample.to_le_bytes());
            file.extend((-sample).to_le_bytes());
        }
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("fugator-mixer-{}-{count}.wav", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::write(&path, file).unwrap();
        let sound = Sound::of(&path, Cut::default());
        let _ = fs::remove_file(&path);
        Source {
            sound: sound.unwrap(),
            kernel: Arc::new(Kernel::of(rate, RATE)),
            lasts: samples.len() as f64,
            loops,
        }
    }

    fn sine(count: usize, hertz: f32, rate: u32) -> Vec<f32> {
        let sample = |k: usize| (TAU * ((k as f32 * hertz / rate as f32) % 1.0)).sin() * 0.5;
        (0..count).map(sample).collect()
    }

    /// Plays ticks at a device that takes so many samples at once, and whose clock runs faster by a part.
    struct Run {
        mixer: Mixer,
        played: Vec<[f32; 2]>,
        block: usize,
        faster: f64,
    }

    impl Run {
        fn new() -> Run {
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
                while !source.ahead(voice.place).iter().all(is_there) {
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

        fn until(&mut self, time: f64) {
            while self.now() < time {
                let mut samples = vec![[0.0; 2]; self.block];
                self.mixer.mixes(self.now(), &mut samples);
                self.played.extend(samples);
            }
        }

        fn left(&self) -> Vec<f32> {
            self.played.iter().map(|sample| sample[0]).collect()
        }
    }

    fn voice(source: &Source, does: Does, place: f64) -> Sounding {
        Sounding {
            voice: 1,
            source: Some(source.clone()),
            does,
            place,
            factor: [1.0; 2],
        }
    }

    /// The voice of a sound that begins in the tick 1.
    fn plays(source: &Source, k: u32) -> Vec<Sounding> {
        let does = if k == 0 { Does::Waits } else { Does::Plays };
        let place = f64::from(k.saturating_sub(1)) * TICK;
        vec![voice(source, does, place)]
    }

    /// The greatest step from one sample to the next.
    fn step(of: &[f32]) -> f32 {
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
        run.tick(30, 0.0, vec![voice(&source, Does::Jumps, 2.0034)]);
        for k in 31..45 {
            let place = 2.0034 + f64::from(k - 30) * TICK;
            run.tick(k, 0.0, vec![voice(&source, Does::Plays, place)]);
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
            voices[0].place %= 0.1;
            run.tick(k, 0.002, voices);
        }
        let left = run.left();
        let first = left.iter().position(|of| *of != 0.0).unwrap();
        let expected = sine(80_000, 100.0, RATE);
        let far = left[first..].iter().zip(&expected[1..]);
        let far = far.map(|(is, was)| (is - was).abs()).fold(0.0, f32::max);
        assert!(far < 0.01, "{far}");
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
                voices[0].place %= 1.0;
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
