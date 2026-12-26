//! Civil time (`74-time`, from TIME-21 on): `wall-clock`, the parts of a time, the functions over days and times
//! of day, and the operators over the points of the wall clock.
//!
//! What rests on the wall clock or on its time zone stops the engine where nothing has set the clock
//! ([`NO_CLOCK`]), but only in a lane that computes.

use std::borrow::Cow;

use super::Walk;
use super::cells::Key;
use super::kernel::fields_of;
use super::text::strings;
use super::time::{each, over_times};
use crate::civil::{self, Civil, Dated, Field, Language, NO_CLOCK, Part};
use crate::column::{Column, Data, Mask};
use crate::op::Op;
use crate::row::Row;
use crate::time::LONG;
use crate::zone::{self, Zone};

/// The time on this path of fields, where one lies there, and the fields behind it.
pub(super) fn civil_on<'d, 'n>(
    of: &'d Data,
    path: &'n str,
) -> Option<(&'d Data, impl Iterator<Item = &'n str> + use<'n>)> {
    let (mut of, mut names) = (of, fields_of(path).peekable());
    loop {
        names.peek()?;
        match of {
            Data::Civil(..) => return Some((of, names)),
            Data::Record(_) => match of.behind(names.next().into_iter()) {
                Cow::Borrowed(field) => of = field,
                Cow::Owned(_) => return None,
            },
            _ => return None,
        }
    }
}

impl Walk<'_, '_, '_> {
    /// The time zone of the computer in this tick, which matters only where a lane computes with it.
    pub(super) fn zone(&self, active: &[bool]) -> Result<&Zone, &'static str> {
        match &self.turn.post.clock {
            Some(clock) => Ok(&clock.zone),
            None if active.contains(&true) => Err(NO_CLOCK),
            None => Ok(&zone::UTC),
        }
    }

    /// What the wall clock shows when the tick begins (TIME-22), in each of these lanes, or what the fields on
    /// this path give of it.
    pub(super) fn wall_clock(&self, path: &str, active: &[bool]) -> Result<Data, &'static str> {
        let shows = match &self.turn.post.clock {
            _ if !active.contains(&true) => 0,
            Some(clock) => clock.shows(self.turn.clock.begins(self.turn.k))?,
            None => return Err(NO_CLOCK),
        };
        let shows = Data::Civil(Civil::WallTime, vec![shows; active.len()]);
        self.parts_of_a_time(shows, fields_of(path), active)
    }

    /// What these fields give of a time, one of the other (TIME-23 to TIME-26).
    pub(super) fn parts_of_a_time<'n>(
        &self,
        of: Data,
        names: impl Iterator<Item = &'n str>,
        active: &[bool],
    ) -> Result<Data, &'static str> {
        let mut of = of;
        for name in names {
            let Data::Civil(kind, values) = &of else {
                unreachable!("the checker finds fields only in times")
            };
            let field = kind.field(name);
            let field = field.expect("the checker passes only fields of the time");
            of = match field {
                Field::Date | Field::Time => {
                    let zone = self.zone(active)?;
                    let local = |lane: usize| match (zone.local(values[lane]), field) {
                        ((day, _), Field::Date) => day,
                        ((_, time), _) => time,
                    };
                    let kind = match field {
                        Field::Date => Civil::Date,
                        _ => Civil::TimeOfDay,
                    };
                    Data::Civil(kind, each(active, local))
                }
                _ => {
                    let parts: Row<i32> = each(active, |lane| field.part(values[lane]));
                    match field {
                        Field::Weekday => self.weekdays(&parts),
                        _ => Data::Int(parts),
                    }
                }
            };
        }
        Ok(of)
    }

    /// The days of the week with these numbers (TIME-26).
    fn weekdays(&self, numbers: &[i32]) -> Data {
        let names = &self.scoped.types[self.scoped.weekday].names;
        let cases = numbers.iter().map(|&n| n.unsigned_abs() as usize);
        let cases: Vec<usize> = cases.collect();
        let is_there = |case: &usize| cases.contains(case);
        let payloads = (0..names.parts.len()).filter(is_there);
        let payloads = payloads.map(|case| (case, Vec::new())).collect();
        Data::of_cases(names, cases, payloads)
    }

    pub(super) fn compute_dated(
        &self,
        (instance, id): Key,
        of: Dated,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let args = self.arguments(id).iter();
        let args: Vec<&Data> = args.map(|&k| &self.computed((instance, k)).data).collect();
        let time = |k: usize, lane: usize| match args[k] {
            Data::Civil(_, values) => values[lane],
            _ => unreachable!("the checker gives a time"),
        };
        let data = match of {
            Dated::WallTime => {
                let zone = self.zone(&active)?;
                let moments = active.iter().enumerate().map(|(lane, &a)| match a {
                    true => zone.moment(time(0, lane), time(1, lane)).ok_or(LONG),
                    false => Ok(0),
                });
                Data::Civil(Civil::WallTime, moments.collect::<Result<_, _>>()?)
            }
            Dated::DaysBetween => Data::Int(each(&active, |lane| {
                let days = time(1, lane) - time(0, lane);
                i32::try_from(days).expect("no day lies further away than a `WallTime` reaches")
            })),
            Dated::TimeBetween => Data::Bool(each(&active, |lane| {
                civil::is_between(time(0, lane), time(1, lane), time(2, lane))
            })),
            Dated::Parse(of) => {
                let Data::String(texts) = args[0] else {
                    unreachable!("the checker gives a String")
                };
                let zone = match of {
                    Civil::WallTime => self.zone(&active)?,
                    _ => &zone::UTC,
                };
                let values: Vec<_> = each(&active, |lane| civil::parsed(of, &texts[lane], zone));
                return Ok(self.numbers(&values, |values| Data::Civil(of, values), active));
            }
        };
        Ok(Column::new(data, active))
    }

    /// `(format-time x pattern)` (TIME-44).
    pub(super) fn compute_format_time(
        &mut self,
        (instance, time): Key,
        pattern: &[Part],
        language: Option<Language>,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let lanes = active.iter().filter(|&&a| a).count();
        let longest: usize = pattern.iter().map(Part::longest).sum();
        self.more_elements(lanes.saturating_mul(1 + longest))?;
        let Data::Civil(of, values) = &self.computed((instance, time)).data else {
            unreachable!("the checker gives a time")
        };
        let zone = match of {
            Civil::WallTime => self.zone(&active)?,
            _ => &zone::UTC,
        };
        let data = strings(&active, |lane| {
            Ok(civil::formatted(
                (*of, values[lane]),
                pattern,
                language,
                zone,
            ))
        })?;
        Ok(Column::new(data, active))
    }
}

/// `+` or `-` where one of the arguments is a point of the wall clock or a time of day, lane by lane from the left
/// (TIME-29 to TIME-32); none where no argument is one.
pub(super) fn over_civil(op: Op, args: &[&Column]) -> Option<Data> {
    let has_one = args.iter().any(|arg| matches!(arg.data, Data::Civil(..)));
    if !has_one || !matches!(op, Op::Add | Op::Subtract) {
        return None;
    }
    let lanes = 0..args[0].active.len();
    let mut so_far = args[0].clone();
    for next in &args[1..] {
        so_far.data = match (&so_far.data, &next.data) {
            (Data::Civil(_, a), Data::Civil(_, b)) => {
                Data::Duration(lanes.clone().map(|k| civil::between(a[k], b[k])).collect())
            }
            (Data::Civil(of, a), Data::Duration(d)) | (Data::Duration(d), Data::Civil(of, a)) => {
                let units = |k: usize| match op {
                    Op::Add => i128::from(d[k]),
                    _ => -i128::from(d[k]),
                };
                let later = lanes.clone().map(|k| civil::later(a[k], units(k)));
                Data::Civil(*of, later.collect())
            }
            _ => over_times(op, &[&so_far, *next]).expect("the others are over spans"),
        };
    }
    Some(so_far.data)
}
