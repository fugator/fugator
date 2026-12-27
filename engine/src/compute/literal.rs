//! Leaves that are values (NUM-10, READ-05, READ-10, READ-20).

use crate::civil::{self, Civil};
use crate::column::{Column, Data, Mask};
use crate::leaf::{self, Kind};
use crate::row::Row;

/// The column of a leaf that is a value.
pub(super) fn literal(text: &str, float: bool, active: Mask) -> Column {
    let lanes = active.len();
    let data = match leaf::kind(text) {
        // binary32, rounded to nearest, ties to even (NUM-10).
        Kind::Number if float => Data::Float(Row::all(text.parse().expect("digits"), lanes)),
        Kind::Number => Data::Int(Row::all(
            text.parse().expect("the checker saw the range"),
            lanes,
        )),
        Kind::Bool => Data::Bool(Row::all(text == "true", lanes)),
        Kind::String => Data::String(vec![leaf::string_of(text).into(); lanes]),
        Kind::Keyword => Data::Keyword(vec![text.into(); lanes]),
        // TIME-27, TIME-28.
        Kind::TimeOfDay => civil(Civil::TimeOfDay, civil::time_written(text), lanes),
        Kind::Date => civil(Civil::Date, civil::day_written(text), lanes),
        _ => unreachable!("the checker passes only leaves that are values"),
    };
    Column::new(data, active)
}

fn civil(of: Civil, value: Option<i64>, lanes: usize) -> Data {
    Data::Civil(of, vec![value.expect("the leaf is one"); lanes])
}
