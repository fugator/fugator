//! Values that are not finite outside of the walk (`98-finite`): what a script sends and what a Control starts with.

use crate::scope::Defined;
use crate::{Texels, Value, compute};

/// Whether every number in this value is finite, also among the arguments of a message for an `OscOut`. What has none
/// counts as finite.
pub(crate) fn is_finite(value: &Value) -> bool {
    match value {
        Value::Float(x) => x.is_finite(),
        Value::List(values)
        | Value::Vector(values)
        | Value::Stereo(values)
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
        Value::Score { clips, .. } => clips.iter().all(is_finite),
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
        // Its places are no numbers that a program counts with; it is taken as a whole (FINITE-06).
        | Value::Layout(_)
        | Value::ToWrite { .. }
        | Value::Medium(_) => true,
        Value::OscMessage { arguments, .. } => arguments.iter().all(is_finite),
    }
}

/// Whether a message for an `OscOut` lies in this value in which a number is not finite.
pub(crate) fn has_a_message_that_is_not(value: &Value) -> bool {
    let any = |values: &[Value]| values.iter().any(has_a_message_that_is_not);
    match value {
        Value::OscMessage { .. } => !is_finite(value),
        Value::List(values)
        | Value::Case {
            payload: values, ..
        } => any(values),
        Value::Pair(parts) => any(&parts[..]),
        Value::Map(entries) => entries.iter().any(|(_, of)| has_a_message_that_is_not(of)),
        Value::Pool { places, .. } => places.iter().flatten().any(has_a_message_that_is_not),
        Value::Record { fields, .. } => fields.iter().any(|(_, of)| has_a_message_that_is_not(of)),
        Value::Score { clips, .. } => any(clips),
        _ => false,
    }
}

fn are_finite(texels: &Texels) -> bool {
    match texels {
        Texels::Int(_) | Texels::Bool(_) => true,
        Texels::Float(all) => all_are_finite(all),
        Texels::Vector(components) => components.iter().all(are_finite),
        Texels::Others(all) => all.iter().all(is_finite),
    }
}

/// Whether each of these is finite. It looks at many of them in one step, which a search that may end at each one cannot.
fn all_are_finite(numbers: &[f32]) -> bool {
    const AT_ONCE: usize = 1 << 12;
    let are_finite = |some: &[f32]| some.iter().fold(true, |all, x| all & x.is_finite());
    numbers.chunks(AT_ONCE).all(are_finite)
}

/// Whether a part of this value is finite, if it has one: a number, a vector or a colour counts as a whole, as in a cell
/// (FINITE-06).
pub(crate) fn has_a_finite_part(value: &Value) -> bool {
    match value {
        Value::List(values)
        | Value::Curve(values)
        | Value::Mesh(values)
        | Value::Anim(values)
        | Value::Case {
            payload: values, ..
        } => values.iter().any(has_a_finite_part),
        Value::Pair(parts) => parts.iter().any(has_a_finite_part),
        Value::Map(entries) => entries.iter().any(|(_, value)| has_a_finite_part(value)),
        Value::Pool { places, .. } => places.iter().flatten().any(has_a_finite_part),
        Value::Record { fields, .. } | Value::Layers(fields) => {
            fields.iter().any(|(_, value)| has_a_finite_part(value))
        }
        Value::Raster { texels, .. } => {
            (0..texels.len()).any(|texel| has_a_finite_part(&texels.value(texel)))
        }
        Value::Score { clips, .. } => clips.iter().any(has_a_finite_part),
        _ => is_finite(value),
    }
}

/// This value as a start value beside a guard: the neutral value for each part that is not finite (FINITE-15).
pub(crate) fn as_a_start(value: Value, types: &[Defined]) -> Result<Value, &'static str> {
    match is_finite(&value) {
        true => Ok(value),
        false => compute::a_start_of(&value, types),
    }
}

#[cfg(test)]
mod tests {
    use super::all_are_finite;

    /// FINITE-06: one number that is not finite counts wherever it stands, also behind the last whole step.
    #[test]
    fn one_number_counts_wherever_it_stands() {
        let mut numbers = vec![1.0; 9001];
        for len in [0, 1, 4096, 4097, 9001] {
            assert!(all_are_finite(&numbers[..len]));
        }
        for place in [0, 1, 4095, 4096, 8191, 8192, 9000] {
            for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                numbers[place] = x;
                assert!(!all_are_finite(&numbers), "{x} at {place}");
                assert!(all_are_finite(&numbers[..place]));
            }
            numbers[place] = -0.0;
        }
    }
}
