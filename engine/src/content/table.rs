//! A table as it stands in a file (FILE-52, FILE-58 to FILE-60).

use super::{Lines, Wrong};

/// A row that is no empty line: the line in which it begins, and its cells.
pub(crate) type Row = (u32, Vec<String>);

/// The signs that can part the cells, of which the first counts where two are as frequent.
const SEPARATORS: [char; 3] = [',', ';', '\t'];

/// Where a cell ends that stands in no quotes.
fn ends(c: char, separator: char) -> bool {
    c == separator || matches!(c, '\n' | '\r')
}

/// The rows of a table with this sign between two cells. A line without a character is none (FILE-58).
pub(crate) fn rows(text: &str, separator: char) -> Result<Vec<Row>, Wrong> {
    let mut lines = Lines::of(text);
    let (mut rows, mut at) = (Vec::new(), 0);
    while at < text.len() {
        let (start, mut cells) = (at, Vec::new());
        let line = lines.at(start);
        loop {
            let (cell, end) = cell_at(text, at, separator, &mut lines)?;
            cells.push(cell);
            at = end;
            if !text[at..].starts_with(separator) {
                break;
            }
            at += separator.len_utf8();
        }
        if at > start {
            rows.push((line, cells));
        }
        // The sign that ends the line.
        at += 1;
    }
    Ok(rows)
}

/// The cell that begins here, and the place behind it. In quotes stand also separators and ends of lines, and two
/// of them stand for one (FILE-59).
fn cell_at(
    text: &str,
    start: usize,
    separator: char,
    lines: &mut Lines<'_>,
) -> Result<(String, usize), Wrong> {
    let is_end = |c: char| ends(c, separator);
    let Some(mut rest) = text[start..].strip_prefix('"') else {
        let length = text[start..].find(is_end).unwrap_or(text.len() - start);
        return Ok((text[start..start + length].to_string(), start + length));
    };
    let mut cell = String::new();
    loop {
        let Some((part, behind)) = rest.split_once('"') else {
            return Err(Wrong::at(lines.at(start), "a quote has no end"));
        };
        cell.push_str(part);
        match behind.strip_prefix('"') {
            Some(more) => {
                cell.push('"');
                rest = more;
            }
            None if behind.is_empty() || behind.starts_with(is_end) => {
                return Ok((cell, text.len() - behind.len()));
            }
            None => {
                let why = "something stands behind a cell in quotes";
                return Err(Wrong::at(lines.at(start), why));
            }
        }
    }
}

/// The sign between the cells of a table (FILE-60): the most frequent one in its first line with a character,
/// outside of quotes. A quote opens only at the beginning of a cell, and right behind one that closed.
pub(super) fn separator_of(text: &str) -> char {
    let (mut counts, mut quoted, mut opens) = ([0_usize; 3], false, true);
    for c in text.trim_start_matches(['\r', '\n']).chars() {
        if matches!(c, '\r' | '\n') && !quoted {
            break;
        }
        if c == '"' && (quoted || opens) {
            quoted = !quoted;
            opens = true;
        } else if !quoted {
            let sign = SEPARATORS.iter().position(|&sign| sign == c);
            opens = sign.is_some();
            if let Some(sign) = sign {
                counts[sign] += 1;
            }
        }
    }
    let most = counts.iter().max().expect("there are three");
    let first = counts.iter().position(|count| count == most);
    SEPARATORS[first.expect("one of them is the largest")]
}
