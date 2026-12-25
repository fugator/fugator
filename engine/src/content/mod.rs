//! What stands in a file that a program reads or writes as data (`87-files`): the text of a file, what stands at
//! its places as JSON ([`json`]) or in a table ([`table`]), the value of a type that comes of it ([`reading`]), and
//! the lines of a `CsvLog` ([`log`]).

mod json;
pub(crate) mod log;
pub(crate) mod reading;
pub(crate) mod table;

/// The mark of the byte order, which can stand at the beginning of a text in UTF-8.
pub(crate) const BYTE_ORDER: char = '\u{feff}';

/// Why a file cannot be read as what the program takes it for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Wrong {
    /// The line in which it begins what cannot be read, counted from 1 (FILE-45).
    pub(crate) line: u32,
    pub(crate) why: String,
}

impl Wrong {
    fn at(line: u32, why: impl Into<String>) -> Wrong {
        let why = why.into();
        Wrong { line, why }
    }
}

/// What stands at one place of a file: in a cell of a table or as a value in JSON.
#[derive(Clone, Debug, PartialEq)]
struct Part {
    what: What,
    /// The line in which it begins.
    line: u32,
}

#[derive(Clone, Debug, PartialEq)]
enum What {
    /// The text of a cell.
    Cell(String),
    Text(String),
    /// A number as JSON writes it.
    Number(String),
    Truth(bool),
    Null,
    List(Vec<Part>),
    /// Each name with what stands behind it, in their order.
    Object(Vec<(String, Part)>),
    /// A row of a table with so many cells, which are more than the first one has (FILE-58).
    LongRow(usize),
}

/// The text that a file holds (FILE-62): UTF-8, and where it is not, Windows-1252, of which five bytes mean nothing
/// and stay what they are.
pub(crate) fn text_of(bytes: &[u8]) -> String {
    /// The characters of the bytes from 0x80 to 0x9f.
    const OWN: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž',
        '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}',
        'ž', 'Ÿ',
    ];
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    if let Ok(text) = str::from_utf8(bytes) {
        return text.to_string();
    }
    let letter = |&byte: &u8| match byte {
        0x80..=0x9f => OWN[usize::from(byte - 0x80)],
        _ => char::from(byte),
    };
    bytes.iter().map(letter).collect()
}

/// Counts the lines of a text on the way through it. A line ends with U+000D and U+000A, together or alone.
struct Lines<'t> {
    text: &'t str,
    line: u32,
    /// The place up to which the ends are counted.
    counted: usize,
}

impl<'t> Lines<'t> {
    fn of(text: &'t str) -> Lines<'t> {
        Lines {
            text,
            line: 1,
            counted: 0,
        }
    }

    /// The line in which this place stands, which does not lie before the place asked for last.
    fn at(&mut self, place: usize) -> u32 {
        let bytes = self.text.as_bytes();
        let ends = (self.counted..place).filter(|&k| match bytes[k] {
            b'\r' => true,
            b'\n' => k == 0 || bytes[k - 1] != b'\r',
            _ => false,
        });
        let ends = u32::try_from(ends.count()).unwrap_or(u32::MAX);
        self.line = self.line.saturating_add(ends);
        self.counted = self.counted.max(place);
        self.line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FILE-62.
    #[test]
    fn a_text_is_utf_8_or_else_windows_1252() {
        assert_eq!(text_of("Süd €".as_bytes()), "Süd €");
        assert_eq!(text_of(b"S\xfcd \x80"), "Süd €");
        assert_eq!(text_of(b"\xef\xbb\xbfn"), "n");
        // Only one mark is none of the text, and only at its beginning.
        assert_eq!(text_of(b"\xef\xbb\xbf\xef\xbb\xbfn"), "\u{feff}n");
        let all: Vec<u8> = (0..=255).collect();
        let text = text_of(&all);
        assert_eq!(text.chars().count(), 256);
        let mut letters: Vec<char> = text.chars().collect();
        letters.dedup();
        assert_eq!(letters.len(), 256);
    }

    #[test]
    fn each_end_of_a_line_counts_once() {
        let text = "a\r\nb\rc\nd\n\re";
        let mut lines = Lines::of(text);
        let at = |lines: &mut Lines<'_>, of: char| lines.at(text.find(of).unwrap());
        assert_eq!(
            ['a', 'b', 'c', 'd', 'e'].map(|of| at(&mut lines, of)),
            [1, 2, 3, 4, 6]
        );
        // Also between the two signs of one end.
        let mut lines = Lines::of("\r\n");
        assert_eq!([0, 1, 2].map(|place| lines.at(place)), [1, 2, 2]);
    }
}
