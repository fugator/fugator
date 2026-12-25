//! How loud it is at a microphone (DEVICE-18, DEVICE-19).

use std::collections::VecDeque;

/// How many ticks `show` has in a second.
const TICKS: u32 = 120;

/// Divides what a microphone hears among the ticks of `show`. A device hands on many samples at once, and not in the
/// clock of the ticks: of those that come every ten milliseconds, one tick in six would find none. So as many wait as
/// come at once, and each tick takes its share of a second.
pub(crate) struct Level {
    /// Samples in a second.
    rate: u32,
    /// The part of a sample that the ticks so far have left over, in parts of `TICKS`.
    rest: u32,
    waiting: VecDeque<[f32; 2]>,
    /// Whether enough of them wait.
    is_running: bool,
}

impl Level {
    pub(crate) fn of(rate: u32) -> Level {
        Level {
            rate,
            rest: 0,
            waiting: VecDeque::new(),
            is_running: false,
        }
    }

    /// The level in the next tick, after these samples have come, of which so many come at once; none as long as there is
    /// nothing to measure.
    pub(crate) fn of_a_tick(&mut self, came: Vec<[f32; 2]>, at_once: usize) -> Option<f32> {
        self.waiting.extend(came);
        self.rest += self.rate;
        let share = (self.rest / TICKS) as usize;
        self.rest %= TICKS;
        let waits = self.waiting.len();
        self.is_running |= waits >= share + at_once;
        if !self.is_running {
            return None;
        }
        // Where the ticks were late or the device is faster than its rate, one tick takes what is too much.
        let takes = match waits > share + 3 * at_once {
            true => waits - at_once,
            false => share.min(waits),
        };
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
    /// In each tick that `is_late` names, the engine does not ask.
    fn levels(
        ticks: usize,
        rate: usize,
        at_once: usize,
        sample: impl Fn(usize) -> [f32; 2],
        is_late: impl Fn(usize) -> bool,
    ) -> Vec<Option<f32>> {
        let mut level = Level::of(rate as u32);
        let mut from = 0;
        let asked = (1..=ticks).filter(|&k| !is_late(k));
        let levels = asked.map(|k| {
            let until = k * rate / 120 / at_once * at_once;
            let came = (from..until).map(&sample).collect();
            from = until;
            level.of_a_tick(came, at_once)
        });
        levels.collect()
    }

    /// DEVICE-19: once it has begun, each tick has a level, however many samples a device hands on at once.
    #[test]
    fn each_tick_has_a_level() {
        for rate in [8_000, 44_100, 48_000, 96_000] {
            for at_once in [1, 64, 441, 480, 1024, 4096] {
                let levels = levels(1200, rate, at_once, |_| [0.25, 0.25], |_| false);
                let begins = levels.iter().position(Option::is_some).unwrap();
                // Not later than two of what comes at once, and two ticks.
                let latest = 2 * at_once * 120 / rate + 3;
                assert!(begins <= latest, "{rate} {at_once}: {begins}");
                assert!(
                    levels[begins..].iter().all(|of| *of == Some(0.25)),
                    "{rate} {at_once}"
                );
            }
        }
    }

    /// DEVICE-18: a sample counts for one value, not for two and not for none.
    #[test]
    fn each_sample_counts_once() {
        // One loud sample among silent ones.
        for loud in [5000, 5399, 5400, 7777] {
            let one = |k| if k == loud { [1.0, 0.0] } else { [0.0, 0.0] };
            let levels = levels(240, 48_000, 480, one, |_| false);
            let heard: Vec<f32> = levels
                .into_iter()
                .flatten()
                .filter(|of| *of > 0.0)
                .collect();
            assert_eq!(heard.len(), 1, "{loud}");
        }
    }

    /// After ticks that came late, the level is again as near to what sounds as before.
    #[test]
    fn a_late_tick_leaves_nothing_behind() {
        let begins = 48_000;
        let steps = |k| if k < begins { [0.0; 2] } else { [0.0, 0.5] };
        let hears = |is_late: fn(usize) -> bool| {
            let levels = levels(240, 48_000, 480, steps, is_late);
            levels
                .iter()
                .rev()
                .take_while(|of| **of == Some(0.5))
                .count()
        };
        let in_time = hears(|_| false);
        let after_late_ones = hears(|k| (60..90).contains(&k));
        assert!(in_time.abs_diff(after_late_ones) <= 2);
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
