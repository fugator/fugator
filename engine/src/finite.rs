//! Values that are not finite outside of the walk (`98-finite`): what a script sends and what a Control starts with.

use crate::{Texels, Value};

/// Whether every number in this value is finite. What has none counts as finite, and so does what a host or a network
/// gets as a whole.
pub(crate) fn is_finite(value: &Value) -> bool {
    match value {
        Value::Float(x) => x.is_finite(),
        Value::List(values)
        | Value::Vector(values)
        | Value::Curve(values)
        | Value::Mesh(values)
        | Value::Anim(values)
        | Value::Case {
            payload: values, ..
        } => values.iter().all(is_finite),
        Value::Pair(parts) => parts.iter().all(is_finite),
        Value::Map(entries) => entries
            .iter()
            .all(|(key, value)| is_finite(key) && is_finite(value)),
        Value::Pool { places, .. } => places.iter().flatten().all(is_finite),
        Value::Record { fields, .. } | Value::Layers(fields) => {
            fields.iter().all(|(_, value)| is_finite(value))
        }
        Value::Events(events) => events.values.iter().all(is_finite),
        Value::Raster { texels, .. } => are_finite(texels),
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
        | Value::Audio(_)
        | Value::ToWrite { .. }
        | Value::OscMessage { .. }
        | Value::Medium(_) => true,
    }
}

fn are_finite(texels: &Texels) -> bool {
    match texels {
        Texels::Int(_) | Texels::Bool(_) => true,
        Texels::Float(all) => all.iter().all(|x| x.is_finite()),
        Texels::Vector(components) => components.iter().all(are_finite),
        Texels::Others(all) => all.iter().all(is_finite),
    }
}

/// A number, a vector or a colour as a start value: the neutral one where it is not finite (FINITE-13 to FINITE-15).
pub(crate) fn as_a_start(value: Value) -> Value {
    if is_finite(&value) {
        return value;
    }
    match value {
        Value::Float(_) => Value::Float(0.0),
        Value::Vector(components) => {
            Value::Vector(components.iter().map(|_| Value::Float(0.0)).collect())
        }
        other => other,
    }
}
