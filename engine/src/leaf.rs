//! What a leaf is, by its text alone (READ-03, READ-05 to READ-09, READ-12 to READ-15, READ-18,
//! READ-22, TIME-27, TIME-28).

use crate::unicode;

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
    /// A time of day that there is, `hh:mm` or `hh:mm:ss` (TIME-27).
    TimeOfDay,
    /// A day that there is, `yyyy-mm-dd` (TIME-28).
    Date,
    /// It begins with a digit, one of 0 to 9 or another that Unicode leads as one, maybe after a
    /// minus or another minus sign, and is neither a number nor a time of day nor a day (READ-08,
    /// READ-13, READ-20 to READ-23).
    NoNumber,
    /// It begins, maybe after a minus or another minus sign, with a character of which the model
    /// does not know whether it is a digit (box `unicode` of `10-reading`).
    Unsure,
    /// Any other leaf with a point (READ-09).
    FieldPath,
    /// Any other leaf (READ-09).
    Name,
}

/// The minus signs other than `-`. None of them makes a number, and before a digit none of them
/// makes a name (READ-14, READ-22).
const OTHER_MINUS: [char; 3] = ['\u{2212}', '\u{FE63}', '\u{FF0D}'];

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

/// The kind of a leaf that the reader gave.
pub fn kind(text: &str) -> Kind {
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let first = text
        .strip_prefix('-')
        .or_else(|| text.strip_prefix(OTHER_MINUS))
        .unwrap_or(text)
        .chars()
        .next();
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
        } else if is_a_time_of_day(text) {
            Kind::TimeOfDay
        } else if is_a_day(text) {
            Kind::Date
        } else {
            Kind::NoNumber
        }
    } else if first.is_some_and(unicode::is_unsure) {
        Kind::Unsure
    } else if first.is_some_and(unicode::is_digit) {
        Kind::NoNumber
    } else if text.contains('.') {
        Kind::FieldPath
    } else {
        Kind::Name
    }
}

/// What stands between these marks as numbers, each of so many digits; none where anything else does.
fn numbers<const N: usize>(text: &str, mark: char, digits: [usize; N]) -> Option<[u32; N]> {
    let mut parts = text.split(mark);
    let mut numbers = [0; N];
    for (number, digits) in numbers.iter_mut().zip(digits) {
        let part = parts.next()?;
        if part.len() != digits || !of_digits(part) {
            return None;
        }
        *number = part.parse().ok()?;
    }
    parts.next().is_none().then_some(numbers)
}

fn is_a_time_of_day(text: &str) -> bool {
    let clock = numbers(text, ':', [2, 2]).map(|[hour, minute]| [hour, minute, 0]);
    let clock = clock.or_else(|| numbers(text, ':', [2, 2, 2]));
    clock.is_some_and(|[hour, minute, second]| hour < 24 && minute < 60 && second < 60)
}

fn is_a_day(text: &str) -> bool {
    let Some([year, month, day]) = numbers(text, '-', [4, 2, 2]) else {
        return false;
    };
    let is_leap = year % 4 == 0 && year % 100 != 0 || year % 400 == 0;
    let days = match month {
        2 => 28 + u32::from(is_leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    (1..=days).contains(&day)
}

/// Whether a leaf is a value by itself, whatever stands around it: a number, a truth value, a string
/// a time of day, a day or a keyword.
pub(crate) fn is_value(text: &str) -> bool {
    matches!(
        kind(text),
        Kind::Number | Kind::TimeOfDay | Kind::Date | Kind::Bool | Kind::String | Kind::Keyword
    )
}

/// Whether a leaf is a number above 0, one with a point after rounding (NUM-10).
pub(crate) fn is_above_zero(text: &str) -> bool {
    kind(text) == Kind::Number && text.parse::<f32>().is_ok_and(|number| number > 0.0)
}

/// Whether the text is a row of the digits 0 to 9, at least one long (READ-12).
fn of_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

/// What a name begins with, where a rule asks for a capital or a small letter (TICK-05, DEFOP-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Initial {
    Capital,
    Small,
    /// Neither of the two, such as `+` or a letter of a script without capitals.
    Neither,
    /// No rule says whether this character is a capital or a small letter.
    Unsaid,
}

/// What a name begins with. A letter is a capital or a small one where it has a partner of the
/// other kind whose partner it is in turn, as `ü` has `Ü`. No rule says what counts beyond that
/// (#454): a letter without a partner, such as `ß` or `ª`, one whose partner has another, such as
/// `µ` or `ς`, a capital and a small letter in one, such as `ǅ`, a sign or a number that looks like
/// a letter, such as `ⓐ` or `ⅻ`, and `ʕ`, which Unicode led as a small letter until its version 16.
pub(crate) fn initial(name: &str) -> Initial {
    let Some(c) = name.chars().next() else {
        return Initial::Neither;
    };
    let (capital, small) = (only(c.to_uppercase()), only(c.to_lowercase()));
    if (capital, small) == (Some(c), Some(c)) {
        return if c.is_lowercase() || c.is_uppercase() || c == 'ʕ' {
            Initial::Unsaid
        } else {
            Initial::Neither
        };
    }
    if c.is_numeric() || ('Ⓐ'..='ⓩ').contains(&c) {
        Initial::Unsaid
    } else if c.is_lowercase() && capital.and_then(|c| only(c.to_lowercase())) == Some(c) {
        Initial::Small
    } else if c.is_uppercase() && small.and_then(|c| only(c.to_uppercase())) == Some(c) {
        Initial::Capital
    } else {
        Initial::Unsaid
    }
}

/// The one character of a row, or none where there are more.
fn only(mut characters: impl Iterator<Item = char>) -> Option<char> {
    let first = characters.next();
    first.filter(|_| characters.next().is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DEFOP-12, TICK-05: `initial` agrees with ASCII, and beyond it says of a letter what it says
    /// the other way round of its partner.
    #[test]
    fn a_small_letter_has_a_capital() {
        for c in '\0'..=char::MAX {
            let of = initial(&c.to_string());
            if c.is_ascii() {
                assert_eq!(of == Initial::Capital, c.is_ascii_uppercase(), "{c:?}");
                assert_eq!(of == Initial::Small, c.is_ascii_lowercase(), "{c:?}");
                assert_ne!(of, Initial::Unsaid, "{c:?}");
            }
            let (partner, its) = match of {
                Initial::Small => (c.to_uppercase().to_string(), Initial::Capital),
                Initial::Capital => (c.to_lowercase().to_string(), Initial::Small),
                _ => continue,
            };
            assert_eq!(initial(&partner), its, "{c:?}");
        }
    }
}
