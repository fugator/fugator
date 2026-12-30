//! The time zone of a computer: how many seconds its clocks are ahead of UTC, with every change of them (TIME-23,
//! TIME-33, TIME-34), and how a line of a script names it (`74-time`).
//!
//! Which zone it is, the computer that the engine runs on says itself ([`follows`]). A program names none, so the
//! engine has no table of the zones of the world.

mod computer;
#[cfg(any(not(windows), test))]
mod file;
pub(crate) mod follows;
#[cfg(any(windows, test))]
mod registry;
mod rule;

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::bytes::in_bytes;
use crate::civil::{self, DAY, MICROS, Told, WallClock};
use crate::read::is_space;

/// The clocks of this zone show the same at all times.
pub(crate) static UTC: Zone = Zone::fixed(0);

/// How far the clocks of a computer are ahead of UTC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Zone {
    /// So many seconds before the first change.
    first: i64,
    /// The changes: from which point on they are ahead by how much, in the order of time.
    changes: Vec<(i64, i64)>,
}
in_bytes!(Zone { first, changes });

impl Zone {
    /// A zone whose clocks never change, so many seconds ahead of UTC.
    pub(crate) const fn fixed(ahead: i64) -> Zone {
        Zone {
            first: ahead,
            changes: Vec::new(),
        }
    }

    /// The zone of the computer that the engine runs on; UTC where it names none.
    pub(crate) fn of_the_computer() -> Zone {
        computer::zone().unwrap_or(Zone::fixed(0))
    }

    /// The zone whose clocks are so far ahead of UTC from each of these points on, and before the first of them as
    /// far as there. None without a point, and where one of them is given two distances.
    pub(crate) fn from_points(mut points: Vec<(i64, i64)>) -> Option<Zone> {
        points.sort_unstable();
        points.dedup();
        if points.windows(2).any(|of| of[0].0 == of[1].0) {
            return None;
        }
        let first = points.first()?.1;
        // Where they are as far ahead as before nothing changes.
        let mut before = first;
        points.retain(|&(_, ahead)| std::mem::replace(&mut before, ahead) != ahead);
        Some(Zone {
            first,
            changes: points,
        })
    }

    /// How many seconds its clocks are ahead of UTC at this point.
    pub(crate) fn ahead(&self, micros: i64) -> i64 {
        match self.changes.partition_point(|&(from, _)| from <= micros) {
            0 => self.first,
            k => self.changes[k - 1].1,
        }
    }

    /// The day and the time of day that its clocks show at a point (TIME-23).
    pub(crate) fn local(&self, micros: i64) -> (i64, i64) {
        let shown = i128::from(micros) + i128::from(self.ahead(micros) * MICROS);
        let day = i128::from(DAY);
        let part = |of: i128| i64::try_from(of).expect("a day and a time in it are smaller");
        (part(shown.div_euclid(day)), part(shown.rem_euclid(day)))
    }

    /// The point at which its clocks show this day and this time of day (TIME-33): of two the first, and where they
    /// jump over it, the point at which they do (TIME-34). None where no `WallTime` reaches so far.
    pub(crate) fn moment(&self, day: i64, time: i64) -> Option<i64> {
        let shown = i128::from(day) * i128::from(DAY) + i128::from(time);
        // No clock is a day or more ahead or behind: what changes earlier or later does not matter.
        let near = i128::from(DAY);
        let begin = |&(from, _): &(i64, i64)| i128::from(from) < shown - near;
        let begin = self.changes.partition_point(begin);
        let before = begin.checked_sub(1).map(|k| self.changes[k]);
        let first = before.map_or((None, self.first), |(from, ahead)| (Some(from), ahead));
        let others = self.changes[begin..].iter();
        let others = others.map(|&(from, ahead)| (Some(from), ahead));
        let mut periods = std::iter::once(first).chain(others).peekable();
        let mut jumped = None;
        while let Some((from, ahead)) = periods.next() {
            let point = shown - i128::from(ahead * MICROS);
            let is_later =
                |&(next, _): &(Option<i64>, i64)| next.is_some_and(|next| point >= next.into());
            if periods.peek().is_some_and(is_later) {
                continue;
            }
            match from.map(i128::from) {
                Some(from) if point < from => {
                    jumped = jumped.or(Some(from));
                    if from > shown + near {
                        break;
                    }
                }
                _ => return i64::try_from(point).ok(),
            }
        }
        jumped.and_then(|from| i64::try_from(from).ok())
    }

    /// What a line of a script says that sets the clock to this point in this zone: the point as the clocks there
    /// show it, and behind it, after commas, the changes of the zone.
    pub(crate) fn line(&self, micros: i64) -> String {
        let mut points = vec![(micros, self.ahead(micros))];
        points.extend(&self.changes);
        // Before the earliest point of a line its zone is as at that one.
        if let Some(&(first, _)) = self.changes.first()
            && first <= micros
        {
            points.insert(1, (first - DAY, self.first));
        }
        let points = points.iter().map(|&(point, ahead)| {
            let (day, time) = Zone::fixed(ahead).local(point);
            civil::written_ahead(day, time, ahead)
        });
        points.collect::<Vec<_>>().join(", ")
    }

    /// The point to which a line of a script sets the clock, and the zone that it names, as [`Zone::line`] writes
    /// them; UTC where the first point names none, as each of the others has to.
    pub(crate) fn read(line: &str) -> Option<(i64, Zone)> {
        let points = line.split(',').enumerate().map(|(k, point)| {
            let told = civil::told(point.trim_matches(is_space))?;
            let ahead = match told {
                Told::Point(_, Some(ahead)) => ahead,
                _ if k == 0 => 0,
                _ => return None,
            };
            Some((told.point(&UTC)?, ahead))
        });
        let points: Vec<(i64, i64)> = points.collect::<Option<_>>()?;
        let (micros, _) = *points.first()?;
        Some((micros, Zone::from_points(points)?))
    }
}

/// The clocks of the computer, for whoever says when something happened. No program reads them here.
#[derive(Clone, Debug)]
pub struct Clocks {
    zone: Arc<Zone>,
}

impl Clocks {
    /// Those of the computer that the engine runs on. On Windows it takes a moment to find out its time zone.
    pub fn of_the_computer() -> Clocks {
        Clocks {
            zone: Arc::new(Zone::of_the_computer()),
        }
    }

    /// What they show at this moment, as in `2026-12-22 18:00:03`.
    pub fn show(&self, moment: SystemTime) -> String {
        WallClock::at(moment, &self.zone).text()
    }
}

/// The point of the wall clock that this moment is.
pub(crate) fn point_of(moment: SystemTime) -> i64 {
    match moment.duration_since(UNIX_EPOCH) {
        Ok(since) => micros_of(since),
        Err(before) => -micros_of(before.duration()),
    }
}

fn micros_of(of: Duration) -> i64 {
    of.as_micros().try_into().unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Zones as different as the engine meets them: without a change, with summer time in the north and in the south,
    /// with one of half an hour, with a clock that is behind in winter, and west of Greenwich.
    const RULES: [&str; 7] = [
        "UTC0",
        "<+0530>-5:30",
        "CET-1CEST,M3.5.0,M10.5.0/3",
        "NZST-12NZDT,M9.5.0,M4.1.0/3",
        "<+1030>-10:30<+11>-11,M10.1.0,M4.1.0",
        "IST-1GMT0,M10.5.0,M3.5.0/1",
        "<-02>2<-01>,M3.5.0/-1,M10.5.0/0",
    ];

    /// Points around some changes of a zone, each a quarter of an hour behind the one before, and some of any time.
    fn points(zone: &Zone) -> Vec<i64> {
        let quarter = 900 * MICROS;
        let changes = zone.changes.iter().step_by(7);
        let near = changes.flat_map(|&(from, _)| (-20..20).map(move |k| from + k * quarter));
        let any = (-40..140).map(|k| k * 300 * DAY + k * 1_234_567);
        near.chain(any).collect()
    }

    /// TIME-23, TIME-33, TIME-34: a clock shows a time at the point that the time names, or twice, and then it names
    /// the first of both; where the clocks jump over it, it names the point at which they do.
    #[test]
    fn a_time_names_the_point_at_which_the_clocks_show_it() {
        for rule in RULES {
            let zone = rule::zone(rule).unwrap();
            let (mut twice, mut never) = (0, 0);
            for point in points(&zone) {
                let shown = zone.local(point);
                let first = zone.moment(shown.0, shown.1).unwrap();
                assert!(first <= point, "{rule} {point}");
                assert_eq!(zone.local(first), shown, "{rule} {point}");
                twice += usize::from(first < point);
                // The same time of the next day, whether the clocks show it or not.
                let (day, time) = zone.local(point - DAY);
                let next = (day + 1, time);
                let named = zone.moment(next.0, next.1).unwrap();
                if zone.local(named) != next {
                    never += 1;
                    let is_one = |&(from, _): &(i64, i64)| from == named;
                    assert!(zone.changes.iter().any(is_one), "{rule} {point}");
                    assert!(zone.local(named) > next && zone.local(named - 1) < next);
                }
            }
            let has_changes = !zone.changes.is_empty();
            assert_eq!((twice > 0, never > 0), (has_changes, has_changes), "{rule}");
        }
    }

    /// ZS-10: the line that sets the clock names the point and the whole zone.
    #[test]
    fn a_line_names_the_whole_zone() {
        for rule in RULES {
            let zone = rule::zone(rule).unwrap();
            for point in points(&zone).into_iter().step_by(23) {
                let line = zone.line(point);
                let read = Zone::read(&line);
                assert!(
                    read == Some((point, zone.clone())),
                    "{rule} {point}: {line}"
                );
            }
        }
    }

    /// FILE-78: the column `time` of a log says what the clocks of the computer show.
    #[test]
    fn a_moment_has_the_text_of_its_point() {
        let [zone, berlin] =
            ["UTC0", "CET-1CEST,M3.5.0,M10.5.0/3"].map(|rule| Arc::new(rule::zone(rule).unwrap()));
        for (seconds, utc, there) in [
            // `date -u -d @1797965243`
            (1_797_965_243, "2026-12-22 18:47:23", "2026-12-22 19:47:23"),
            (1_782_864_000, "2026-07-01 00:00:00", "2026-07-01 02:00:00"),
        ] {
            let moment = UNIX_EPOCH + Duration::from_millis(1000 * seconds + 999);
            let texts = [&zone, &berlin].map(|zone| WallClock::at(moment, zone).text());
            assert_eq!(texts, [utc, there]);
        }
        let before = UNIX_EPOCH - Duration::from_secs(1);
        assert_eq!(WallClock::at(before, &zone).text(), "1969-12-31 23:59:59");
    }

    /// A line of the vault that names one distance, or none, says that the clocks never change.
    #[test]
    fn a_line_may_name_one_point() {
        for (line, ahead) in [
            ("2026-12-24T18:29:50+01:00", 3600),
            ("2026-12-24 18:29:50.5Z", 0),
            ("2026-12-24 18:29", 0),
            ("1766429241", 0),
        ] {
            let (point, zone) = Zone::read(line).unwrap();
            assert_eq!(zone, Zone::fixed(ahead), "{line}");
            assert_eq!(Zone::read(&zone.line(point)), Some((point, zone)));
        }
        for none in ["", ",", "2026-12-24T18:29:50+01:00,", "gestern"] {
            assert_eq!(Zone::read(none), None, "{none}");
        }
    }

    /// A change of the zone names a point with its distance from UTC, and one point has one distance.
    #[test]
    fn a_change_names_its_distance() {
        let start = "2026-07-01T12:00+02:00";
        for change in ["2026-10-25T01:00Z", "2026-10-25T02:00+01:00", start] {
            let line = format!("{start}, {change}");
            assert!(Zone::read(&line).is_some(), "{line}");
        }
        for change in [
            "2026-07-01T10:00Z",
            "2026-10-25T02:00",
            "1792890000",
            "morgen",
        ] {
            let line = format!("{start}, {change}");
            assert_eq!(Zone::read(&line), None, "{line}");
        }
    }
}
