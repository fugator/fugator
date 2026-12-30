//! A channel of a sound input on which a timecode comes, and when each of its samples was heard.

use std::time::{Duration, Instant};

use fugator::media::{Heard, Line};
use fugator::named::Named;

use crate::microphone::{Open, opens};

/// How many samples it hears in a second, if one may choose.
const RATE: u32 = 48_000;
/// For how long the shortest way of a sample counts.
const COUNTS: Duration = Duration::from_secs(1);

/// Opens this channel, counted from 0.
pub(crate) fn follows(named: Option<&Named>, channel: u32) -> Result<Box<dyn Line>, String> {
    let channel = u16::try_from(channel).unwrap_or(u16::MAX);
    let open = opens(named, channel.saturating_add(1), RATE, [channel; 2])?;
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
/// evenly: so each of them counts as if it had come as fast as the fastest of the last time.
struct Steady {
    rate: f64,
    /// When the first one would have been heard, and how many there were.
    begun: Option<Instant>,
    count: u64,
    /// By how much the fastest was later than that, in seconds: now, and in the time before.
    least: [f64; 2],
    since: Instant,
}

impl Steady {
    fn of(rate: u32) -> Steady {
        Steady {
            rate: rate.max(1).into(),
            begun: None,
            count: 0,
            least: [f64::INFINITY; 2],
            since: Instant::now(),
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
    fn ended(rate: f64, late: impl Fn(u32) -> f64, lost: impl Fn(u32) -> usize) -> Vec<f64> {
        let begun = Instant::now();
        let mut steady = Steady::of(48_000);
        let mut at = 0.0;
        let ended = (0..3000).map(|k| {
            at += 480.0 / rate;
            let came = begun + Duration::from_secs_f64(at + late(k));
            let ended = steady.ended(480 - lost(k), came);
            ended.saturating_duration_since(begun).as_secs_f64() - at
        });
        ended.collect()
    }

    /// TC-02: the time of a picture does not tremble with what the system does beside it, also where the clock of the
    /// device goes otherwise than that of the computer, and after samples were lost.
    #[test]
    fn samples_are_heard_evenly() {
        let late = |k: u32| f64::from(k * 7919 % 13) / 1000.0;
        for rate in [48_000.0, 48_010.0, 47_990.0] {
            for off in ended(rate, late, |_| 0).into_iter().skip(20) {
                // In two seconds these clocks part by less than half a millisecond.
                assert!(off.abs() < 0.0005, "{rate}: {off}");
            }
        }
        let lost = |k: u32| if k == 1000 { 400 } else { 0 };
        let after = &ended(48_000.0, late, lost)[1000 + 210..];
        assert!(after.iter().all(|off| off.abs() < 0.0005));
    }
}
