//! What a leaf is, by its text alone (READ-03, READ-05 to READ-09, READ-12 to READ-15, READ-18,
//! READ-22, TIME-27, TIME-28).

use std::cmp::Ordering;

use crate::{civil, unicode};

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
        } else if civil::time_written(text).is_some() {
            Kind::TimeOfDay
        } else if civil::day_written(text).is_some() {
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

/// Whether a number is one that no `Float` holds. One without a point is a `Float` only by its type (NUM-10).
pub(crate) fn is_beyond_a_float(text: &str) -> bool {
    text.contains('.') && !text.parse::<f32>().is_ok_and(f32::is_finite)
}

/// The same of a number without a point, if it is a `Float`.
pub(crate) fn is_beyond_every_float(text: &str) -> bool {
    kind(text) == Kind::Number && !text.parse::<f32>().is_ok_and(f32::is_finite)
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

/// On which side of 0 the number lies that a leaf writes, before a `Float` comes of it (NATIVE-12, NATIVE-14); none where
/// the leaf is no number.
pub(crate) fn side_of_zero(text: &str) -> Option<Ordering> {
    let is_a_number = kind(text) == Kind::Number;
    is_a_number.then(|| match text.contains(|c| ('1'..='9').contains(&c)) {
        true if text.starts_with('-') => Ordering::Less,
        true => Ordering::Greater,
        false => Ordering::Equal,
    })
}

/// Whether the text is a row of the digits 0 to 9, at least one long (READ-12).
fn of_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

/// What a name begins with, where a rule asks for a capital or a small letter (TICK-05, DEFOP-12, READ-26).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Initial {
    Capital,
    Small,
    /// Neither of the two, such as `+` or a letter of a script without capitals.
    Neither,
}

/// What a name begins with (READ-26): a small letter is what Unicode leads as one (Ll), a capital what it leads as
/// one (Lu).
pub(crate) fn initial(name: &str) -> Initial {
    match name.chars().next() {
        Some(c) if c.is_numeric() || is_like_a_letter(c) => Initial::Neither,
        Some(c) if c.is_lowercase() => Initial::Small,
        Some(c) if c.is_uppercase() => Initial::Capital,
        _ => Initial::Neither,
    }
}

pub(crate) fn begins_small(name: &str) -> bool {
    initial(name) == Initial::Small
}

pub(crate) fn begins_with_a_capital(name: &str) -> bool {
    initial(name) == Initial::Capital
}

/// What Unicode calls small or a capital although it leads it as neither (`Other_Lowercase` and `Other_Uppercase` of
/// its `PropList.txt`, beside what counts as a number): raised and lowered letters, circled ones, and `ʕ`, which it led
/// as a small letter until its version 16.
fn is_like_a_letter(c: char) -> bool {
    matches!(c,
        'ª' | 'º' | 'ʕ' | 'ʰ'..='ˤ' | '\u{345}' | 'ͺ' | 'ჼ' | 'ᴬ'..='ᵪ' | 'ᵸ' | 'ᶛ'..='ᶿ' | 'ⁱ'..='ₜ' | 'Ⓐ'..='ⓩ'
        | 'ⱼ'..='ⱽ' | 'ꚜ'..='ꚝ' | 'ꝰ' | '\u{a7f1}'..='ꟴ' | 'ꟸ'..='ꟹ' | 'ꭜ'..='ꭟ' | 'ꭩ' | '𐞀'..='𐞺' | '𞀰'..='𞁭'
        | '🄰'..='🅉' | '🅐'..='🅩' | '🅰'..='🆉'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// READ-26: `initial` agrees with ASCII, and beyond it a letter whose partner has it in turn for its own is one of
    /// the other kind.
    #[test]
    fn a_small_letter_has_a_capital() {
        for c in '\0'..=char::MAX {
            let of = initial(&c.to_string());
            if c.is_ascii() {
                assert_eq!(of == Initial::Capital, c.is_ascii_uppercase(), "{c:?}");
                assert_eq!(of == Initial::Small, c.is_ascii_lowercase(), "{c:?}");
            }
            let (partner, back, its) = match of {
                Initial::Small => {
                    let partner = c.to_uppercase().to_string();
                    let back = partner.to_lowercase();
                    (partner, back, Initial::Capital)
                }
                Initial::Capital => {
                    let partner = c.to_lowercase().to_string();
                    let back = partner.to_uppercase();
                    (partner, back, Initial::Small)
                }
                Initial::Neither => continue,
            };
            if partner != c.to_string() && back == c.to_string() {
                assert_eq!(initial(&partner), its, "{c:?}");
            }
        }
    }

    /// READ-26: what only looks like a letter, or belongs to a script without the two kinds, is neither.
    #[test]
    fn what_only_looks_like_a_letter_is_neither() {
        for c in "ªºʰʕⓐⒶⅻⅫ🄰日+_1".chars() {
            assert_eq!(initial(&c.to_string()), Initial::Neither, "{c:?}");
        }
        for (small, capital) in ["üÜ", "αΑ", "жЖ"]
            .iter()
            .map(|both| both.split_at(both.len() / 2))
        {
            assert!(
                begins_small(small) && begins_with_a_capital(capital),
                "{small}"
            );
        }
        assert!(["ß", "ĸ"].iter().all(|of| begins_small(of)));
        assert!(!begins_small("") && !begins_with_a_capital(""));
    }
}
