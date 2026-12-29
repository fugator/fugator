//! JSON as it stands in a file (RFC 8259), each value with its line, and why a text is none.

use super::{Lines, Part, What, Wrong};

/// How deep the values may stand in one another that are read: as deep as those of a program that are kept.
pub(super) const DEEPEST: usize = 1 << 9;

/// The one value that a text writes.
pub(super) fn value(text: &str) -> Result<Part, Wrong> {
    let mut reader = Reader {
        text,
        at: 0,
        lines: Lines::of(text),
        depth: 0,
    };
    let part = reader.value()?;
    reader.space();
    match reader.at == text.len() {
        true => Ok(part),
        false => Err(reader.wrong("something stands behind the value")),
    }
}

struct Reader<'t> {
    text: &'t str,
    /// The place of what comes next.
    at: usize,
    lines: Lines<'t>,
    depth: usize,
}

impl<'t> Reader<'t> {
    fn rest(&self) -> &'t str {
        &self.text[self.at..]
    }

    /// What is wrong at the place of what comes next.
    fn wrong(&mut self, why: impl Into<String>) -> Wrong {
        Wrong::at(self.lines.at(self.at), why)
    }

    fn space(&mut self) {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start_matches([' ', '\t', '\n', '\r']).len();
    }

    /// Whether this sign comes next, and if so passes over it.
    fn takes(&mut self, sign: char) -> bool {
        let is_next = self.rest().starts_with(sign);
        self.at += usize::from(is_next) * sign.len_utf8();
        is_next
    }

    /// Passes over this sign, which comes next, maybe behind space.
    fn over(&mut self, sign: char) -> Result<(), Wrong> {
        self.space();
        match self.takes(sign) {
            true => Ok(()),
            false => Err(self.wrong(format!("a ‘{sign}’ is missing"))),
        }
    }

    fn value(&mut self) -> Result<Part, Wrong> {
        self.space();
        let line = self.lines.at(self.at);
        let what = match self.rest().as_bytes().first() {
            Some(b'"') => What::Text(self.text()?),
            Some(b'[' | b'{') if self.depth == DEEPEST => {
                return Err(self.wrong("the values stand deeper in one another than anyone reads"));
            }
            Some(b'[') => What::List(self.inside(']', Self::value)?),
            Some(b'{') => What::Object(self.inside('}', Self::member)?),
            _ => {
                let ends = |c: char| ",:]} \t\n\r".contains(c);
                let rest = self.rest();
                let word = &rest[..rest.find(ends).unwrap_or(rest.len())];
                let what = match word {
                    "true" => What::Truth(true),
                    "false" => What::Truth(false),
                    "null" => What::Null,
                    "" => return Err(self.wrong("a value is missing")),
                    number if is_a_number(number) => What::Number(number.to_string()),
                    _ => return Err(self.wrong(format!("‘{word}’ is no value"))),
                };
                self.at += word.len();
                what
            }
        };
        Ok(Part { what, line })
    }

    /// The parts between two brackets, the first of which comes next, with a comma between two.
    fn inside<P>(
        &mut self,
        end: char,
        part: fn(&mut Self) -> Result<P, Wrong>,
    ) -> Result<Vec<P>, Wrong> {
        self.at += 1;
        self.depth += 1;
        let mut parts = Vec::new();
        self.space();
        if !self.takes(end) {
            loop {
                parts.push(part(self)?);
                self.space();
                if self.takes(end) {
                    break;
                }
                self.over(',')?;
            }
        }
        self.depth -= 1;
        Ok(parts)
    }

    /// A name in an object, and what stands behind it.
    fn member(&mut self) -> Result<(String, Part), Wrong> {
        let name = self.text()?;
        self.over(':')?;
        Ok((name, self.value()?))
    }

    /// The text between two quotes, each escape as what it stands for.
    fn text(&mut self) -> Result<String, Wrong> {
        self.over('"')?;
        let mut text = String::new();
        loop {
            let rest = self.rest();
            // What stands there as it is.
            let end = rest.find(|c: char| matches!(c, '"' | '\\') || c < ' ');
            let end = end.unwrap_or(rest.len());
            text.push_str(&rest[..end]);
            self.at += end;
            if self.takes('"') {
                return Ok(text);
            }
            if !self.takes('\\') {
                return Err(self.wrong("a text has no end in its line"));
            }
            text.push(self.escaped()?);
        }
    }

    /// The character that stands behind a `\`, also one that is written as two halves.
    fn escaped(&mut self) -> Result<char, Wrong> {
        let Some(letter) = self.rest().chars().next() else {
            return Err(self.wrong("a text has no end in its line"));
        };
        let c = match letter {
            '"' | '\\' | '/' => letter,
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => {
                let half = "half a character stands in a text";
                self.at += 1;
                let first = self.unit()?;
                let code = match first {
                    0xd800..0xdc00 => {
                        let is_second = self.takes('\\') && self.takes('u');
                        let second = if is_second { self.unit()? } else { 0 };
                        if !(0xdc00..0xe000).contains(&second) {
                            return Err(self.wrong(half));
                        }
                        0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00)
                    }
                    _ => first,
                };
                return char::from_u32(code).ok_or_else(|| self.wrong(half));
            }
            _ => return Err(self.wrong(format!("‘\\{letter}’ is no character of a text"))),
        };
        self.at += 1;
        Ok(c)
    }

    /// The four digits of an escaped character.
    fn unit(&mut self) -> Result<u32, Wrong> {
        let digits = self.rest().get(..4);
        let digits = digits.filter(|of| of.bytes().all(|b| b.is_ascii_hexdigit()));
        let unit = digits.and_then(|of| u32::from_str_radix(of, 16).ok());
        let unit = unit.ok_or_else(|| self.wrong("‘\\u’ is no character of a text"))?;
        self.at += 4;
        Ok(unit)
    }
}

/// Whether JSON writes a number so.
fn is_a_number(word: &str) -> bool {
    let is_of_digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let (number, power) = match word.split_once(['e', 'E']) {
        Some((number, power)) => (number, Some(power)),
        None => (word, None),
    };
    let number = number.strip_prefix('-').unwrap_or(number);
    let (whole, fraction) = match number.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (number, None),
    };
    is_of_digits(whole)
        && (whole == "0" || !whole.starts_with('0'))
        && fraction.is_none_or(is_of_digits)
        && power.is_none_or(|of| is_of_digits(of.strip_prefix(['+', '-']).unwrap_or(of)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Json;

    /// The same without the lines.
    fn plain(part: &Part) -> Json {
        match &part.what {
            What::Text(text) => Json::from(text.as_str()),
            What::Number(number) => number
                .parse()
                .map_or_else(|_| Json::Number(number.clone()), Json::Int),
            What::Truth(is_true) => Json::Bool(*is_true),
            What::Null => Json::Null,
            What::List(parts) => Json::List(parts.iter().map(plain).collect()),
            What::Object(parts) => {
                let parts = parts.iter();
                Json::Object(parts.map(|(name, of)| (name.clone(), plain(of))).collect())
            }
            What::Cell(_) | What::LongRow(_) => unreachable!("JSON has no cells"),
        }
    }

    /// A text is JSON here exactly where the reader of MCP takes it, but that here half a character is none.
    #[test]
    fn it_is_the_json_of_the_answers() {
        for text in [
            "7",
            " [1, 2.50, -0, 1e3, 1E-2] ",
            "[]",
            "{ }",
            r#"{"a": [true, false, null], "ä\n": "\u00e4\ud83d\ude00\/", "a": {}}"#,
            "",
            " ",
            "[1,]",
            "[,]",
            "[1 2]",
            "[1",
            "{\"a\"}",
            "{\"a\":}",
            "{\"a\" 1}",
            "{a: 1}",
            "{\"a\": 1,}",
            "1 2",
            "01",
            "-",
            "1.",
            ".5",
            "1e",
            "+1",
            "0x1",
            "NaN",
            "True",
            "nullx",
            "'a'",
            "\"",
            "\"\\\"",
            "\"\\x\"",
            "\"\\u12\"",
            "\"\\u12g4\"",
            "\"\\u+123\"",
            "\"a\nb\"",
            "\"\\u12ä\"",
            "[1]]",
            "\u{a0}1",
        ] {
            assert_eq!(
                value(text).ok().as_ref().map(plain),
                Json::read(text),
                "{text}"
            );
        }
        for half in [
            r#""\ud83d""#,
            r#""\ude00""#,
            r#""\ud83dx""#,
            r#""\ud83d\u0041""#,
        ] {
            assert!(value(half).is_err(), "{half}");
        }
    }

    /// FILE-45: the line is the one in which it begins.
    #[test]
    fn what_is_wrong_stands_in_its_line() {
        for (text, line) in [
            ("[1,\n 2,\r\n x]", 3),
            ("[1\r2]", 2),
            ("{\"a\":\n\n 1\n \"b\": 2}", 4),
            ("[\"a\",\n\"b]", 2),
            ("1\n\n2", 3),
            ("\n\n", 3),
        ] {
            assert_eq!(value(text).unwrap_err().line, line, "{text:?}");
        }
        let What::List(parts) = value("[1,\n\n[2,\n3], 4]").unwrap().what else {
            panic!("it is a list")
        };
        let lines: Vec<u32> = parts.iter().map(|part| part.line).collect();
        assert_eq!(lines, [1, 3, 4]);
    }

    #[test]
    fn no_depth_aborts() {
        let nested = |depth: usize| "[".repeat(depth) + &"]".repeat(depth);
        assert!(value(&nested(DEEPEST)).is_ok());
        for depth in [DEEPEST + 1, 1_000_000] {
            assert!(value(&nested(depth)).is_err());
        }
    }
}
