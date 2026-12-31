//! What stands in the JSON of a glTF file, asked for by its names.

use fugator::json::Json;

pub(super) fn number(of: &Json) -> Option<f64> {
    match of {
        Json::Int(n) => Some(*n as f64),
        Json::Number(text) => text.parse().ok(),
        _ => None,
    }
}

/// A place or a count.
pub(super) fn count(of: &Json) -> Option<usize> {
    let n = match of {
        Json::Int(n) => *n,
        // Some programs write 3.0.
        Json::Number(text) => {
            let n: f64 = text.parse().ok()?;
            (n.fract() == 0.0 && n.abs() < 1e15).then_some(n as i64)?
        }
        _ => return None,
    };
    usize::try_from(n).ok()
}

/// So many numbers.
pub(super) fn numbers<const N: usize>(of: &Json) -> Option<[f64; N]> {
    let numbers: Option<Vec<f64>> = of.items()?.iter().map(number).collect();
    numbers?.try_into().ok()
}

/// The items of a list that may be missing.
pub(super) fn items<'j>(of: &'j Json, name: &str) -> &'j [Json] {
    of.get(name).and_then(Json::items).unwrap_or(&[])
}
