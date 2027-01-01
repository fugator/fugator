//! Which values a port carries (PORT-17): those of the types without parts, records, enums, lists and events of
//! them. The checker sees the types of what a program sends; what a script sends and a start value are
//! looked at when they come, as the model does, which knows no events there.

use std::collections::HashSet;
use std::sync::Arc;

use crate::column::Names;
use crate::identity::bits;
use crate::library::{BuiltIn, ERR, Generic, OK, Vector};
use crate::part::FAULT;
use crate::port::TYPE_AT_A_PORT;
use crate::scope::{Declared, Defined, Dimensions, Geometry, Parts};
use crate::score;
use crate::sound;
use crate::{Events, Step, Texels, Value};

/// How a value is looked at for its type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    /// Of the rasters only a picture in colour has one, and nothing that has points.
    Plain,
    /// Rasters of any texels, what has points, events and cameras too.
    Whole,
    /// As the model looks at a type that is written in the text: a value of a type that it does not know there has it not.
    AsWritten,
}

impl Declared {
    /// Whether the engine sends values of this type: all but functions and those of a type that nobody knows, also
    /// where one lies in another value. Nothing outside of `main` makes a raster (box `island-rasters`), so a value of
    /// a type in which one can lie holds none.
    pub(crate) fn can_be_sent(&self, types: &[Defined]) -> bool {
        self.holds_only(types, &|of| {
            !matches!(
                of,
                Declared::Function(_) | Declared::Variable(_) | Declared::Untyped
            )
        })
    }

    /// Whether no function, raster or events can lie in a value of this type.
    pub(crate) fn is_of_plain_parts(&self, types: &[Defined]) -> bool {
        self.can_be_sent(types)
            && self.holds_only(types, &|of| {
                !matches!(of, Declared::Raster(..) | Declared::Events(_))
            })
    }

    /// Whether a raster can lie in a value of this type.
    pub(crate) fn can_hold_a_raster(&self, types: &[Defined]) -> bool {
        !self.holds_only(types, &|of| !matches!(of, Declared::Raster(..)))
    }

    /// Whether this holds of the type and of each that can lie in it.
    fn holds_only(&self, types: &[Defined], holds: &dyn Fn(&Declared) -> bool) -> bool {
        let mut seen = HashSet::new();
        let mut todo = vec![self];
        while let Some(of) = todo.pop() {
            if !holds(of) {
                return false;
            }
            if let Declared::Named(k) = of {
                if !seen.insert(*k) {
                    continue;
                }
                match &types[*k].parts {
                    Parts::Record(fields) => todo.extend(fields),
                    Parts::Enum(cases) => todo.extend(cases.iter().flatten()),
                }
            }
            todo.extend(of.args());
        }
        true
    }

    /// Whether an output of `main` carries it.
    pub(crate) fn is_plain(&self) -> bool {
        matches!(
            self,
            Declared::Int | Declared::Float | Declared::Bool | Declared::String | Declared::Unit
        )
    }

    /// Whether this value has the type.
    pub(crate) fn is_type_of(&self, value: &Value, types: &[Defined]) -> bool {
        self.has_the_value(value, types, Look::Plain)
    }

    /// The same also for a raster of any texels, for what has points, for events and for a camera.
    pub(crate) fn is_type_of_any(&self, value: &Value, types: &[Defined]) -> bool {
        self.has_the_value(value, types, Look::Whole)
    }

    /// Whether this value has the type, and a port of an island carries it where the model looks at it: it does not
    /// know the types of keywords, ids, events and cameras there, nor that of a raster or the records of `79-poses`.
    pub(crate) fn is_carried(&self, value: &Value, types: &[Defined]) -> bool {
        self.has_the_value(value, types, Look::AsWritten)
    }

    /// The type that a value says of itself, with [`Declared::Untyped`] for what it leaves open, such as the type of the
    /// elements of an empty list. None where it has no type of this version, or the model says none, as of a curve and of
    /// a record of `79-poses`; the reason to stop where the engine does not look. The walk is as deep as the value.
    pub(crate) fn of_value(
        value: &Value,
        types: &[Defined],
    ) -> Result<Option<Declared>, &'static str> {
        /// The type of all these; none where one has none or another one than those before.
        fn of_all<'v>(
            values: impl Iterator<Item = &'v Value>,
            types: &[Defined],
        ) -> Result<Option<Declared>, &'static str> {
            let mut out = Some(Declared::Untyped);
            for value in values {
                let next = Declared::of_value(value, types)?;
                out = out.zip(next).and_then(|(all, of)| all.together_with(&of));
            }
            Ok(out)
        }

        let named = |name: &str| {
            let is_it = |of: &Defined| match &of.parts {
                Parts::Record(_) => of.names.name == name,
                Parts::Enum(_) => of.names.parts.iter().any(|case| case == name),
            };
            let of = Declared::Named(types.iter().position(is_it)?);
            of.is_carried(value, types).then_some(of)
        };
        Ok(Some(match value {
            Value::Int(_) => Declared::Int,
            Value::Float(_) => Declared::Float,
            Value::Bool(_) => Declared::Bool,
            Value::String(_) => Declared::String,
            Value::Unit => Declared::Unit,
            Value::ShowTime(_) => Declared::ShowTime,
            Value::Duration(_) => Declared::Duration,
            Value::Civil(of, _) => Declared::Civil(*of),
            Value::Vector(components) => Declared::Vector(Vector::of_these(components)),
            Value::Stereo(_) => Declared::Vector(Vector::STEREO),
            Value::Keyword(_) | Value::Id(_) => return Ok(None),
            Value::List(values) => {
                let of = of_all(values.iter(), types)?;
                return Ok(of.map(|of| Declared::List(Arc::new(of))));
            }
            Value::Pair(parts) => {
                let of = [&parts[0], &parts[1]].map(|part| Declared::of_value(part, types));
                let [first, second] = of;
                let both = first?.zip(second?);
                return Ok(both.map(|(a, b)| Declared::Pair(Arc::new([a, b]))));
            }
            Value::Map(entries) => {
                let keys = of_all(entries.iter().map(|(key, _)| key), types)?;
                let values = of_all(entries.iter().map(|(_, value)| value), types)?;
                let both = keys.zip(values);
                return Ok(both.map(|(k, v)| Declared::Map(Arc::new([k, v]))));
            }
            Value::Case { name, payload } => match Generic::of(name) {
                Some(of @ (Generic::Some | Generic::None | Generic::Ok | Generic::Err)) => {
                    let Some(held) = of_all(payload.iter(), types)? else {
                        return Ok(None);
                    };
                    match of {
                        Generic::Ok => Declared::Result(Arc::new([held, Declared::Untyped])),
                        Generic::Err => Declared::Result(Arc::new([Declared::Untyped, held])),
                        _ => Declared::Option(Arc::new(held)),
                    }
                }
                Some(of) if of.case().is_some() => {
                    // The number of a clip is none of what the edit is made of.
                    let clip = payload.last().filter(|_| of != Generic::RemoveClip);
                    let Some(clip) = clip else {
                        return Ok(Some(Declared::edit(Declared::Untyped)));
                    };
                    let clip = Declared::of_value(clip, types)?;
                    return Ok(clip.map(|clip| Declared::edit(clip.carried().clone())));
                }
                _ => return Ok(named(name)),
            },
            Value::Record { name, fields }
                if *name == score::names_of_a_clip().name && named(name).is_none() =>
            {
                let what = Declared::of_value(&fields[score::WHAT].1, types)?;
                return Ok(what.map(Declared::clip));
            }
            Value::Score { clips, .. } => {
                let Some(clip) = of_all(clips.iter(), types)? else {
                    return Ok(None);
                };
                Declared::Score(Arc::new(match clip {
                    Declared::Clip(_) => clip.carried().clone(),
                    _ => Declared::Untyped,
                }))
            }
            Value::Record { name, .. } => return Ok(named(name)),
            Value::Audio(_) => Declared::Audio,
            Value::Layout(_) => Declared::Layout,
            Value::OscMessage { .. } => Declared::OscMessage,
            Value::ToWrite { content, .. } => Declared::ToWrite {
                is_a_picture: matches!(**content, Value::Raster { .. }),
            },
            // The model takes each of colours for a picture, whatever its dimensions.
            Value::Raster { size, texels }
                if size.len() != Dimensions::Two.count()
                    && matches!(texels, Texels::Vector(of) if of.len() == Vector::COLOR.count) =>
            {
                return Err(FAULT);
            }
            Value::Raster { .. } | Value::Medium(_) => {
                let color = Arc::new(Declared::Vector(Vector::COLOR));
                let of = Declared::Raster(Dimensions::Two, color);
                return Ok(of.is_type_of(value, types).then_some(of));
            }
            Value::Curve(_) | Value::Mesh(_) | Value::Anim(_) => return Ok(None),
            _ => return Err(TYPE_AT_A_PORT),
        }))
    }

    /// The one type of two values of which these are the types, each with what the other leaves open.
    fn together_with(&self, other: &Declared) -> Option<Declared> {
        let two = |a: &[Declared; 2], b: &[Declared; 2]| {
            let first = a[0].together_with(&b[0])?;
            Some(Arc::new([first, a[1].together_with(&b[1])?]))
        };
        Some(match (self, other) {
            (Declared::Untyped, of) | (of, Declared::Untyped) => of.clone(),
            (Declared::List(a), Declared::List(b)) => Declared::List(Arc::new(a.together_with(b)?)),
            (Declared::Option(a), Declared::Option(b)) => {
                Declared::Option(Arc::new(a.together_with(b)?))
            }
            (Declared::Result(a), Declared::Result(b)) => Declared::Result(two(a, b)?),
            (Declared::Pair(a), Declared::Pair(b)) => Declared::Pair(two(a, b)?),
            (Declared::Map(a), Declared::Map(b)) => Declared::Map(two(a, b)?),
            (Declared::Score(a), Declared::Score(b)) => {
                Declared::Score(Arc::new(a.together_with(b)?))
            }
            (Declared::Clip(_), Declared::Clip(_)) => {
                Declared::clip(self.carried().together_with(other.carried())?)
            }
            (Declared::Edit(_), Declared::Edit(_)) => {
                Declared::edit(self.carried().together_with(other.carried())?)
            }
            (a, b) => (a == b).then(|| a.clone())?,
        })
    }

    /// The walk is as deep as the value.
    fn has_the_value(&self, value: &Value, types: &[Defined], look: Look) -> bool {
        if look == Look::AsWritten {
            let is_unknown = match self {
                Declared::Keyword
                | Declared::Id
                | Declared::Camera
                | Declared::Events(_)
                | Declared::Raster(..) => true,
                Declared::Geometry(of, _) => *of != Geometry::Curve,
                Declared::Named(k) => !types[*k].is_as_written(),
                _ => false,
            };
            if is_unknown {
                return false;
            }
        }
        match (self, value) {
            (Declared::Int, Value::Int(_))
            | (Declared::Float, Value::Float(_))
            | (Declared::Bool, Value::Bool(_))
            | (Declared::String, Value::String(_))
            | (Declared::Unit, Value::Unit)
            | (Declared::Keyword, Value::Keyword(_))
            | (Declared::ShowTime, Value::ShowTime(_))
            | (Declared::Duration, Value::Duration(_))
            | (Declared::Audio, Value::Audio(_))
            | (Declared::Layout, Value::Layout(_))
            | (Declared::OscMessage, Value::OscMessage { .. })
            | (Declared::Id | Declared::StrokeId, Value::Id(_)) => true,
            (Declared::ToWrite { is_a_picture }, Value::ToWrite { content, .. }) => {
                *is_a_picture == matches!(**content, Value::Raster { .. })
            }
            (Declared::Civil(of), Value::Civil(is, _)) => of == is,
            (Declared::Vector(of), Value::Vector(components)) => {
                *of == Vector::of_these(components)
            }
            (Declared::Vector(of), Value::Stereo(_)) => *of == Vector::STEREO,
            // All its texels have one type.
            (Declared::Raster(dimensions, of), Value::Raster { size, texels })
                if look == Look::Whole =>
            {
                let mut texels = texels.values();
                size.len() == dimensions.count()
                    && texels
                        .next()
                        .is_none_or(|texel| of.has_the_value(&texel, types, look))
            }
            (Declared::Geometry(Geometry::Curve, of), Value::Curve(points)) => {
                let mut points = points.iter();
                points.all(|point| of.has_the_value(point, types, look))
            }
            (Declared::Geometry(Geometry::Mesh, of), Value::Mesh(points))
            | (Declared::Geometry(Geometry::Anim, of), Value::Anim(points))
                if look == Look::Whole =>
            {
                let mut points = points.iter();
                points.all(|point| of.has_the_value(point, types, look))
            }
            (Declared::Events(of), Value::Events(events)) if look == Look::Whole => {
                let mut values = events.values.iter();
                values.all(|value| of.has_the_value(value, types, look))
            }
            (Declared::Camera, Value::Record { name, fields }) if look == Look::Whole => {
                let of = Names::of_a_camera();
                of.name == *name && of.parts.iter().eq(fields.iter().map(|(field, _)| field))
            }
            (Declared::Raster(Dimensions::Two, of), Value::Raster { size, texels }) => {
                let Texels::Vector(channels) = texels else {
                    return false;
                };
                let mut channels = channels.iter();
                size.len() == 2
                    && **of == Declared::Vector(Vector::COLOR)
                    && channels.len() == Vector::COLOR.count
                    && channels.all(|channel| matches!(channel, Texels::Float(_)))
            }
            // It stands for a raster of colours.
            (Declared::Raster(Dimensions::Two, of), Value::Medium(picture)) => {
                **of == Declared::Vector(Vector::COLOR) && picture.is_seen()
            }
            (Declared::List(of), Value::List(values)) => values
                .iter()
                .all(|value| of.has_the_value(value, types, look)),
            (Declared::Option(of), Value::Case { name, payload }) => {
                match (Generic::of(name), &payload[..]) {
                    (Some(Generic::Some), [value]) => of.has_the_value(value, types, look),
                    (Some(Generic::None), []) => true,
                    _ => false,
                }
            }
            (Declared::Result(of), Value::Case { name, payload }) => {
                match (Generic::of(name), &payload[..]) {
                    (Some(Generic::Ok), [value]) => of[OK].has_the_value(value, types, look),
                    (Some(Generic::Err), [error]) => of[ERR].has_the_value(error, types, look),
                    _ => false,
                }
            }
            (Declared::Pair(of), Value::Pair(parts)) => {
                let mut each = of.iter().zip(&parts[..]);
                each.all(|(of, value)| of.has_the_value(value, types, look))
            }
            (Declared::Map(of), Value::Map(entries)) => entries.iter().all(|(key, value)| {
                of[0].has_the_value(key, types, look) && of[1].has_the_value(value, types, look)
            }),
            (Declared::Named(_) | Declared::Clip(_), Value::Record { name, fields }) => {
                let (names, of) = match self {
                    Declared::Named(k) => match &types[*k].parts {
                        Parts::Record(of) => (&types[*k].names, &of[..]),
                        Parts::Enum(_) => return false,
                    },
                    _ => (score::names_of_a_clip(), self.args()),
                };
                let mut each = of.iter().zip(&names.parts).zip(fields);
                names.name == *name
                    && of.len() == fields.len()
                    && each.all(|((of, part), (field, value))| {
                        part == field && of.has_the_value(value, types, look)
                    })
            }
            (Declared::Edit(_), Value::Case { name, payload }) => {
                let case = Generic::of(name).and_then(Generic::case);
                let held = case.filter(|&(of, _)| of == BuiltIn::Edit);
                let held = held.and_then(|(_, case)| self.held_in(case));
                held.is_some_and(|held| {
                    let mut each = held.iter().zip(payload);
                    held.len() == payload.len()
                        && each.all(|(of, value)| of.has_the_value(value, types, look))
                })
            }
            (Declared::Score(of), Value::Score { clips, .. }) => {
                let clip = Declared::clip(Declared::clone(of));
                clips
                    .iter()
                    .all(|value| clip.has_the_value(value, types, look))
            }
            (Declared::Named(k), Value::Case { name, payload }) => {
                let Defined { names, parts, .. } = &types[*k];
                let Parts::Enum(cases) = parts else {
                    return false;
                };
                let case = names.parts.iter().position(|case| case == name);
                case.is_some_and(|case| {
                    let mut each = cases[case].iter().zip(payload);
                    cases[case].len() == payload.len()
                        && each.all(|(of, value)| of.has_the_value(value, types, look))
                })
            }
            _ => false,
        }
    }
}

/// Whether two values are the same to the bit (INCR-10): 0.0 and -0.0 are not. Of events their values count, and not
/// from which messages they come.
pub(crate) fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Float(a), Value::Float(b)) => bits(*a) == bits(*b),
        (Value::List(a), Value::List(b))
        | (Value::Vector(a), Value::Vector(b))
        | (Value::Stereo(a), Value::Stereo(b))
        | (Value::Curve(a), Value::Curve(b))
        | (Value::Mesh(a), Value::Mesh(b))
        | (Value::Anim(a), Value::Anim(b)) => all(a, b, same),
        (Value::Events(a), Value::Events(b)) => all(&a.values, &b.values, same),
        (Value::Pair(a), Value::Pair(b)) => all(&a[..], &b[..], same),
        (Value::Map(a), Value::Map(b)) => all(a, b, |a, b| same(&a.0, &b.0) && same(&a.1, &b.1)),
        (Value::Pool { places: x, .. }, Value::Pool { places: y, .. }) => {
            let is_one = |x: &Option<Value>, y: &Option<Value>| match (x, y) {
                (Some(x), Some(y)) => same(x, y),
                _ => x.is_none() && y.is_none(),
            };
            all(x, y, is_one)
        }
        (
            Value::Record { name, fields },
            Value::Record {
                name: other,
                fields: others,
            },
        ) => name == other && all(fields, others, same_part),
        (Value::Layers(a), Value::Layers(b)) => all(a, b, same_part),
        (
            Value::Case { name, payload },
            Value::Case {
                name: other,
                payload: others,
            },
        ) => name == other && all(payload, others, same),
        (
            Value::Raster { size, texels },
            Value::Raster {
                size: other,
                texels: others,
            },
        ) => size == other && same_texels(texels, others),
        (Value::Audio(a), Value::Audio(b)) => all(a, b, |a, b| {
            let is_one = |a: &Step, b: &Step| match (a, b) {
                (Step::Element(a, k), Step::Element(b, l)) => k == l && same(a, b),
                _ => a == b,
            };
            (&a.name, a.time) == (&b.name, b.time)
                && bits(a.factor) == bits(b.factor)
                && all(&a.places, &b.places, |a, b| bits(*a) == bits(*b))
                && all(&a.call, &b.call, is_one)
        }),
        (Value::Layout(a), Value::Layout(b)) => a.is_the_same(b),
        (
            Value::ToWrite { name, content },
            Value::ToWrite {
                name: other,
                content: others,
            },
        ) => name == other && same(content, others),
        (
            Value::OscMessage { address, arguments },
            Value::OscMessage {
                address: other,
                arguments: others,
            },
        ) => address == other && all(arguments, others, same),
        (
            Value::Score { clips, free, reach },
            Value::Score {
                clips: others,
                free: other_free,
                reach: other_reach,
            },
        ) => (free, reach) == (other_free, other_reach) && all(clips, others, same),
        (
            Value::Int(_)
            | Value::Bool(_)
            | Value::String(_)
            | Value::Keyword(_)
            | Value::Unit
            | Value::ShowTime(_)
            | Value::Duration(_)
            | Value::Civil(..)
            | Value::Id(_)
            | Value::Size(_)
            | Value::Medium(_),
            _,
        ) => a == b,
        (
            Value::Float(_)
            | Value::List(_)
            | Value::Vector(_)
            | Value::Stereo(_)
            | Value::Curve(_)
            | Value::Mesh(_)
            | Value::Anim(_)
            | Value::Events(_)
            | Value::Pair(_)
            | Value::Map(_)
            | Value::Pool { .. }
            | Value::Record { .. }
            | Value::Layers(_)
            | Value::Case { .. }
            | Value::Raster { .. }
            | Value::Audio(_)
            | Value::Layout(_)
            | Value::ToWrite { .. }
            | Value::OscMessage { .. }
            | Value::Score { .. },
            _,
        ) => false,
    }
}

/// Whether these are as many, and each is as the one at its place.
fn all<T>(a: &[T], b: &[T], is_same: impl Fn(&T, &T) -> bool) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| is_same(a, b))
}

fn same_part((name, a): &(String, Value), (other, b): &(String, Value)) -> bool {
    name == other && same(a, b)
}

fn same_texels(a: &Texels, b: &Texels) -> bool {
    match (a, b) {
        (Texels::Float(a), Texels::Float(b)) => all(a, b, |a, b| bits(*a) == bits(*b)),
        (Texels::Vector(a), Texels::Vector(b)) => all(a, b, same_texels),
        (Texels::Others(a), Texels::Others(b)) => all(a, b, same),
        _ => a == b,
    }
}

/// How deep values lie in one another in it, as [`Data::depth`](crate::column::Data::depth) counts it.
pub(crate) fn depth(value: &Value) -> usize {
    let mut most = 0;
    each_part(value, &mut |part| most = most.max(depth(part)));
    match value {
        // Something stands in a list also where it has no elements.
        Value::List(_) | Value::Pool { .. } => 1 + most.max(1),
        // These have a list of their vertices, and a map has one of pairs.
        Value::Curve(_) | Value::Mesh(_) | Value::Anim(_) => 2 + most.max(1),
        Value::Map(_) => 3 + most,
        _ => 1 + most,
    }
}

/// Whether it is a raster or one lies in it.
pub(crate) fn holds_a_raster(value: &Value) -> bool {
    let mut holds = matches!(value, Value::Raster { .. });
    each_part(value, &mut |part| holds |= holds_a_raster(part));
    holds
}

/// Shows each value that lies in this one, not what lies in those.
fn each_part<'v>(value: &'v Value, see: &mut dyn FnMut(&'v Value)) {
    match value {
        Value::List(values)
        | Value::Vector(values)
        | Value::Stereo(values)
        | Value::Curve(values)
        | Value::Mesh(values)
        | Value::Anim(values)
        | Value::Events(Events { values, .. })
        | Value::OscMessage {
            arguments: values, ..
        }
        | Value::Case {
            payload: values, ..
        }
        | Value::Score { clips: values, .. } => values.iter().for_each(see),
        Value::Record { fields, .. } | Value::Layers(fields) => {
            fields.iter().for_each(|(_, value)| see(value));
        }
        Value::Pair(parts) => parts.iter().for_each(see),
        Value::Pool { places, .. } => places.iter().flatten().for_each(see),
        Value::Map(entries) => entries.iter().for_each(|(key, value)| {
            see(key);
            see(value);
        }),
        Value::ToWrite { content, .. } => see(content),
        // What they hold cannot hold one of them.
        Value::Raster { .. } | Value::Audio(_) | Value::Layout(_) => {}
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
        | Value::Size(_)
        | Value::Medium(_) => {}
    }
}

/// How many numbers of a picture take no more room than one value.
const NUMBERS_IN_A_VALUE: usize = 12;
const _: () = assert!(NUMBERS_IN_A_VALUE * size_of::<f32>() <= size_of::<Value>());

/// How much a message with this value takes of what a run holds at most: as much as the value holds, and for a picture
/// as many values as have room where its numbers lie.
pub(crate) fn load(value: &Value) -> usize {
    match value {
        Value::Raster { texels, .. } => 1 + room(texels),
        Value::Medium(picture) => 1 + picture.numbers().div_ceil(NUMBERS_IN_A_VALUE),
        _ => size(value),
    }
}

fn room(texels: &Texels) -> usize {
    match texels {
        Texels::Int(of) => of.len().div_ceil(NUMBERS_IN_A_VALUE),
        Texels::Float(of) => of.len().div_ceil(NUMBERS_IN_A_VALUE),
        Texels::Bool(of) => of.len().div_ceil(NUMBERS_IN_A_VALUE),
        Texels::Vector(parts) => parts.iter().map(room).sum(),
        Texels::Others(values) => values.iter().map(size).sum(),
    }
}

/// How much a value holds: each number, list, record, pair and map counts, and each character of a text.
pub(crate) fn size(value: &Value) -> usize {
    match value {
        Value::String(text) | Value::Keyword(text) => 1 + text.len(),
        Value::List(values)
        | Value::Vector(values)
        | Value::Stereo(values)
        | Value::Curve(values)
        | Value::Mesh(values)
        | Value::Anim(values)
        | Value::Score { clips: values, .. }
        | Value::Case {
            payload: values, ..
        } => 1 + values.iter().map(size).sum::<usize>(),
        Value::Record { fields, .. } => 1 + fields.iter().map(|(_, of)| size(of)).sum::<usize>(),
        Value::Events(events) => 1 + events.values.iter().map(size).sum::<usize>(),
        Value::Audio(voices) => sound::size(voices),
        Value::Layout(text) => text.elements(),
        Value::ToWrite { name, content } => 1 + name.len() + size(content),
        Value::Raster { size, .. } => size.iter().map(|&side| side as usize).product(),
        Value::OscMessage { address, arguments } => {
            1 + address.len() + arguments.iter().map(size).sum::<usize>()
        }
        Value::Pair(parts) => 1 + parts.iter().map(size).sum::<usize>(),
        Value::Pool { places, .. } => 1 + places.iter().flatten().map(size).sum::<usize>(),
        Value::Map(entries) => {
            1 + (entries.iter().map(|(key, value)| size(key) + size(value))).sum::<usize>()
        }
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::column::{Data, Names};

    /// A value that comes from outside is as deep as the column that is made of it, so that nothing comes in with which a
    /// program could not compute.
    #[test]
    fn a_value_is_as_deep_as_its_column() {
        let list = |values: &[Value]| Value::List(values.to_vec());
        let map = |value: &Value| Value::Map(vec![(Value::Int(1), value.clone())]);
        // The one record that needs no definition.
        let names = Names::of_a_camera();
        let record = |value: &Value| Value::Record {
            name: names.name.clone(),
            fields: names
                .parts
                .iter()
                .map(|name| (name.clone(), value.clone()))
                .collect(),
        };
        let vector = Value::Vector(vec![Value::Float(1.0), Value::Float(2.0)]);
        let mut values = vec![
            Value::Int(1),
            Value::String("a".to_string()),
            list(&[]),
            Value::Map(Vec::new()),
            Value::Curve(vec![vector.clone(), vector.clone()]),
            Value::Mesh(Vec::new()),
            Value::Pool {
                places: vec![None, Some(vector.clone())],
                on_the_gpu: false,
            },
            vector,
        ];
        for _ in 0..3 {
            for value in &values {
                assert_eq!(depth(value), Data::of(value, 1, &[]).depth(), "{value:?}");
            }
            let deeper = values.iter().flat_map(|value| {
                let pair = Value::Pair(Box::new([value.clone(), Value::Int(1)]));
                [
                    list(&[value.clone(), value.clone()]),
                    map(value),
                    record(value),
                    pair,
                ]
            });
            values = deeper.collect();
        }
    }

    /// INCR-10: two rasters are the same where each texel is, to the bit, whatever a texel is made of.
    #[test]
    fn rasters_are_the_same_where_each_bit_is() {
        let raster = |texels: Texels| Value::Raster {
            size: vec![2, 1],
            texels,
        };
        let floats = |a: f32, b: f32| Texels::Float(vec![a, b]);
        let rasters = [
            floats(0.0, 1.0),
            floats(-0.0, 1.0),
            floats(f32::NAN, 1.0),
            floats(0.0, 2.0),
            Texels::Vector(vec![floats(0.0, 1.0), floats(0.0, 1.0)]),
            Texels::Vector(vec![floats(0.0, 1.0), floats(-0.0, 1.0)]),
            Texels::Vector(vec![floats(0.0, 1.0)]),
            Texels::Others(vec![Value::Float(0.0), Value::Float(1.0)]),
            Texels::Others(vec![Value::Float(-0.0), Value::Float(1.0)]),
        ];
        for (k, one) in rasters.iter().enumerate() {
            for (l, other) in rasters.iter().enumerate() {
                let [one, other] = [one, other].map(|of| raster(of.clone()));
                assert_eq!(same(&one, &other), k == l, "{one:?} and {other:?}");
            }
        }
    }
}
