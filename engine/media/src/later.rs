//! What a microphone hears, for the islands that compute with its samples (DEVICE-20). They ask for the next ones tick by
//! tick, a little ahead of their time, and the device brings many at once. So each comes a little later than it was
//! heard: as late as it takes for none to be missing, and no later. That is another time for one that computes many at
//! once than for one that computes few.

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
/// Where it has been later than it takes by so many seconds for a while, it does not catch up but jumps.
const FAR: f64 = 0.1;
const WHILE: usize = 4;
/// A device from which nothing has come for so many seconds is silent.
const WAITS: f64 = 0.05;
/// How many seconds of samples it keeps: a tick may be late, and one of `show` asks for up to 10 seconds at once.
const KEEPS: f64 = 12.0;

/// The samples of a microphone, and who listens to them.
pub(crate) struct Later {
    heard: Heard,
    /// The islands, by their rate and by how many samples they compute at once: those with the same ones hear the same.
    ears: HashMap<(u32, usize), Ear>,
}

/// What it has heard, and how many samples before these are gone.
struct Heard {
    /// How many it hears in a second.
    rate: f64,
    samples: VecDeque<[f32; 2]>,
    gone: u64,
}

/// What an island hears of it.
struct Ear {
    kernel: Arc<Kernel>,
    /// Which samples belong to which time, the ways that come later behind the others.
    ways: VecDeque<Way>,
    /// Up to which time it has asked, what it got last, and up to where it had asked when the last samples came.
    reach: f64,
    last: [f32; 2],
    fresh: f64,
    /// The first sample since it listens, or since the device was silent last.
    since: f64,
    /// How many seconds of samples were there more than of the time that was asked for, at the least: since the current
    /// second has begun, and in those before it.
    lead: f64,
    leads: VecDeque<f64>,
    second: f64,
}

/// From this time on this sample belongs to it, and the next ones follow.
#[derive(Clone, Copy, Debug)]
struct Way {
    from: f64,
    /// None where nothing is heard that changes, but this.
    place: Option<f64>,
    holds: [f32; 2],
    /// How many of them belong to a second.
    by: f64,
}

impl Way {
    fn at(&self, time: f64) -> Option<f64> {
        Some(self.place? + (time - self.from) * self.by)
    }
}

impl Later {
    pub(crate) fn of(rate: u32) -> Later {
        Later {
            heard: Heard {
                rate: f64::from(rate),
                samples: VecDeque::new(),
                gone: 0,
            },
            ears: HashMap::new(),
        }
    }

    /// Takes what the device has heard.
    pub(crate) fn hears(&mut self, samples: &[[f32; 2]]) {
        let heard = &mut self.heard;
        heard.samples.extend(samples);
        let most = (KEEPS * heard.rate) as usize;
        let gone = heard.samples.len().saturating_sub(most);
        heard.samples.drain(..gone);
        heard.gone += gone as u64;
        for ear in self.ears.values_mut() {
            if !samples.is_empty() {
                ear.fresh = ear.reach;
            }
            ear.seconds(&self.heard);
        }
    }

    /// The samples from this time on, so many of them for an island of this rate that computes so many at once; the same
    /// ones where it asks again. `at_once` says how many come from the device at once.
    pub(crate) fn samples(
        &mut self,
        at: f64,
        count: usize,
        island: (u32, usize),
        at_once: usize,
    ) -> Vec<[f32; 2]> {
        let (rate, _) = island;
        if !self.ears.contains_key(&island) {
            // One that asks no more is gone.
            self.ears.retain(|_, ear| ear.reach + KEEPS > at);
        }
        let ear = self.ears.entry(island);
        let ear = ear.or_insert_with(|| Ear::of(&self.heard, rate));
        let end = at + count as f64 / f64::from(rate);
        let is_new = end > ear.reach;
        ear.looks(&self.heard, [at, end], at_once);
        while ear.ways.get(1).is_some_and(|next| next.from + 1.0 < at) {
            ear.ways.pop_front();
        }
        let mut around = Vec::new();
        let times = (0..count).map(|k| at + k as f64 / f64::from(rate));
        let samples: Vec<[f32; 2]> = times
            .map(|time| ear.sample(&self.heard, time, &mut around))
            .collect();
        if is_new {
            ear.last = samples.last().copied().unwrap_or(ear.last);
        }
        samples
    }
}

impl Heard {
    /// How many samples it has heard in all.
    fn count(&self) -> f64 {
        self.gone as f64 + self.samples.len() as f64
    }

    /// This sample, or the one that is nearest to it.
    fn near(&self, k: i64) -> [f32; 2] {
        let k = usize::try_from(k - self.gone as i64).unwrap_or(0);
        let last = self.samples.len().saturating_sub(1);
        self.samples.get(k.min(last)).copied().unwrap_or_default()
    }
}

impl Ear {
    /// One that hears what comes from now on.
    fn of(heard: &Heard, rate: u32) -> Ear {
        Ear {
            kernel: Kernel::between(heard.rate as u32, rate),
            ways: VecDeque::new(),
            reach: f64::NEG_INFINITY,
            last: [0.0; 2],
            fresh: f64::NEG_INFINITY,
            since: heard.count(),
            lead: f64::INFINITY,
            leads: VecDeque::new(),
            second: f64::NEG_INFINITY,
        }
    }

    /// Looks whether everything is there that belongs to this time, and goes another way otherwise.
    fn looks(&mut self, heard: &Heard, [at, end]: [f64; 2], at_once: usize) {
        // What was asked for already stays as it is.
        if end <= self.reach {
            return;
        }
        let from = at.max(self.reach);
        let half = self.kernel.half as f64;
        let there = heard.count() - half;
        let lead = there / heard.rate - end;
        self.lead = self.lead.min(lead);
        self.reach = self.reach.max(end);
        let last = self.ways.back();
        let place = last.and_then(|last| last.at(end));
        let bundle = at_once as f64 / heard.rate;
        let is_silent = from - self.fresh > WAITS + 2.0 * bundle;
        let begins = |place: f64| (place - (end - from) * heard.rate).round();
        let anew = begins(there - (bundle + SPARE) * heard.rate);
        let place = match place {
            // Nothing was heard as yet, or since the device was silent. The next samples may come only as late as this
            // device brings any.
            None => {
                let first = self.since.max(heard.gone as f64) + half;
                if is_silent || anew < first {
                    return;
                }
                self.leads.clear();
                (self.lead, self.second) = (lead, self.reach);
                Some(anew)
            }
            Some(place) if place <= there => {
                let first = last.and_then(|last| last.at(from)).unwrap_or(place);
                if heard.gone == 0 || first - half >= heard.gone as f64 {
                    return;
                }
                // What it would come over from is gone as well.
                self.ways.clear();
                self.goes(from - FADE, None, 0.0);
                self.ways[0].holds = self.last;
                Some(anew)
            }
            Some(_) if is_silent => {
                self.since = heard.count();
                None
            }
            Some(_) => Some(begins(there - SPARE * heard.rate)),
        };
        self.goes(from, place, heard.rate);
    }

    /// Goes another way from this time on.
    fn goes(&mut self, from: f64, place: Option<f64>, by: f64) {
        self.ways.push_back(Way {
            from,
            place,
            holds: [0.0; 2],
            by,
        });
    }

    /// Looks once in a second how tight it was.
    fn seconds(&mut self, heard: &Heard) {
        if self.reach - self.second < 1.0 {
            return;
        }
        self.second = self.reach;
        let lead = std::mem::replace(&mut self.lead, f64::INFINITY);
        self.leads.push_back(lead);
        if self.leads.len() > LOOKS {
            self.leads.pop_front();
        }
        self.evens(heard);
    }

    /// Goes a little faster or slower, so that the samples come no later than it takes.
    fn evens(&mut self, heard: &Heard) {
        let Some(last) = self.ways.back().copied() else {
            return;
        };
        let Some(place) = last.at(self.reach) else {
            return;
        };
        let late = self.reach - place / heard.rate;
        let least = |of: usize| {
            let leads = self.leads.iter().rev().take(of);
            leads.fold(f64::INFINITY, |least, lead| least.min(*lead)) + late - SPARE
        };
        let mut leads = self.leads.iter().rev().copied();
        let (lead, before) = (leads.next(), leads.nth(WHILE - 2));
        // A program that was late and comes back to its time will need what is there now.
        let less = before.zip(lead).map(|(before, lead)| before - lead);
        let comes_back = less.is_some_and(|less| less > TURNS * WHILE as f64);
        let far = least(WHILE);
        if before.is_some() && far > FAR && far.is_finite() {
            if !comes_back {
                let place = (place + far * heard.rate).round();
                self.goes(self.reach, Some(place), heard.rate);
            }
            return;
        }
        let over = least(LOOKS);
        let over = if comes_back { over.min(0.0) } else { over };
        // Once it does so, it goes on until almost nothing is left of that.
        let goes_its_way = last.by == heard.rate;
        let enough = if goes_its_way { 2.0 } else { 8.0 };
        let faster = match over.is_finite() && over.abs() > SPARE / enough {
            true => (over / EVENS).clamp(-TURNS, TURNS),
            false => 0.0,
        };
        let by = heard.rate * (1.0 + faster);
        if by != last.by {
            // Then the samples are again those of the device as they are.
            let place = if faster == 0.0 { place.round() } else { place };
            self.goes(self.reach, Some(place), by);
        }
    }

    /// The sample for this time.
    fn sample(&self, heard: &Heard, time: f64, around: &mut Vec<[f32; 2]>) -> [f32; 2] {
        // The times are counted from the first sample of a tick on, and rounded.
        let way = self.ways.iter().rposition(|way| way.from <= time + 1e-7);
        way.map_or([0.0; 2], |way| self.fades(heard, way, time, around))
    }

    /// The sample for this time on the way of this number: it fades in, over what was heard before.
    fn fades(&self, heard: &Heard, k: usize, time: f64, around: &mut Vec<[f32; 2]>) -> [f32; 2] {
        let way = &self.ways[k];
        let new = self.on(heard, way, time, around);
        let part = ((time - way.from) / FADE) as f32;
        if part >= 1.0 {
            return new;
        }
        let before = match k {
            0 => [0.0; 2],
            _ => self.fades(heard, k - 1, time, around),
        };
        let part = part.max(0.0);
        std::array::from_fn(|k| before[k] + (new[k] - before[k]) * part)
    }

    /// What belongs to this time on this way.
    fn on(&self, heard: &Heard, way: &Way, time: f64, around: &mut Vec<[f32; 2]>) -> [f32; 2] {
        let Some(place) = way.at(time) else {
            return way.holds;
        };
        // For the same rate or a higher one a sample of the device stays as it is; for a lower one what is too high for that
        // is taken out of it.
        if self.kernel.keeps && (place - place.round()).abs() < 1e-4 {
            return heard.near(place.round() as i64);
        }
        let first = place.floor() as i64 + 1 - self.kernel.half as i64;
        around.clear();
        around.extend((first..first + 2 * self.kernel.half as i64).map(|k| heard.near(k)));
        self.kernel.at(around, place - place.floor())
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
                let count = (until.ceil() as usize).saturating_sub(self.asked);
                let count = count.div_ceil(block) * block;
                if count == 0 {
                    continue;
                }
                let at = self.asked as f64 / f64::from(rate);
                let samples = self.later.samples(at, count, self.island, self.at_once);
                assert_eq!(samples.len(), count);
                let again = self.later.samples(at, count, self.island, self.at_once);
                assert!(samples == again, "asked again");
                self.asked += count;
                self.heard.extend(samples);
            }
        }

        fn left(&self) -> Vec<f32> {
            self.heard.iter().map(|sides| sides[0]).collect()
        }

        fn ear(&self) -> &Ear {
            &self.later.ears[&self.island]
        }

        /// How much later than the device what it hears is, in seconds, by the clock of the device.
        fn late(&self) -> f64 {
            let ear = self.ear();
            let last = ear.ways.back().unwrap().at(ear.reach).unwrap();
            (self.later.heard.count() - last) / self.later.heard.rate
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
            let ways = &plays.ear().ways;
            let jumps = ways.iter().zip(ways.iter().skip(1)).map(|(before, next)| {
                let goes_on = before.at(next.from).expect("it is heard");
                (next.at(next.from).expect("it is heard") - goes_on).abs()
            });
            assert!(jumps.fold(0.0, f64::max) <= 0.5);
            assert!(plays.late() < 0.045, "{drift}: {}", plays.late());
        }
    }

    #[test]
    fn in_the_end_the_samples_are_as_they_are() {
        let mut plays = Plays::of(48_000, 480, (48_000, 256));
        // At first the ticks are up to 20 ms late, later no more.
        plays.ticks(240, |k| (k % 5) as f64 * 0.005, |k| k as f32);
        plays.ticks(3_600, |_| 0.0, |k| k as f32);
        let turned = plays.ear().ways.back().unwrap().from;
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

    /// Where it goes another way before it has quite come over to the last one, it goes on from what is heard there.
    #[test]
    fn ways_close_behind_each_other_are_heard_as_no_stroke() {
        let mut later = Later::of(48_000);
        let hears = sine(200.0, 48_000.0);
        let all: Vec<[f32; 2]> = (0..9_600).map(|k| [hears(k); 2]).collect();
        later.hears(&all);
        let mut ear = Ear::of(&later.heard, 48_000);
        for (from, place) in [
            (0.0, 480),
            (0.02, 1_560),
            (0.021, 1_480),
            (0.021, 1_700),
            (0.0235, 1_500),
        ] {
            ear.goes(from, Some(f64::from(place)), 48_000.0);
        }
        let times = (480..2_400).map(|k| f64::from(k) / 48_000.0);
        let left: Vec<f32> = times
            .map(|time| ear.sample(&later.heard, time, &mut Vec::new())[0])
            .collect();
        let most = (2.0 * PI * 200.0 / 48_000.0) as f32 + 2.0 / 240.0;
        assert!(step(&left) <= most, "{}", step(&left));
        assert!(left.iter().any(|of| *of > 0.999));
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
        let late = plays.late();
        assert!((0.0..0.5).contains(&late), "{late}");
        let most = (2.0 * PI * 200.0 / 48_000.0) as f32 + 2.0 / 240.0;
        assert!(step(&plays.left()[9_600..]) <= most * 1.01);
    }

    /// What was heard before the pause does not come again.
    #[test]
    fn after_a_pause_it_begins_with_what_is_heard_then() {
        for pause in [20, 60, 1_500] {
            let mut plays = Plays::of(48_000, 480, (48_000, 256));
            plays.ticks(240, |_| 0.0, sine(200.0, 48_000.0));
            // What the device would have heard in the pause it does not bring either.
            let (gone, came) = (plays.ticks, plays.came);
            plays.ticks(pause, |k| (gone as f64 - k as f64) / SHOW, |_| 0.0);
            plays.came = (plays.ticks as f64 / SHOW * 48_000.0) as usize / 480 * 480;
            plays.ticks(240, |_| 0.0, |_| 0.0);
            assert!(plays.came > came);
            let left = plays.left();
            let end = left.iter().rposition(|of| *of != 0.0).unwrap();
            let silent =
                gone as f64 / SHOW + WAITS + 2.0 * 0.01 + 2.0 * (1.0 / SHOW + 256.0 / 48_000.0);
            assert!((end as f64) < (silent + FADE) * 48_000.0, "{pause}: {end}");
            let most = (2.0 * PI * 200.0 / 48_000.0) as f32 + 2.0 / 240.0;
            assert!(step(&left[9_600..]) <= most * 1.01, "{pause}");
        }
    }

    /// Nor does an island hear it that begins in the pause.
    #[test]
    fn who_begins_in_a_pause_hears_nothing_from_before() {
        for block in [64, 1_024] {
            let mut later = Later::of(48_000);
            later.hears(&[[0.9; 2]; 48_000]);
            let mut left = Vec::new();
            for tick in 0..240_u32 {
                // It comes 100 ticks after the island has begun.
                let new = if tick < 100 { 0 } else { 400 };
                later.hears(&vec![[0.1; 2]; new]);
                let count = ((tick as usize + 1) * 400).saturating_sub(left.len());
                let count = count.div_ceil(block) * block;
                let at = 1.0 + left.len() as f64 / 48_000.0;
                let samples = later.samples(at, count, (48_000, block), 400);
                left.extend(samples.iter().map(|sides| sides[0]));
            }
            let most = left.iter().copied().fold(0.0, f32::max);
            assert!(most < 0.1001, "{block}: {most}");
            assert!((left[left.len() - 1] - 0.1).abs() < 1e-4);
        }
    }

    /// A program that hangs for long and catches up slowly needs what is there still.
    #[test]
    fn who_catches_up_misses_nothing() {
        for pace in [0.02, 0.1, 0.5] {
            let mut plays = Plays::of(8_000, 80, (8_000, 64));
            plays.ticks(240, |_| 0.0, |k| k as f32);
            let hangs = |k: u64| (4.0 - (k - 240) as f64 / SHOW * pace).max(0.0);
            plays.ticks((5.0 / pace * SHOW) as u64, hangs, |k| k as f32);
            let left = &plays.left()[1_600..];
            // It neither jumps nor falls back; at 2 million a number has eight steps to the next.
            let far = left.windows(2).map(|two| (two[1] - two[0] - 1.0).abs());
            let far = far.fold(0.0, f32::max);
            assert!(far <= 0.25, "{pace}: {far}");
            assert!(plays.late() < 0.045, "{pace}: {}", plays.late());
        }
    }

    /// What it has kept no longer cannot fade out either.
    #[test]
    fn who_hangs_longer_than_it_keeps_goes_on_without_a_stroke() {
        let mut plays = Plays::of(8_000, 80, (8_000, 64));
        plays.ticks(240, |_| 0.0, sine(40.0, 8_000.0));
        let hangs = |k: u64| (KEEPS + 2.0 - (k - 240) as f64 / SHOW).max(0.0);
        plays.ticks(1_800, hangs, sine(40.0, 8_000.0));
        let most = (2.0 * PI * 40.0 / 8_000.0) as f32 + 2.0 / 40.0;
        assert!(step(&plays.left()[1_600..]) <= most * 1.01);
        assert!(plays.late() < 0.045, "{}", plays.late());
    }

    #[test]
    fn an_island_with_few_samples_hears_too() {
        for island in [(4_800, 32), (480, 4), (60, 1), (8, 1), (1, 1), (1, 10)] {
            let mut plays = Plays::of(48_000, 480, island);
            plays.ticks(if island.1 == 10 { 3_600 } else { 600 }, |_| 0.0, |_| 0.5);
            let left = plays.left();
            let last = left[left.len() - 1];
            assert!((last - 0.5).abs() < 1e-4, "{island:?}: {last}");
        }
    }

    /// One that computes many samples at once makes the others no later, and each hears without a stroke.
    #[test]
    fn two_islands_hear_beside_each_other() {
        let hears = sine(200.0, 48_000.0);
        let islands = [(48_000, 32), (48_000, 1_024), (48_000, 32)];
        let mut alone = Later::of(48_000);
        let mut later = Later::of(48_000);
        let mut heard = [const { Vec::new() }; 4];
        let mut came = 0;
        for tick in 0..960 {
            // Now and then a bundle comes some ticks late.
            let late = if tick % 240 > 230 { tick % 10 } else { 0 };
            let until = ((tick - late) * 400).max(came);
            let new: Vec<[f32; 2]> = (came..until).map(|k| [hears(k), 0.0]).collect();
            came = until;
            alone.hears(&new);
            later.hears(&new);
            for (k, heard) in heard.iter_mut().enumerate() {
                let (of, island) = match k {
                    3 => (&mut alone, islands[0]),
                    _ => (&mut later, islands[k]),
                };
                let count = ((tick + 1) * 400_usize).saturating_sub(heard.len());
                let count = count.div_ceil(island.1) * island.1;
                let at = heard.len() as f64 / 48_000.0;
                heard.extend(of.samples(at, count, island, 400));
            }
        }
        let [a, b, c, d] = heard.map(|of| of.iter().map(|sides| sides[0]).collect::<Vec<f32>>());
        assert!(a == c, "with the same block they hear the same");
        assert!(a == d, "one with another block changes nothing");
        let most = (2.0 * PI * 200.0 / 48_000.0) as f32 + 2.0 / 240.0;
        for left in [a, b] {
            assert!(
                step(&left[9_600..]) <= most * 1.01,
                "{}",
                step(&left[9_600..])
            );
            assert!(left[left.len() - 48_000..].iter().any(|of| *of > 0.999));
        }
    }
}
