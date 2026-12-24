//! Leaves that are values (NUM-10, READ-05, READ-10).

use crate::column::{Column, Data};
use crate::leaf::{self, Kind};

/// The column of a leaf that is a value.
pub(super) fn literal(text: &str, float: bool, active: Vec<bool>) -> Column {
    let lanes = active.len();
    let data = match leaf::kind(text) {
        // binary32, rounded to nearest, ties to even (NUM-10).
        Kind::Number if float => Data::Float(vec![text.parse().expect("digits"); lanes]),
        Kind::Number => Data::Int(vec![
            text.parse().expect("the checker saw the range");
            lanes
        ]),
        Kind::Bool => Data::Bool(vec![text == "true"; lanes]),
        Kind::String => Data::String(vec![string_of(text).into(); lanes]),
        Kind::Keyword => Data::Keyword(vec![text.into(); lanes]),
        _ => unreachable!("the checker passes only leaves that are values"),
    };
    Column::new(data, active)
}

/// The characters of a string as it is written: what stands between its quotes, each escape as
/// its character (READ-05, READ-10).
pub(crate) fn string_of(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text[1..text.len() - 1].chars();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => match chars.next().expect("the reader saw the escape") {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                other => other,
            },
            c => c,
        });
    }
    out
}
