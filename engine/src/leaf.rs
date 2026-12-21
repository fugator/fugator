//! What a leaf is, by its text alone (READ-03, READ-05 to READ-09, READ-12, READ-13, READ-18).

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
    /// It begins, maybe after a minus, with a character beyond ASCII. Whether Unicode leads that
    /// character as a digit, so that the leaf is no name (READ-13, READ-15), the engine cannot tell
    /// without the tables of Unicode, which it does not have yet.
    Beyond,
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
    } else if unsigned.starts_with(|c: char| !c.is_ascii()) {
        Kind::Beyond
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
