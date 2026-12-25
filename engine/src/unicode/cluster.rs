//! The extended grapheme clusters of a text (Unicode Standard Annex 29; TEXT-29), as far as the model knows them.
//!
//! The rules of the annex have the names GB1 to GB999 there. Those for the parts of Hangul, for the scripts of
//! India and for what stands before a letter are not here: at the characters that they join the model stops.

use super::{EXTEND, JOINER, holds};

/// Reads a text character by character and says where a cluster ends.
#[derive(Default)]
pub(crate) struct Clusters {
    end: End,
}

/// How the cluster that is read ends, as far as the next character asks for it.
#[derive(Clone, Copy, Default)]
enum End {
    /// At the start of the text, or with a control character: nothing goes on with it.
    #[default]
    Break,
    CarriageReturn,
    /// It is this letter of a flag alone.
    OfAFlag(char),
    /// With this character and with what extends it.
    Whole(char),
    /// The same, and one joiner behind that.
    Joined(char),
    /// With something that only what extends it goes on with.
    Other,
}

impl Clusters {
    /// Whether the next character goes on with the cluster; if not, it begins one. None where the model does not
    /// know it (box `unicode` of `82-text`).
    pub(crate) fn goes_on(&mut self, c: char) -> Option<bool> {
        if is_of_a_script_that_joins(c) {
            return None;
        }
        let extends = c == JOINER || holds(&EXTEND, c);
        let end = match self.end {
            // GB3 to GB5.
            End::CarriageReturn if c == '\n' => Some(End::Break),
            End::CarriageReturn | End::Break => None,
            _ if is_control(c) => None,
            // GB9.
            End::OfAFlag(of) | End::Whole(of) if extends => Some(match c {
                JOINER => End::Joined(of),
                _ => End::Whole(of),
            }),
            _ if extends => Some(End::Other),
            // GB12, GB13.
            End::OfAFlag(_) if is_a_letter_of_a_flag(c) => Some(End::Whole(c)),
            // GB11.
            End::Joined(of) if !of.is_ascii() && !c.is_ascii() && !is_a_letter_of_a_flag(c) => {
                if !is_joined(of) || !is_joined(c) {
                    return None;
                }
                Some(End::Whole(c))
            }
            _ => None,
        };
        self.end = end.unwrap_or(match c {
            '\r' => End::CarriageReturn,
            _ if is_control(c) => End::Break,
            _ if extends => End::Other,
            _ if is_a_letter_of_a_flag(c) => End::OfAFlag(c),
            _ => End::Whole(c),
        });
        Some(end.is_some())
    }
}

/// Of the controls the model knows only these.
fn is_control(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')
}

fn is_a_letter_of_a_flag(c: char) -> bool {
    matches!(c, '\u{1F1E6}'..='\u{1F1FF}')
}

/// Whether the character is one of those scripts, or signs, whose characters join in ways of their own: Devanagari,
/// Thai, the parts of Hangul and others. The model does not say how.
fn is_of_a_script_that_joins(c: char) -> bool {
    matches!(
        c,
        '\u{0900}'..='\u{109F}'
            | '\u{1100}'..='\u{11FF}'
            | '\u{1700}'..='\u{1CFF}'
            | '\u{A800}'..='\u{ABFF}'
            | '\u{D7B0}'..='\u{D7FF}'
            | '\u{10A00}'..='\u{11FFF}'
            | '\u{16000}'..='\u{16FFF}'
            | '\u{1D000}'..='\u{1D1FF}'
    )
}

/// Whether the character is a picture of which the model knows that a joiner joins it with another one of these:
/// all of them are Extended_Pictographic in every version of Unicode from 14 to 18. Whether it joins two characters
/// that are not both among these, the model does not say.
fn is_joined(c: char) -> bool {
    matches!(
        c,
        '\u{2640}'
            | '\u{2642}'
            | '\u{2695}'..='\u{2696}'
            | '\u{2708}'
            | '\u{2764}'
            | '\u{1F300}'..='\u{1F321}'
            | '\u{1F324}'..='\u{1F393}'
            | '\u{1F39E}'..='\u{1F3F0}'
            | '\u{1F3F3}'..='\u{1F3F5}'
            | '\u{1F3F7}'..='\u{1F3FA}'
            | '\u{1F400}'..='\u{1F4FD}'
            | '\u{1F4FF}'..='\u{1F53D}'
            | '\u{1F549}'..='\u{1F54E}'
            | '\u{1F550}'..='\u{1F567}'
            | '\u{1F5E8}'
            | '\u{1F5FA}'..='\u{1F64F}'
            | '\u{1F680}'..='\u{1F6C5}'
            | '\u{1F6CB}'..='\u{1F6D2}'
            | '\u{1F6D5}'..='\u{1F6E5}'
            | '\u{1F90C}'..='\u{1F93A}'
            | '\u{1F93C}'..='\u{1F945}'
            | '\u{1F947}'..='\u{1F9FF}'
            | '\u{1FA6E}'..='\u{1FAFF}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lengths of the clusters in characters; none where the model does not know them.
    fn lengths(text: &str) -> Option<Vec<usize>> {
        let (mut lengths, mut cluster) = (Vec::new(), Clusters::default());
        for c in text.chars() {
            match lengths.last_mut() {
                Some(last) if cluster.goes_on(c)? => *last += 1,
                Some(_) => lengths.push(1),
                None => {
                    cluster.goes_on(c)?;
                    lengths.push(1);
                }
            }
        }
        Some(lengths)
    }

    /// Lines of `GraphemeBreakTest.txt`, with which Unicode checks its own annex, one or more for each rule.
    #[test]
    fn the_rules_of_the_annex() {
        for (text, expected) in [
            // GB3 to GB5.
            ("\r\n", &[2][..]),
            ("\n\r", &[1, 1]),
            ("\r\u{308}", &[1, 1]),
            ("a\r\nb", &[1, 2, 1]),
            // GB9.
            ("a\u{308}", &[2]),
            ("a\u{200D}", &[2]),
            (" \u{308} ", &[2, 1]),
            // GB11.
            ("👶🏿👶", &[2, 1]),
            ("🛑\u{200D}🛑", &[3]),
            ("a\u{200D}🛑", &[2, 1]),
            ("👶🏿\u{308}\u{200D}👶🏿", &[6]),
            // GB12, GB13.
            ("🇦🇧🇨b", &[2, 1, 1]),
            ("a🇦🇧\u{200D}🇨b", &[1, 3, 1, 1]),
            ("a🇦\u{200D}🇧🇨b", &[1, 2, 2, 1]),
            ("a🇦🇧🇨🇩b", &[1, 2, 2, 1]),
            // GB999.
            ("ab", &[1, 1]),
        ] {
            assert_eq!(lengths(text).as_deref(), Some(expected), "{text:?}");
        }
    }

    /// At the scripts whose characters join in ways of their own the model stops, and at a joiner between two
    /// characters beyond ASCII that are not both pictures it knows.
    #[test]
    fn what_the_model_does_not_say() {
        for text in [
            "ก",
            "क्\u{200D}ष",
            "ᄀ",
            "é\u{200D}é",
            "🛑\u{200D}é",
            "é\u{200D}🛑",
        ] {
            assert_eq!(lengths(text), None, "{text:?}");
        }
        // A whole syllable of Hangul is one character.
        assert_eq!(lengths("각a"), Some(vec![1, 1]));
    }
}
