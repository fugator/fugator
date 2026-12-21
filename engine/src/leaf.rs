//! What a leaf is, by its text alone (READ-03, READ-05 to READ-09, READ-12, READ-13, READ-18).

use crate::unicode::{OTHER_DIGITS, UNPRINTABLE};

/// The kinds of leaves. Every leaf is of exactly one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// It begins with `:` (READ-03).
    Keyword,
    /// It stands in quotes (READ-05).
    String,
    /// `true` or `false` (READ-07).
    Bool,
    /// `_` (READ-08).
    Blank,
    /// Digits 0 to 9 with at most one point between them and at most one minus before them
    /// (READ-06, READ-12, READ-14, READ-18).
    Number,
    /// It begins with a digit, or with a minus and a digit, and is no number (READ-08, READ-20).
    NoNumber,
    /// It begins with another character Unicode leads as a digit, or with a minus and one
    /// (READ-13, READ-21).
    OtherDigit,
    /// Any other leaf with a point (READ-09).
    FieldPath,
    /// Any other leaf (READ-09).
    Name,
}

/// The kind of a leaf that the reader gave.
pub fn kind(text: &str) -> Kind {
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    if text.starts_with(':') {
        Kind::Keyword
    } else if text.starts_with('"') {
        Kind::String
    } else if text == "true" || text == "false" {
        Kind::Bool
    } else if text == "_" {
        Kind::Blank
    } else if unsigned.starts_with(|c: char| c.is_ascii_digit()) {
        let (whole, fraction) = match unsigned.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (unsigned, None),
        };
        if of_digits(whole) && fraction.is_none_or(of_digits) {
            Kind::Number
        } else {
            Kind::NoNumber
        }
    } else if unsigned.starts_with(is_other_digit) {
        Kind::OtherDigit
    } else if text.contains('.') {
        Kind::FieldPath
    } else {
        Kind::Name
    }
}

/// Whether the text is a row of the digits 0 to 9, at least one long (READ-12).
fn of_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

/// Whether Unicode, in the version of the table, leads the character as a digit and it is none of
/// 0 to 9 (READ-13, READ-15).
fn is_other_digit(c: char) -> bool {
    within(OTHER_DIGITS, c)
}

/// Whether a range of the table holds the character.
fn within(table: &[(char, char)], c: char) -> bool {
    let after = table.partition_point(|&(first, _)| first <= c);
    after > 0 && c <= table[after - 1].1
}

/// Whether a leaf begins, maybe after a minus, with a character beyond ASCII that cannot be
/// printed: unassigned, private, a control or a format character. A newer Unicode may lead such a
/// character as a digit (READ-15, box `unicode` of `10-reading`).
pub(crate) fn unknown_start(text: &str) -> bool {
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    unsigned
        .chars()
        .next()
        .is_some_and(|c| within(UNPRINTABLE, c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// READ-12, READ-13, READ-15: the tables are searched by halves, so each is in order, holds
    /// nothing of ASCII, and no digit of Unicode is a character that cannot be printed.
    #[test]
    fn the_tables_are_in_order_and_apart() {
        for table in [OTHER_DIGITS, UNPRINTABLE] {
            let mut before = '\u{7F}';
            for &(first, last) in table {
                assert!(before < first && first <= last, "{first:?}");
                before = last;
            }
        }
        for &(first, last) in OTHER_DIGITS {
            assert!((first..=last).all(|c| !within(UNPRINTABLE, c)), "{first:?}");
        }
    }
}
