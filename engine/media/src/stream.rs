//! How the samples that an island of the program computes become those of a device (DEVICE-76). They come tick by tick,
//! and there is no more of them than that: where the next ones do not come, the last one fades out.

use std::collections::VecDeque;
use std::sync::Arc;

use crate::mixer::{FADE, NEAR};
use crate::resample::Kernel;

/// Samples that follow each other, with their times in seconds.
#[derive(Clone, Debug)]
pub(crate) struct Samples {
    /// When they came, by the clock of the computer, and when the tick lay with which they did, since the begin of the
    /// run.
    pub(crate) came: f64,
    pub(crate) given: f64,
    /// When the first of them lies.
    pub(crate) at: f64,
    /// How many of them last a second.
    pub(crate) rate: f64,
    pub(crate) kernel: Arc<Kernel>,
    pub(crate) is_silent: bool,
    pub(crate) samples: Vec<Option<[f32; 2]>>,
}

/// Samples of one rate, as an output plays them.
pub(crate) struct Stream {
    rate: f64,
    kernel: Arc<Kernel>,
    /// What is still to be played. Between one and the next no one gives anything.
    runs: VecDeque<Run>,
    /// Which sample of the first of them comes next. None where it plays none.
    place: Option<f64>,
    /// How loud that is, from 0 to 1.
    fade: f32,
    /// A sound begins with it, and so there is nothing to fade in.
    is_fresh: bool,
    /// What was played last.
    last: [f32; 2],
    /// Where it fades out from, and how much is left of that.
    leaves: [f32; 2],
    left: f32,
}

/// Samples that follow each other.
struct Run {
    /// When the first of them lay, and how many are gone since.
    at: f64,
    gone: u64,
    samples: VecDeque<Sample>,
    has_begun: bool,
}

#[derive(Clone, Copy)]
enum Sample {
    Heard([f32; 2]),
    /// `Panic` is on (CUE-49).
    Silent([f32; 2]),
    /// It is not finite (DEVICE-98).
    Broken,
    /// No one gives any (DEVICE-64).
    Nothing,
}

/// Which samples a device asks for.
#[derive(Clone, Copy)]
pub(crate) struct Asked {
    /// The time of the program from which on they are mixed, and how far one is from the next.
    pub(crate) from: f64,
    pub(crate) pace: f64,
    /// How many of them the device plays in a second.
    pub(crate) rate: f64,
}

impl Stream {
    /// One in which these samples go on, once it has taken them.
    pub(crate) fn of(samples: &Samples) -> Stream {
        Stream {
            rate: samples.rate,
            kernel: Arc::clone(&samples.kernel),
            runs: VecDeque::new(),
            place: None,
            fade: 0.0,
            is_fresh: false,
            last: [0.0; 2],
            leaves: [0.0; 2],
            left: 0.0,
        }
    }

    pub(crate) fn goes_on_in(&self, samples: &Samples) -> bool {
        self.rate == samples.rate
    }

    /// Whether nothing is heard of it now.
    pub(crate) fn is_quiet(&self) -> bool {
        self.place.is_none_or(|place| place < 0.0) && self.left == 0.0
    }

    /// Whether nothing is heard of it any more, unless it takes something.
    pub(crate) fn is_over(&self) -> bool {
        self.is_quiet() && self.runs.iter().all(|run| run.samples.is_empty())
    }

    #[cfg(test)]
    pub(crate) fn waits(&self) -> usize {
        self.runs.iter().map(|run| run.samples.len()).sum()
    }

    /// Takes the next samples. What it has already for their time or later does not count any more. Those that begin
    /// beside others that end there fade in.
    pub(crate) fn takes(&mut self, of: Samples, is_beside: bool) {
        let has_begun = self.ends(of.at) || is_beside;
        let samples = of.samples.into_iter().map(|sides| match sides {
            None => Sample::Nothing,
            Some(sides) if !sides.iter().all(|side| side.is_finite()) => Sample::Broken,
            Some(sides) if of.is_silent => Sample::Silent(sides),
            Some(sides) => Sample::Heard(sides),
        });
        let rate = self.rate;
        let goes_on = |run: &&mut Run| {
            let end = run.begins(rate) + run.samples.len() as f64 / rate;
            (of.at - end).abs() * rate < 0.5
        };
        match self.runs.back_mut().filter(goes_on) {
            Some(run) => run.samples.extend(samples),
            None => self.runs.push_back(Run {
                at: of.at,
                gone: 0,
                samples: samples.collect(),
                has_begun,
            }),
        }
    }

    /// Plays nothing that lies at this time or later. True if it has played such already.
    pub(crate) fn ends(&mut self, at: f64) -> bool {
        while let Some(run) = self.runs.back_mut() {
            let left = ((at - run.begins(self.rate)) * self.rate).round();
            if left > 0.0 || left == 0.0 && run.has_begun {
                run.samples.truncate(left as usize);
                return false;
            }
            let has_begun = run.has_begun;
            self.runs.pop_back();
            if has_begun {
                self.stops();
                return true;
            }
        }
        false
    }

    /// Adds the next samples to those of the device. `around` is only room to work in.
    pub(crate) fn adds(
        &mut self,
        samples: &mut [[f32; 2]],
        asked: Asked,
        around: &mut Vec<[f32; 2]>,
    ) {
        self.goes_to(asked);
        let by = asked.pace * self.rate;
        // A device of the same rate gets the samples as they are.
        let by = if (by - 1.0).abs() < 1e-9 { 1.0 } else { by };
        let half = self.kernel.half as i64;
        let first = self.place.map_or(0, |place| place.floor() as i64);
        around.clear();
        if let (Some(run), Some(_)) = (self.runs.front(), self.place) {
            let count = (by * samples.len() as f64) as i64 + 2 * half + 2;
            let from = first + 1 - half;
            around.extend((from..from + count).map(|k| run.near(k)));
        }
        let kernel = Arc::clone(&self.kernel);
        let between = |place: f64| {
            let before = (place.floor() as i64 - first) as usize;
            kernel.at(&around[before..], place.fract())
        };
        let fade = (1.0 / (FADE * asked.rate)) as f32;
        for sample in samples {
            let played = self.next(by, fade, between);
            for side in 0..2 {
                self.last[side] = played[side] + self.leaves[side] * self.left;
                sample[side] += self.last[side];
            }
            self.left = (self.left - fade).max(0.0);
        }
        self.forgets();
    }

    /// The next sample, and goes on by so many. Where there is none, it waits for it.
    fn next(&mut self, by: f64, fade: f32, between: impl Fn(f64) -> [f32; 2]) -> [f32; 2] {
        let (Some(run), Some(place)) = (self.runs.front_mut(), self.place) else {
            return [0.0; 2];
        };
        if place < 0.0 {
            self.place = Some(place + by);
            return [0.0; 2];
        }
        let Some(&of) = run.samples.get(place as usize) else {
            self.fades_out();
            return [0.0; 2];
        };
        run.has_begun = true;
        self.place = Some(place + by);
        let is_fresh = std::mem::take(&mut self.is_fresh);
        let (sides, fade) = match of {
            Sample::Heard(sides) => (sides, fade),
            Sample::Silent(sides) => (sides, -fade),
            Sample::Broken | Sample::Nothing => {
                self.fades_out();
                self.is_fresh = matches!(of, Sample::Nothing);
                return [0.0; 2];
            }
        };
        if is_fresh && self.left == 0.0 && fade > 0.0 {
            self.fade = 1.0;
        }
        let played = match place.fract() {
            0.0 => sides,
            _ => between(place),
        };
        let played = played.map(|side| side * self.fade);
        self.fade = (self.fade + fade).clamp(0.0, 1.0);
        played
    }

    /// Goes to where the program is, if what it plays is not near that.
    fn goes_to(&mut self, asked: Asked) {
        let near = NEAR * self.rate + 1.0;
        while let Some(run) = self.runs.front() {
            let there = (asked.from - run.begins(self.rate)) * self.rate;
            let is_near = |place: &f64| *place >= 0.0 && (there - place).abs() <= near;
            // One that begins does so with its first sample, also if that comes a little late.
            let begins = !run.has_begun && there <= near;
            let place = self.place.filter(is_near);
            let place = place.unwrap_or(if begins { there.min(0.0) } else { there });
            let is_over = place >= run.samples.len() as f64;
            if is_over && self.runs.len() > 1 {
                self.runs.pop_front();
                self.stops();
                continue;
            }
            if self.place.is_none_or(|before| !is_near(&before)) {
                self.stops();
                self.is_fresh = begins;
                self.begins_at(if self.rate == asked.rate {
                    place.round()
                } else {
                    place
                });
            }
            return;
        }
    }

    /// Goes on with this sample. Those that came too late are not heard any more.
    fn begins_at(&mut self, place: f64) {
        let Some(run) = self.runs.front_mut() else {
            return;
        };
        run.has_begun |= place > 0.0;
        if place < run.samples.len() as f64 {
            self.place = Some(place);
        } else {
            run.gone += run.samples.len() as u64;
            run.samples.clear();
        }
    }

    /// Plays nothing until it has gone somewhere.
    fn stops(&mut self) {
        self.fades_out();
        self.is_fresh = false;
        self.place = None;
    }

    /// What was played last fades out, and what comes next fades in.
    fn fades_out(&mut self) {
        if self.fade > 0.0 {
            (self.leaves, self.left, self.fade) = (self.last, 1.0, 0.0);
        }
    }

    /// Forgets the samples that it does not need any more.
    fn forgets(&mut self) {
        let Some(run) = self.runs.front_mut() else {
            return;
        };
        let gone = match self.place {
            Some(place) => place as usize,
            None => 0,
        };
        let gone = gone.saturating_sub(self.kernel.half).min(run.samples.len());
        run.samples.drain(..gone);
        run.gone += gone as u64;
        self.place = self.place.map(|place| place - gone as f64);
    }
}

impl Run {
    /// When the first of the samples lies that are left.
    fn begins(&self, rate: f64) -> f64 {
        self.at + self.gone as f64 / rate
    }

    /// A sample for those between two. Behind the last one that came it stays as it is.
    fn near(&self, k: i64) -> [f32; 2] {
        let Ok(k) = usize::try_from(k) else {
            return [0.0; 2];
        };
        let of = self.samples.get(k).or(self.samples.back());
        match of {
            Some(Sample::Heard(sides) | Sample::Silent(sides)) => *sides,
            _ => [0.0; 2],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mixer::tests::{RATE, Run as Device, silence, sine, step};

    /// A tick of `show`.
    const SHOW: f64 = 1.0 / 120.0;
    /// How many samples an island computes at once.
    const BLOCK: usize = 256;

    /// What an island gives to an output: its samples from the first tick on.
    struct Island {
        rate: u32,
        kernel: Arc<Kernel>,
        samples: Vec<f32>,
    }

    impl Island {
        fn new(rate: u32, samples: Vec<f32>) -> Island {
            Island {
                rate,
                kernel: Arc::new(Kernel::of(rate, RATE)),
                samples,
            }
        }

        /// What comes with a tick of `show`, so many seconds after its time: the blocks that begin before the next one.
        fn gives(&self, k: u32, late: f64) -> Option<Samples> {
            let rate = f64::from(self.rate);
            let block = |k: u32| (f64::from(k) * SHOW * rate / BLOCK as f64 - 1e-9).ceil() as usize;
            let first = block(k) * BLOCK;
            let given = f64::from(k) * SHOW;
            let samples = self.samples.get(first..)?;
            let samples = &samples[..(block(k + 1) * BLOCK - first).min(samples.len())];
            (!samples.is_empty()).then(|| Samples {
                came: given + late,
                given,
                at: first as f64 / rate,
                rate,
                kernel: Arc::clone(&self.kernel),
                is_silent: false,
                samples: samples.iter().map(|&of| Some([of, -of])).collect(),
            })
        }
    }

    fn gives(to: &mut Device, samples: Option<Samples>) {
        if let Some(samples) = samples {
            to.until(samples.came);
            to.mixer.takes_samples(samples);
        }
    }

    /// Samples of which no two are the same, and none is 0.
    fn all_other(count: usize) -> Vec<f32> {
        (1..=count).map(|k| k as f32 / count as f32).collect()
    }

    /// Where the first sample is played.
    fn first(of: &[f32]) -> usize {
        of.iter().position(|of| *of != 0.0).unwrap()
    }

    #[test]
    fn samples_of_the_same_rate_come_out_as_they_are() {
        let island = Island::new(RATE, all_other(48_000));
        let mut device = Device::new();
        for k in 0..121 {
            let late = [0.0, 0.004, 0.009, 0.001][k as usize % 4];
            gives(&mut device, island.gives(k, late));
        }
        device.until(1.2);
        let left = device.left();
        let first = first(&left);
        let begins = first as f64 / f64::from(RATE);
        assert!((0.01..0.035).contains(&begins), "{begins}");
        let other = (0..48_000).find(|&k| left[first + k] != island.samples[k]);
        assert_eq!(other, None);
        assert!(device.played.iter().all(|of| of[1] == -of[0]));
        // Behind the last one it fades out for less than a block (DEVICE-64).
        let end = &left[first + 48_000 - 1..];
        assert!(step(end) < 0.005, "{}", step(end));
        assert!(end[BLOCK..].iter().all(|of| *of == 0.0));
    }

    #[test]
    fn samples_that_come_late_are_not_lost() {
        let island = Island::new(RATE, all_other(96_000));
        let mut device = Device::new();
        for k in 0..240 {
            // From the tick 60 on, one in three comes later than the device waits for it.
            let late = if k >= 60 && k % 3 == 0 { 0.03 } else { 0.0 };
            gives(&mut device, island.gives(k, late));
        }
        let left = device.left();
        // They are missed once, and then it waits so long that they are there.
        let gap = silence(&left[..90_000]);
        assert!((1..1_500).contains(&gap), "{gap}");
        let gaps = left[first(&left)..90_000].windows(2);
        assert_eq!(gaps.filter(|two| two[0] != 0.0 && two[1] == 0.0).count(), 1);
        let from = island.samples.iter().position(|of| *of == left[89_000]);
        let from = &island.samples[from.unwrap()..];
        assert_eq!(left[89_000..90_000], from[..1_000]);
        assert!(step(&left) < 0.005, "{}", step(&left));
    }

    #[test]
    fn samples_come_back_to_the_time_of_the_program() {
        let island = Island::new(RATE, all_other(192_000));
        let mut device = Device::new();
        for k in 0..400 {
            // The tick 60 takes 1.2 seconds, and those behind it catch up.
            let late = (1.2 - 0.007 * (f64::from(k) - 60.0)).max(0.0);
            gives(
                &mut device,
                island.gives(k, if k < 60 { 0.0 } else { late }),
            );
        }
        let left = device.left();
        assert!(step(&left) < 0.005, "{}", step(&left));
        let place = |at: usize| island.samples.iter().position(|of| *of == left[at]);
        let far = |at: usize| (at - place(at).unwrap()) as f64 / f64::from(RATE);
        assert!((0.01..0.035).contains(&far(20_000)), "{}", far(20_000));
        let end = left.len() - 1;
        assert!((0.01..0.075).contains(&far(end)), "{}", far(end));
    }

    #[test]
    fn samples_of_another_rate_sound_as_they_are() {
        let island = Island::new(44_100, sine(88_200, 100.0, 44_100));
        let mut device = Device::new();
        for k in 0..240 {
            gives(&mut device, island.gives(k, 0.002));
        }
        let left = device.left();
        let expected = sine(80_000, 100.0, RATE);
        let far = left[first(&left)..].iter().zip(&expected[1..]);
        let far = far.map(|(is, was)| (is - was).abs()).fold(0.0, f32::max);
        assert!(far < 0.01, "{far}");
    }

    #[test]
    fn a_device_with_another_clock_stays_with_the_samples() {
        for faster in [5e-4, -5e-4] {
            let second = sine(48_000, 100.0, RATE);
            let island = Island::new(RATE, second.repeat(60));
            let mut device = Device::new();
            device.faster = faster;
            for k in 0..120 * 60 {
                gives(&mut device, island.gives(k, f64::from(k * 7 % 5) * 0.001));
            }
            let left = device.left();
            assert_eq!(silence(&left).min(2), 1);
            let smooth = step(&sine(1_000, 100.0, RATE)) * 1.05;
            assert!(step(&left) < smooth, "{} {smooth}", step(&left));
        }
    }

    /// CUE-49: what comes again when `Panic` goes on or off counts instead of what was there.
    #[test]
    fn in_a_panic_samples_go_on_in_silence() {
        let island = Island::new(RATE, vec![0.5; 48_000]);
        let mut device = Device::new();
        let is_silent = |k: u32| (40..80).contains(&k);
        for k in 0..120 {
            // At the ticks 40 and 80 a block of the tick before is not over yet.
            if [40, 80].contains(&k) {
                let mut again = island.gives(k - 1, SHOW).unwrap();
                let left = again.at + again.samples.len() as f64 / again.rate - f64::from(k) * SHOW;
                let gone = again.samples.len() - (left * again.rate).round() as usize;
                again.samples.drain(..gone);
                again.at += gone as f64 / again.rate;
                again.given += SHOW;
                again.is_silent = is_silent(k);
                gives(&mut device, Some(again));
            }
            let samples = island.gives(k, 0.0);
            let samples = samples.map(|of| Samples {
                is_silent: is_silent(k),
                ..of
            });
            gives(&mut device, samples);
        }
        let left = device.left();
        let first = first(&left);
        let at = |k: usize| first + k * 400;
        assert!(left[at(0)..at(40) - 2].iter().all(|of| *of == 0.5));
        assert!(left[at(40) + BLOCK..at(80) - 2].iter().all(|of| *of == 0.0));
        assert!(left[at(80) + BLOCK..at(110)].iter().all(|of| *of == 0.5));
        assert!(step(&left[first..]) < 0.005, "{}", step(&left[first..]));
    }

    /// DEVICE-98.
    #[test]
    fn samples_that_are_not_finite_are_silent() {
        let mut samples = vec![0.5; 24_000];
        samples[10_000..12_000].fill(f32::NAN);
        samples[13_000] = f32::INFINITY;
        let island = Island::new(RATE, samples);
        let mut device = Device::new();
        for k in 0..60 {
            gives(&mut device, island.gives(k, 0.0));
        }
        let left = device.left();
        let left = &left[first(&left)..];
        assert!(left.iter().all(|of| of.is_finite()));
        assert!(step(left) < 0.005, "{}", step(left));
        assert!(left[..10_000].iter().all(|of| *of == 0.5));
        assert!(left[10_000 + BLOCK..12_000].iter().all(|of| *of == 0.0));
        assert!(left[12_000 + BLOCK..13_000].iter().all(|of| *of == 0.5));
    }

    /// DEVICE-64.
    #[test]
    fn where_no_one_gives_samples_it_is_silent() {
        let island = Island::new(RATE, vec![0.5; 48_000]);
        let mut device = Device::new();
        for k in 0..120 {
            let samples = island.gives(k, 0.0).map(|mut of| {
                let first = (of.at * of.rate).round() as usize;
                for (k, sample) in (first..).zip(&mut of.samples) {
                    if (10_000..12_000).contains(&k) || k == 13_000 {
                        *sample = None;
                    }
                }
                of
            });
            // Where a whole tick has none, nothing comes.
            let is_heard = |of: &Samples| of.samples.iter().any(Option::is_some);
            gives(&mut device, samples.filter(is_heard));
        }
        let left = device.left();
        let left = &left[first(&left)..];
        assert!(left[..10_000].iter().all(|of| *of == 0.5));
        assert!(step(&left[..11_999]) < 0.005);
        assert!(left[10_000 + BLOCK..12_000].iter().all(|of| *of == 0.0));
        // What begins there lacks nothing, but where the one before is still heard, the two do not add up.
        assert!(left[12_000..13_000].iter().all(|of| *of == 0.5));
        assert!(step(&left[12_000..]) < 0.005, "{}", step(&left[12_000..]));
        assert!(left[13_000 + BLOCK..40_000].iter().all(|of| *of == 0.5));
    }

    #[test]
    fn an_island_with_another_rate_goes_on_where_the_one_before_ends() {
        let before = Island::new(RATE, sine(48_000, 100.0, RATE));
        let after = Island::new(44_100, sine(44_100, 100.0, 44_100));
        let mut device = Device::new();
        for k in 0..120 {
            let of = if k < 48 { &before } else { &after };
            gives(&mut device, of.gives(k, 0.0));
        }
        let left = device.left();
        let smooth = step(&sine(1_000, 100.0, RATE)) * 1.5;
        assert!(step(&left) < smooth, "{} {smooth}", step(&left));
        assert!(silence(&left) < 2 * BLOCK, "{}", silence(&left));
    }

    #[test]
    fn samples_that_always_come_too_late_do_not_pile_up() {
        let island = Island::new(RATE, all_other(480_000));
        let mut device = Device::new();
        gives(&mut device, island.gives(0, 0.0));
        for k in 1..1_200 {
            // The clock learns from what comes in time, and that is always the same.
            let mut late = island.gives(k, 0.0);
            if let Some(late) = &mut late {
                late.at -= 0.2;
            }
            gives(&mut device, late);
        }
        let mixer = &device.mixer;
        assert!(mixer.waits() < 4_800, "{}", mixer.waits());
    }
}
