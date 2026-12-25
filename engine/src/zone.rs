//! The time zone to which the computer is set: how far its clock is ahead of UTC at a moment (FILE-78), and the text
//! of that clock. The system says it: a file as `tzfile(5)` describes it (RFC 9636) on Linux and macOS, and on
//! Windows its registry.

use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DAY: i64 = 24 * 60 * 60;

/// The zone of the computer. What a system tells only of the present moment it is asked again now and then.
pub(crate) struct Zone {
    rules: Option<Rules>,
    /// How many seconds the clock is ahead now, where the system has no rules to read, and when it was asked.
    now: Option<(i64, Instant)>,
}

impl Zone {
    /// How long what the system said of the present moment counts.
    const HOLDS: Duration = Duration::from_secs(60);

    pub(crate) fn of_the_computer() -> Zone {
        let variable = std::env::var("TZ").ok();
        let rules = match file_of(variable.as_deref()) {
            Some(path) => std::fs::read(path).ok().and_then(|of| Rules::read(&of)),
            None => variable.and_then(|rule| Rules::of_each_year(&rule)),
        };
        Zone { rules, now: None }
    }

    /// The clock on the wall at this moment, as in `2026-12-22 18:00:03`.
    pub(crate) fn text(&mut self, moment: SystemTime) -> String {
        let seconds = match moment.duration_since(UNIX_EPOCH) {
            Ok(since) => i64::try_from(since.as_secs()).unwrap_or(i64::MAX / 2),
            Err(before) => -i64::try_from(before.duration().as_secs()).unwrap_or(i64::MAX / 2),
        };
        let ahead = match &self.rules {
            Some(rules) => rules.ahead(seconds),
            None => self.ahead_now(),
        };
        shown(seconds + ahead)
    }

    fn ahead_now(&mut self) -> i64 {
        match self.now {
            Some((ahead, at)) if at.elapsed() < Zone::HOLDS => ahead,
            _ => {
                let ahead = asked().unwrap_or(0);
                self.now = Some((ahead, Instant::now()));
                ahead
            }
        }
    }
}

/// The file with the rules of the zone: that of the computer, or one that the variable `TZ` names. None where the
/// variable says the rule itself or nothing, or a system has no such files.
fn file_of(variable: Option<&str>) -> Option<PathBuf> {
    match variable.map(|name| name.strip_prefix(':').unwrap_or(name)) {
        None => Some(PathBuf::from("/etc/localtime")),
        Some("") => None,
        Some(name) if name.starts_with('/') => Some(PathBuf::from(name)),
        Some(name) => {
            let folders = ["/usr/share/zoneinfo", "/var/db/timezone/zoneinfo"];
            let mut paths = folders
                .iter()
                .map(|folder| PathBuf::from(folder).join(name));
            paths.find(|path| path.is_file())
        }
    }
}

/// How many seconds the clock of Windows is ahead now: its registry holds how many minutes it is behind.
fn asked() -> Option<i64> {
    if !cfg!(windows) {
        return None;
    }
    let key = r"HKLM\SYSTEM\CurrentControlSet\Control\TimeZoneInformation";
    let mut asks = std::process::Command::new("reg");
    let answer = asks.args(["query", key, "/v", "ActiveTimeBias"]).output();
    behind(&String::from_utf8_lossy(&answer.ok()?.stdout)).map(|minutes| -60 * minutes)
}

/// The number in what `reg query` says, such as `ActiveTimeBias    REG_DWORD    0xffffffc4`, which has 32 bits with a
/// sign.
fn behind(answer: &str) -> Option<i64> {
    let mut words = answer.split_whitespace();
    let digits = words.find_map(|word| word.strip_prefix("0x"))?;
    let bits = u32::from_str_radix(digits, 16).ok()?;
    Some(i64::from(bits.cast_signed()))
}

/// Seconds since the begin of 1970 on some clock as its day and its time.
fn shown(seconds: i64) -> String {
    let (day, time) = (seconds.div_euclid(DAY), seconds.rem_euclid(DAY));
    let (year, month, day) = date(day);
    let (hour, minute, second) = (time / 3600, time / 60 % 60, time % 60);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
}

/// The year, the month and the day that lies so many days behind the first of 1970.
fn date(day: i64) -> (i64, i64, i64) {
    // Counted from the first of March of the year 0, a leap day ends its year, and 400 years are alike.
    let day = day + 719_468;
    let (era, day) = (day.div_euclid(146_097), day.rem_euclid(146_097));
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let first = (153 * month + 2) / 5;
    let (year, month) = (400 * era + year, (month + 2) % 12 + 1);
    (year + i64::from(month <= 2), month, day - first + 1)
}

/// How many days the first day of a month lies behind the first of 1970.
fn day_of(year: i64, month: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let (era, year) = (year.div_euclid(400), year.rem_euclid(400));
    let month = (month + 9) % 12;
    146_097 * era + 365 * year + year / 4 - year / 100 + (153 * month + 2) / 5 - 719_468
}

/// The rules of a zone.
#[derive(Debug)]
struct Rules {
    /// From when on the clock is how many seconds ahead, in the order of time.
    changes: Vec<(i64, i64)>,
    /// How many it is before all of them.
    first: i64,
    /// What holds behind the last of them, if the file says more than that.
    then: Option<Yearly>,
}

impl Rules {
    /// The rule that the variable `TZ` says itself, such as `CET-1CEST,M3.5.0,M10.5.0/3`.
    fn of_each_year(rule: &str) -> Option<Rules> {
        let then = Yearly::read(rule)?;
        Some(Rules {
            changes: Vec::new(),
            first: then.standard,
            then: Some(then),
        })
    }

    fn read(file: &[u8]) -> Option<Rules> {
        /// What a file begins with.
        const HEAD: usize = 44;
        let counts = |head: &[u8]| -> Option<[usize; 6]> {
            let head = head.get(..HEAD).filter(|head| head.starts_with(b"TZif"))?;
            let (counts, _) = head[20..].as_chunks::<4>();
            let counts: &[[u8; 4]; 6] = counts.try_into().ok()?;
            Some(counts.map(|count| u32::from_be_bytes(count) as usize))
        };
        // The first half holds the times that 32 bits can say; the second one, where there is one, all of them.
        let [utc, standard, leaps, times, types, letters] = counts(file)?;
        let (file, size) = match file.get(4)? {
            0 => (file, 4),
            _ => {
                let first = 5 * times + 6 * types + letters + 8 * leaps + standard + utc;
                (file.get(HEAD + first..)?, 8)
            }
        };
        let [utc, standard, leaps, times, types, letters] = counts(file)?;
        let (moments, rest) = file[HEAD..].split_at_checked(times * size)?;
        let (kinds, rest) = rest.split_at_checked(times)?;
        let (ahead, rest) = rest.split_at_checked(6 * types)?;
        let (ahead, _) = ahead.as_chunks::<6>();
        let ahead = ahead
            .iter()
            .map(|&[a, b, c, d, ..]| i32::from_be_bytes([a, b, c, d]).into());
        let ahead: Vec<i64> = ahead.collect();
        let moment = |bytes: &[u8]| match *bytes {
            [a, b, c, d] => i32::from_be_bytes([a, b, c, d]).into(),
            _ => i64::from_be_bytes(bytes.try_into().expect("eight bytes")),
        };
        let changes = moments.chunks_exact(size).map(moment).zip(kinds);
        let changes = changes.map(|(from, &kind)| Some((from, *ahead.get(usize::from(kind))?)));
        let then = rest.get(letters + leaps * (size + 4) + standard + utc..);
        let then = then
            .and_then(|then| str::from_utf8(then).ok())
            .map(str::trim);
        Some(Rules {
            changes: changes.collect::<Option<_>>()?,
            first: *ahead.first()?,
            then: then.and_then(Yearly::read),
        })
    }

    /// How many seconds the clock is ahead of UTC at this moment.
    fn ahead(&self, moment: i64) -> i64 {
        let behind = self.changes.partition_point(|&(from, _)| from <= moment);
        match (&self.then, behind.checked_sub(1)) {
            (Some(then), _) if behind == self.changes.len() => then.ahead(moment),
            (_, Some(last)) => self.changes[last].1,
            (_, None) => self.first,
        }
    }
}

/// What holds each year, as POSIX writes it: `CET-1CEST,M3.5.0,M10.5.0/3`.
#[derive(Debug, PartialEq, Eq)]
struct Yearly {
    standard: i64,
    /// In summer: how many seconds the clock is ahead then, and when it begins and ends, each by the clock that
    /// holds until then.
    summer: Option<(i64, [Turns; 2])>,
}

/// A time of the year.
#[derive(Debug, PartialEq, Eq)]
struct Turns {
    day: Day,
    /// In seconds from the begin of that day on.
    time: i64,
}

#[derive(Debug, PartialEq, Eq)]
enum Day {
    /// The n-th day of the year from 1 on, without a leap day.
    Of365(i64),
    /// The n-th from 0 on, with it.
    Of366(i64),
    /// In this month the n-th of these days of the week, 0 for Sunday, and the fifth is the last.
    Of { month: i64, week: i64, day: i64 },
}

impl Yearly {
    fn read(text: &str) -> Option<Yearly> {
        let (standard, rest) = ahead_in(name_in(text)?)?;
        if rest.is_empty() {
            let summer = None;
            return Some(Yearly { standard, summer });
        }
        let rest = name_in(rest)?;
        let (ahead, rest) = match rest.starts_with(',') {
            true => (standard + 3600, rest),
            false => ahead_in(rest)?,
        };
        let (begins, ends) = rest.strip_prefix(',')?.split_once(',')?;
        let turns = [Turns::read(begins)?, Turns::read(ends)?];
        Some(Yearly {
            standard,
            summer: Some((ahead, turns)),
        })
    }

    fn ahead(&self, moment: i64) -> i64 {
        let Some((summer, [begins, ends])) = &self.summer else {
            return self.standard;
        };
        let (year, ..) = date((moment + self.standard).div_euclid(DAY));
        let begins = begins.in_the_year(year) - self.standard;
        let ends = ends.in_the_year(year) - summer;
        // In the south summer lies over the turn of the year.
        let is_summer = match begins < ends {
            true => (begins..ends).contains(&moment),
            false => !(ends..begins).contains(&moment),
        };
        if is_summer { *summer } else { self.standard }
    }
}

/// What stands behind the name of a zone.
fn name_in(text: &str) -> Option<&str> {
    match text.strip_prefix('<') {
        Some(quoted) => quoted.split_once('>').map(|(_, rest)| rest),
        None => {
            let rest = text.trim_start_matches(|c: char| c.is_ascii_alphabetic());
            (rest.len() < text.len()).then_some(rest)
        }
    }
}

/// How many seconds a clock is ahead, of which POSIX says how far it is behind, and what stands after that.
fn ahead_in(text: &str) -> Option<(i64, &str)> {
    let end = text.find(|c: char| !(c.is_ascii_digit() || "+-:".contains(c)));
    let (time, rest) = text.split_at(end.unwrap_or(text.len()));
    Some((-seconds_in(time)?, rest))
}

/// `[+-]hh[:mm[:ss]]` in seconds.
fn seconds_in(text: &str) -> Option<i64> {
    let (sign, digits) = match text.strip_prefix('-') {
        Some(digits) => (-1, digits),
        None => (1, text.strip_prefix('+').unwrap_or(text)),
    };
    let mut seconds = 0;
    let mut parts = digits.split(':');
    for unit in [3600, 60, 1] {
        let Some(part) = parts.next() else { break };
        seconds += unit * number_in(part)?;
    }
    parts.next().is_none().then_some(sign * seconds)
}

/// A number of few digits.
fn number_in(text: &str) -> Option<i64> {
    let is_one = (1..=3).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
    is_one.then(|| text.parse().ok())?
}

impl Turns {
    fn read(text: &str) -> Option<Turns> {
        let (day, time) = match text.split_once('/') {
            Some((day, time)) => (day, seconds_in(time)?),
            None => (text, 2 * 3600),
        };
        let day = if let Some(rest) = day.strip_prefix('M') {
            let mut parts = rest.split('.').map(number_in);
            let mut next = |from: i64, to: i64| parts.next()?.filter(|n| (from..=to).contains(n));
            Day::Of {
                month: next(1, 12)?,
                week: next(1, 5)?,
                day: next(0, 6)?,
            }
        } else if let Some(day) = day.strip_prefix('J') {
            Day::Of365(number_in(day)?)
        } else {
            Day::Of366(number_in(day)?)
        };
        Some(Turns { day, time })
    }

    /// When it is in this year, in seconds since the begin of 1970 on the clock that holds until then.
    fn in_the_year(&self, year: i64) -> i64 {
        let first = day_of(year, 1);
        let day = match self.day {
            Day::Of365(n) => {
                let is_leap = day_of(year, 3) - first == 60;
                first + n - 1 + i64::from(is_leap && n >= 60)
            }
            Day::Of366(n) => first + n,
            Day::Of { month, week, day } => {
                let first = day_of(year, month);
                let next = day_of(year + month / 12, month % 12 + 1);
                // The first of 1970 was a Thursday.
                let nth = first + (day - 4 - first).rem_euclid(7) + 7 * (week - 1);
                if nth < next { nth } else { nth - 7 }
            }
        };
        day * DAY + self.time
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_has_one_date() {
        let mut last = date(-800_000);
        for day in -799_999..800_000 {
            let of @ (year, month, number) = date(day);
            assert!(of > last, "{day}");
            assert_eq!(day_of(year, month) + number - 1, day);
            last = of;
        }
        assert_eq!(shown(0), "1970-01-01 00:00:00");
        // `date -u -d @1797965243`
        assert_eq!(shown(1_797_965_243), "2026-12-22 18:47:23");
    }

    #[test]
    fn the_rule_of_a_year_is_read_as_posix_writes_it() {
        let ahead = |rule: &str, moment| Yearly::read(rule).unwrap().ahead(moment);
        let berlin = "CET-1CEST,M3.5.0,M10.5.0/3";
        // In 2026 summer begins on 29 March and ends on 25 October, both at 01:00 UTC.
        let (begins, ends) = (1_774_746_000, 1_792_890_000);
        let hours = |moment| ahead(berlin, moment) / 3600;
        assert_eq!(
            [begins - 1, begins, ends - 1, ends].map(hours),
            [1, 2, 2, 1]
        );
        // The variable `TZ` can say it.
        let rules = Rules::of_each_year(berlin).unwrap();
        assert_eq!([begins - 1, begins].map(|of| rules.ahead(of)), [3600, 7200]);
        // The day of the year without the leap day and with it, a name in brackets, minutes, and no summer.
        assert_eq!(ahead("<+0530>-5:30", 0), 19_800);
        let days = ["A0B,J60/0,J61/0", "A0B,59/0,60/0"];
        for year in [2026, 2028] {
            let march = day_of(year, 3) * DAY;
            let is_leap = year == 2028;
            assert_eq!(
                days.map(|of| ahead(of, march)),
                [3600, if is_leap { 0 } else { 3600 }]
            );
        }
        for wrong in [
            "",
            "1",
            "CET",
            "CET-1CEST",
            "CET-1CEST,M3.5.0",
            "CET-1CEST,M13.5.0,M10.5.0",
        ] {
            assert_eq!(Yearly::read(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn what_the_registry_says_is_behind() {
        let answer = "\r\nHKEY_LOCAL_MACHINE\\SYSTEM\r\n    ActiveTimeBias    REG_DWORD    0xffffffc4\r\n\r\n";
        assert_eq!(behind(answer), Some(-60));
        assert_eq!(behind("ActiveTimeBias REG_DWORD 0x12c"), Some(300));
        assert_eq!(behind("ERROR"), None);
    }

    #[test]
    fn a_broken_file_has_no_rules() {
        assert!(Rules::read(b"").is_none());
        assert!(Rules::read(&[b"TZif2".as_slice(), &[0xff; 100]].concat()).is_none());
        assert!(Rules::read(&[b"TZif2".as_slice(), &[0; 39]].concat()).is_none());
    }
}
