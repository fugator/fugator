//! The value of a type that comes of what stands in a file (FILE-44 to FILE-61).
//!
//! The types that the engine lacks, such as those of the calendar, `Option` and `Map`, come here with them.

use std::collections::HashMap;

use super::{Part, What, Wrong, json, table};
use crate::Value;
use crate::leaf::{self, Kind as Leaf};
use crate::read::Tree;
use crate::scope::{Declared, Defined, Parts, Scoped};

/// Why the engine reads no value of a type out of a file.
const UNKNOWN_TYPE: &str = "the engine lacks a type that stands in the file";

/// Why no value comes of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Fails {
    /// It is not to be read as its type.
    Wrong(Wrong),
    /// The engine cannot do it, for this reason.
    Refused(&'static str),
}

impl From<Wrong> for Fails {
    fn from(wrong: Wrong) -> Fails {
        Fails::Wrong(wrong)
    }
}

/// Computes what stands at a node of a definition, free of its surroundings.
pub(crate) type Computes<'c> = &'c mut dyn FnMut(usize) -> Result<Value, &'static str>;

/// The value of this type that a text gives which stands in the file at this path (FILE-49, FILE-50).
pub(crate) fn value_in_file(
    path: &str,
    text: &str,
    of: &Declared,
    program: (&Tree<'_>, &Scoped),
    computes: Computes<'_>,
) -> Result<Value, Fails> {
    let (tree, scoped) = program;
    let is_a_table = path.ends_with(".csv");
    let mut reader = Reader {
        tree,
        scoped,
        separator: is_a_table.then(|| table::separator_of(text)),
        computes,
        computed: HashMap::new(),
    };
    match of {
        Declared::String => Ok(Value::String(text.to_string())),
        Declared::List(of) if is_a_table => reader.rows(text, of),
        _ => reader.value(&json::value(text)?, of),
    }
}

struct Reader<'r> {
    tree: &'r Tree<'r>,
    scoped: &'r Scoped,
    /// The sign between the cells of a table.
    separator: Option<char>,
    computes: Computes<'r>,
    /// What stands behind each `:else` that some row needed: it is the same in every row.
    computed: HashMap<usize, Value>,
}

impl Reader<'_> {
    /// From each row behind the first an object with the names that stand in the first (FILE-52).
    fn rows(&mut self, text: &str, of: &Declared) -> Result<Value, Fails> {
        let separator = self.separator.expect("it is a table");
        let mut rows = table::rows(text, separator)?.into_iter();
        let (line, names) = rows.next().unwrap_or((1, Vec::new()));
        self.fits_the_head(&names, line, of)?;
        let values = rows.map(|(line, cells)| self.value(&in_columns(&names, cells, line), of));
        Ok(Value::List(values.collect::<Result<_, _>>()?))
    }

    /// Whether the names of the columns have one for each field that needs one, and no two for a field (FILE-56).
    fn fits_the_head(&mut self, names: &[String], line: u32, of: &Declared) -> Result<(), Fails> {
        let Declared::Named(record) = *of else {
            return Err(Fails::Refused(UNKNOWN_TYPE));
        };
        for (field, otherwise) in self.fields(record) {
            let meant = folded(field);
            let count = names.iter().filter(|name| folded(name) == meant).count();
            if count > 1 {
                return Err(Wrong::at(line, format!("two columns are called {field}")).into());
            }
            if count == 0 && otherwise.is_none() {
                return Err(Wrong::at(line, format!("no column is called {field}")).into());
            }
        }
        Ok(())
    }

    /// The fields of a record, each with the node behind its `:else`.
    fn fields(&self, record: usize) -> Vec<(&str, Option<usize>)> {
        let Defined { node, names, .. } = &self.scoped.types[record];
        let Some(node) = *node else {
            // `Body`, the one of the library that a file can hold, needs each of them.
            return names.parts.iter().map(|name| (&**name, None)).collect();
        };
        let children = self.tree.children(node);
        let written = children[2..].iter();
        let written = written.filter_map(|&field| self.tree.call_of(field));
        let fields = written.filter_map(|field| {
            let options = self.tree.pairs(field.get(2..)?)?;
            let otherwise = options.iter().find(|(word, _)| *word == ":else");
            Some((self.tree.leaf(field[0])?, otherwise.map(|of| of.1)))
        });
        fields.collect()
    }

    /// The value of this type that stands at a place (FILE-61).
    fn value(&mut self, part: &Part, of: &Declared) -> Result<Value, Fails> {
        let none = |what: &str| {
            let why = format!("{} is no {what}", standing(part));
            Fails::Wrong(Wrong::at(part.line, why))
        };
        match of {
            Declared::String => match &part.what {
                What::Cell(text) | What::Text(text) => Ok(Value::String(text.clone())),
                _ => Err(none("text")),
            },
            Declared::Int => whole_in(part)
                .map(Value::Int)
                .ok_or_else(|| none("whole number")),
            Declared::Float => {
                let has_commas = self.separator.is_some_and(|separator| separator != ',');
                let number = float_in(part, has_commas);
                number.map(Value::Float).ok_or_else(|| none("number"))
            }
            Declared::Bool => truth_in(part)
                .map(Value::Bool)
                .ok_or_else(|| none("truth value")),
            Declared::Vector(vector) => match &part.what {
                What::List(parts) if parts.len() == vector.count => {
                    let numbers = parts.iter().map(|part| self.value(part, &Declared::Float));
                    Ok(Value::Vector(numbers.collect::<Result<_, _>>()?))
                }
                _ => Err(none(vector.name())),
            },
            Declared::List(of) => match &part.what {
                What::List(parts) => {
                    // A loop needs less of the stack than an iterator, and lists can stand deep in one another.
                    let mut values = Vec::with_capacity(parts.len());
                    for part in parts {
                        values.push(self.value(part, of)?);
                    }
                    Ok(Value::List(values))
                }
                _ => Err(none("list")),
            },
            Declared::Named(of) => {
                let Defined { names, parts, .. } = &self.scoped.types[*of];
                match (parts, &part.what) {
                    (Parts::Record(types), What::Object(there)) => {
                        let fields = self.record(*of, types, there, part.line)?;
                        let name = names.name.clone();
                        Ok(Value::Record { name, fields })
                    }
                    (Parts::Record(_), _) => Err(none(&names.name)),
                    (Parts::Enum(_), _) => {
                        let case = case_in(part, &names.parts);
                        let case = case.ok_or_else(|| none(&format!("case of {}", names.name)))?;
                        Ok(Value::Case {
                            name: case.to_string(),
                            payload: Vec::new(),
                        })
                    }
                }
            }
            _ => Err(Fails::Refused(UNKNOWN_TYPE)),
        }
    }

    /// The fields of a record, each from the part whose name means it (FILE-53). What means none of them is passed
    /// over (FILE-54).
    fn record(
        &mut self,
        record: usize,
        types: &[Declared],
        there: &[(String, Part)],
        line: u32,
    ) -> Result<Vec<(String, Value)>, Fails> {
        let folds: Vec<String> = there.iter().map(|(name, _)| folded(name)).collect();
        let fields: Vec<(String, Option<usize>)> = self
            .fields(record)
            .into_iter()
            .map(|(name, otherwise)| (name.to_string(), otherwise))
            .collect();
        let mut values = Vec::with_capacity(types.len());
        for ((field, otherwise), of) in fields.into_iter().zip(types) {
            let meant = folded(&field);
            let mut parts = there.iter().zip(&folds).filter(|(_, name)| **name == meant);
            let part = parts.next().map(|((_, part), _)| part);
            if parts.next().is_some() {
                return Err(Wrong::at(line, format!("{field} stands there twice")).into());
            }
            let value = match part.filter(|part| !is_blank(part, of)) {
                Some(part) => self.value(part, of)?,
                // FILE-55, FILE-57.
                None => match otherwise {
                    Some(node) => {
                        let known = self.computed.get(&node).cloned();
                        let value = known.map_or_else(|| (self.computes)(node), Ok);
                        let value = value.map_err(Fails::Refused)?;
                        self.computed.insert(node, value.clone());
                        as_float(value, of)
                    }
                    None if part.is_some() && *of == Declared::String => {
                        Value::String(String::new())
                    }
                    None => return Err(Wrong::at(line, format!("{field} is missing")).into()),
                },
            };
            values.push((field, value));
        }
        Ok(values)
    }
}

/// A number written without a point is a `Float` where one is expected (NUM-08).
fn as_float(value: Value, of: &Declared) -> Value {
    match (value, of) {
        (Value::Int(n), Declared::Float) => Value::Float(n as f32),
        (value, _) => value,
    }
}

/// A row as an object with the names of the columns; the cells that are missing at its end are empty (FILE-57).
fn in_columns(names: &[String], cells: Vec<String>, line: u32) -> Part {
    if cells.len() > names.len() {
        let what = What::LongRow(cells.len());
        return Part { what, line };
    }
    let cells = cells.into_iter().chain(std::iter::repeat(String::new()));
    let cells = cells.map(|cell| Part {
        what: What::Cell(cell),
        line,
    });
    let what = What::Object(names.iter().cloned().zip(cells).collect());
    Part { what, line }
}

/// A name in a file as it is compared with that of a field or a case: without spaces, `-` and `_`, in small letters
/// (FILE-53).
fn folded(name: &str) -> String {
    let letters = name.chars().filter(|c| !matches!(c, ' ' | '-' | '_'));
    letters.collect::<String>().to_lowercase()
}

/// Whether this is a cell with nothing in it. Space at its edges counts only at a `String`.
fn is_blank(part: &Part, of: &Declared) -> bool {
    match &part.what {
        What::Cell(text) if *of == Declared::String => text.is_empty(),
        What::Cell(text) => text.trim().is_empty(),
        _ => false,
    }
}

/// What stands at a place, for a message.
fn standing(part: &Part) -> String {
    match &part.what {
        What::Cell(text) | What::Text(text) | What::Number(text) => format!("‘{text}’"),
        What::Truth(is_true) => format!("‘{is_true}’"),
        What::Null => "‘null’".to_string(),
        What::List(_) => "a list".to_string(),
        What::Object(_) => "an object".to_string(),
        What::LongRow(count) => format!("a row with {count} cells"),
    }
}

/// The text of a cell without the space at its edges, or a text.
fn text_in(part: &Part) -> &str {
    match &part.what {
        What::Cell(text) => text.trim(),
        What::Text(text) => text,
        _ => "",
    }
}

fn whole_in(part: &Part) -> Option<i32> {
    match &part.what {
        What::Number(number) => whole(number),
        What::Cell(text) if !text.contains('.') => {
            let text = text.trim();
            (leaf::kind(text) == Leaf::Number).then(|| whole(text))?
        }
        _ => None,
    }
}

/// The nearest `Float` to the number that stands there; none where that lies beyond all of them.
fn float_in(part: &Part, has_commas: bool) -> Option<f32> {
    let number = match &part.what {
        What::Number(number) => number.clone(),
        What::Cell(text) => {
            let text = match has_commas {
                true => text.trim().replace(',', "."),
                false => text.trim().to_string(),
            };
            (leaf::kind(&text) == Leaf::Number).then_some(text)?
        }
        _ => return None,
    };
    number
        .parse()
        .ok()
        .filter(|number: &f32| number.is_finite())
}

/// The whole number that a number of JSON is, as in `7`, `7.0` and `0.7e1`, where an `Int` holds it.
fn whole(number: &str) -> Option<i32> {
    let (number, power) = number.split_once(['e', 'E']).unwrap_or((number, "0"));
    let (sign, number) = match number.strip_prefix('-') {
        Some(number) => (-1, number),
        None => (1, number),
    };
    let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
    let digits = [whole, fraction].concat();
    let digits = digits.trim_start_matches('0');
    let significant = digits.trim_end_matches('0');
    if significant.is_empty() {
        return Some(0);
    }
    // A power that no `i64` holds lies far beyond every `Int`, or so does the number behind the point.
    let far = if power.starts_with('-') {
        i64::MIN
    } else {
        i64::MAX
    };
    let zeros = (digits.len() - significant.len()) as i64 - fraction.len() as i64;
    let zeros = zeros.saturating_add(power.parse().unwrap_or(far));
    // The largest `Int` has ten digits.
    let zeros = u32::try_from(zeros).ok().filter(|&zeros| zeros < 10)?;
    let n: i64 = significant
        .get(..11)
        .is_none()
        .then_some(significant)?
        .parse()
        .ok()?;
    i32::try_from(sign * n * 10_i64.pow(zeros)).ok()
}

fn truth_in(part: &Part) -> Option<bool> {
    match &part.what {
        What::Truth(is_true) => Some(*is_true),
        What::Cell(text) => match text.trim().to_lowercase().as_str() {
            "true" | "wahr" | "1" => Some(true),
            "false" | "falsch" | "0" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// The case whose name stands there; none where it could be two.
fn case_in<'n>(part: &Part, names: &'n [String]) -> Option<&'n str> {
    let meant = folded(text_in(part));
    let mut cases = names.iter().filter(|name| folded(name) == meant);
    let case = cases.next()?;
    cases.next().is_none().then_some(case)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A number is whole as often as it is one, however it is written.
    #[test]
    fn a_number_is_whole_however_it_is_written() {
        for n in [
            0,
            7,
            -7,
            10,
            120,
            2_147_483_647,
            -2_147_483_648,
            1_000_000_000,
        ] {
            let forms = [
                format!("{n}"),
                format!("{n}.0"),
                format!("{n}.000e0"),
                format!("{n}00e-2"),
                format!("{n}0.0E-1"),
                format!("{}e-3", i64::from(n) * 1000),
            ];
            for form in forms {
                assert_eq!(whole(&form), Some(n), "{form}");
            }
        }
        assert_eq!(whole("0.012e3"), Some(12));
        assert_eq!(whole("-0"), Some(0));
        assert_eq!(whole("0e99999999999999999999"), Some(0));
        for no in [
            "2147483648",
            "-2147483649",
            "1e10",
            "1.5",
            "1e-1",
            "1e99999999999999999999",
            "1e-99999999999999999999",
            "100000000000000000001",
        ] {
            assert_eq!(whole(no), None, "{no}");
        }
    }
}
