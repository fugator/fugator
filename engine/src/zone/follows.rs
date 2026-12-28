//! The clock of the computer, as a program that plays follows it: a line of the script sets the wall clock with the
//! first tick, and again where the two have come apart or the computer is in another time zone (ADR-0133 sentence 1).
//! So the recording holds all that the program sees of it (ZS-10).

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant, SystemTime};

use super::{Zone, computer, micros_of, point_of};
use crate::module::{without_a_prefix, without_fields};
use crate::play::begins_at;
use crate::read::read;

/// The word of a line that sets the wall clock (`74-time`).
pub(crate) const WORD: &str = "wall-clock";

/// So many microseconds the wall clock of the program and the one of the computer may lie apart, which is about a
/// tick of `main`.
const APART: i64 = 20_000;

/// The computer says its zone again after this time. On Windows a program of its own does.
const EVERY: Duration = Duration::from_secs(if cfg!(windows) { 60 } else { 1 });

/// The names of the library that give a point of the wall clock, and the type of what gives one.
const NAMES: [&str; 4] = [WORD, "wall-time", "parse-wall-time", "WallTime"];

/// What a program has to do with the wall clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Says {
    /// What it gives can rest on the clock: only one that writes one of these names, also with the prefix of the module
    /// `time`, has a value of it.
    pub(crate) reads: bool,
    /// It has a Control, a trigger, a device or an island by the name of the clock. A line that begins with it is then
    /// for that.
    pub(crate) names: bool,
}

impl Says {
    pub(crate) fn of(text: &str) -> Says {
        // What cannot be read does not perform.
        let Ok(tree) = read(text) else {
            return Says::default();
        };
        let is_one = |leaf: &str| NAMES.contains(&without_a_prefix(without_fields(leaf)));
        let is_named = |&top: &usize| {
            let form = tree.call_of(top).unwrap_or_default();
            form.get(1).and_then(|&name| tree.leaf(name)) == Some(WORD)
        };
        Says {
            reads: (0..tree.size()).any(|node| tree.leaf(node).is_some_and(is_one)),
            names: tree.tops().iter().any(is_named),
        }
    }
}

/// The clock of the computer beside a performance.
pub(crate) struct Follows {
    /// The zones that the computer says, or why it says none.
    zones: Receiver<Result<Zone, String>>,
    /// What it has said first, for which somebody has waited already.
    first: Option<Result<Zone, String>>,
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
            first: None,
            zone: None,
            is_new: false,
            set: None,
            _looks: looks,
        }
    }

    /// The same once the computer has said its zone, so that no line waits for it.
    pub(crate) fn once_known(mut self) -> Follows {
        self.first = self.zones.recv().ok();
        self
    }

    /// What the line says that sets the wall clock with tick `k` of `show`, if one is to, where the run has begun at
    /// this moment; or why the computer says no zone.
    pub(crate) fn line(&mut self, k: u64, begun: Instant) -> Option<Result<String, String>> {
        // The first time it waits until the computer has said it.
        let first = match self.zone {
            None => self.first.take().or_else(|| self.zones.recv().ok()),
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
            goes_on.abs_diff(shows) > APART.unsigned_abs()
        };
        if !self.is_new && !self.set.is_none_or(is_apart) {
            return None;
        }
        (self.is_new, self.set) = (false, Some((k, shows)));
        Some(Ok(format!("{WORD} {}", zone.line(shows))))
    }

    /// The program has not taken the last line, so another one that can read the clock has to be told of it anew.
    pub(crate) fn is_refused(&mut self) {
        self.set = None;
    }
}

/// The point that the clock of the computer shows at this moment, which lies close by. The computer can turn to
/// something else while this looks at the clock; then it looks again, and the quickest of all looks counts.
fn point_at(moment: Instant) -> i64 {
    const QUICK: Duration = Duration::from_millis(1);
    const MOST: usize = 10;
    let mut looks = vec![look_at(moment)];
    while looks[looks.len() - 1].0 > QUICK && looks.len() < MOST {
        looks.push(look_at(moment));
    }
    let (_, shows) = looks.into_iter().min().expect("there is one");
    shows
}

/// How long one look at the clock of the computer took, and the point that it shows at this moment.
fn look_at(moment: Instant) -> (Duration, i64) {
    let before = Instant::now();
    let shows = SystemTime::now();
    let took = before.elapsed();
    let between = |from: Instant, to: Instant| micros_of(to.saturating_duration_since(from));
    let since = between(moment, before) - between(before, moment);
    (took, point_of(shows).saturating_sub(since))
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
            first: None,
            zone: None,
            is_new: false,
            set: None,
            _looks: looks,
        };
        (says, follows)
    }

    /// The line of the next tick, which sets the clock.
    fn set(
        follows: &mut Follows,
        ticks: &mut impl Iterator<Item = u64>,
        begun: Instant,
    ) -> (i64, Zone) {
        let line = follows.line(ticks.next().unwrap(), begun).unwrap().unwrap();
        Zone::read(line.strip_prefix(WORD).unwrap()).unwrap()
    }

    /// It is set with the first tick, and again only where something has changed.
    #[test]
    fn a_line_comes_where_the_clocks_come_apart() {
        let (says, mut follows) = follows();
        let mut ticks = 0..;
        says.send(Ok(Zone::fixed(3600))).unwrap();
        let begun = Instant::now();
        let now = || point_of(SystemTime::now());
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
        // Where the program did not take the line, the next one is told all of it again.
        follows.is_refused();
        assert_eq!(set(&mut follows, &mut ticks, begun).1, Zone::fixed(-7200));
        assert_eq!(follows.line(ticks.next().unwrap(), begun), None);
    }

    /// Who has waited for its zone beside the ticks holds up no line.
    #[test]
    fn a_zone_that_is_known_is_not_waited_for() {
        let (says, follows) = follows();
        says.send(Ok(Zone::fixed(3600))).unwrap();
        let mut follows = follows.once_known();
        drop(says);
        let (_, zone) = set(&mut follows, &mut (0..), Instant::now());
        assert_eq!(zone, Zone::fixed(3600));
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

    /// The names of the library that give a point of the wall clock, and what only looks like one of them.
    #[test]
    fn a_program_that_reads_the_clock_names_it() {
        for text in [
            "wall-clock.time.hour",
            "(wall-time 2026-12-24 8:00)",
            "(parse-wall-time \"2026-12-24 8:00\")",
            "(x (Events WallTime))",
            "(module a)\n1\n;; ---\n(module b)\nwall-clock.date",
            "(use time :as t)\nt/wall-clock.time.hour",
            "(use time :as t)\n(OscIn x :port 1 :out [(y (Events t/WallTime))])",
        ] {
            assert!(Says::of(text).reads, "{text}");
        }
        for text in [
            "(let [wand 1 clock time] wand)",
            "(Control wall-left :default 0.5)",
            "1 ; the wall-clock",
            "\"wall-clock\"",
            "(wall-clock.date",
        ] {
            assert_eq!(Says::of(text), Says::default(), "{text}");
        }
        for text in [
            "(Control wall-clock :default 0.5)",
            "1\n(Trigger wall-clock)",
        ] {
            assert!(Says::of(text).names, "{text}");
        }
    }
}
