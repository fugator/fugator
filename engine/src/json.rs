//! Data as JSON, as the commands give their answers.

use std::fmt::{self, Display, Formatter, Write};

/// A value of JSON.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Text(String),
    List(Vec<Json>),
    /// The names with their values, in this order.
    Object(Vec<(&'static str, Json)>),
}

impl Json {
    /// A list of what the function makes of each item.
    pub fn list<T>(items: impl IntoIterator<Item = T>, of: impl FnMut(T) -> Json) -> Json {
        Json::List(items.into_iter().map(of).collect())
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
        let value = Json::Object(vec![
            ("none", Json::Null),
            ("some", Json::list([1, -2], Json::Int)),
            ("empty", Json::List(Vec::new())),
            ("true", Json::Bool(true)),
            ("inside", Json::Object(Vec::new())),
        ]);
        let written = r#"{"none": null, "some": [1, -2], "empty": [], "true": true, "inside": {}}"#;
        assert_eq!(value.to_string(), written);
    }

    #[test]
    fn a_text_stays_in_one_line() {
        let text = Json::from("a b\"\\\n\r\t\u{1}\u{1f}\u{7f}ä😀");
        assert_eq!(
            text.to_string(),
            "\"a b\\\"\\\\\\n\\r\\t\\u0001\\u001f\u{7f}ä😀\""
        );
    }
}
