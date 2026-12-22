//! A reader for the JSON that `model.py` writes: arrays, strings, whole numbers, `null`, `true` and
//! `false`. Objects and numbers with a fraction or an exponent do not occur there and are refused.

/// A value of JSON as far as the lines of `model.py` hold them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    List(Vec<Json>),
}

impl Json {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        match self {
            Json::Int(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[Json]> {
        match self {
            Json::List(items) => Some(items),
            _ => None,
        }
    }
}

/// Reads one value that fills the whole text, apart from white space around it.
pub fn parse(text: &str) -> Result<Json, String> {
    let mut reader = Reader {
        chars: text.char_indices().peekable(),
        text,
    };
    let value = reader.value()?;
    reader.space();
    match reader.chars.peek() {
        None => Ok(value),
        Some(&(at, c)) => Err(format!("{c:?} after the value at byte {at}")),
    }
}

struct Reader<'a> {
    chars: std::iter::Peekable<std::str::CharIndices<'a>>,
    text: &'a str,
}

impl Reader<'_> {
    fn space(&mut self) {
        while self
            .chars
            .next_if(|&(_, c)| matches!(c, ' ' | '\t' | '\n' | '\r'))
            .is_some()
        {}
    }

    fn value(&mut self) -> Result<Json, String> {
        self.space();
        match self.chars.peek().copied() {
            None => Err("the text ends where a value should be".to_string()),
            Some((_, '[')) => self.list(),
            Some((_, '"')) => self.string().map(Json::Str),
            Some((_, '-' | '0'..='9')) => self.number(),
            Some((at, _)) => self.word(at),
        }
    }

    fn list(&mut self) -> Result<Json, String> {
        self.chars.next();
        let mut items = Vec::new();
        self.space();
        if self.chars.next_if(|&(_, c)| c == ']').is_some() {
            return Ok(Json::List(items));
        }
        loop {
            items.push(self.value()?);
            self.space();
            match self.chars.next() {
                Some((_, ',')) => continue,
                Some((_, ']')) => return Ok(Json::List(items)),
                Some((at, c)) => return Err(format!("{c:?} at byte {at} where , or ] should be")),
                None => return Err("the text ends inside a list".to_string()),
            }
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.chars.next();
        let mut out = String::new();
        loop {
            match self.chars.next() {
                None => return Err("the text ends inside a string".to_string()),
                Some((_, '"')) => return Ok(out),
                Some((_, '\\')) => out.push(self.escape()?),
                Some((at, c)) if (c as u32) < 0x20 => {
                    return Err(format!("control character {c:?} at byte {at} in a string"));
                }
                Some((_, c)) => out.push(c),
            }
        }
    }

    fn escape(&mut self) -> Result<char, String> {
        Ok(match self.chars.next() {
            Some((_, '"')) => '"',
            Some((_, '\\')) => '\\',
            Some((_, '/')) => '/',
            Some((_, 'b')) => '\u{8}',
            Some((_, 'f')) => '\u{c}',
            Some((_, 'n')) => '\n',
            Some((_, 'r')) => '\r',
            Some((_, 't')) => '\t',
            Some((_, 'u')) => {
                let first = self.hex()?;
                if (0xD800..0xDC00).contains(&first) {
                    let pair = (
                        self.chars.next().map(|(_, c)| c),
                        self.chars.next().map(|(_, c)| c),
                    );
                    if pair != (Some('\\'), Some('u')) {
                        return Err(format!("a high surrogate {first:04x} without a low one"));
                    }
                    let second = self.hex()?;
                    if !(0xDC00..0xE000).contains(&second) {
                        return Err(format!("{first:04x} is not followed by a low surrogate"));
                    }
                    char::from_u32(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00))
                        .ok_or_else(|| format!("no character for {first:04x} {second:04x}"))?
                } else {
                    char::from_u32(first).ok_or_else(|| format!("a lone surrogate {first:04x}"))?
                }
            }
            Some((at, c)) => return Err(format!("unknown escape \\{c} at byte {at}")),
            None => return Err("the text ends inside an escape".to_string()),
        })
    }

    fn hex(&mut self) -> Result<u32, String> {
        let mut n = 0;
        for _ in 0..4 {
            let digit = self.chars.next().and_then(|(_, c)| c.to_digit(16));
            n = n * 16 + digit.ok_or("an escape \\u needs four hex digits")?;
        }
        Ok(n)
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.chars.peek().map_or(self.text.len(), |&(at, _)| at);
        self.chars.next();
        while self.chars.next_if(|&(_, c)| c.is_ascii_digit()).is_some() {}
        let end = self.chars.peek().map_or(self.text.len(), |&(at, _)| at);
        if let Some(&(at, c @ ('.' | 'e' | 'E'))) = self.chars.peek() {
            return Err(format!("{c:?} at byte {at}: only whole numbers are read"));
        }
        let digits = &self.text[start..end];
        digits
            .parse()
            .map(Json::Int)
            .map_err(|_| format!("{digits} is no whole number"))
    }

    fn word(&mut self, at: usize) -> Result<Json, String> {
        for (word, value) in [
            ("null", Json::Null),
            ("true", Json::Bool(true)),
            ("false", Json::Bool(false)),
        ] {
            if self.text[at..].starts_with(word) {
                for _ in 0..word.len() {
                    self.chars.next();
                }
                return Ok(value);
            }
        }
        Err(format!("no value begins at byte {at}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_model_py_writes() {
        let line = r#"["small", "(f \"\\n\")", null, 4, [2, 3], ["values", [["W-A-01", 1]], ["\u00e4", "\ud83d\ude00"], true, false, -12]]"#;
        let value = parse(line).unwrap();
        let items = value.as_list().unwrap();
        assert_eq!(items[0], Json::Str("small".into()));
        assert_eq!(items[1].as_str(), Some("(f \"\\n\")"));
        assert_eq!(items[2], Json::Null);
        assert_eq!(items[3].as_int(), Some(4));
        let verdict = items[5].as_list().unwrap();
        assert_eq!(
            verdict[2],
            Json::List(vec![Json::Str("ä".into()), Json::Str("😀".into())])
        );
        assert_eq!(
            &verdict[3..],
            &[Json::Bool(true), Json::Bool(false), Json::Int(-12)]
        );
    }

    #[test]
    fn reads_characters_written_as_they_are() {
        assert_eq!(parse("\"ä😀\"").unwrap(), Json::Str("ä😀".into()));
    }

    #[test]
    fn refuses_what_it_does_not_read() {
        for text in [
            "",
            "[1,",
            "[1 2]",
            "\"a",
            "1.5",
            "1e3",
            "{}",
            "nul",
            "[1] 2",
            "\"\\ud800\"",
            "\"\\x\"",
            "\"\u{1}\"",
        ] {
            assert!(parse(text).is_err(), "{text:?} was read");
        }
    }
}
