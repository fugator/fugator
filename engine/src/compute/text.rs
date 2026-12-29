//! What the functions over text and `format` give (`82-text`), lane by lane.

use std::borrow::Cow;
use std::sync::Arc as Rc;

use super::Walk;
use crate::civil::{self, Civil};
use crate::column::{Column, Data, Lists, Mask};
use crate::module;
use crate::text::{self, Part, Place, Text};
use crate::zone::{self, Zone};

/// How long the text of an `Int`, a `Float` and a `Bool` is at most.
const LONGEST_INT: usize = 11;
const LONGEST_FLOAT: usize = 48;
const LONGEST_BOOL: usize = 5;
/// And that of a time, whose year has six digits at most.
const LONGEST_TIME: usize = 24;

/// To find the clusters of a text takes about as long for a byte as so many steps.
const CLUSTERED: usize = 16;

impl Walk<'_, '_, '_> {
    pub(super) fn compute_text(
        &mut self,
        instance: usize,
        of: Text,
        nodes: &[usize],
        active: Mask,
    ) -> Result<Column, &'static str> {
        // Events are read like a list of them.
        let first = (instance, nodes[0]);
        let events = matches!(self.computed(first).data, Data::Events(_));
        let events = events.then(|| Data::List(self.elements_in(first)));
        let args = nodes.iter().map(|&k| &self.computed((instance, k)).data);
        let mut args: Vec<&Data> = args.collect();
        args[0] = events.as_ref().unwrap_or(args[0]);
        // A text that it makes is no more than a few times as long as what it reads.
        let read = length_of_texts(&args, &active);
        match of {
            Text::Graphemes => self.more_steps(read.saturating_mul(CLUSTERED))?,
            Text::StartsWith | Text::ParseInt | Text::ParseFloat => self.more_steps(read)?,
            _ => self.more_elements(read)?,
        }
        let args = nodes.iter().map(|&k| &self.computed((instance, k)).data);
        let mut args: Vec<&Data> = args.collect();
        args[0] = events.as_ref().unwrap_or(args[0]);
        let string = |k: usize, lane: usize| match args[k] {
            Data::String(texts) => &*texts[lane],
            _ => unreachable!("the checker gives a String"),
        };
        let first = |lane: usize| string(0, lane);
        let zone = self.zone_for(&args, &active)?;
        let data = match of {
            Text::Str => strings(&active, |lane| {
                Ok(args.iter().map(|of| text_of(of, lane, zone)).collect())
            })?,
            Text::Upper => strings(&active, |lane| text::upper(first(lane)))?,
            Text::Lower => strings(&active, |lane| text::lower(first(lane)))?,
            Text::Trim => strings(&active, |lane| Ok(text::trimmed(first(lane))?.into()))?,
            Text::DropLastGrapheme => strings(&active, |lane| {
                Ok(text::without_the_last(first(lane))?.into())
            })?,
            Text::Join => {
                let Data::List(lists) = args[0] else {
                    unreachable!("the checker gives a List")
                };
                strings(&active, |lane| {
                    let (of, begin, length) = lists.piece(lane);
                    let texts = (begin..begin + length).map(|k| text_of(of, k, zone));
                    Ok(texts.collect::<Vec<_>>().join(string(1, lane)))
                })?
            }
            Text::Split => lists(&active, |lane| {
                Ok(text::split(first(lane), string(1, lane)))
            })?,
            Text::Chars => lists(&active, |lane| text::clusters(first(lane)))?,
            Text::Graphemes => {
                let count = |lane| Ok(text::clusters(first(lane))?.len() as i32);
                Data::Int(each(&active, 0, count)?)
            }
            Text::StartsWith => Data::Bool(each(&active, false, |lane| {
                Ok(first(lane).starts_with(string(1, lane)))
            })?),
            Text::ParseInt => {
                let numbers: Vec<_> = each(&active, None, |lane| text::int_in(first(lane)))?;
                return Ok(self.numbers(&numbers, Data::Int, active));
            }
            Text::ParseFloat => {
                let numbers: Vec<_> = each(&active, None, |lane| text::float_in(first(lane)))?;
                return Ok(self.numbers(&numbers, Data::Float, active));
            }
        };
        Ok(Column::new(data, active))
    }

    /// The time zone of the computer, where the text of one of these rests on it.
    fn zone_for(&self, args: &[&Data], active: &[bool]) -> Result<&Zone, &'static str> {
        let is_one = |of: &&Data| matches!(of, Data::Civil(Civil::WallTime, _));
        match args.iter().any(is_one) {
            true => self.zone(active),
            false => Ok(&zone::UTC),
        }
    }

    /// Each number as a `Some`, and a `None` where there is none (LIB-44).
    pub(super) fn numbers<T: Copy + Default, V: FromIterator<T>>(
        &self,
        of: &[Option<T>],
        data: impl Fn(V) -> Data,
        active: Mask,
    ) -> Column {
        let numbers = data(of.iter().map(|of| of.unwrap_or_default()).collect());
        let one = of.iter().enumerate().map(|(lane, of)| of.map(|_| lane));
        self.options(&numbers, one.collect(), active)
    }

    /// The pattern of a `format` with an argument at each of its places (TEXT-12).
    pub(super) fn compute_format(
        &mut self,
        instance: usize,
        parts: &[Part],
        nodes: &[usize],
        active: Mask,
    ) -> Result<Column, &'static str> {
        let args = nodes.iter().map(|&k| &self.computed((instance, k)).data);
        let read = length_of_texts(&args.collect::<Vec<_>>(), &active);
        self.more_elements(read)?;
        let args = nodes[1..].iter();
        let args: Vec<&Data> = args.map(|&k| &self.computed((instance, k)).data).collect();
        let zone = self.zone_for(&args, &active)?;
        let data = strings(&active, |lane| {
            let mut args = args.iter();
            let mut next = || *args.next().expect("the checker counts the arguments");
            let texts = parts.iter().map(|part| match part {
                Part::Written(text) => text.into(),
                Part::Place(Place::Text) => text_of(next(), lane, zone),
                Part::Place(Place::Rounded(places)) => match next() {
                    Data::Float(x) => text::rounded(x[lane], *places).into(),
                    _ => unreachable!("the checker gives a Float"),
                },
                Part::Place(Place::Filled(digits)) => match next() {
                    Data::Int(n) => text::filled(n[lane], *digits).into(),
                    _ => unreachable!("the checker gives an Int"),
                },
            });
            Ok(texts.collect())
        })?;
        Ok(Column::new(data, active))
    }
}

/// How many bytes the texts of these arguments have at most in the lanes that compute, and one more for each of
/// them; where the first is a list, the others stand between each two of its texts (TEXT-23).
fn length_of_texts(args: &[&Data], active: &[bool]) -> usize {
    let lanes = active.iter().enumerate().filter(|&(_, &a)| a);
    let mut all = 0usize;
    for (lane, _) in lanes {
        let mut times = 1;
        for &of in args {
            let length = match of {
                Data::List(lists) => {
                    let (of, begin, length) = lists.piece(lane);
                    times = length;
                    let texts = (begin..begin + length).map(|k| length_of(of, k));
                    texts.fold(0, usize::saturating_add)
                }
                _ => length_of(of, lane).saturating_mul(times),
            };
            all = all.saturating_add(length);
        }
    }
    all
}

fn length_of(of: &Data, lane: usize) -> usize {
    1 + match of {
        Data::String(texts) | Data::Keyword(texts) => texts[lane].len(),
        Data::Int(_) => LONGEST_INT,
        Data::Float(_) => LONGEST_FLOAT,
        Data::Bool(_) => LONGEST_BOOL,
        Data::Civil(..) => LONGEST_TIME,
        _ => text_of(of, lane, &zone::UTC).len(),
    }
}

/// The text of a value (TEXT-08), in this time zone (TIME-43).
fn text_of<'d>(of: &'d Data, lane: usize, zone: &Zone) -> Cow<'d, str> {
    match of {
        Data::String(texts) | Data::Keyword(texts) => (&*texts[lane]).into(),
        Data::Int(n) => n[lane].to_string().into(),
        Data::Float(x) => text::of_float(x[lane]).into(),
        Data::Bool(b) => b[lane].to_string().into(),
        Data::Civil(of, values) => civil::text(*of, values[lane], zone).into(),
        _ => {
            let (names, cases) = of.names_of_cases().zip(of.cases()).expect("it has a text");
            module::written(&names.parts[cases[lane]]).into()
        }
    }
}

/// What this gives in each lane that computes, and in the others something of no meaning.
fn each<T: Clone, V: FromIterator<T>>(
    active: &[bool],
    nothing: T,
    value: impl Fn(usize) -> Result<T, &'static str>,
) -> Result<V, &'static str> {
    let lanes = active.iter().enumerate();
    lanes
        .map(|(lane, &a)| match a {
            true => value(lane),
            false => Ok(nothing.clone()),
        })
        .collect()
}

pub(super) fn strings(
    active: &[bool],
    text: impl Fn(usize) -> Result<String, &'static str>,
) -> Result<Data, &'static str> {
    each(active, Rc::from(""), |lane| Ok(text(lane)?.into())).map(Data::String)
}

fn lists<'s>(
    active: &[bool],
    parts: impl Fn(usize) -> Result<Vec<&'s str>, &'static str>,
) -> Result<Data, &'static str> {
    let parts: Vec<Vec<&str>> = each(active, Vec::new(), parts)?;
    let texts = parts.iter().flatten().map(|&text| text.into());
    let texts = Data::String(texts.collect());
    Ok(Data::List(Lists::of_lengths(
        parts.iter().map(Vec::len),
        texts,
    )))
}
