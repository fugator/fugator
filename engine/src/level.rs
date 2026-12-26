//! How loud it is at a microphone (DEVICE-18, DEVICE-19).

use std::collections::VecDeque;
use std::time::Duration;

/// How many ticks `show` has in a second.
const TICKS: u32 = 120;
/// Ticks that come late and catch up within this time each have their share; behind that the level is to be of now again.
const LATE: Duration = Duration::from_secs(4);

/// Divides what a microphone hears among the ticks of `show`. A device hands on many samples at once, and not in the
/// clock of the ticks: of those that come every ten milliseconds, one tick in six would find none. So as many wait as
/// come at once, and each tick takes its share of a second, also one that comes late.
pub(crate) struct Level {
    /// Samples in a second.
    rate: u32,
    /// The part of a sample that the ticks so far have left over, in parts of `TICKS`.
    rest: u32,
    waiting: VecDeque<[f32; 2]>,
    /// Whether enough of them wait.
    is_running: bool,
    /// The fewest that a tick has left behind since this time.
    fewest: usize,
    since: Duration,
}

impl Level {
    pub(crate) fn of(rate: u32) -> Level {
        Level {
            rate,
            rest: 0,
            waiting: VecDeque::new(),
            is_running: false,
            fewest: usize::MAX,
            since: Duration::ZERO,
        }
    }

    /// The level in the next tick, which is computed at this time, after these samples have come, of which so many come at
    /// once; none as long as there is nothing to measure.
    pub(crate) fn of_a_tick(
        &mut self,
        came: Vec<[f32; 2]>,
        at_once: usize,
        now: Duration,
    ) -> Option<f32> {
        self.waiting.extend(came);
        self.rest += self.rate;
        let share = (self.rest / TICKS) as usize;
        self.rest %= TICKS;
        let waits = self.waiting.len();
        self.is_running |= waits >= share + at_once;
        if !self.is_running {
            return None;
        }
        let mut takes = match share < waits {
            true => share,
            // The device is slower than its rate or late: something is left for the next tick.
            false => waits.div_ceil(2),
        };
        if now.saturating_sub(self.since) > LATE {
            // More than has to wait did so all the time: the device is faster than its rate, or the program too slow.
            takes += self.fewest.saturating_sub(at_once).min(waits - takes);
            (self.fewest, self.since) = (usize::MAX, now);
        }
        self.fewest = self.fewest.min(waits - takes);
        self.is_running = takes > 0;
        loud(self.waiting.drain(..takes))
    }
}

/// The root of the mean of the squares, at the loudest channel; none without a sample and where one is not finite
/// (DEVICE-41).
fn loud(samples: impl ExactSizeIterator<Item = [f32; 2]>) -> Option<f32> {
    let count = samples.len() as f64;
    let sums = samples.fold([0.0; 2], |sums: [f64; 2], sample| {
        [0, 1].map(|k| sums[k] + f64::from(sample[k]).powi(2))
    });
    let [left, right] = sums.map(|sum| (sum / count).sqrt() as f32);
    (left.is_finite() && right.is_finite()).then_some(left.max(right))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The levels of so many ticks at a device that hands on so many samples at once, each of them what `sample` gives.
    /// It gives them in a clock that goes `pace` times as fast as that of the ticks, and tick `k` is computed when tick
    /// `is_at(k)` should begin.
    fn levels(
        ticks: usize,
        (rate, at_once, pace): (usize, usize, f64),
        sample: impl Fn(usize) -> [f32; 2],
        is_at: impl Fn(usize) -> usize,
    ) -> Vec<Option<f32>> {
        let mut level = Level::of(rate as u32);
        let mut from = 0;
        let levels = (1..=ticks).map(|k| {
            let until = (is_at(k) * rate) as f64 / 120.0 * pace;
            let until = until as usize / at_once * at_once;
            let came = (from..until).map(&sample).collect();
            from = until;
            let now = Duration::from_secs(1) * is_at(k) as u32 / TICKS;
            level.of_a_tick(came, at_once, now)
        });
        levels.collect()
    }

    /// Whether each tick has a level once it has begun, and how many ticks that takes.
    fn begins(levels: &[Option<f32>]) -> Option<usize> {
        let begins = levels.iter().position(Option::is_some)?;
        levels[begins..]
            .iter()
            .all(Option::is_some)
            .then_some(begins)
    }

    /// DEVICE-19: once it has begun, each tick has a level, however many samples a device hands on at once, and also where
    /// its clock is not that of the ticks.
    #[test]
    fn each_tick_has_a_level() {
        for rate in [8_000, 44_100, 48_000] {
            for at_once in [1, 480, 4096] {
                for pace in [0.99, 0.9999, 1.0, 1.01] {
                    let of = (rate, at_once, pace);
                    let levels = levels(2400, of, |_| [0.25, 0.25], |k| k);
                    // Not later than two of what comes at once, and three ticks.
                    let latest = 2 * at_once * 120 / rate + 3;
                    assert!(begins(&levels).is_some_and(|of| of <= latest), "{of:?}");
                    assert!(levels.iter().flatten().all(|of| *of == 0.25), "{of:?}");
                }
            }
        }
    }

    /// DEVICE-19: also a tick that comes late has a level, and those that catch up behind it.
    #[test]
    fn a_late_tick_has_a_level_too() {
        for late in [1, 2, 5, 60, 600] {
            let levels = levels(
                1200,
                (48_000, 480, 1.0),
                |_| [0.5, 0.25],
                |k| {
                    if (300..300 + late).contains(&k) {
                        300 + late
                    } else {
                        k
                    }
                },
            );
            assert!(begins(&levels).is_some(), "{late}");
        }
    }

    /// DEVICE-18: a sample counts for one value, not for two and not for none.
    #[test]
    fn each_sample_counts_once() {
        // One loud sample among silent ones.
        for loud in [5000, 5399, 5400, 7777] {
            for pace in [0.99, 1.0, 1.01] {
                let one = |k| [f32::from(k == loud), 0.0];
                let levels = levels(2400, (48_000, 480, pace), one, |k| k);
                let heard = levels.iter().flatten().filter(|of| **of > 0.0);
                assert_eq!(heard.count(), 1, "{loud} {pace}");
            }
        }
    }

    /// The level is as near to what sounds after ticks that came late, and with a device that is a little faster, as with
    /// one that is in time.
    #[test]
    fn nothing_stays_behind() {
        let hears = |pace, is_at: fn(usize) -> usize| {
            let begins = (48_000.0 * 25.0 * pace) as usize;
            let steps = |k| [0.0, f32::from(k >= begins)];
            let levels = levels(3600, (48_000, 480, pace), steps, is_at);
            levels.iter().position(|of| *of == Some(1.0)).unwrap()
        };
        let in_time = hears(1.0, |k| k);
        for (pace, is_at) in [
            (1.0, (|k| k.max(720)) as fn(usize) -> usize),
            (1.001, |k| k),
            (0.999, |k| k),
            (1.0, |k| k.max((k / 1000) * 1000 + 30)),
        ] {
            let after = hears(pace, is_at);
            assert!(in_time.abs_diff(after) <= 4, "{pace}: {in_time} {after}");
        }
    }

    /// Where nothing comes any more there is no level, and when it does again there is one in each tick.
    #[test]
    fn a_device_that_stops_has_no_level() {
        let levels = levels(
            600,
            (48_000, 480, 1.0),
            |_| [0.5; 2],
            |k| if k < 300 { k.min(200) } else { k },
        );
        assert_eq!(levels[250], None);
        assert!(begins(&levels[300..]).is_some());
    }

    /// DEVICE-18: the loudest channel counts. DEVICE-41: what is not finite is no level.
    #[test]
    fn the_loudest_channel_counts() {
        let of = |sample: [f32; 2]| loud([sample; 3].into_iter());
        assert_eq!(of([0.5, 0.25]), of([0.25, 0.5]));
        assert_eq!(of([0.5, 0.25]), of([0.5, 0.5]));
        assert_eq!(of([-0.5, 0.0]), of([0.5, 0.0]));
        assert_eq!(of([f32::NAN, 0.0]), None);
        assert_eq!(of([0.0, f32::INFINITY]), None);
        assert_eq!(loud([].into_iter()), None);
    }
}
