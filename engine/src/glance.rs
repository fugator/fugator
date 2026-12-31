//! What there is to see of the expressions of a program while it runs, for a host that looks into it
//! ([`Host::watches`](crate::play::Host::watches)): of each what it gives, in short. Nothing here changes what the program
//! gives, and a large value is not taken whole: of a list the first elements, of a raster how large it is.

use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use crate::Value;
use crate::column::{Data, Names, Of};
use crate::module::written;

/// How many elements of a list are taken, how many parts of a record, and how many characters of a text.
const ELEMENTS: usize = 8;
const PARTS: usize = 16;
const LETTERS: usize = 80;

/// How deep it goes into a value.
const DEEPEST: usize = 3;

/// How someone looks at what the expressions of a program give.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Watching {
    /// Nobody does.
    #[default]
    Not,
    /// Someone does in a show: what a tick does not hand over by itself is not to be seen.
    Reads,
    /// Someone does who works on it: each expression is computed by itself and says
    /// what it gives.
    Keeps,
}

/// What there is to see of an expression.
#[derive(Clone, Debug, PartialEq)]
pub struct Looked {
    /// Where it stands in the text of the program; of a stage of a `|>`, which is a call only with the value that comes into it
    /// (DEFOP-31), where it begins.
    pub at: Range<usize>,
    /// In how many places it gives something: for each call of the operator and for each element in which it stands.
    pub places: usize,
    /// Whether it may give something in more places, of which nothing is known: what stands is not computed again, and in a
    /// show not even for whoever looks.
    pub more: bool,
    /// What it gives in the first of them, or gave when it was computed last; none where it has not given anything yet.
    pub gives: Option<Glance>,
    /// The smallest and the largest number, where it gives one in several places.
    pub range: Option<[f64; 2]>,
    /// Why it has no value, where it has none in some place, and in how many.
    pub lacks: Option<(String, usize)>,
    /// How long ago one saw it computed last; none where the tick has a value of it.
    pub rests: Option<Duration>,
    /// The events that came last, or that a `Bool` was true which is false now, and how long ago; none for anything else, and
    /// where nobody has seen that.
    pub came: Option<(Glance, Duration)>,
}

/// A value, as far as one sees it at a glance.
#[derive(Clone, Debug, PartialEq)]
pub enum Glance {
    /// A single value, such as a number.
    Value(Value),
    /// A colour: red, green and blue, multiplied with its opacity, and that.
    Colour([f32; 4]),
    /// The numbers of a vector.
    Numbers(Vec<Value>),
    /// A record with its fields, as many as are taken, and how many more there are.
    Record(String, Vec<(String, Glance)>, usize),
    /// A case of an enum with its payload.
    Case(String, Vec<Glance>),
    /// How many elements it has, of what kind, and the first of them; of events the last.
    Many(Many, usize, Vec<Glance>),
    /// How many texels a raster has in each direction.
    Picture(Vec<u32>),
    /// What has no short form, by the name of its type.
    Other(&'static str),
    /// It lies deeper than one looks.
    Deeper,
}

/// What it is of which there are many.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Many {
    List,
    Map,
    Pool,
    Events,
    /// The points of a curve or a mesh, or the keys of an animation.
    Points,
    /// The clips of a score.
    Clips,
}

impl Looked {
    /// The same expression runs elsewhere, too.
    pub(crate) fn joins(&mut self, other: &Looked) {
        let of = |of: &Looked| of.range.or(of.gives.as_ref()?.number().map(|x| [x; 2]));
        self.more |= other.more;
        match (self.places, other.places) {
            (_, 0) if self.places > 0 => {}
            // Neither runs: what the one gave that has run last.
            (0, 0) if self.rests <= other.rests => {}
            (0, _) => {
                self.gives.clone_from(&other.gives);
                (self.range, self.rests) = (other.range, other.rests);
            }
            _ => {
                self.range = match (of(self), of(other)) {
                    (Some([a, b]), Some([c, d])) => Some([a.min(c), b.max(d)]),
                    (one, other) => one.or(other),
                };
            }
        }
        self.places += other.places;
        self.lacks = match (self.lacks.take(), &other.lacks) {
            (Some((text, places)), Some((_, more))) => Some((text, places + more)),
            (one, other) => one.or(other.clone()),
        };
        let ago = |of: &Looked| of.came.as_ref().map(|(_, ago)| *ago);
        if ago(self).is_none_or(|own| ago(other).is_some_and(|ago| ago < own)) {
            self.came.clone_from(&other.came);
        }
    }
}

impl Glance {
    /// The number, if it is one that is finite.
    pub fn number(&self) -> Option<f64> {
        let number = match self {
            Glance::Value(Value::Int(n)) => f64::from(*n),
            Glance::Value(Value::Float(x)) => f64::from(*x),
            _ => return None,
        };
        number.is_finite().then_some(number)
    }

    /// What there is to see of the value in this lane.
    pub(crate) fn of(data: &Data, lane: usize) -> Glance {
        Glance::within(data, lane, 0)
    }

    fn within(data: &Data, lane: usize, depth: usize) -> Glance {
        if depth > DEEPEST {
            return Glance::Deeper;
        }
        match data {
            Data::Int(_)
            | Data::Float(_)
            | Data::Bool(_)
            | Data::Keyword(_)
            | Data::Unit(_)
            | Data::ShowTime(_)
            | Data::Duration(_)
            | Data::Civil(..)
            | Data::Id(_)
            | Data::Size(_) => Glance::Value(data.value(lane)),
            Data::String(texts) => {
                let text = &texts[lane];
                let end = text.char_indices().nth(LETTERS).map(|(end, _)| end);
                let text = match end {
                    Some(end) => format!("{}…", &text[..end]),
                    None => text.to_string(),
                };
                Glance::Value(Value::String(text))
            }
            Data::Record(of) => Glance::of_a_record(of.names(), of.fields(), lane, depth),
            Data::Case(of) => {
                let case = of.numbers()[lane];
                let payload = of.payloads().iter().find(|(number, _)| *number == case);
                let payload = payload.into_iter().flat_map(|(_, parts)| parts);
                let payload = payload.take(PARTS);
                let payload = payload.map(|part| Glance::within(part, lane, depth + 1));
                let name = written(&of.names().parts[case]).to_string();
                Glance::Case(name, payload.collect())
            }
            Data::List(of) => {
                let (of, begin, length) = of.piece(lane);
                Glance::many(Many::List, of, (begin, length), depth)
            }
            Data::Pool(of) => {
                let (values, begin, length) = of.values.piece(lane);
                match of.kinds[lane].on_the_gpu {
                    // To read its elements would take time.
                    true => Glance::Many(Many::Pool, length, Vec::new()),
                    false => Glance::many(Many::Pool, values, (begin, length), depth),
                }
            }
            Data::Events(of) => {
                let events = &of[lane].values;
                let last = events[events.len().saturating_sub(ELEMENTS)..].iter();
                let last = last.map(Glance::of_a_value).collect();
                Glance::Many(Many::Events, events.len(), last)
            }
            Data::Score(of) => {
                let (clips, length) = (of[lane].pieces().next(), of[lane].len());
                match clips {
                    Some(clips) => Glance::many(Many::Clips, clips, (0, length), depth),
                    None => Glance::Many(Many::Clips, 0, Vec::new()),
                }
            }
            Data::Raster(of) => Glance::Picture(of[lane].size.sides().to_vec()),
            Data::Audio(_) => Glance::Other("Audio"),
            Data::Layout(_) => Glance::Other("Layout"),
            Data::Function(_) => Glance::Other("fn"),
            Data::ToWrite(_) => Glance::Other("ToWrite"),
            Data::OscMessage(_) => Glance::Other("OscMessage"),
            Data::TexelPlace(_) | Data::Away(_) => Glance::Deeper,
        }
    }

    fn many(of: Many, elements: &Data, (begin, length): (usize, usize), depth: usize) -> Glance {
        let first = begin..begin + length.min(ELEMENTS);
        let first = first.map(|k| Glance::within(elements, k, depth + 1));
        Glance::Many(of, length, first.collect())
    }

    fn of_a_record(names: &Arc<Names>, fields: &[Data], lane: usize, depth: usize) -> Glance {
        let list = |of: Many| match fields.first() {
            Some(Data::List(entries)) => {
                let (entries, begin, length) = entries.piece(lane);
                Glance::many(of, entries, (begin, length), depth)
            }
            _ => Glance::Deeper,
        };
        if fields.iter().any(|of| matches!(of, Data::Away(_))) {
            return Glance::Deeper;
        }
        match names.of {
            Of::Map => return list(Many::Map),
            Of::Geometry(_) => return list(Many::Points),
            Of::Vector if fields.len() == 4 => {
                let channel = |k: usize| match fields[k].value(lane) {
                    Value::Float(x) => x,
                    _ => 0.0,
                };
                return Glance::Colour([0, 1, 2, 3].map(channel));
            }
            Of::Vector => {
                return Glance::Numbers(fields.iter().map(|of| of.value(lane)).collect());
            }
            Of::Named | Of::Pair | Of::Rasters => {}
        }
        let parts = names.parts.iter().zip(fields).take(PARTS);
        let parts = parts.map(|(name, of)| {
            let of = Glance::within(of, lane, depth + 1);
            (written(name).to_string(), of)
        });
        let more = fields.len().saturating_sub(PARTS);
        Glance::Record(written(&names.name).to_string(), parts.collect(), more)
    }

    /// The same of a value that has come from outside.
    fn of_a_value(value: &Value) -> Glance {
        match value {
            Value::Record { name, fields } => {
                let parts = fields.iter().take(PARTS);
                let parts = parts.map(|(name, of)| (written(name).into(), Glance::of_a_value(of)));
                let more = fields.len().saturating_sub(PARTS);
                Glance::Record(written(name).to_string(), parts.collect(), more)
            }
            Value::Case { name, payload } => {
                let payload = payload.iter().take(PARTS).map(Glance::of_a_value);
                Glance::Case(written(name).to_string(), payload.collect())
            }
            Value::List(items) => {
                let first = items.iter().take(ELEMENTS).map(Glance::of_a_value);
                Glance::Many(Many::List, items.len(), first.collect())
            }
            Value::Vector(parts) => Glance::Numbers(parts.clone()),
            Value::Raster { size, .. } => Glance::Picture(size.clone()),
            Value::Int(_)
            | Value::Float(_)
            | Value::Bool(_)
            | Value::String(_)
            | Value::Keyword(_)
            | Value::Unit
            | Value::ShowTime(_)
            | Value::Duration(_)
            | Value::Civil(..)
            | Value::Id(_)
            | Value::Size(_) => Glance::Value(value.clone()),
            _ => Glance::Deeper,
        }
    }
}
