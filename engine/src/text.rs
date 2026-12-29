//! What the library does with text (`82-text`): its functions, the pattern of a `format`, and what text a
//! number has. What Unicode says of a character is asked in `unicode`.

use std::sync::Arc;

use crate::UNICODE;
use crate::civil::Dated;
use crate::leaf::{self, Kind};
use crate::scope::Declared;
use crate::unicode;

/// A function of `82-text`; `format` is none of them, for its pattern stands in the text of the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Text {
    /// `(str a …)` (TEXT-06).
    Str,
    /// `(upper s)` (TEXT-21).
    Upper,
    /// `(lower s)` (TEXT-36).
    Lower,
    /// `(trim s)` (TEXT-22).
    Trim,
    /// `(join xs s)` (TEXT-23).
    Join,
    /// `(split s t)` (TEXT-24).
    Split,
    /// `(chars s)` (TEXT-34).
    Chars,
    /// `(graphemes s)` (TEXT-29).
    Graphemes,
    /// `(drop-last-grapheme s)` (TEXT-30).
    DropLastGrapheme,
    /// `(starts-with? s t)` (TEXT-35).
    StartsWith,
    /// `(parse-int s)` (TEXT-26).
    ParseInt,
    /// `(parse-float s)` (TEXT-27).
    ParseFloat,
}

impl Text {
    pub(crate) fn of(head: &str) -> Option<Text> {
        Some(match head {
            "str" => Text::Str,
            "upper" => Text::Upper,
            "lower" => Text::Lower,
            "trim" => Text::Trim,
            "join" => Text::Join,
            "split" => Text::Split,
            "chars" => Text::Chars,
            "graphemes" => Text::Graphemes,
            "drop-last-grapheme" => Text::DropLastGrapheme,
            "starts-with?" => Text::StartsWith,
            "parse-int" => Text::ParseInt,
            "parse-float" => Text::ParseFloat,
            _ => return None,
        })
    }

    /// Whether it takes so many arguments.
    pub(crate) fn takes(self, count: usize) -> bool {
        match self {
            Text::Str => count >= 1,
            Text::Join | Text::Split | Text::StartsWith => count == 2,
            Text::Upper
            | Text::Lower
            | Text::Trim
            | Text::Chars
            | Text::Graphemes
            | Text::DropLastGrapheme
            | Text::ParseInt
            | Text::ParseFloat => count == 1,
        }
    }

    pub(crate) fn gives_a_list(self) -> bool {
        matches!(self, Text::Split | Text::Chars)
    }

    /// The type of what it gives.
    pub(crate) fn declared(self) -> Declared {
        match self {
            Text::Split | Text::Chars => Declared::List(Arc::new(Declared::String)),
            Text::Graphemes => Declared::Int,
            Text::StartsWith => Declared::Bool,
            Text::ParseInt => Declared::Option(Arc::new(Declared::Int)),
            Text::ParseFloat => Declared::Option(Arc::new(Declared::Float)),
            Text::Str
            | Text::Upper
            | Text::Lower
            | Text::Trim
            | Text::Join
            | Text::DropLastGrapheme => Declared::String,
        }
    }
}

/// Whether a call with this head makes a text or reads one, also of a time, and so is not small (INCR-17).
pub(crate) fn goes_over_a_text(head: &str) -> bool {
    matches!(head, "format" | "format-time")
        || Text::of(head).is_some()
        || Dated::of(head).is_some_and(Dated::reads_a_text)
}

/// A part of the pattern of a `format`, read from the left (TEXT-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Written(String),
    /// A place for the next argument.
    Place(Place),
}

/// How the argument stands at its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// `{}`: its text (TEXT-12).
    Text,
    /// `{:.n}`: a `Float`, rounded to `n` places behind the point (TEXT-16).
    Rounded(usize),
    /// `{:0n}`: an `Int` with at least `n` digits (TEXT-37).
    Filled(usize),
}

/// The parts of a pattern; none where a brace stands in none of the ways of TEXT-14.
pub(crate) fn pattern(text: &str) -> Option<Vec<Part>> {
    let (mut parts, mut written) = (Vec::new(), String::new());
    let mut rest = text;
    while let Some(at) = rest.find(['{', '}']) {
        written.push_str(&rest[..at]);
        rest = &rest[at..];
        if rest.starts_with("{{") || rest.starts_with("}}") {
            written.push_str(&rest[..1]);
            rest = &rest[2..];
            continue;
        }
        let (inside, after) = rest.strip_prefix('{')?.split_once('}')?;
        let place = match *inside.as_bytes() {
            [] => Place::Text,
            [b':', b'.', n @ b'0'..=b'9'] => Place::Rounded((n - b'0').into()),
            [b':', b'0', n @ b'1'..=b'9'] => Place::Filled((n - b'0').into()),
            _ => return None,
        };
        parts.push(Part::Written(std::mem::take(&mut written)));
        parts.push(Part::Place(place));
        rest = after;
    }
    written.push_str(rest);
    parts.push(Part::Written(written));
    Some(parts)
}

/// How the arguments of a `format` with this pattern stand, in their order.
pub(crate) fn places(parts: &[Part]) -> impl Iterator<Item = Place> {
    parts.iter().filter_map(|part| match part {
        Part::Written(_) => None,
        Part::Place(place) => Some(*place),
    })
}

/// The text of a `Float`: of the shortest numbers that read as it the nearest one, and of two as near the one
/// with the even last digit (TEXT-09), without an exponent and with a digit on both sides of the point (TEXT-10).
/// What is not finite is `inf`, `-inf` or `NaN` (TEXT-11).
pub(crate) fn of_float(x: f32) -> String {
    if !x.is_finite() {
        return x.to_string();
    }
    let sign = if x.is_sign_negative() { "-" } else { "" };
    let x = x.abs();
    // The standard library knows how many digits it takes, but of two numbers as near it gives the greater one.
    let shortest = format!("{x:e}");
    let count = digits_of(&shortest).0.len();
    let even = format!("{x:.*e}", count - 1);
    let is_read_as_it = even.parse() == Ok(x);
    let (digits, exponent) = digits_of(if is_read_as_it { &even } else { &shortest });
    // How many digits stand before the point.
    let before = exponent + 1;
    let zeros = |count: i32| "0".repeat(count.max(0) as usize);
    let whole = digits.len().min(before.max(0) as usize);
    let (whole, fraction) = digits.split_at(whole);
    let whole = match whole {
        "" => "0".to_string(),
        _ => format!("{whole}{}", zeros(before - whole.len() as i32)),
    };
    let fraction = match fraction {
        "" => "0".to_string(),
        _ => format!("{}{fraction}", zeros(-before)),
    };
    format!("{sign}{whole}.{fraction}")
}

/// The digits of a number as the standard library writes it with an exponent, and that one: the first digit is
/// worth ten to it.
fn digits_of(written: &str) -> (String, i32) {
    let (digits, exponent) = written.split_once('e').expect("it has an exponent");
    (digits.replace('.', ""), exponent.parse().expect("a number"))
}

/// The text of a `Float`, its exact value rounded to so many places behind the point, of two numbers as near to
/// the one with the even last digit (TEXT-16 to TEXT-18), and without a minus before zero (TEXT-19); what is not finite
/// as `str` writes it (TEXT-20).
pub(crate) fn rounded(x: f32, places: usize) -> String {
    let text = format!("{x:.places$}");
    let is_zero = text.bytes().all(|c| matches!(c, b'-' | b'0' | b'.'));
    match text.strip_prefix('-') {
        Some(text) if is_zero => text.to_string(),
        _ => text,
    }
}

/// The digits of an `Int` with zeros before them, so that there are at least so many (TEXT-37).
pub(crate) fn filled(n: i32, digits: usize) -> String {
    let sign = if n < 0 { "-" } else { "" };
    format!("{sign}{:0digits$}", n.unsigned_abs())
}

/// The text where the model knows each character of it, and else the reason to stop.
fn known(s: &str) -> Result<&str, &'static str> {
    match s.chars().all(unicode::is_known) {
        true => Ok(s),
        false => Err(UNICODE),
    }
}

/// Each code point as its full mapping, without regard to a language (TEXT-21).
pub(crate) fn upper(s: &str) -> Result<String, &'static str> {
    if s.chars().any(unicode::has_a_new_capital) {
        return Err(UNICODE);
    }
    Ok(known(s)?.chars().flat_map(char::to_uppercase).collect())
}

/// The same with small letters, and without regard to what stands beside it (TEXT-36).
pub(crate) fn lower(s: &str) -> Result<String, &'static str> {
    Ok(known(s)?.chars().flat_map(char::to_lowercase).collect())
}

/// Without the White_Space of Unicode at both ends (TEXT-22).
pub(crate) fn trimmed(s: &str) -> Result<&str, &'static str> {
    Ok(known(s)?.trim())
}

/// The number that stands in the text beside white space, as it would stand in a program (READ-06).
fn number(s: &str) -> Result<Option<&str>, &'static str> {
    let text = trimmed(s)?;
    Ok((leaf::kind(text) == Kind::Number).then_some(text))
}

/// The number without a point in the text (TEXT-26); none also where it is no `Int` (TEXT-28).
pub(crate) fn int_in(s: &str) -> Result<Option<i32>, &'static str> {
    // A point is none of the characters that Rust takes in one.
    Ok(number(s)?.and_then(|number| number.parse().ok()))
}

/// The number in the text, rounded as a literal is (TEXT-27); none also where that is infinite (TEXT-28).
pub(crate) fn float_in(s: &str) -> Result<Option<f32>, &'static str> {
    let x = number(s)?.and_then(|number| number.parse().ok());
    Ok(x.filter(|x: &f32| x.is_finite()))
}

/// The parts of `s` before, between and behind the places at which `t` stands in it (TEXT-24); an empty `t`
/// stands nowhere (TEXT-25).
pub(crate) fn split<'s>(s: &'s str, t: &str) -> Vec<&'s str> {
    match t {
        "" => vec![s],
        _ => s.split(t).collect(),
    }
}

/// The extended grapheme clusters in their order (TEXT-29, TEXT-34).
pub(crate) fn clusters(s: &str) -> Result<Vec<&str>, &'static str> {
    known(s)?;
    let (mut parts, mut start) = (Vec::new(), 0);
    let mut cluster = unicode::Clusters::default();
    for (at, c) in s.char_indices() {
        if !cluster.goes_on(c).ok_or(UNICODE)? && at > 0 {
            parts.push(&s[start..at]);
            start = at;
        }
    }
    parts.extend((start < s.len()).then(|| &s[start..]));
    Ok(parts)
}

/// Without the last of them (TEXT-30).
pub(crate) fn without_the_last(s: &str) -> Result<&str, &'static str> {
    let last = clusters(s)?.last().map_or(0, |last| last.len());
    Ok(&s[..s.len() - last])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers from all over the range of `Float`, both signs among them.
    fn floats() -> impl Iterator<Item = f32> {
        let bits = (0..=u32::MAX).step_by(40_009);
        bits.map(f32::from_bits).filter(|x| x.is_finite())
    }

    /// TEXT-12, TEXT-14: what is written stands between the places, and each other brace is wrong.
    #[test]
    fn a_pattern_has_only_the_braces_that_the_rule_names() {
        let kinds = |text: &str| pattern(text).map(|parts| places(&parts).collect::<Vec<_>>());
        assert_eq!(kinds(""), Some(vec![]));
        assert_eq!(kinds("{{}}"), Some(vec![]));
        assert_eq!(kinds("{{{}}}"), Some(vec![Place::Text]));
        let all = [Place::Rounded(0), Place::Filled(9), Place::Text];
        assert_eq!(kinds("ü{:.0}{:09} {}"), Some(all.to_vec()));
        for wrong in [
            "{",
            "}",
            "{}}",
            "{{}",
            "{ }",
            "{x}",
            "{:}",
            "{:.}",
            "{:2}",
            "{:00}",
            "{:0}",
            "{:.10}",
            "{:010}",
            "{:.²}",
            "{:.2f}",
            "{{{",
            "{\u{301}}",
        ] {
            assert_eq!(kinds(wrong), None, "{wrong}");
        }
    }

    /// TEXT-12: a text without a brace is a pattern that gives itself.
    #[test]
    fn a_pattern_without_a_place_is_what_is_written() {
        for text in ["", "a", "ä ☃", "\n"] {
            assert_eq!(pattern(text), Some(vec![Part::Written(text.into())]));
        }
    }

    /// TEXT-09, TEXT-10: the text of a number reads as the number, has no exponent and a digit on both sides of the
    /// point.
    #[test]
    fn the_text_of_a_float_reads_as_it() {
        for x in floats().chain([0.0, -0.0, f32::MIN_POSITIVE, f32::MAX, f32::MIN]) {
            let text = of_float(x);
            let read: f32 = text.parse().expect("a number");
            assert_eq!(read.to_bits(), x.to_bits(), "{text}");
            let (whole, fraction) = text.split_once('.').expect("a point");
            let whole = whole.strip_prefix('-').unwrap_or(whole);
            for digits in [whole, fraction] {
                let is_a_digit = |c: u8| c.is_ascii_digit();
                assert!(
                    !digits.is_empty() && digits.bytes().all(is_a_digit),
                    "{text}"
                );
            }
            assert!(whole == "0" || !whole.starts_with('0'), "{text}");
            assert!(fraction == "0" || !fraction.ends_with('0'), "{text}");
        }
    }

    /// TEXT-09: no number with a digit less reads as it. The nearest one of those is asked; at a power of two, where the
    /// numbers below lie closer than those above, that would not be enough.
    #[test]
    fn no_shorter_text_reads_as_the_float() {
        for x in floats().filter(|x| x.to_bits() & 0x7F_FFFF != 0) {
            let text = of_float(x);
            let digits = text.trim_matches(['-', '0', '.']).replace('.', "");
            let count = digits.trim_matches('0').len();
            if count > 1 {
                let shorter = format!("{x:.*e}", count - 2);
                assert_ne!(shorter.parse(), Ok(x), "{text} and {shorter}");
            }
        }
    }

    /// TEXT-09: a number that lies in the middle between two texts of the same length gets the one with the even last
    /// digit.
    #[test]
    fn between_two_texts_as_near_the_even_one_holds() {
        let quarters =
            [0.25, 0.75].map(|part| (1 << 21..1 << 22).step_by(997).map(move |n| (n, part)));
        for (n, part) in quarters.into_iter().flatten() {
            let x = n as f32 + part;
            let text = of_float(x);
            let away = (text.parse::<f64>().expect("a number") - f64::from(x)).abs();
            assert!((away - 0.05).abs() < 1e-6, "{text}");
            assert!(text.ends_with(['0', '2', '4', '6', '8']), "{text}");
        }
    }

    /// TEXT-16 to TEXT-19 against the same in whole numbers: `m` parts of two to the `s`, times ten to the places.
    #[test]
    fn a_rounded_float_is_the_nearest_with_so_many_places() {
        for (m, s, places) in (-300..=300i64).flat_map(|m| {
            (0..=9u32).flat_map(move |s| (0..=9usize).map(move |places| (7 * m, s, places)))
        }) {
            let x = m as f32 / (1 << s) as f32;
            let (all, part) = (m.unsigned_abs() * 10u64.pow(places as u32), 1 << s);
            let (mut whole, rest) = (all / part, all % part);
            if 2 * rest > part || 2 * rest == part && whole % 2 == 1 {
                whole += 1;
            }
            let sign = if m < 0 && whole > 0 { "-" } else { "" };
            let digits = format!("{whole:0width$}", width = places + 1);
            let (before, after) = digits.split_at(digits.len() - places);
            let point = if places > 0 { "." } else { "" };
            let expected = format!("{sign}{before}{point}{after}");
            assert_eq!(rounded(x, places), expected, "{m} / 2^{s}");
        }
        assert_eq!(rounded(-0.0, 3), rounded(0.0, 3));
    }

    /// TEXT-37: the digits read as the number, there are at least as many as asked, and no zero too many.
    #[test]
    fn a_filled_int_has_at_least_so_many_digits() {
        let ints = [0, 7, -7, 10, -10, 123_456_789, i32::MAX, i32::MIN];
        for (n, digits) in ints.into_iter().flat_map(|n| (1..=9).map(move |k| (n, k))) {
            let text = filled(n, digits);
            assert_eq!(text.parse(), Ok(n));
            let written = text.strip_prefix('-').unwrap_or(&text);
            let needed = n.unsigned_abs().to_string().len();
            assert_eq!(written.len(), needed.max(digits), "{text}");
        }
    }

    /// TEXT-21, TEXT-36: a letter gives the same whatever stands beside it, also a sigma at the end of a word, and the
    /// small letters of the capitals are small.
    #[test]
    fn letters_do_not_look_at_their_neighbours() {
        let texts = ["", "a", "Σ", "ΑΣ", "ß", "İ", "ŉ", "1", " ", "ﬁ", "\u{301}"];
        for (a, b) in texts.iter().flat_map(|a| texts.map(|b| (a, b))) {
            for of in [upper, lower] {
                let both = of(a).and_then(|a| Ok(a + &of(b)?));
                assert_eq!(of(&format!("{a}{b}")), both);
            }
        }
        for c in (0..0x3000).filter_map(char::from_u32) {
            if let Ok(small) = lower(&c.to_string()) {
                assert_eq!(lower(&small), Ok(small.clone()), "{c:?}");
            }
        }
    }

    /// TEXT-22: nothing but white space goes, and none is left at the ends.
    #[test]
    fn what_is_trimmed_is_white_space() {
        for s in [
            "",
            " ",
            "\t\u{A0} a b \u{3000}\n",
            "a",
            "\u{2028}ä\u{85}",
            "\u{301} ",
        ] {
            let rest = trimmed(s).expect("the model knows it");
            let at = s.find(rest).expect("it stands in it");
            let gone = s[..at].chars().chain(s[at + rest.len()..].chars());
            assert!(gone.into_iter().all(char::is_whitespace), "{s:?}");
            assert!(!rest.starts_with(char::is_whitespace) && !rest.ends_with(char::is_whitespace));
        }
    }

    /// TEXT-24, TEXT-25: with what they were parted by between them the parts are the text again, and it stands in
    /// none of them.
    #[test]
    fn the_parts_of_a_split_are_the_text() {
        for (s, t) in [
            ("", ""),
            ("", ","),
            ("a,b", ","),
            (",a,,b,", ","),
            ("aaaa", "aa"),
            ("aaaaa", "aa"),
            ("abc", ""),
            ("ä☃ä", "☃"),
            ("abc", "abc"),
            ("ab", "abc"),
        ] {
            let parts = split(s, t);
            assert_eq!(parts.join(t), s);
            assert!(t.is_empty() || parts.iter().all(|part| !part.contains(t)));
        }
        assert_eq!(split("ab", "").len(), 1);
    }

    /// TEXT-29, TEXT-30, TEXT-34: the clusters one after another are the text, each is one alone, and without the last
    /// one the others are left.
    #[test]
    fn the_clusters_are_the_text() {
        let texts = [
            "",
            "a",
            "\r\n\r",
            "e\u{301}\u{302}",
            "\u{301}a",
            "🇩🇪🇫🇷🇯",
            "👩‍🚀👩🏽‍🚀",
            "❤\u{FE0F}‍🔥☃",
            "a\u{200D}b",
            "\n\u{301}",
            "🇩\u{301}🇪",
        ];
        for s in texts {
            let parts = clusters(s).expect("the model knows them");
            assert_eq!(parts.concat(), s);
            for part in &parts {
                assert_eq!(clusters(part), Ok(vec![*part]), "{s:?}");
            }
            let rest = without_the_last(s).expect("the model knows them");
            assert_eq!(
                clusters(rest).as_deref(),
                Ok(&parts[..parts.len().max(1) - 1])
            );
        }
    }

    /// What the model does not know stops the engine (box `unicode` of `82-text`), and `split` looks at no property of
    /// a character.
    #[test]
    fn what_the_model_does_not_know_stops() {
        let private = "a\u{E000}";
        assert_eq!(upper(private), Err(UNICODE));
        assert_eq!(lower(private), Err(UNICODE));
        assert_eq!(trimmed(private), Err(UNICODE));
        assert_eq!(clusters(private), Err(UNICODE));
        assert_eq!(without_the_last(private), Err(UNICODE));
        assert_eq!(upper("\u{19B}"), Err(UNICODE));
        assert_eq!(split(private, "a").len(), 2);
    }
}
