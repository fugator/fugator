//! A channel of a sound input on which a timecode comes, and when each of its samples was heard.

use std::time::{Duration, Instant};

use fugator::media::{Heard, Line};
use fugator::named::Named;

use crate::microphone::{Open, opens};

/// How much later than expected samples come where some before them were lost.
const LOST: f64 = 0.03;
/// For how long the shortest way of a sample counts.
const COUNTS: Duration = Duration::from_secs(1);

/// Opens this channel, counted from 0. The device goes at the rate that it has, as with macOS another one would hold for
/// all that is open on it.
pub(crate) fn follows(named: Option<&Named>, channel: u32) -> Result<Box<dyn Line>, String> {
    let channel = u16::try_from(channel).unwrap_or(u16::MAX);
    let open = opens(named, channel.saturating_add(1), None, [channel; 2])?;
    let steady = Steady::of(open.rate);
    Ok(Box::new(Followed { open, steady }))
}

struct Followed {
    open: Open,
    steady: Steady,
}

impl Line for Followed {
    fn says(&self) -> String {
        self.open.says.clone()
    }

    fn rate(&self) -> u32 {
        self.open.rate
    }

    fn hears(&mut self) -> Vec<Heard> {
        let heard = self.open.heard.try_iter();
        let heard = heard.map(|(samples, came)| Heard {
            ended: self.steady.ended(samples.len(), came),
            samples: samples.into_iter().map(|[of, _]| of).collect(),
        });
        heard.collect()
    }

    fn problem(&mut self) -> Option<String> {
        self.open.problem()
    }
}

/// When samples were heard. The system gives them now a little earlier and now a little later, but the device hears them
/// evenly: so each of them counts as if it had come as fast as the fastest of the last time. Where the system had no time
/// for them and lost some, that begins anew.
struct Steady {
    rate: f64,
    /// When the first one would have been heard, and how many there were.
    begun: Option<Instant>,
    count: u64,
    /// By how much the fastest was later than that, in seconds: now, and in the time before.
    least: [f64; 2],
    since: Instant,
    /// When the last ones came, and whether they were as late as if some had been lost.
    last: Option<(Instant, bool)>,
}

impl Steady {
    fn of(rate: u32) -> Steady {
        Steady {
            rate: rate.max(1).into(),
            begun: None,
            count: 0,
            least: [f64::INFINITY; 2],
            since: Instant::now(),
            last: None,
        }
    }

    /// When the last of so many samples was heard, which have come now.
    fn ended(&mut self, count: usize, came: Instant) -> Instant {
        self.count += count as u64;
        let begun = *self.begun.get_or_insert(came);
        let lies = self.count as f64 / self.rate;
        let late = came.saturating_duration_since(begun).as_secs_f64() - lies;
        if came.saturating_duration_since(self.since) > COUNTS {
            // Its clock does not go as ours, and some may have been lost.
            self.least = [f64::INFINITY, self.least[0]];
            self.since = came;
        }
        let is_late = late - self.least[0].min(self.least[1]) > LOST;
        let last = self.last.replace((came, is_late));
        // Those that only had to wait come at once, one behind the other.
        let half = Duration::from_secs_f64(count as f64 / self.rate / 2.0);
        if is_late && last.is_some_and(|(last, was_late)| was_late && came - last > half) {
            self.least = [f64::INFINITY; 2];
        }
        self.least[0] = self.least[0].min(late);
        let on_its_way = late - self.least[0].min(self.least[1]);
        let on_its_way = Duration::try_from_secs_f64(on_its_way).unwrap_or_default();
        came.checked_sub(on_its_way).unwrap_or(came)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The times of blocks that come late in turn, counted in seconds.
    fn ended(rate: f64, late: impl Fn(u32) -> f64) -> Vec<f64> {
        let begun = Instant::now();
        let mut steady = Steady::of(48_000);
        let mut at = 0.0;
        let ended = (0..3000).map(|k| {
            at += 480.0 / rate;
            let came = begun + Duration::from_secs_f64(at + late(k));
            let ended = steady.ended(480, came);
            ended.saturating_duration_since(begun).as_secs_f64() - at
        });
        ended.collect()
    }

    /// TC-02: the time of a picture does not tremble with what the system does beside it, also where the clock of the
    /// device goes otherwise than that of the computer.
    #[test]
    fn samples_are_heard_evenly() {
        let late = |k: u32| f64::from(k * 7919 % 13) / 1000.0;
        for rate in [48_000.0, 48_010.0, 47_990.0] {
            for off in ended(rate, late).into_iter().skip(20) {
                // In two seconds these clocks part by less than half a millisecond.
                assert!(off.abs() < 0.0005, "{rate}: {off}");
            }
        }
    }

    /// TC-17: after samples were lost their time is right again with the second block, and where some only had to wait it
    /// stays right.
    #[test]
    fn lost_samples_are_noticed() {
        let begun = Instant::now();
        for pause in [0.05, 0.1, 0.5, 2.0] {
            for is_lost in [true, false] {
                let mut steady = Steady::of(48_000);
                for k in 0..600_u32 {
                    let mut heard = f64::from(k + 1) / 100.0;
                    let mut came = heard;
                    if is_lost && k >= 300 {
                        heard += pause;
                        came = heard;
                    } else if k >= 300 {
                        came = heard.max(3.0 + pause);
                    }
                    let ended = steady.ended(480, begun + Duration::from_secs_f64(came));
                    let off = ended.saturating_duration_since(begun).as_secs_f64() - heard;
                    if k != 300 || !is_lost {
                        assert!(off.abs() < 0.0001, "{pause} {is_lost} {k}: {off}");
                    }
                }
            }
        }
    }
}
