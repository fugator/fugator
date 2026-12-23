//! Data as JSON (RFC 8259): as the commands give their answers, and as MCP asks for them.

use std::fmt::{self, Display, Formatter, Write};
use std::str::Chars;

/// A value of JSON.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    /// Any other number, as it is written.
    Number(String),
    Text(String),
    List(Vec<Json>),
    /// The names with their values, in this order.
    Object(Vec<(String, Json)>),
}

/// How deep the values may stand in one another that are read.
const DEEPEST: usize = 100;

impl Json {
    /// A list of what the function makes of each item.
    pub fn list<T>(items: impl IntoIterator<Item = T>, of: impl FnMut(T) -> Json) -> Json {
        Json::List(items.into_iter().map(of).collect())
    }

    /// The names with their values.
    pub fn object<'n>(entries: impl IntoIterator<Item = (&'n str, Json)>) -> Json {
        let entries = entries.into_iter();
        Json::Object(entries.map(|(name, of)| (name.to_string(), of)).collect())
    }

    /// Reads a text that is one value and nothing else; none where it is not, or where its values stand
    /// deeper in one another than anyone needs.
    pub fn read(text: &str) -> Option<Json> {
        let mut reader = Reader {
            rest: text.chars(),
            depth: 0,
        };
        let value = reader.value()?;
        reader.space();
        reader.rest.as_str().is_empty().then_some(value)
    }

    /// What an object has under a name; of several the last.
    pub fn get(&self, name: &str) -> Option<&Json> {
        let Json::Object(entries) = self else {
            return None;
        };
        let mut entries = entries.iter().rev();
        entries.find(|(of, _)| of == name).map(|(_, value)| value)
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Json::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn int(&self) -> Option<i64> {
        match self {
            Json::Int(n) => Some(*n),
            _ => None,
        }
    }

    pub fn items(&self) -> Option<&[Json]> {
        match self {
            Json::List(items) => Some(items),
            _ => None,
        }
    }
}

/// What is still to read of a text.
struct Reader<'t> {
    rest: Chars<'t>,
    depth: usize,
}

impl Reader<'_> {
    fn space(&mut self) {
        let rest = self.rest.as_str();
        self.rest = rest.trim_start_matches([' ', '\t', '\n', '\r']).chars();
    }

    /// Whether this comes next, and if so passes over it.
    fn takes(&mut self, text: &str) -> bool {
        let rest = self.rest.as_str().strip_prefix(text);
        self.rest = rest.unwrap_or(self.rest.as_str()).chars();
        rest.is_some()
    }

    fn value(&mut self) -> Option<Json> {
        self.space();
        match self.rest.as_str().chars().next()? {
            '"' => self.string().map(Json::Text),
            '[' | '{' => {
                self.depth += 1;
                let value = (self.depth <= DEEPEST).then(|| self.inside())?;
                self.depth -= 1;
                value
            }
            '-' | '0'..='9' => self.number(),
            _ => {
                let words = [
                    ("null", Json::Null),
                    ("true", Json::Bool(true)),
                    ("false", Json::Bool(false)),
                ];
                let mut words = words.into_iter();
                words.find_map(|(word, value)| self.takes(word).then_some(value))
            }
        }
    }

    /// A list or an object, whose bracket comes next.
    fn inside(&mut self) -> Option<Json> {
        let is_list = self.rest.next() == Some('[');
        let end = if is_list { "]" } else { "}" };
        let (mut items, mut entries) = (Vec::new(), Vec::new());
        self.space();
        let mut is_over = self.takes(end);
        while !is_over {
            if is_list {
                items.push(self.value()?);
            } else {
                self.space();
                let name = self.string()?;
                self.space();
                self.takes(":").then_some(())?;
                entries.push((name, self.value()?));
            }
            self.space();
            is_over = self.takes(end);
            if !is_over && !self.takes(",") {
                return None;
            }
        }
        Some(match is_list {
            true => Json::List(items),
            false => Json::Object(entries),
        })
    }

    fn number(&mut self) -> Option<Json> {
        let rest = self.rest.as_str();
        let end = rest.find(|c: char| !(c.is_ascii_digit() || "+-.eE".contains(c)));
        let (text, rest) = rest.split_at(end.unwrap_or(rest.len()));
        let is_of_digits =
            |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        let (number, power) = match text.split_once(['e', 'E']) {
            Some((number, power)) => (number, Some(power)),
            None => (text, None),
        };
        let (whole, fraction) = match number.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (number, None),
        };
        let whole = whole.strip_prefix('-').unwrap_or(whole);
        let is_number = is_of_digits(whole)
            && (whole == "0" || !whole.starts_with('0'))
            && fraction.is_none_or(is_of_digits)
            && power.is_none_or(|of| is_of_digits(of.strip_prefix(['+', '-']).unwrap_or(of)));
        self.rest = rest.chars();
        is_number.then(|| match text.parse() {
            Ok(n) => Json::Int(n),
            Err(_) => Json::Number(text.to_string()),
        })
    }

    /// A text between quotes, and nothing else.
    fn string(&mut self) -> Option<String> {
        self.takes("\"").then_some(())?;
        let mut text = String::new();
        loop {
            let c = match self.rest.next()? {
                '"' => return Some(text),
                '\\' => match self.rest.next()? {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    'u' => self.escaped()?,
                    c @ ('"' | '\\' | '/') => c,
                    _ => return None,
                },
                c if c < ' ' => return None,
                c => c,
            };
            text.push(c);
        }
    }

    /// The character behind `\u`; one beyond the first 65 536 is written as two. A half of one alone is
    /// no character: what stands for such a one does.
    fn escaped(&mut self) -> Option<char> {
        let first = self.unit()?;
        if !(0xd800..0xdc00).contains(&first) {
            return Some(char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER));
        }
        let behind = self.rest.clone();
        if self.takes("\\u")
            && let second @ 0xdc00..0xe000 = self.unit()?
        {
            return char::from_u32(0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00));
        }
        self.rest = behind;
        Some(char::REPLACEMENT_CHARACTER)
    }

    /// The four digits of an escaped character.
    fn unit(&mut self) -> Option<u32> {
        let digits = self.rest.by_ref().take(4);
        let digits: Option<Vec<u32>> = digits.map(|c| c.to_digit(16)).collect();
        let digits = digits.filter(|digits| digits.len() == 4)?;
        Some(digits.iter().fold(0, |of, digit| 16 * of + digit))
    }
}

impl From<&str> for Json {
    fn from(text: &str) -> Json {
        Json::Text(text.to_string())
    }
}

/// The value in one line.
impl Display for Json {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Json::Null => f.write_str("null"),
            Json::Bool(value) => write!(f, "{value}"),
            Json::Int(value) => write!(f, "{value}"),
            Json::Number(value) => f.write_str(value),
            Json::Text(text) => write_text(text, f),
            Json::List(items) => {
                f.write_char('[')?;
                for (k, item) in items.iter().enumerate() {
                    f.write_str(if k > 0 { ", " } else { "" })?;
                    item.fmt(f)?;
                }
                f.write_char(']')
            }
            Json::Object(entries) => {
                f.write_char('{')?;
                for (k, (name, value)) in entries.iter().enumerate() {
                    f.write_str(if k > 0 { ", " } else { "" })?;
                    write_text(name, f)?;
                    f.write_str(": ")?;
                    value.fmt(f)?;
                }
                f.write_char('}')
            }
        }
    }
}

/// A text between quotes: what JSON does not allow there as it is, escaped (RFC 8259, 7).
fn write_text(text: &str, f: &mut Formatter<'_>) -> fmt::Result {
    f.write_char('"')?;
    for c in text.chars() {
        match c {
            '"' => f.write_str("\\\"")?,
            '\\' => f.write_str("\\\\")?,
            '\n' => f.write_str("\\n")?,
            '\r' => f.write_str("\\r")?,
            '\t' => f.write_str("\\t")?,
            c if c < ' ' => write!(f, "\\u{:04x}", u32::from(c))?,
            c => f.write_char(c)?,
        }
    }
    f.write_char('"')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_each_kind_of_value() {
        let value = Json::object([
            ("none", Json::Null),
            ("some", Json::list([1, -2], Json::Int)),
            ("empty", Json::List(Vec::new())),
            ("true", Json::Bool(true)),
            ("inside", Json::object([])),
        ]);
        let written = r#"{"none": null, "some": [1, -2], "empty": [], "true": true, "inside": {}}"#;
        assert_eq!(value.to_string(), written);
        assert_eq!(Json::read(written), Some(value));
    }

    #[test]
    fn a_text_stays_in_one_line() {
        let text = Json::from("a b\"\\\n\r\t\u{1}\u{1f}\u{7f}ä😀");
        assert_eq!(
            text.to_string(),
            "\"a b\\\"\\\\\\n\\r\\t\\u0001\\u001f\u{7f}ä😀\""
        );
        assert_eq!(Json::read(&text.to_string()), Some(text));
    }

    #[test]
    fn reads_what_json_allows() {
        let int = |n| Some(Json::Int(n));
        assert_eq!(Json::read(" \t\r\n-0 "), int(0));
        assert_eq!(Json::read("9223372036854775807"), int(i64::MAX));
        for number in [
            "9223372036854775808",
            "1.50",
            "-0.0",
            "1e3",
            "0E-10",
            "2.5e+07",
        ] {
            let read = Json::read(number);
            assert_eq!(read, Some(Json::Number(number.to_string())));
            assert_eq!(read.unwrap().to_string(), number);
        }
        let text = |text: &str| Some(Json::from(text));
        assert_eq!(
            Json::read(r#""\/\b\f\u00e4\uD83D\ude00\\u""#),
            text("/\u{8}\u{c}ä😀\\u")
        );
        // The halves of a character stand alone.
        assert_eq!(
            Json::read(r#""\ud83dx\ude00\ud83d\u0041""#),
            text("\u{fffd}x\u{fffd}\u{fffd}A")
        );
        let twice = Json::read(r#"{"a": 1, "b": [ ], "a": {"c": "d"}}"#).unwrap();
        let of_a = twice.get("a").unwrap();
        assert_eq!(of_a.get("c").and_then(Json::text), Some("d"));
        assert_eq!(
            (twice.get("c"), of_a.text(), of_a.int()),
            (None, None, None)
        );
        let list = Json::read("[1,\n2 , 3]").unwrap();
        let items: Vec<_> = list.items().unwrap().iter().map(Json::int).collect();
        assert_eq!(items, [Some(1), Some(2), Some(3)]);
    }

    #[test]
    fn refuses_what_json_does_not_allow() {
        for text in [
            "",
            " ",
            "nul",
            "nullx",
            "True",
            "1 2",
            "[1,]",
            "[,]",
            "[1 2]",
            "[",
            "]",
            "{",
            "{\"a\"}",
            "{\"a\": }",
            "{\"a\": 1,}",
            "{a: 1}",
            "{\"a\" 1}",
            "{\"a\": 1]",
            "\"",
            "\"\\\"",
            "\"\\x\"",
            "\"\\u12\"",
            "\"\\u12g4\"",
            "\"\\u+123\"",
            "\"\n\"",
            "'a'",
            "01",
            "-",
            "-01",
            "+1",
            ".5",
            "1.",
            "1.e3",
            "1e",
            "1e+",
            "1-2",
            "1.2.3",
            "0x1",
            "NaN",
            "\u{a0}1",
            "// a\n1",
        ] {
            assert_eq!(Json::read(text), None, "{text:?}");
        }
    }

    #[test]
    fn no_depth_aborts() {
        let nested = |depth: usize| "[".repeat(depth) + &"]".repeat(depth);
        assert!(Json::read(&nested(DEEPEST)).is_some());
        for depth in [DEEPEST + 1, 1_000_000] {
            assert_eq!(Json::read(&nested(depth)), None);
        }
        // What stands beside one another is not deep.
        let many = format!("[{}[]]", "[],".repeat(1000));
        assert_eq!(
            Json::read(&many).unwrap().items().map(<[_]>::len),
            Some(1001)
        );
    }
}
