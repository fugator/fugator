//! The lines of a `CsvLog` (FILE-77 to FILE-85, FILE-97).

use super::{BYTE_ORDER, table};
use crate::Value;
use crate::message::written;

/// How the file of a `CsvLog` is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Log {
    /// The sign between two cells: a comma, or a semicolon beside numbers with a comma (FILE-84).
    pub(crate) separator: char,
    /// Whether the first column is the time at which a line is sent (FILE-78).
    pub(crate) has_time: bool,
}

/// What stands in a file before a `CsvLog` goes on in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Before {
    /// Nothing: it begins with the names of the columns.
    Nothing,
    /// The lines of this log, the last of them with its end or without it.
    Lines { is_ended: bool },
    /// Something else, which stays under another name (FILE-82, FILE-97).
    Another,
}

impl Log {
    /// What stands before the first line: the names of the columns (FILE-81), and before them the mark by which a
    /// table with semicolons is known (FILE-84).
    pub(crate) fn head(self, names: &[String]) -> String {
        let time = self.has_time.then(|| "time".to_string());
        let names = time.into_iter().chain(names.iter().cloned());
        let line = self.joined(names);
        match self.separator {
            ';' => format!("{BYTE_ORDER}{line}"),
            _ => line,
        }
    }

    /// The line for a record, sent at this time; none for what is no record.
    pub(crate) fn line(self, time: Option<String>, record: &Value) -> Option<String> {
        let Value::Record { fields, .. } = record else {
            return None;
        };
        let cells = fields.iter().map(|(_, value)| self.cell(value));
        Some(self.joined(time.into_iter().chain(cells)))
    }

    /// The text of a value as it stands in a cell.
    fn cell(self, value: &Value) -> String {
        match value {
            Value::String(text) => text.clone(),
            Value::Case { name, .. } => name.clone(),
            Value::Float(_) if self.separator == ';' => written(value).replace('.', ","),
            _ => written(value),
        }
    }

    /// The cells as a line with its end. A line with nothing in it would be none (FILE-58).
    fn joined(self, cells: impl Iterator<Item = String>) -> String {
        let is_quoted = |c: char| c == self.separator || matches!(c, '"' | '\n' | '\r');
        let cells: Vec<String> = cells
            .map(|cell| match cell.contains(is_quoted) {
                true => format!("\"{}\"", cell.replace('"', "\"\"")),
                false => cell,
            })
            .collect();
        let line = cells.join(&String::from(self.separator));
        match line.is_empty() {
            true => "\"\"\n".to_string(),
            false => line + "\n",
        }
    }

    /// How a log with this head goes on in a file with this text.
    pub(crate) fn before(self, head: &str, there: &str) -> Before {
        if there.is_empty() {
            return Before::Nothing;
        }
        let rows = |text: &str| {
            let text = text.strip_prefix(BYTE_ORDER).unwrap_or(text);
            table::rows(text, self.separator)
        };
        let names = |text: &str| Some(rows(text).ok()?.into_iter().next()?.1);
        match names(there) {
            Some(columns) if Some(&columns) == names(head).as_ref() => Before::Lines {
                is_ended: there.ends_with('\n'),
            },
            _ => Before::Another,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOGS: [Log; 2] = [
        Log {
            separator: ',',
            has_time: false,
        },
        Log {
            separator: ';',
            has_time: true,
        },
    ];

    /// FILE-59, FILE-85: whatever stands in a cell comes back out of the table.
    #[test]
    fn a_line_is_read_as_it_was_written() {
        let texts = ["", "a", "\"", "a,b;c\td", "zwei\r\nZeilen", " \"\"x", "1,5"];
        for log in LOGS {
            for texts in [&texts[..], &texts[..1], &texts[2..3], &[""; 3]] {
                let fields = texts.iter().map(|text| {
                    let value = Value::String(text.to_string());
                    (String::new(), value)
                });
                let record = Value::Record {
                    name: String::new(),
                    fields: fields.collect(),
                };
                let line = log.line(None, &record).unwrap();
                let rows = table::rows(&line.repeat(2), log.separator).unwrap();
                assert_eq!(rows.len(), 2, "{line:?}");
                assert!(rows.iter().all(|(_, cells)| cells == texts), "{line:?}");
            }
        }
    }

    /// FILE-82, FILE-97: a log goes on in its own file, and in no other.
    #[test]
    fn a_log_goes_on_only_where_the_columns_are_its_own() {
        let names = ["n".to_string(), "ort, genau".to_string()];
        for log in LOGS {
            let head = log.head(&names);
            assert_eq!(log.before(&head, ""), Before::Nothing);
            let is_ended = |is_ended| Before::Lines { is_ended };
            assert_eq!(log.before(&head, &head), is_ended(true));
            assert_eq!(log.before(&head, &format!("{head}1")), is_ended(false));
            // A quote that nobody closed would swallow the lines to come.
            assert_eq!(log.before(&head, &format!("{head}\"1")), Before::Another);
            assert_eq!(log.before(&head, "n\n"), Before::Another);
            let other = LOGS.into_iter().find(|other| *other != log).unwrap();
            assert_eq!(log.before(&head, &other.head(&names)), Before::Another);
        }
    }
}
