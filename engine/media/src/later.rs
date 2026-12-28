//! What a microphone hears, for the islands that compute with its samples (DEVICE-20). They ask for the next ones tick by
//! tick, a little ahead of their time, and the device brings many at once. So each comes a little later than it was
//! heard: as late as it takes for none to be missing, and no later.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use crate::mixer::FADE;
use crate::resample::Kernel;

/// How many seconds of samples are to be there still when it is tightest.
const SPARE: f64 = 0.004;
/// For how many seconds it counts how tight it was.
const LOOKS: usize = 20;
/// What it is late too much or too little it makes up for in so many seconds, and turns the pace by no more than this:
/// that is a thirtieth of a semitone.
const EVENS: f64 = 2.0;
const TURNS: f64 = 0.002;
/// Where it is later than it takes by so many seconds, it does not catch up but jumps.
const FAR: f64 = 0.1;
/// A device from which nothing has come for so many seconds is silent.
const WAITS: f64 = 0.05;
/// How many seconds of samples it keeps: a tick may be late.
const KEEPS: f64 = 10.0;

/// The samples of a microphone.
pub(crate) struct Later {
    /// How many it hears in a second.
    rate: f64,
    /// What it has heard, and how many samples before these are gone.
    samples: VecDeque<[f32; 2]>,
    gone: u64,
    /// Which of them belong to which time, the ways that come later behind the others.
    ways: VecDeque<Way>,
    /// Up to which time an island has asked.
    reach: f64,
    /// Up to where an island had asked when the last samples came.
    fresh: f64,
    /// How many seconds of samples were there more than of the time that was asked for, at the least: since the current
    /// second has begun, and in those before it.
    lead: f64,
    leads: VecDeque<f64>,
    second: f64,
    kernels: HashMap<u32, Arc<Kernel>>,
}

/// From this time on this sample belongs to it, and the next ones follow.
#[derive(Clone, Copy, Debug)]
struct Way {
    from: f64,
    /// None where nothing is heard.
    place: Option<f64>,
    /// How many of them belong to a second.
    by: f64,
    /// It does not go on where the one before was, and that fades over into it.
    fades: bool,
}

impl Way {
    fn at(&self, time: f64) -> Option<f64> {
        Some(self.place? + (time - self.from) * self.by)
    }
}

impl Later {
    pub(crate) fn of(rate: u32) -> Later {
        Later {
            rate: f64::from(rate),
            samples: VecDeque::new(),
            gone: 0,
            ways: VecDeque::new(),
            reach: f64::NEG_INFINITY,
            fresh: f64::NEG_INFINITY,
            lead: f64::INFINITY,
            leads: VecDeque::new(),
            second: f64::NEG_INFINITY,
            kernels: HashMap::new(),
        }
    }

    /// Takes what the device has heard.
    pub(crate) fn hears(&mut self, samples: &[[f32; 2]]) {
        if !samples.is_empty() {
            self.fresh = self.reach;
            self.samples.extend(samples);
        }
        let most = (KEEPS * self.rate) as usize;
        let gone = self.samples.len().saturating_sub(most);
        self.samples.drain(..gone);
        self.gone += gone as u64;
        if self.reach - self.second >= 1.0 {
            self.second = self.reach;
            self.leads
                .push_back(std::mem::replace(&mut self.lead, f64::INFINITY));
            if self.leads.len() > LOOKS {
                self.leads.pop_front();
            }
            self.evens();
        }
    }

    /// The samples for this time, so many of them of this rate; the same ones where it is asked again. `at_once` says how
    /// many come from the device at once.
    pub(crate) fn samples(
        &mut self,
        at: f64,
        rate: u32,
        count: usize,
        at_once: usize,
    ) -> Vec<[f32; 2]> {
        let own = self.rate as u32;
        let kernel = self.kernels.entry(rate);
        let kernel = Arc::clone(kernel.or_insert_with(|| Arc::new(Kernel::of(own, rate))));
        let end = at + count as f64 / f64::from(rate);
        self.looks([at, end], kernel.half, at_once);
        while self
            .ways
            .get(1)
            .is_some_and(|next| next.from + 1.0 < self.reach)
        {
            self.ways.pop_front();
        }
        let mut around = Vec::new();
        let times = (0..count).map(|k| at + k as f64 / f64::from(rate));
        times
            .map(|time| self.sample(time, &kernel, &mut around))
            .collect()
    }

    /// How many samples it has heard in all.
    fn heard(&self) -> f64 {
        self.gone as f64 + self.samples.len() as f64
    }

    /// Looks whether everything is there that belongs to this time, and goes another way otherwise.
    fn looks(&mut self, [at, end]: [f64; 2], half: usize, at_once: usize) {
        let there = self.heard() - half as f64;
        let lead = there / self.rate - end;
        // What was asked for already stays as it is.
        let from = at.max(self.reach);
        self.lead = self.lead.min(lead);
        self.reach = self.reach.max(end);
        let last = self.ways.back();
        let place = last.and_then(|last| last.at(end));
        let bundle = at_once as f64 / self.rate;
        let is_silent = from - self.fresh > WAITS + 2.0 * bundle;
        let goes = |place: f64| Some((place - (end - from) * self.rate).round());
        let place = match place {
            // Nothing was heard as yet. The next samples may come only as late as this device brings any.
            None if is_silent => return,
            None => {
                let place = there - (bundle + SPARE) * self.rate;
                if place < self.gone as f64 {
                    return;
                }
                self.leads.clear();
                (self.lead, self.second) = (lead, self.reach);
                goes(place)
            }
            Some(place) if place <= there => {
                let first = last.and_then(|last| last.at(from)).unwrap_or(place);
                if self.gone == 0 || first - half as f64 >= self.gone as f64 {
                    return;
                }
                goes(there - (bundle + SPARE) * self.rate)
            }
            Some(_) if is_silent => None,
            Some(_) => goes(there - SPARE * self.rate),
        };
        self.ways.push_back(Way {
            from,
            place,
            by: self.rate,
            fades: true,
        });
    }

    /// Goes a little faster or slower, so that the samples come no later than it takes.
    fn evens(&mut self) {
        let Some(last) = self.ways.back().copied() else {
            return;
        };
        let Some(place) = last.at(self.reach) else {
            return;
        };
        let late = self.reach - place / self.rate;
        let least = |of: usize| {
            let leads = self.leads.iter().rev().take(of);
            leads.fold(f64::INFINITY, |least, lead| least.min(*lead)) + late - SPARE
        };
        let far = least(4);
        if self.leads.len() >= 4 && far > FAR && far.is_finite() {
            self.ways.push_back(Way {
                from: self.reach,
                place: Some((place + far * self.rate).round()),
                by: self.rate,
                fades: true,
            });
            return;
        }
        let over = least(LOOKS);
        // Once it does so, it goes on until almost nothing is left of that.
        let goes_its_way = last.by == self.rate;
        let enough = if goes_its_way { 2.0 } else { 8.0 };
        let faster = match over.is_finite() && over.abs() > SPARE / enough {
            true => (over / EVENS).clamp(-TURNS, TURNS),
            false => 0.0,
        };
        let by = self.rate * (1.0 + faster);
        if by != last.by {
            // Then the samples are again those of the device as they are.
            let is_back = faster == 0.0;
            self.ways.push_back(Way {
                from: self.reach,
                place: Some(if is_back { place.round() } else { place }),
                by,
                fades: is_back,
            });
        }
    }

    /// The sample for this time.
    fn sample(&self, time: f64, kernel: &Kernel, around: &mut Vec<[f32; 2]>) -> [f32; 2] {
        // The times are counted from the first sample of a tick on, and rounded.
        let is_on = |way: &Way| way.from <= time + 1e-7;
        let Some(on) = self.ways.iter().rposition(is_on) else {
            return [0.0; 2];
        };
        let way = &self.ways[on];
        let new = self.on(way, time, kernel, around);
        let gone = (time - way.from) / FADE;
        if !way.fades || gone >= 1.0 {
            return new;
        }
        let before = on.checked_sub(1).map(|before| &self.ways[before]);
        let old = before.map_or([0.0; 2], |way| self.on(way, time, kernel, around));
        let gone = gone.max(0.0) as f32;
        std::array::from_fn(|k| old[k] + (new[k] - old[k]) * gone)
    }

    /// What belongs to this time on this way.
    fn on(&self, way: &Way, time: f64, kernel: &Kernel, around: &mut Vec<[f32; 2]>) -> [f32; 2] {
        let Some(place) = way.at(time) else {
            return [0.0; 2];
        };
        // For the same rate or a higher one a sample of the device stays as it is; for a lower one what is too high for that
        // is taken out of it.
        if kernel.keeps && (place - place.round()).abs() < 1e-4 {
            return self.near(place.round() as i64);
        }
        let first = place.floor() as i64 + 1 - kernel.half as i64;
        around.clear();
        around.extend((first..first + 2 * kernel.half as i64).map(|k| self.near(k)));
        kernel.at(around, place - place.floor())
    }

    /// This sample, or the one that is nearest to it.
    fn near(&self, k: i64) -> [f32; 2] {
        let k = usize::try_from(k - self.gone as i64).unwrap_or(0);
        let last = self.samples.len().saturating_sub(1);
        self.samples.get(k.min(last)).copied().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use super::*;

    /// How many ticks of `show` a second has.
    const SHOW: f64 = 120.0;

    /// A program that asks tick by tick, and a device.
    struct Plays {
        later: Later,
        /// How many samples the device hears in a second, by the clock of the program, and how many it brings at once.
        rate: f64,
        at_once: usize,
        /// How many of them have come, and how many ticks of `show` are gone.
        came: usize,
        ticks: u64,
        /// The rate and the block of the island, and how many samples it has asked for.
        island: (u32, usize),
        asked: usize,
        heard: Vec<[f32; 2]>,
    }

    impl Plays {
        fn of(rate: u32, at_once: usize, island: (u32, usize)) -> Plays {
            Plays {
                later: Later::of(rate),
                rate: f64::from(rate),
                at_once,
                came: 0,
                ticks: 0,
                island,
                asked: 0,
                heard: Vec::new(),
            }
        }

        /// So many ticks, each of them so many seconds late, as the device hears this.
        fn ticks(&mut self, count: u64, late: impl Fn(u64) -> f64, hears: impl Fn(usize) -> f32) {
            for _ in 0..count {
                let now = self.ticks as f64 / SHOW + late(self.ticks);
                let came = (now * self.rate) as usize / self.at_once * self.at_once;
                let new: Vec<[f32; 2]> = (self.came..came.max(self.came))
                    .map(|k| [hears(k), -hears(k)])
                    .collect();
                self.came += new.len();
                self.later.hears(&new);
                self.ticks += 1;
                let (rate, block) = self.island;
                let until = self.ticks as f64 / SHOW * f64::from(rate);
                let count = (until.ceil() as usize - self.asked).div_ceil(block) * block;
                let at = self.asked as f64 / f64::from(rate);
                let samples = self.later.samples(at, rate, count, self.at_once);
                assert_eq!(samples.len(), count);
                assert_eq!(
                    samples,
                    self.later.samples(at, rate, count, self.at_once),
                    "asked again"
                );
                self.asked += count;
                self.heard.extend(samples);
            }
        }

        fn left(&self) -> Vec<f32> {
            self.heard.iter().map(|sides| sides[0]).collect()
        }
    }

    /// The largest step from one sample to the next.
    fn step(samples: &[f32]) -> f32 {
        let steps = samples.windows(2).map(|two| (two[1] - two[0]).abs());
        steps.fold(0.0, f32::max)
    }

    fn sine(hertz: f64, rate: f64) -> impl Fn(usize) -> f32 {
        move |k| (2.0 * PI * hertz * k as f64 / rate).sin() as f32
    }

    #[test]
    fn it_gives_each_sample_once_and_in_order() {
        let mut plays = Plays::of(48_000, 256, (48_000, 256));
        plays.ticks(600, |_| 0.0, |k| k as f32);
        let left = plays.left();
        // It begins in silence and fades in; from then on it goes on by one.
        let on = &left[4_800..];
        assert!(on.windows(2).all(|two| two[1] - two[0] == 1.0));
        // A tick asks for up to a block more than its time, and the device is up to a bundle behind.
        let late = (4_800.0 - on[0]) / 48.0;
        assert!((10.0..30.0).contains(&late), "{late} ms");
        assert!(plays.heard.iter().all(|[left, right]| *left == -right));
    }

    #[test]
    fn another_rate_changes_no_tone() {
        for (rate, island) in [(44_100, 48_000), (48_000, 44_100), (96_000, 48_000)] {
            let mut plays = Plays::of(rate, 480, (island, 128));
            plays.ticks(480, |_| 0.0, sine(1_000.0, f64::from(rate)));
            let left = &plays.left()[island as usize..];
            // A sine is its own neighbours, wherever it began: x[k-1] + x[k+1] = 2 cos(w) x[k].
            let w = 2.0 * (2.0 * PI * 1_000.0 / f64::from(island)).cos();
            let far = left.windows(3).map(|of| {
                let [a, b, c] = [of[0], of[1], of[2]].map(f64::from);
                (a + c - w * b).abs()
            });
            let far = far.fold(0.0, f64::max);
            assert!(far < 5e-4, "{rate} to {island}: {far}");
            assert!(left.iter().copied().fold(0.0, f32::max) > 0.999);
        }
    }

    #[test]
    fn a_tone_too_high_for_the_island_is_not_heard() {
        let mut plays = Plays::of(96_000, 480, (48_000, 256));
        plays.ticks(120, |_| 0.0, sine(30_000.0, 96_000.0));
        let left = &plays.left()[24_000..];
        assert!(left.iter().all(|of| of.abs() < 1e-3));
    }

    #[test]
    fn a_clock_that_goes_another_way_is_not_heard() {
        // Few samples in a second, so that the test takes no longer than it must.
        for (drift, at_once) in [(5e-4, 80), (-5e-4, 80), (-2e-4, 171)] {
            let mut plays = Plays::of(8_000, at_once, (8_000, 64));
            plays.rate *= 1.0 + drift;
            // Ticks that are late by up to 2 ms.
            let late = |k: u64| (k * 7_919 % 21) as f64 * 1e-4;
            plays.ticks(120 * 90, late, sine(40.0, 8_000.0));
            let left = &plays.left()[1_600..];
            // A sine of 40 Hertz goes by this from sample to sample at the most, and where it comes back to the pace of
            // the device it goes over to the sample that is nearest: by half a one at the most in 40.
            let most = (2.0 * PI * 40.0 / 8_000.0) as f32 * (1.01 + 0.5 / 40.0);
            assert!(step(left) <= most, "{drift}: {}", step(left));
            // It neither stops nor falls back.
            let ways = &plays.later.ways;
            let jumps = ways.iter().zip(ways.iter().skip(1)).map(|(before, next)| {
                let goes_on = before.at(next.from).expect("it is heard");
                (next.at(next.from).expect("it is heard") - goes_on).abs()
            });
            assert!(jumps.fold(0.0, f64::max) <= 0.5);
            let last = plays.later.ways.back().unwrap();
            let late = plays.later.reach - last.at(plays.later.reach).unwrap() / 8_000.0;
            let late = late + (plays.later.heard() / 8_000.0 - plays.later.reach);
            assert!(late < 0.045, "{drift}: {late}");
        }
    }

    #[test]
    fn in_the_end_the_samples_are_as_they_are() {
        let mut plays = Plays::of(48_000, 480, (48_000, 256));
        // At first the ticks are up to 20 ms late, later no more.
        plays.ticks(240, |k| (k % 5) as f64 * 0.005, |k| k as f32);
        plays.ticks(3_600, |_| 0.0, |k| k as f32);
        let turned = plays.later.ways.back().unwrap().from;
        assert!((4.0..28.0).contains(&turned), "{turned}");
        let left = plays.left();
        let on = &left[left.len() - 96_000..];
        assert!(on.windows(2).all(|two| two[1] - two[0] == 1.0));
        assert_eq!(on[0].fract(), 0.0);
    }

    #[test]
    fn a_bundle_that_comes_late_is_heard_as_no_stroke() {
        let mut plays = Plays::of(48_000, 480, (48_000, 256));
        plays.ticks(240, |_| 0.0, sine(200.0, 48_000.0));
        // The device brings nothing for some ticks and then everything.
        for late in [2, 4, 12] {
            plays.ticks(1, |_| 0.0, sine(200.0, 48_000.0));
            let before = plays.ticks;
            plays.ticks(
                late,
                |k| (before as f64 - k as f64) / SHOW,
                sine(200.0, 48_000.0),
            );
            plays.ticks(240, |_| 0.0, sine(200.0, 48_000.0));
        }
        let left = &plays.left()[9_600..];
        // Between two places of the sine it goes over in 5 ms: by 2 at the most in 240 samples.
        let most = (2.0 * PI * 200.0 / 48_000.0) as f32 + 2.0 / 240.0;
        assert!(step(left) <= most * 1.01, "{}", step(left));
        assert!(left[left.len() - 48_000..].iter().any(|of| *of > 0.999));
    }

    #[test]
    fn a_program_that_hangs_misses_nothing() {
        let mut plays = Plays::of(48_000, 256, (48_000, 256));
        plays.ticks(240, |_| 0.0, |k| k as f32);
        // A tick that is half a second late, and those behind it catch up.
        let hangs = |k: u64| (0.5 - (k - 240) as f64 / SHOW).max(0.0);
        plays.ticks(240, hangs, |k| k as f32);
        let left = &plays.left()[4_800..];
        assert!(left.windows(2).all(|two| two[1] - two[0] == 1.0));
    }

    #[test]
    fn one_that_falls_silent_fades_out_and_in_again() {
        let mut plays = Plays::of(48_000, 480, (48_000, 256));
        plays.ticks(240, |_| 0.0, |_| 0.5);
        let gone = plays.ticks;
        plays.ticks(120, |k| (gone as f64 - k as f64) / SHOW, |_| 0.5);
        let end = plays.heard.len();
        assert_eq!(plays.heard[end - 24_000..], [[0.0; 2]; 24_000]);
        plays.ticks(120, |_| 0.0, |_| 0.5);
        let left = plays.left();
        assert_eq!(left[left.len() - 24_000..], [0.5; 24_000]);
        assert!(step(&left) <= 0.5 / 240.0 * 1.01, "{}", step(&left));
    }

    /// Of a program that has been too slow for long, what it hears is not later and later.
    #[test]
    fn it_does_not_stay_behind() {
        let mut plays = Plays::of(48_000, 256, (48_000, 256));
        plays.ticks(1_200, |k| k as f64 / 2_000.0, sine(200.0, 48_000.0));
        let lead = plays.later.heard() / 48_000.0 - plays.later.reach;
        let last = plays.later.ways.back().unwrap();
        let late = plays.later.reach - last.at(plays.later.reach).unwrap() / 48_000.0 + lead;
        assert!((0.0..0.5).contains(&late), "{late}");
        let most = (2.0 * PI * 200.0 / 48_000.0) as f32 + 2.0 / 240.0;
        assert!(step(&plays.left()[9_600..]) <= most * 1.01);
    }

    #[test]
    fn two_islands_hear_the_same() {
        let mut later = Later::of(48_000);
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for tick in 0..600_usize {
            let new: Vec<[f32; 2]> = (tick * 400..tick * 400 + 400)
                .map(|k| [k as f32, 0.0])
                .collect();
            later.hears(&new);
            for (heard, block) in [(&mut a, 32), (&mut b, 1_024)] {
                let count = ((tick + 1) * 400 - heard.len().min((tick + 1) * 400)).div_ceil(block);
                let at = heard.len() as f64 / 48_000.0;
                heard.extend(later.samples(at, 48_000, count * block, 400));
            }
        }
        let count = a.len().min(b.len());
        let far = |k: &usize| (a[*k][0] - b[*k][0]).abs() > 0.1;
        assert_eq!((9_600..count).find(far), None);
        let steps = a[9_600..count].windows(2).map(|two| two[1][0] - two[0][0]);
        assert!(steps.into_iter().all(|step| (step - 1.0).abs() < 0.25));
    }
}
