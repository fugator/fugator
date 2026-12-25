//! The clock of the computer, as a program that plays follows it: a line of the script sets the wall clock with the
//! first tick, and again where the two have come apart or the computer is in another time zone (ADR-0133 sentence 1).
//! So the recording holds all that the program sees of it (ZS-10).

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::{Zone, computer};
use crate::play::begins_at;

/// The word of a line that sets the wall clock (`74-time`).
pub(crate) const WORD: &str = "wall-clock";

/// So many microseconds the wall clock of the program and the one of the computer may lie apart, which is about a
/// tick of `main`.
const APART: i64 = 20_000;

/// The computer says its zone again after this time. On Windows a program of its own does.
const EVERY: Duration = Duration::from_secs(if cfg!(windows) { 60 } else { 1 });

/// Whether what a program gives can rest on the wall clock: only one that writes one of these names has a value of it.
pub(crate) fn is_read_by(text: &str) -> bool {
    ["wall-", "WallTime"].iter().any(|name| text.contains(name))
}

/// The clock of the computer beside a performance.
pub(crate) struct Follows {
    /// The zones that the computer says, or why it says none.
    zones: Receiver<Result<Zone, String>>,
    zone: Option<Zone>,
    /// Whether the last line that set the clock named another one.
    is_new: bool,
    /// The tick of `show` and the point of the last line that set the clock.
    set: Option<(u64, i64)>,
    /// Once this is gone no one looks for the zone any more.
    _looks: Sender<()>,
}

impl Follows {
    /// From now on something looks for the zone of the computer.
    pub(crate) fn begin() -> Follows {
        let (says, zones) = channel();
        let (looks, is_over) = channel();
        std::thread::spawn(move || {
            let mut last = None;
            loop {
                let zone = computer::zone();
                if last.as_ref() != Some(&zone) {
                    last = Some(zone.clone());
                    if says.send(zone).is_err() {
                        return;
                    }
                }
                if is_over.recv_timeout(EVERY) != Err(RecvTimeoutError::Timeout) {
                    return;
                }
            }
        });
        Follows {
            zones,
            zone: None,
            is_new: false,
            set: None,
            _looks: looks,
        }
    }

    /// What the line says that sets the wall clock with tick `k` of `show`, if one is to, where the run has begun at
    /// this moment; or why the computer says no zone.
    pub(crate) fn line(&mut self, k: u64, begun: Instant) -> Option<Result<String, String>> {
        // The first time it waits until the computer has said it.
        let first = match self.zone {
            None => self.zones.recv().ok(),
            Some(_) => None,
        };
        for zone in first.into_iter().chain(self.zones.try_iter()) {
            match zone {
                Ok(zone) => {
                    self.is_new = true;
                    self.zone = Some(zone);
                }
                // One that is known stays.
                Err(_) if self.zone.is_some() => {}
                Err(reason) => return Some(Err(reason)),
            }
        }
        let zone = self.zone.as_ref()?;
        let begins = begun + begins_at(k);
        let shows = point_at(begins);
        let is_apart = |(from, micros): (u64, i64)| {
            let since = begins_at(k).saturating_sub(begins_at(from));
            let goes_on = micros.saturating_add(micros_of(since));
            // One that was read late is no other one.
            shows.is_some_and(|shows| goes_on.abs_diff(shows) > APART.unsigned_abs())
        };
        if !self.is_new && !self.set.is_none_or(is_apart) {
            return None;
        }
        let shows = shows?;
        (self.is_new, self.set) = (false, Some((k, shows)));
        Some(Ok(format!("{WORD} {}", zone.line(shows))))
    }
}

fn micros_of(of: Duration) -> i64 {
    of.as_micros().try_into().unwrap_or(i64::MAX)
}

/// The point that the clock of the computer shows at this moment, which lies close by. None where the computer was
/// busy with something else while this looked at the clock.
fn point_at(moment: Instant) -> Option<i64> {
    let before = Instant::now();
    let shows = SystemTime::now();
    if before.elapsed() > Duration::from_millis(1) {
        return None;
    }
    let between = |from: Instant, to: Instant| micros_of(to.saturating_duration_since(from));
    let since = between(moment, before) - between(before, moment);
    let shows = match shows.duration_since(UNIX_EPOCH) {
        Ok(since) => micros_of(since),
        Err(before) => -micros_of(before.duration()),
    };
    Some(shows.saturating_sub(since))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: Duration = Duration::from_secs(1);

    /// A clock of a computer that is in these zones, one after the other.
    fn follows() -> (Sender<Result<Zone, String>>, Follows) {
        let (says, zones) = channel();
        let (looks, _) = channel();
        let follows = Follows {
            zones,
            zone: None,
            is_new: false,
            set: None,
            _looks: looks,
        };
        (says, follows)
    }

    /// The line of a tick that sets the clock. A computer that is busy with something else may need several.
    fn set(
        follows: &mut Follows,
        ticks: &mut impl Iterator<Item = u64>,
        begun: Instant,
    ) -> (i64, Zone) {
        let line = ticks.find_map(|k| follows.line(k, begun)).unwrap().unwrap();
        Zone::read(line.strip_prefix(WORD).unwrap()).unwrap()
    }

    /// It is set with the first tick, and again only where something has changed.
    #[test]
    fn a_line_comes_where_the_clocks_come_apart() {
        let (says, mut follows) = follows();
        let mut ticks = 0..;
        says.send(Ok(Zone::fixed(3600))).unwrap();
        let begun = Instant::now();
        let now = || micros_of(SystemTime::now().duration_since(UNIX_EPOCH).unwrap());
        let before = now();
        let (shows, zone) = set(&mut follows, &mut ticks, begun);
        assert_eq!(zone, Zone::fixed(3600));
        assert!((before - APART..now() + micros_of(SECOND)).contains(&shows));
        // The run goes on, however late a tick is.
        for k in ticks.by_ref().take(100) {
            assert_eq!(follows.line(k, begun), None);
        }
        // The computer is somewhere else, and says a zone no more, which changes nothing.
        says.send(Ok(Zone::fixed(-7200))).unwrap();
        assert_eq!(set(&mut follows, &mut ticks, begun).1, Zone::fixed(-7200));
        says.send(Err("no zone".to_string())).unwrap();
        assert_eq!(follows.line(ticks.next().unwrap(), begun), None);
        // To a run that begins a second later the clock of the computer shows more with the same tick.
        let (from, stood) = follows.set.unwrap();
        let begun = begun + SECOND;
        let (shows, _) = set(&mut follows, &mut ticks, begun);
        let since = micros_of(begins_at(follows.set.unwrap().0) - begins_at(from));
        let more = shows - stood - since;
        assert!(more.abs_diff(micros_of(SECOND)) < 100_000, "{more}");
        assert_eq!(follows.line(ticks.next().unwrap(), begun), None);
    }

    #[test]
    fn a_computer_may_say_no_zone() {
        let (says, mut follows) = follows();
        says.send(Err("no zone".to_string())).unwrap();
        assert_eq!(
            follows.line(0, Instant::now()),
            Some(Err("no zone".to_string()))
        );
    }

    /// The names of the library that give a point of the wall clock, and a name of the program that has nothing to do
    /// with it.
    #[test]
    fn a_program_that_reads_the_clock_names_it() {
        for text in [
            "wall-clock.time.hour",
            "(wall-time 2026-12-24 8:00)",
            "(x (Events WallTime))",
        ] {
            assert!(is_read_by(text), "{text}");
        }
        assert!(!is_read_by("(let [wand 1 clock time] wand)"));
    }
}
