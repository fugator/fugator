//! What Unicode says of a character, in its newest version, and whether the engine may say so: of the one that
//! a leaf begins with whether it is a digit (READ-13, READ-15), and of those of a text what its functions ask
//! (TEXT-31). What the standard library knows of Unicode is asked there.

mod cluster;
pub(crate) mod normal;
mod table;

pub(crate) use cluster::Clusters;

/// Whether Unicode leads the character as a digit; 0 to 9 are among them (READ-13, READ-22).
pub(crate) fn is_digit(c: char) -> bool {
    match c.is_ascii() {
        true => c.is_ascii_digit(),
        false => holds(&DIGITS, c),
    }
}

/// Whether the character is one of which the model does not know if it is a digit (box `unicode` of
/// `10-reading`). The model asks the tables of its Python, and the oldest Python that runs it knows
/// Unicode 14.0. Where the model is not determined the engine says nothing (ADR-0054 sentence 4),
/// also where its own table knows the character. Every character of ASCII is known.
pub(crate) fn is_unsure(c: char) -> bool {
    !c.is_ascii() && holds(&UNSURE, c)
}

/// U+200D, which joins pictures to one.
const JOINER: char = '\u{200D}';

/// Whether the model knows the character of a text (box `unicode` of `82-text`): one of which it knows whether it is
/// a digit, a space, or the joiner.
pub(crate) fn is_known(c: char) -> bool {
    !is_unsure(c) || c.is_whitespace() || c == JOINER
}

/// Whether the capital of this letter came with one of the versions 16 to 18 of Unicode: the model stops at it (box
/// `unicode` of `82-text`).
pub(crate) fn has_a_new_capital(c: char) -> bool {
    matches!(
        c,
        '\u{019B}'
            | '\u{0264}'
            | '\u{0277}'
            | '\u{027C}'
            | '\u{A7D3}'
            | '\u{A7D5}'
            | '\u{AB4B}'
            | '\u{AB4C}'
    )
}

/// Whether the character belongs to the one before it and is no letter of its own. Two marks of a voiced sound are
/// one, those of the narrow Katakana.
pub(crate) fn is_a_mark(c: char) -> bool {
    holds(&EXTEND, c) && !matches!(c, '\u{FF9E}' | '\u{FF9F}')
}

/// Where each run of a table begins, counted from U+0000 on.
const fn starts<const N: usize>(mut runs: [u32; N]) -> [u32; N] {
    let mut k = 1;
    while k < N {
        runs[k] += runs[k - 1];
        k += 1;
    }
    runs
}

static DIGITS: [u32; table::DIGITS.len()] = starts(table::DIGITS);
static UNSURE: [u32; table::UNSURE.len()] = starts(table::UNSURE);
static EXTEND: [u32; table::EXTEND.len()] = starts(table::EXTEND);

/// Whether a table holds the character: the runs lie inside and outside in turn.
fn holds(starts: &[u32], c: char) -> bool {
    starts.partition_point(|&start| start <= u32::from(c)) % 2 == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> impl Iterator<Item = char> {
        '\0'..=char::MAX
    }

    /// READ-12, READ-13: 0 to 9 are the only digits of ASCII, and no digit is anything else than a
    /// number to the standard library, which knows the wider class of Unicode.
    #[test]
    fn a_digit_is_a_number() {
        for c in all().filter(|&c| is_digit(c)) {
            assert!(c.is_numeric(), "{c:?}");
            assert_eq!(c.is_ascii(), c.is_ascii_digit(), "{c:?}");
        }
        assert!(('0'..='9').all(is_digit));
    }

    /// READ-13: a leaf that begins with a letter may be a name, whatever the script.
    #[test]
    fn no_letter_is_a_digit() {
        for c in all().filter(|c| c.is_alphabetic()) {
            assert!(!is_digit(c), "{c:?}");
        }
    }

    /// READ-13: whoever makes the table anew sees here when a kind of digit is missing: the digits of
    /// scripts, which come in rows of ten, and those that are raised, lowered, ringed or bracketed.
    #[test]
    fn no_kind_of_digit_is_missing() {
        let rows = [
            '٠', '۰', '०', '০', '๐', '᠐', '０', '𝟎', '𝟘', '𝟢', '𝟬', '𝟶', '🯰',
        ];
        for zero in rows.map(u32::from) {
            let row = (zero..zero + 10).filter_map(char::from_u32);
            assert_eq!(row.filter(|&c| is_digit(c)).count(), 10, "U+{zero:04X}");
        }
        let others = [
            '²'..='³',
            '¹'..='¹',
            '⁰'..='⁰',
            '⁴'..='⁹',
            '₀'..='₉',
            '①'..='⑨',
            '⑴'..='⑼',
            '⒈'..='⒐',
            '⓪'..='⓪',
            '⓵'..='⓽',
            '⓿'..='⓿',
            '❶'..='❾',
            '➀'..='➈',
            '➊'..='➒',
            '🄀'..='🄊',
        ];
        for mut row in others {
            assert!(row.all(is_digit), "{row:?}");
        }
    }

    /// Every character of ASCII is known; a control, a space and a character for private use never.
    #[test]
    fn what_stands_for_nothing_seen_is_unsure() {
        for c in all() {
            let private = matches!(c, '\u{E000}'..='\u{F8FF}' | '\u{F0000}'..);
            if c.is_ascii() {
                assert!(!is_unsure(c), "{c:?}");
            } else if c.is_control() || c.is_whitespace() || private {
                assert!(is_unsure(c), "{c:?}");
            }
        }
    }
}
