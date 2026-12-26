//! A time zone as a rule that holds in every year, as POSIX writes it for `TZ`.

use super::Zone;
use super::computer::{YEARS, zone_of};
use crate::civil::days_of;

const HOUR: i64 = 3600;

/// The zone of the rule that a text names.
pub(super) fn zone(text: &str) -> Option<Zone> {
    let rule = read(text)?;
    zone_of(rule.standard, &rule.changes())
}

/// The rule that a text names as POSIX has it for `TZ`, such as `CET-1CEST,M3.5.0,M10.5.0/3`.
pub(super) fn read(text: &str) -> Option<Rule> {
    /// The name of a time, in brackets or of three letters or more.
    fn name(text: &str) -> Option<&str> {
        if let Some(rest) = text.strip_prefix('<') {
            return Some(rest.split_once('>')?.1);
        }
        let end = text
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(text.len());
        (end >= 3).then(|| &text[end..])
    }
    /// `[+-]h[h[h]][:mm[:ss]]` in seconds.
    fn time(text: &str) -> Option<i64> {
        let (sign, text) = match text.strip_prefix('-') {
            Some(text) => (-1, text),
            None => (1, text.strip_prefix('+').unwrap_or(text)),
        };
        let mut parts = text.split(':').map(whole);
        let mut next = || parts.next().unwrap_or(Some(0));
        let (hours, minutes, seconds) = (next()?, next()?, next()?);
        let fits = parts.next().is_none() && hours <= 167 && minutes < 60 && seconds < 60;
        fits.then_some(sign * (hours * HOUR + minutes * 60 + seconds))
    }
    fn whole(text: &str) -> Option<i64> {
        let is_one =
            !text.is_empty() && text.len() <= 3 && text.bytes().all(|b| b.is_ascii_digit());
        is_one.then(|| text.parse().ok()).flatten()
    }
    /// A day of the year, and behind a `/` the time of the change, else two in the morning.
    fn change(text: &str) -> Option<(On, i64)> {
        let (on, at) = match text.split_once('/') {
            Some((on, at)) => (on, time(at)?),
            None => (text, 2 * HOUR),
        };
        let on = if let Some(on) = on.strip_prefix('M') {
            let mut parts = on.split('.').map(whole);
            let (month, week, day) = (parts.next()??, parts.next()??, parts.next()??);
            let fits = (1..=12).contains(&month) && (1..=5).contains(&week) && day <= 6;
            (fits && parts.next().is_none()).then_some(On::Weekday { month, week, day })?
        } else if let Some(number) = on.strip_prefix('J') {
            let number = whole(number).filter(|n| (1..=365).contains(n))? - 1;
            On::Day {
                number,
                is_without_a_leap_day: true,
            }
        } else {
            On::Day {
                number: whole(on).filter(|n| *n <= 365)?,
                is_without_a_leap_day: false,
            }
        };
        Some((on, at))
    }
    /// The distance from UTC at the beginning of a text, which POSIX counts to the west, and the rest.
    fn distance(text: &str) -> Option<(i64, &str)> {
        let end = text.find(|c: char| !c.is_ascii_digit() && !"+-:".contains(c));
        let (distance, rest) = text.split_at(end.unwrap_or(text.len()));
        let distance = time(distance)?;
        (distance.abs() < 24 * HOUR).then_some((-distance, rest))
    }
    let (standard, rest) = distance(name(text)?)?;
    if rest.is_empty() {
        return Some(Rule {
            standard,
            summer: None,
        });
    }
    let rest = name(rest)?;
    let (ahead, rest) = match rest.starts_with(',') || rest.is_empty() {
        true => (standard + HOUR, rest),
        false => distance(rest)?,
    };
    // Without days a system takes those of the United States.
    let days = match rest {
        "" => "M3.2.0,M11.1.0",
        _ => rest.strip_prefix(',')?,
    };
    let (begins, ends) = days.split_once(',')?;
    let summer = Some(Summer {
        ahead,
        begins: change(begins)?,
        ends: change(ends)?,
    });
    Some(Rule { standard, summer })
}

/// A day on which the clocks change, in every year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum On {
    /// The day of the year with this number, the first is 0; the other way of counting has no 29 February.
    Day {
        number: i64,
        is_without_a_leap_day: bool,
    },
    /// This day of the week, Sunday 0, in this week of a month, 5 the last.
    Weekday { month: i64, week: i64, day: i64 },
}

impl On {
    /// The day in this year, counted from 1970-01-01.
    fn in_year(self, year: i64) -> i64 {
        let first = days_of(year, 1, 1);
        match self {
            On::Day {
                number,
                is_without_a_leap_day,
            } => {
                let is_a_leap_year = days_of(year, 3, 1) - days_of(year, 2, 1) == 29;
                let is_later = is_without_a_leap_day && is_a_leap_year && number >= 59;
                first + number + i64::from(is_later)
            }
            On::Weekday { month, week, day } => {
                let first = days_of(year, month, 1);
                let next = days_of(year + month / 12, month % 12 + 1, 1);
                // 1970-01-01 was a Thursday.
                let from_first = (day - (first + 4)).rem_euclid(7);
                let on = first + from_first + 7 * (week - 1);
                if on < next { on } else { on - 7 }
            }
        }
    }
}

/// How the clocks of a zone change in every year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Rule {
    /// The seconds ahead of UTC without summer time.
    standard: i64,
    summer: Option<Summer>,
}

/// The summer time of a zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Summer {
    /// The seconds ahead of UTC.
    ahead: i64,
    /// When it begins and ends: the day, and the seconds after its midnight that the clocks show until then.
    begins: (On, i64),
    ends: (On, i64),
}

impl Rule {
    /// The changes in the years that the engine takes, and in the one before them, in the order of time: from which
    /// second on the clocks are how far ahead.
    pub(super) fn changes(self) -> Vec<(i64, i64)> {
        let Some(summer) = self.summer else {
            return Vec::new();
        };
        let at = |year: i64, (on, time): (On, i64), ahead: i64| {
            on.in_year(year) * 24 * HOUR + time - ahead
        };
        let mut changes: Vec<(i64, bool)> = (*YEARS.start() - 1..=*YEARS.end())
            .flat_map(|year| {
                let begins = at(year, summer.begins, self.standard);
                [(begins, true), (at(year, summer.ends, summer.ahead), false)]
            })
            .collect();
        // A summer time that begins as the one before ends goes on.
        changes.sort_unstable();
        let ahead = |is_summer| match is_summer {
            true => summer.ahead,
            false => self.standard,
        };
        let changes = changes.iter();
        changes.map(|&(from, is)| (from, ahead(is))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civil::{DAY, MICROS};

    /// A rule says the same in several ways, and each of its changes comes on the day of the week that it names.
    #[test]
    fn a_rule_is_read_as_posix_has_it() {
        let same = |a: &str, b: &str| {
            let zones = [a, b].map(|text| zone(text).expect(text));
            assert_eq!(zones[0], zones[1], "{a} {b}");
        };
        same(
            "CET-1CEST,M3.5.0,M10.5.0/3",
            "<A+1>-01:00:00<B>-2,M3.5.0/02:00,M10.5.0/+3:00:00",
        );
        same("EST5EDT", "EST5EDT4,M3.2.0/2,M11.1.0/2");
        // The same day of the year without 29 February, and with it one more behind that in a leap year.
        same("AAA0BBB,J60,J300", "AAA0BBB,J60/2,J300/2");
        let days = |rule: &str| zone(rule).unwrap().changes;
        let (without, with) = (days("AAA0BBB,J60/0,J300/1"), days("AAA0BBB,59/0,299/1"));
        for (k, (without, with)) in without.iter().zip(&with).enumerate() {
            let is_a_leap_year = (k / 2 + 1970) % 4 == 0;
            assert_eq!(without.0 - with.0, if is_a_leap_year { DAY } else { 0 });
        }
        // In summer time all the year: each year's begins as the one before ends.
        assert_eq!(zone("XXX3EDT4,0/0,J365/23"), Some(Zone::fixed(-4 * HOUR)));
        let berlin = zone("CET-1CEST,M3.5.0,M10.5.0/3").unwrap();
        assert_eq!(berlin.changes.len(), 2 * 130);
        for (from, _) in berlin.changes {
            // In UTC both come at one on a Sunday, within the last seven days of a month of 31.
            let (day, time) = (from.div_euclid(DAY), from.rem_euclid(DAY));
            assert_eq!((time, (day + 4) % 7), (HOUR * MICROS, 0));
            let month = |day: i64| crate::civil::Field::Month.part(day);
            assert_ne!(month(day), month(day + 7));
        }
    }

    #[test]
    fn what_is_no_rule_is_none() {
        for text in [
            "",
            "UTC",
            "Europe/Berlin",
            "AB1",
            "<AB1",
            "CET-1:60",
            "CET-1::2",
            "CET-24",
            "CET-1CEST,M3.5.0",
            "CET-1CEST,M13.5.0,M10.5.0",
            "CET-1CEST,M3.6.0,M10.5.0",
            "CET-1CEST,M3.5.7,M10.5.0",
            "CET-1CEST,J0,J5",
            "CET-1CEST,1,366",
            "CET-1CEST,M3.5.0,M10.5.0,",
            "CET-1CEST-2x",
            "CET-1CEST,M3.5.0/168,M10.5.0",
            "CET-1é",
        ] {
            assert_eq!(zone(text), None, "{text}");
        }
    }
}
