//! Civil time (`74-time`, from TIME-21 on): the points of the wall clock, the days of the calendar and the
//! times of day, how they are counted, and how texts name them.
//!
//! Each is a whole number (TIME-21): a `WallTime` the microseconds since 1970-01-01, 0:00 UTC, a `Date` the
//! days since then, a `TimeOfDay` the microseconds since 0:00. Which day and which time of day a point of
//! the wall clock is, only a time zone says ([`Zone`], TIME-23). The engine has no table of the zones of the
//! world: it knows those that the clocks of never change, as a line of a script names them.

use std::collections::HashSet;
use std::sync::Arc;

use crate::island::SECOND;
use crate::leaf::{self, Kind};
use crate::scope::Declared;
use crate::time::{self, LONG};
use crate::{UNICODE, unicode};

/// The reason to stop where a tick reads the wall clock or its time zone and nothing has set them (box
/// `wall-clock` of `74-time`).
pub(crate) const NO_CLOCK: &str = "wall-clock";

/// The microseconds of a second and of a day.
const MICROS: i64 = 1_000_000;
const DAY: i64 = 86_400 * MICROS;

/// The units of show time in a microsecond.
const MICRO: i128 = SECOND / MICROS as i128;

/// The names of the days of the week, which are the cases of `Weekday`, Monday first (TIME-26).
pub(crate) const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// The number of the day of the week with this name.
pub(crate) fn weekday(name: &str) -> Option<usize> {
    WEEKDAYS.iter().position(|day| *day == name)
}

/// The types of civil time (TIME-21).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Civil {
    /// A point of the wall clock, in microseconds since 1970-01-01, 0:00 UTC.
    WallTime,
    /// A day of the Gregorian calendar, in days since 1970-01-01.
    Date,
    /// A time of day, in microseconds since 0:00.
    TimeOfDay,
}

impl Civil {
    pub(crate) fn named(name: &str) -> Option<Civil> {
        Some(match name {
            "WallTime" => Civil::WallTime,
            "Date" => Civil::Date,
            "TimeOfDay" => Civil::TimeOfDay,
            _ => return None,
        })
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Civil::WallTime => "WallTime",
            Civil::Date => "Date",
            Civil::TimeOfDay => "TimeOfDay",
        }
    }

    /// Whether `+` or `-` takes one (TIME-29, TIME-31, TIME-32).
    pub(crate) fn is_computed_with(self) -> bool {
        self != Civil::Date
    }

    /// The field of this name (TIME-23 to TIME-25).
    pub(crate) fn field(self, name: &str) -> Option<Field> {
        let fields: &[(&str, Field)] = match self {
            Civil::WallTime => &[("date", Field::Date), ("time", Field::Time)],
            Civil::Date => &[
                ("year", Field::Year),
                ("month", Field::Month),
                ("day", Field::Day),
                ("weekday", Field::Weekday),
            ],
            Civil::TimeOfDay => &[
                ("hour", Field::Hour),
                ("minute", Field::Minute),
                ("second", Field::Second),
            ],
        };
        let found = fields.iter().find(|(known, _)| *known == name);
        found.map(|&(_, field)| field)
    }
}

/// A field of one of these types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    Date,
    Time,
    Year,
    Month,
    Day,
    Weekday,
    Hour,
    Minute,
    Second,
}

impl Field {
    /// Whether it rests on the time zone (TIME-23).
    pub(crate) fn reads_the_zone(self) -> bool {
        matches!(self, Field::Date | Field::Time)
    }

    /// Its type, where `Weekday` has this number.
    pub(crate) fn declared(self, weekday: usize) -> Declared {
        match self {
            Field::Date => Declared::Civil(Civil::Date),
            Field::Time => Declared::Civil(Civil::TimeOfDay),
            Field::Weekday => Declared::Named(weekday),
            _ => Declared::Int,
        }
    }

    /// The part of a day or of a time of day: a number, or that of a case of `Weekday`.
    pub(crate) fn part(self, of: i64) -> i32 {
        let (year, month, day) = match self {
            Field::Year | Field::Month | Field::Day => civil(of),
            _ => (0, 0, 0),
        };
        let [hour, minute, second] = match self {
            Field::Hour | Field::Minute | Field::Second => clock(of),
            _ => [0; 3],
        };
        let part = match self {
            Field::Year => year,
            Field::Month => month,
            Field::Day => day,
            // 1970-01-01 was a Thursday.
            Field::Weekday => (of + 3).rem_euclid(7),
            Field::Hour => hour,
            Field::Minute => minute,
            Field::Second => second,
            Field::Date | Field::Time => unreachable!("a time zone says these"),
        };
        i32::try_from(part).expect("no day lies further away than a `WallTime` reaches")
    }
}

/// The time zone of a computer, as far as the engine knows one: how many seconds it is ahead of UTC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Zone {
    /// Until the first change.
    ahead: i64,
    /// From which point on it is how many seconds ahead, in the order of time.
    changes: Arc<[(i64, i64)]>,
}

impl Zone {
    pub(crate) fn fixed(ahead: i64) -> Zone {
        Zone {
            ahead,
            changes: Arc::default(),
        }
    }

    pub(crate) fn utc() -> Zone {
        Zone::fixed(0)
    }

    /// One that at each of these points is from then on so many seconds ahead, before the first as at the first; none
    /// where it would be two at one point.
    fn changing(mut points: Vec<(i64, i64)>) -> Option<Zone> {
        points.sort_unstable();
        points.dedup();
        let is_one = points.windows(2).all(|two| two[0].0 < two[1].0);
        let &[(_, ahead), ref changes @ ..] = &points[..] else {
            return None;
        };
        is_one.then(|| Zone {
            ahead,
            changes: changes.into(),
        })
    }

    /// How many seconds it is ahead of UTC at this point.
    fn ahead_at(&self, micros: i128) -> i64 {
        let before = |&(from, _): &(i64, i64)| i128::from(from) <= micros;
        let last = self.changes.partition_point(before).checked_sub(1);
        last.map_or(self.ahead, |last| self.changes[last].1)
    }

    /// The day and the time of day of a point of the wall clock there (TIME-23).
    pub(crate) fn local(&self, micros: i64) -> (i64, i64) {
        let micros = i128::from(micros);
        let shown = micros + i128::from(self.ahead_at(micros) * MICROS);
        let day = i128::from(DAY);
        let part = |of: i128| i64::try_from(of).expect("a day and a time in it are smaller");
        (part(shown.div_euclid(day)), part(shown.rem_euclid(day)))
    }

    /// The point at which the wall clock shows this day and this time of day there (TIME-33): the first of two, and
    /// where the clocks jump over it, the point at which they do (TIME-34). None where no `WallTime` reaches so far.
    pub(crate) fn moment(&self, day: i64, time: i64) -> Option<i64> {
        let shown = i128::from(day) * i128::from(DAY) + i128::from(time);
        let all = [self.ahead]
            .into_iter()
            .chain(self.changes.iter().map(|of| of.1));
        let points = all.map(|ahead| (shown - i128::from(ahead * MICROS), ahead));
        let shows_it = points.filter(|&(at, ahead)| self.ahead_at(at) == ahead);
        let jumps = || {
            let over = |&&(from, ahead): &&(i64, i64)| {
                i128::from(from) + i128::from(ahead * MICROS) > shown
            };
            self.changes.iter().find(over).map(|&(from, _)| from)
        };
        match shows_it.map(|(at, _)| at).min() {
            Some(at) => i64::try_from(at).ok(),
            None => jumps(),
        }
    }
}

/// How the wall clock is set: from this time of the show on, at which it stands on this point, and the time
/// zone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Setting {
    pub(crate) from: i128,
    pub(crate) micros: i64,
    pub(crate) zone: Zone,
}

impl Setting {
    /// A clock that stands from this time of the show on on the point that a text names, in the time zone that stands
    /// there, else in UTC, and behind commas the points at which that one changes, each with what it is from then on;
    /// none where the text names no point, or a change without its zone.
    pub(crate) fn written(text: &str, from: i128) -> Option<Setting> {
        let mut points = text.split(',').map(|point| told(point.trim()));
        let first = points.next()??;
        let micros = first.point(&Zone::utc())?;
        let ahead = match first {
            Told::Point(_, Some(ahead)) => ahead,
            _ => 0,
        };
        let changes = points.map(|told| match told? {
            Told::Point(micros, Some(ahead)) => Some((micros, ahead)),
            _ => None,
        });
        let all = [Some((micros, ahead))].into_iter().chain(changes);
        Some(Setting {
            from,
            micros,
            zone: Zone::changing(all.collect::<Option<_>>()?)?,
        })
    }

    /// Whether the clock goes on for as long as a show can last, before it comes to a point that no `WallTime` is.
    pub(crate) fn lasts(&self) -> bool {
        self.shows(i128::from(i64::MAX)).is_ok()
    }

    /// The point that a clock set like this shows when a tick begins (TIME-22).
    pub(crate) fn shows(&self, begins: i128) -> Result<i64, &'static str> {
        let since = (begins - self.from).div_euclid(MICRO);
        i64::try_from(i128::from(self.micros) + since).map_err(|_| LONG)
    }
}

/// A function of the library over civil time; `format-time` is none of them, for its pattern stands in the
/// text of the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dated {
    /// `(wall-time d c)` (TIME-33).
    WallTime,
    /// `(days-between a b)` (TIME-39).
    DaysBetween,
    /// `(time-between? c a b)` (TIME-36).
    TimeBetween,
    /// `(parse-wall-time s)`, `(parse-date s)` or `(parse-time s)` (TIME-42).
    Parse(Civil),
}

impl Dated {
    pub(crate) fn of(head: &str) -> Option<Dated> {
        Some(match head {
            "wall-time" => Dated::WallTime,
            "days-between" => Dated::DaysBetween,
            "time-between?" => Dated::TimeBetween,
            "parse-wall-time" => Dated::Parse(Civil::WallTime),
            "parse-date" => Dated::Parse(Civil::Date),
            "parse-time" => Dated::Parse(Civil::TimeOfDay),
            _ => return None,
        })
    }

    /// The type of each argument.
    pub(crate) fn takes(self) -> Vec<Declared> {
        let (date, time) = (Civil::Date, Civil::TimeOfDay);
        let civil = |of: &[Civil]| of.iter().map(|&of| Declared::Civil(of)).collect();
        match self {
            Dated::WallTime => civil(&[date, time]),
            Dated::DaysBetween => civil(&[date, date]),
            Dated::TimeBetween => civil(&[time, time, time]),
            Dated::Parse(_) => vec![Declared::String],
        }
    }

    /// The type of what it gives; for a text that of what may stand in it.
    pub(crate) fn gives(self) -> Declared {
        match self {
            Dated::WallTime => Declared::Civil(Civil::WallTime),
            Dated::DaysBetween => Declared::Int,
            Dated::TimeBetween => Declared::Bool,
            Dated::Parse(of) => Declared::Civil(of),
        }
    }

    /// Whether what it gives rests on the time zone.
    pub(crate) fn reads_the_zone(self) -> bool {
        matches!(self, Dated::WallTime | Dated::Parse(Civil::WallTime))
    }
}

/// What reads the time zone of the computer at a node: the call or the field path that stands there (TIME-23,
/// TIME-33, TIME-42, TIME-44), or the form that makes a text of the value there (TIME-43).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ReadBy {
    Itself,
    ItsText,
}

/// Where a program reads the time zone of the computer.
pub(crate) type ZoneReads = HashSet<(usize, ReadBy)>;

/// Whether `c` lies between `a` and `b`, also over midnight (TIME-36 to TIME-38).
pub(crate) fn is_between(c: i64, a: i64, b: i64) -> bool {
    match a < b {
        true => (a..b).contains(&c),
        false => b < a && (c >= a || c < b),
    }
}

/// The days from 1970-01-01 to this one: 365 for each year, and one more for each leap year. A year that
/// begins in March ends with the leap day.
fn days_of(year: i64, month: i64, day: i64) -> i64 {
    let (y, m) = match month < 3 {
        true => (year - 1, month + 9),
        false => (year, month - 3),
    };
    let leaps = y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400);
    365 * y + leaps + (153 * m + 2) / 5 + day - 1 - 719_468
}

/// The year, the month and the day that lies so many days after 1970-01-01. 400 years have 146 097 days, and
/// each begins in March, as in [`days_of`].
fn civil(days: i64) -> (i64, i64, i64) {
    let since = days + 719_468;
    let (ages, day) = (since.div_euclid(146_097), since.rem_euclid(146_097));
    let y = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * y + y / 4 - y / 100);
    let m = (5 * day + 2) / 153;
    let (year, month) = match m < 10 {
        true => (400 * ages + y, m + 3),
        false => (400 * ages + y + 1, m - 9),
    };
    (year, month, day - (153 * m + 2) / 5 + 1)
}

/// The hour, the minute and the second of a time of day.
fn clock(time: i64) -> [i64; 3] {
    let seconds = time / MICROS;
    [seconds / 3600, seconds / 60 % 60, seconds % 60]
}

/// The point that lies so many units of show time later, rounded to a microsecond, at a tie to the even one,
/// in 64 bits (TIME-31).
pub(crate) fn later(micros: i64, units: i128) -> i64 {
    let (whole, rest) = (units.div_euclid(MICRO), units.rem_euclid(MICRO));
    let up = 2 * rest > MICRO || 2 * rest == MICRO && whole.rem_euclid(2) == 1;
    // The lower 64 bits, as TIME-07 has it.
    (i128::from(micros) + whole + i128::from(up)) as i64
}

/// The time from the second point to the first, outside the range of a `Duration` the nearer bound (TIME-30).
pub(crate) fn between(later: i64, earlier: i64) -> i64 {
    time::bounded((i128::from(later) - i128::from(earlier)) * MICRO)
}

/// The numbers that a text writes with this mark between them, each with as many digits as `lengths` allows.
fn numbers<const N: usize>(text: &str, mark: char, lengths: [&[usize]; N]) -> Option<[i64; N]> {
    let mut parts = text.split(mark);
    let mut numbers = [0; N];
    for (number, lengths) in numbers.iter_mut().zip(lengths) {
        let part = parts.next()?;
        let is_one = lengths.contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
        *number = part.parse().ok().filter(|_| is_one)?;
    }
    parts.next().is_none().then_some(numbers)
}

/// The day of these three numbers; none where the calendar has none such.
fn day_of(year: i64, month: i64, day: i64) -> Option<i64> {
    let is_leap = year % 4 == 0 && year % 100 != 0 || year % 400 == 0;
    let last = match month {
        2 => 28 + i64::from(is_leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    (1..=last).contains(&day).then(|| days_of(year, month, day))
}

/// The day that a leaf `yyyy-mm-dd` names (TIME-28); none where there is none such.
pub(crate) fn day_written(text: &str) -> Option<i64> {
    let [year, month, day] = numbers(text, '-', [&[4], &[2], &[2]])?;
    day_of(year, month, day)
}

/// The time of day that a leaf `hh:mm` or `hh:mm:ss` names (TIME-27); none where there is none such.
pub(crate) fn time_written(text: &str) -> Option<i64> {
    let short = || numbers(text, ':', [&[2], &[2]]).map(|[hour, minute]| [hour, minute, 0]);
    let [hour, minute, second] = numbers(text, ':', [&[2], &[2], &[2]]).or_else(short)?;
    let is_one = hour < 24 && minute < 60 && second < 60;
    is_one.then_some((3600 * hour + 60 * minute + second) * MICROS)
}

/// The day that a text from outside names, `yyyy-mm-dd` or `d.m.yyyy` (TIME-41).
fn any_day_written(text: &str) -> Option<i64> {
    match numbers(text, '.', [&[1, 2], &[1, 2], &[4]]) {
        Some([day, month, year]) => day_of(year, month, day),
        None => day_written(text),
    }
}

/// The time of day that a text from outside names, also `h:mm` or `h:mm:ss` (TIME-41).
fn any_time_written(text: &str) -> Option<i64> {
    match text.as_bytes().get(1) {
        Some(b':') => time_written(&format!("0{text}")),
        _ => time_written(text),
    }
}

/// What a text or a number from outside tells of a point of the wall clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Told {
    /// The point, and how many seconds the zone is ahead of UTC that stands in the text, where one does.
    Point(i64, Option<i64>),
    /// The day and the time of day that the clock of the computer shows at it.
    Shown(i64, i64),
}

impl Told {
    /// The point, on a computer in this time zone; none where no `WallTime` reaches so far.
    pub(crate) fn point(self, zone: &Zone) -> Option<i64> {
        match self {
            Told::Point(micros, _) => Some(micros),
            Told::Shown(day, time) => zone.moment(day, time),
        }
    }
}

/// What a text from outside tells of a point (TIME-40, TIME-41); none for any other text.
pub(crate) fn told(text: &str) -> Option<Told> {
    if leaf::kind(text) == Kind::Number {
        return Some(Told::Point(moment_of_a_number(text)?, None));
    }
    if !text.is_ascii() {
        return None;
    }
    let mark = if text.contains('T') { 'T' } else { ' ' };
    let (day, rest) = text.split_once(mark)?;
    let (rest, own) = match rest.strip_suffix('Z') {
        Some(rest) => (rest, Some(0)),
        None => match rest.len().checked_sub(6).map(|at| rest.split_at(at)) {
            Some((rest, away)) if away.starts_with(['+', '-']) => {
                let ahead = time_written(&away[1..])? / MICROS;
                let ahead = if away.starts_with('-') { -ahead } else { ahead };
                (rest, Some(ahead))
            }
            _ => (rest, None),
        },
    };
    let (day, time) = match rest.split_once('.') {
        None => (any_day_written(day)?, any_time_written(rest)?),
        Some((clock, fraction)) => {
            let is_one = !fraction.is_empty() && fraction.bytes().all(|b| b.is_ascii_digit());
            // It stands behind the seconds.
            if !is_one || clock.matches(':').count() != 2 {
                return None;
            }
            let (day, time) = (any_day_written(day)?, any_time_written(clock)?);
            let micros = i64::try_from(shifted(fraction, 6)?).ok()?;
            (day, time + micros)
        }
    };
    // A fraction can round up to the next second, and that to the next day.
    let (day, time) = (day + time / DAY, time % DAY);
    Some(match own {
        Some(ahead) => Told::Point(Zone::fixed(ahead).moment(day, time)?, own),
        None => Told::Shown(day, time),
    })
}

/// The point that a number means which counts from 1970-01-01, 0:00 UTC, by its size in seconds,
/// milliseconds, microseconds or nanoseconds (TIME-40); none where no `WallTime` reaches so far.
pub(crate) fn moment_of_a_number(text: &str) -> Option<i64> {
    let (is_negative, text) = match text.strip_prefix('-') {
        Some(text) => (true, text),
        None => (false, text),
    };
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let whole = whole.trim_start_matches('0');
    // Below 10 to the 11th, the 14th and the 17th.
    let places = match whole.len() {
        0..=11 => 6,
        12..=14 => 3,
        15..=17 => 0,
        _ => -3,
    };
    let digits = format!("{whole}{fraction}");
    let point = whole.len().checked_add_signed(places)?;
    let micros = shifted(&digits, point)?;
    let micros = if is_negative { -micros } else { micros };
    i64::try_from(micros).ok()
}

/// The whole number nearest to these digits with a point before digit `point`, at a tie the even one; none
/// where it has more digits than any time.
fn shifted(digits: &str, point: usize) -> Option<i128> {
    let (whole, rest) = digits.split_at(point.min(digits.len()));
    if point > 30 {
        return None;
    }
    let whole: i128 = format!("0{whole:0<point$}").parse().ok()?;
    let (first, others) = rest.split_at(rest.len().min(1));
    let up = match first {
        "5" => others.bytes().any(|b| b != b'0') || whole % 2 == 1,
        _ => first > "5",
    };
    Some(whole + i128::from(up))
}

/// What a text from outside names of this type, in this time zone where it counts (TIME-42).
pub(crate) fn parsed(of: Civil, text: &str, zone: &Zone) -> Option<i64> {
    match of {
        Civil::Date => any_day_written(text),
        Civil::TimeOfDay => any_time_written(text),
        Civil::WallTime => told(text)?.point(zone),
    }
}

/// The text of a day (TIME-43).
fn text_of_a_day(day: i64) -> String {
    let (year, month, day) = civil(day);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The text of a time of day, without the fraction of its second (TIME-43).
fn text_of_a_time(time: i64) -> String {
    let [hour, minute, second] = clock(time);
    format!("{hour:02}:{minute:02}:{second:02}")
}

/// The text of a value (TIME-43), a point of the wall clock in this time zone.
pub(crate) fn text(of: Civil, value: i64, zone: &Zone) -> String {
    match of {
        Civil::Date => text_of_a_day(value),
        Civil::TimeOfDay => text_of_a_time(value),
        Civil::WallTime => {
            let (day, time) = zone.local(value);
            format!("{} {}", text_of_a_day(day), text_of_a_time(time))
        }
    }
}

/// The value as a report shows it: with every microsecond, and a point of the wall clock in UTC.
pub(crate) fn shown(of: Civil, value: i64) -> String {
    let time = |time: i64| {
        let fraction = format!(".{:06}", time % MICROS);
        let fraction = fraction.trim_end_matches('0').trim_end_matches('.');
        format!("{}{fraction}", text_of_a_time(time))
    };
    match of {
        Civil::Date => text_of_a_day(value),
        Civil::TimeOfDay => time(value),
        Civil::WallTime => {
            let (day, of_day) = Zone::utc().local(value);
            format!("{}T{}Z", text_of_a_day(day), time(of_day))
        }
    }
}

/// How a program names a point on a computer in this time zone: the day and the time that the clock shows there, how
/// many seconds later it is where the clock shows them twice (TIME-34), and the fraction of the second behind them, which
/// a `Float` holds to well below a microsecond (TIME-31, TIME-33). None where the day is none that a leaf writes
/// (TIME-28).
pub(crate) fn call(micros: i64, zone: &Zone) -> Option<String> {
    let (day, time) = zone.local(micros);
    let written = text_of_a_day(day);
    if day_written(&written) != Some(day) {
        return None;
    }
    let behind = micros.checked_sub(zone.moment(day, time - time % MICROS)?)?;
    let mut point = format!("(wall-time {written} {})", text_of_a_time(time));
    match behind / MICROS {
        0 => {}
        later => point = format!("(+ {point} (seconds {later}.0))"),
    }
    match behind % MICROS {
        0 => {}
        later if later < 0 => return None,
        later => point = format!("(+ {point} (seconds 0.{later:06}))"),
    }
    Some(point)
}

/// A language in which `format-time` writes the names of days and months (TIME-47).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Language {
    German,
    English,
}

impl Language {
    pub(crate) fn of(lang: &str) -> Option<Language> {
        match lang {
            "de" => Some(Language::German),
            "en" => Some(Language::English),
            _ => None,
        }
    }

    fn days(self) -> [&'static str; 7] {
        match self {
            Language::German => [
                "Montag",
                "Dienstag",
                "Mittwoch",
                "Donnerstag",
                "Freitag",
                "Samstag",
                "Sonntag",
            ],
            Language::English => WEEKDAYS,
        }
    }

    fn months(self) -> [&'static str; 12] {
        match self {
            Language::German => [
                "Januar",
                "Februar",
                "März",
                "April",
                "Mai",
                "Juni",
                "Juli",
                "August",
                "September",
                "Oktober",
                "November",
                "Dezember",
            ],
            Language::English => [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ],
        }
    }
}

/// A part of the pattern of a `format-time` (TIME-44).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// It stands for itself, also between two `'` (TIME-45).
    Written(String),
    /// This part of the time, as a number of at least so many digits.
    Number(Field, usize),
    /// The name of the day of the week.
    Day,
    /// The name of the month.
    Month,
    /// Letters that stand for nothing (TIME-46).
    Unknown,
}

impl Part {
    fn of(letters: &str) -> Part {
        let field = match letters {
            "yyyy" => Field::Year,
            "MM" | "M" => Field::Month,
            "dd" | "d" => Field::Day,
            "HH" | "H" => Field::Hour,
            "mm" => Field::Minute,
            "ss" => Field::Second,
            "EEEE" => return Part::Day,
            "MMMM" => return Part::Month,
            _ => return Part::Unknown,
        };
        Part::Number(field, letters.len())
    }

    /// Whether a time of this type has this part (TIME-46).
    pub(crate) fn is_of(&self, of: Civil) -> bool {
        let is_of_a_day = match self {
            Part::Written(_) => return true,
            Part::Unknown => return false,
            Part::Day | Part::Month => true,
            Part::Number(field, _) => {
                matches!(field, Field::Year | Field::Month | Field::Day)
            }
        };
        match of {
            Civil::WallTime => true,
            Civil::Date => is_of_a_day,
            Civil::TimeOfDay => !is_of_a_day,
        }
    }

    /// How many bytes it gives at most.
    pub(crate) fn longest(&self) -> usize {
        match self {
            Part::Written(text) => text.len(),
            // A year of six digits with its sign.
            Part::Number(..) => 7,
            Part::Day | Part::Month | Part::Unknown => 10,
        }
    }

    /// Whether it is a name in a language (TIME-47).
    pub(crate) fn is_a_name(&self) -> bool {
        matches!(self, Part::Day | Part::Month)
    }
}

/// Whether a character is a letter (TIME-46). The standard library knows which ones Unicode counts as alphabetic:
/// beside the letters some numbers and signs, and marks that belong to a letter before them. The engine tells the
/// marks of most scripts from letters, but not those of India and its neighbours.
fn is_a_letter(c: char) -> Result<bool, &'static str> {
    if c.is_ascii() || !c.is_alphabetic() {
        return Ok(c.is_ascii_alphabetic());
    }
    let has_other_marks = matches!(
        c,
        '\u{0900}'..='\u{109F}'
            | '\u{1780}'..='\u{17FF}'
            | '\u{1900}'..='\u{1CFF}'
            | '\u{A800}'..='\u{ABFF}'
            | '\u{11000}'..='\u{11FFF}'
            | '\u{16F00}'..='\u{16F9F}'
    );
    if has_other_marks || !unicode::is_known(c) {
        return Err(UNICODE);
    }
    // The letters in circles and squares.
    let is_a_sign = matches!(c, 'Ⓐ'..='ⓩ' | '\u{1F130}'..='\u{1F189}');
    Ok(!c.is_numeric() && !is_a_sign && !unicode::is_a_mark(c))
}

/// The parts of a pattern, read from the left: of a letter as many as stand in a row, and what stands between
/// two `'`.
pub(crate) fn pattern(text: &str) -> Result<Vec<Part>, &'static str> {
    let mut parts = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        if let Some((inside, after)) = rest.strip_prefix('\'').and_then(|at| at.split_once('\'')) {
            parts.push(Part::Written(inside.to_string()));
            rest = after;
            continue;
        }
        let is_a_letter = is_a_letter(first)?;
        let after = match is_a_letter {
            true => rest.trim_start_matches(first),
            false => &rest[first.len_utf8()..],
        };
        let of = &rest[..rest.len() - after.len()];
        parts.push(match is_a_letter {
            true => Part::of(of),
            false => Part::Written(of.to_string()),
        });
        rest = after;
    }
    Ok(parts)
}

/// `(format-time x pattern)` (TIME-44), a point of the wall clock in this time zone. A pattern without the name
/// of a day or a month needs no language.
pub(crate) fn formatted(
    (of, value): (Civil, i64),
    pattern: &[Part],
    language: Option<Language>,
    zone: &Zone,
) -> String {
    let (day, time) = match of {
        Civil::WallTime => zone.local(value),
        Civil::Date => (value, 0),
        Civil::TimeOfDay => (0, value),
    };
    let name = |names: &[&str], field: Field, first: i32| {
        names[usize::try_from(field.part(day) - first).expect("it counts the names")].to_string()
    };
    let language = || language.expect("the checker asks for one");
    let parts = pattern.iter().map(|part| match part {
        Part::Written(text) => text.clone(),
        Part::Number(field @ (Field::Year | Field::Month | Field::Day), digits) => {
            format!("{:0digits$}", field.part(day))
        }
        Part::Number(field, digits) => format!("{:0digits$}", field.part(time)),
        Part::Day => name(&language().days(), Field::Weekday, 0),
        Part::Month => name(&language().months(), Field::Month, 1),
        Part::Unknown => unreachable!("the checker finds it"),
    });
    parts.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TIME-21, TIME-24: a day after each day comes the next one, a year has as many days as it is one with a
    /// leap day, and every seventh day has the same name.
    #[test]
    fn the_days_follow_one_another() {
        let mut before = civil(-1_000_000);
        for days in -999_999..1_000_000 {
            let (year, month, day) = civil(days);
            assert_eq!(days_of(year, month, day), days);
            assert_eq!(day_of(year, month, day), Some(days));
            let next = match (day, month) {
                (1, 1) => (before.0 + 1, 1, 1),
                (1, _) => (before.0, before.1 + 1, 1),
                _ => (before.0, before.1, before.2 + 1),
            };
            assert_eq!((year, month, day), next);
            if day == 1 {
                assert_eq!(day_of(before.0, before.1, before.2 + 1), None);
            }
            let weekday = Field::Weekday.part(days);
            assert_eq!(weekday, Field::Weekday.part(days + 7));
            assert!((0..7).contains(&weekday) && weekday != Field::Weekday.part(days + 1));
            before = (year, month, day);
        }
    }

    /// TIME-27, TIME-28, TIME-42, TIME-43: a day and a time are read as what they are written as.
    #[test]
    fn what_is_written_is_read() {
        for days in (0..60_000).step_by(37) {
            let text = text(Civil::Date, days, &Zone::utc());
            assert_eq!(day_written(&text), Some(days), "{text}");
            assert_eq!(parsed(Civil::Date, &text, &Zone::utc()), Some(days));
        }
        for seconds in (0..86_400).step_by(61) {
            let time = seconds * MICROS;
            let text = text(Civil::TimeOfDay, time, &Zone::utc());
            assert_eq!(time_written(&text), Some(time), "{text}");
            assert_eq!(time_written(&text[..5]), Some(time - time % (60 * MICROS)));
        }
        for zone in [0, 3600, -5 * 3600, 5 * 3600 + 1800].map(Zone::fixed) {
            for micros in (-3..40).map(|k| k * 41_000_000 * MICROS) {
                let text = text(Civil::WallTime, micros, &zone);
                let (day, time) = zone.local(micros);
                assert_eq!(told(&text), Some(Told::Shown(day, time)), "{text}");
                assert_eq!(zone.moment(day, time), Some(micros));
                let shown = shown(Civil::WallTime, micros);
                let own = Some(0);
                assert_eq!(told(&shown), Some(Told::Point(micros, own)), "{shown}");
            }
        }
    }

    /// TIME-40: a number means the same point in each of the units that its size names.
    #[test]
    fn a_number_shows_its_unit() {
        for seconds in [200_000_000i64, 1_766_429_241, 99_999_999_999] {
            let micros = Some(seconds * MICROS);
            for zeros in ["", "000", "000000", "000000000"] {
                assert_eq!(moment_of_a_number(&format!("{seconds}{zeros}")), micros);
                assert_eq!(moment_of_a_number(&format!("00{seconds}{zeros}.0")), micros);
                let before = moment_of_a_number(&format!("-{seconds}{zeros}"));
                assert_eq!(before, Some(-seconds * MICROS));
            }
        }
        // At a tie the even one.
        assert_eq!(moment_of_a_number("0.0000005"), Some(0));
        assert_eq!(moment_of_a_number("0.0000015"), Some(2));
        assert_eq!(moment_of_a_number("0.00000050000001"), Some(1));
        assert_eq!(moment_of_a_number(&"9".repeat(40)), None);
    }

    /// TIME-31: a microsecond more or less, and at a tie the even one.
    #[test]
    fn a_later_point_is_rounded() {
        for (units, micros) in [
            (0, 0),
            (MICRO, 1),
            (-MICRO, -1),
            (MICRO / 2, 0),
            (MICRO / 2 + 1, 1),
            (3 * MICRO / 2, 2),
            (-MICRO / 2, 0),
            (-3 * MICRO / 2, -2),
        ] {
            assert_eq!(later(40, units), 40 + micros, "{units}");
        }
        assert_eq!(later(i64::MAX, MICRO), i64::MIN);
        assert_eq!(between(5, 3), 2 * between(1, 0));
        assert_eq!(between(i64::MAX, i64::MIN), i64::MAX);
    }

    /// TIME-36 to TIME-38: from `a` to `b` and from `b` to `a` together are all times of the day.
    #[test]
    fn each_time_lies_on_one_side() {
        for a in 0..5 {
            for b in 0..5 {
                for c in 0..5 {
                    let (there, back) = (is_between(c, a, b), is_between(c, b, a));
                    assert_eq!(there || back, a != b);
                    assert!(!(there && back));
                }
            }
        }
    }

    /// TIME-44 to TIME-46: a pattern falls into letters in a row, what stands between two `'`, and the rest.
    #[test]
    fn a_pattern_is_read_from_the_left() {
        let written = |text: &str| Part::Written(text.to_string());
        let read = |text: &str| pattern(text).expect("each is known");
        assert_eq!(
            read("dd.MM 'um' H"),
            [
                Part::Number(Field::Day, 2),
                written("."),
                Part::Number(Field::Month, 2),
                written(" "),
                written("um"),
                written(" "),
                Part::Number(Field::Hour, 1),
            ]
        );
        assert_eq!(read("'"), [written("'")]);
        assert_eq!(read("''"), [written("")]);
        assert_eq!(read("ddd"), [Part::Unknown]);
        assert_eq!(read("ää"), [Part::Unknown]);
        assert_eq!(read("'ä'"), [written("ä")]);
        assert_eq!(read("–"), [written("–")]);
        // Letters without a partner, and what Unicode counts as alphabetic and is none.
        for letter in ["年", "ש", "ع", "ア", "ﾞ", "한"] {
            assert_eq!(read(letter), [Part::Unknown], "{letter}");
        }
        for sign in ["Ⓐ", "🅐", "Ⅳ", "\u{0345}"] {
            assert_eq!(read(sign), [written(sign)], "{sign}");
        }
        assert_eq!(pattern("क"), Err(UNICODE));
    }
}
