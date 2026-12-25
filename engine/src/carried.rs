//! Which values a port carries (PORT-17): those of the types without parts, records, enums and lists of
//! them. The checker sees the types of what a program sends; what a script sends and a start value are
//! looked at when they come, as the model does.

use std::collections::HashSet;

use crate::Value;
use crate::library::{ERR, Generic, OK, Vector};
use crate::scope::{Declared, Defined, Parts};

impl Declared {
    /// Whether the engine sends values of this type: all but functions, rasters and those of a type that
    /// nobody knows, also where one lies in another value.
    pub(crate) fn can_be_sent(&self, types: &[Defined]) -> bool {
        let mut seen = HashSet::new();
        let mut todo = vec![self];
        while let Some(of) = todo.pop() {
            match of {
                Declared::List(_)
                | Declared::Option(_)
                | Declared::Result(_)
                | Declared::Pair(_)
                | Declared::Map(_) => todo.extend(of.args()),
                Declared::Named(k) => {
                    if !seen.insert(*k) {
                        continue;
                    }
                    match &types[*k].parts {
                        Parts::Record(fields) => todo.extend(fields),
                        Parts::Enum(cases) => todo.extend(cases.iter().flatten()),
                    }
                }
                Declared::Events(_)
                | Declared::Raster(..)
                | Declared::Function(_)
                | Declared::Variable(_)
                | Declared::Untyped => return false,
                _ => {}
            }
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
        self.has_the_value(value, types, false)
    }

    /// Whether this value has the type, and a port of an island carries it where the model looks at it: it does not
    /// know the types of keywords and ids there, nor the records of the library.
    pub(crate) fn is_carried(&self, value: &Value, types: &[Defined]) -> bool {
        self.has_the_value(value, types, true)
    }

    /// The walk is as deep as the value.
    fn has_the_value(&self, value: &Value, types: &[Defined], at_a_port: bool) -> bool {
        let is_unknown = match self {
            Declared::Keyword | Declared::Id => true,
            Declared::Named(k) => types[*k].node.is_none(),
            _ => false,
        };
        if at_a_port && is_unknown {
            return false;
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
            | (Declared::OscMessage, Value::OscMessage { .. })
            | (Declared::Id, Value::Id(_)) => true,
            (Declared::ToWrite { is_a_picture }, Value::ToWrite { content, .. }) => {
                *is_a_picture == matches!(**content, Value::Raster { .. })
            }
            (Declared::Civil(of), Value::Civil(is, _)) => of == is,
            (Declared::Vector(of), Value::Vector(components)) => {
                *of == Vector::of_these(components)
            }
            (Declared::List(of), Value::List(values)) => values
                .iter()
                .all(|value| of.has_the_value(value, types, at_a_port)),
            (Declared::Option(of), Value::Case { name, payload }) => {
                match (Generic::of(name), &payload[..]) {
                    (Some(Generic::Some), [value]) => of.has_the_value(value, types, at_a_port),
                    (Some(Generic::None), []) => true,
                    _ => false,
                }
            }
            (Declared::Result(of), Value::Case { name, payload }) => {
                match (Generic::of(name), &payload[..]) {
                    (Some(Generic::Ok), [value]) => of[OK].has_the_value(value, types, at_a_port),
                    (Some(Generic::Err), [error]) => of[ERR].has_the_value(error, types, at_a_port),
                    _ => false,
                }
            }
            (Declared::Pair(of), Value::Pair(parts)) => {
                let mut each = of.iter().zip(&parts[..]);
                each.all(|(of, value)| of.has_the_value(value, types, at_a_port))
            }
            (Declared::Map(of), Value::Map(entries)) => entries.iter().all(|(key, value)| {
                of[0].has_the_value(key, types, at_a_port)
                    && of[1].has_the_value(value, types, at_a_port)
            }),
            (Declared::Named(k), Value::Record { name, fields }) => {
                let Defined { names, parts, .. } = &types[*k];
                let Parts::Record(of) = parts else {
                    return false;
                };
                let mut each = of.iter().zip(fields);
                names.name == *name
                    && each.all(|(of, (_, value))| of.has_the_value(value, types, at_a_port))
            }
            (Declared::Named(k), Value::Case { name, payload }) => {
                let Defined { names, parts, .. } = &types[*k];
                let Parts::Enum(cases) = parts else {
                    return false;
                };
                let case = names.parts.iter().position(|case| case == name);
                case.is_some_and(|case| {
                    let mut each = cases[case].iter().zip(payload);
                    each.all(|(of, value)| of.has_the_value(value, types, at_a_port))
                })
            }
            _ => false,
        }
    }
}

/// How much a value holds: each number, list, record, pair and map counts, and each character of a text.
pub(crate) fn size(value: &Value) -> usize {
    match value {
        Value::String(text) | Value::Keyword(text) => 1 + text.len(),
        Value::List(values)
        | Value::Vector(values)
        | Value::Case {
            payload: values, ..
        } => 1 + values.iter().map(size).sum::<usize>(),
        Value::Record { fields, .. } => 1 + fields.iter().map(|(_, of)| size(of)).sum::<usize>(),
        Value::Audio(voices) => 1 + voices.len(),
        Value::ToWrite { name, content } => {
            let texels = match &**content {
                Value::Raster { size, .. } => size.iter().map(|&side| side as usize).product(),
                content => size(content),
            };
            1 + name.len() + texels
        }
        Value::OscMessage { address, arguments } => {
            1 + address.len() + arguments.iter().map(size).sum::<usize>()
        }
        Value::Pair(parts) => 1 + parts.iter().map(size).sum::<usize>(),
        Value::Map(entries) => {
            1 + (entries.iter().map(|(key, value)| size(key) + size(value))).sum::<usize>()
        }
        _ => 1,
    }
}
