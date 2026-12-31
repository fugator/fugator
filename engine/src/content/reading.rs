//! The value of a type that comes of what stands in a file (FILE-44 to FILE-61).

use std::collections::{HashMap, HashSet};

use super::json::{self, DEEPEST};
use super::{Part, What, Wrong, table};
use crate::Value;
use crate::carried;
use crate::civil::{self, Civil, Told};
use crate::leaf::{self, Kind as Leaf};
use crate::message::NO_ZONE;
use crate::module;
use crate::read::Tree;
use crate::scope::{Declared, Defined, Parts, Scoped};
use crate::zone::{UTC, Zone};

/// Why the engine reads no value of a type out of a file.
const UNKNOWN_TYPE: &str = "the engine lacks a type that stands in the file";
/// Why nobody could compute with a value.
const DEEP: &str = "the values stand deeper in one another than anyone reads";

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

/// Computes the value of this type that stands at a node of a definition, free of its surroundings.
pub(crate) type Computes<'c> = &'c mut dyn FnMut(usize, &Declared) -> Result<Value, &'static str>;

/// The value of this type that a text gives which stands in the file at this path (FILE-49, FILE-50). A time of the clocks
/// means a point in this time zone, where one is known.
pub(crate) fn value_in_file(
    (path, text): (&str, &str),
    of: &Declared,
    program: (&Tree<'_>, &Scoped),
    zone: Option<&Zone>,
    computes: Computes<'_>,
) -> Result<Value, Fails> {
    let (tree, scoped) = program;
    let is_a_table = path.ends_with(".csv");
    let mut reader = Reader {
        path,
        zone,
        tree,
        scoped,
        separator: is_a_table.then(|| table::separator_of(text)),
        computes,
        computed: HashMap::new(),
        depth: 0,
    };
    let value = match of {
        Declared::String => Value::String(text.to_string()),
        Declared::List(of) if is_a_table => reader.rows(text, of)?,
        _ => reader.value(&json::value(text)?, of)?,
    };
    // With what the program puts at the place of something, too.
    match carried::depth(&value) > DEEPEST {
        true => Err(Fails::Refused(DEEP)),
        false => Ok(value),
    }
}

struct Reader<'r> {
    path: &'r str,
    zone: Option<&'r Zone>,
    tree: &'r Tree<'r>,
    scoped: &'r Scoped,
    /// The sign between the cells of a table.
    separator: Option<char>,
    computes: Computes<'r>,
    /// What stands behind each `:else` that some row needed: it is the same in every row.
    computed: HashMap<usize, Value>,
    /// How deep the value that is read now stands in others, each `Some`, `Ok` and `Err` among them.
    depth: usize,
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
        // FILE-46: what stands in no row is no part of a table.
        let of = match of {
            Declared::Result(of) => &of[0],
            of => of,
        };
        let Declared::Named(record) = *of else {
            return Err(Fails::Refused(UNKNOWN_TYPE));
        };
        let Parts::Record(types) = &self.scoped.types[record].parts else {
            return Err(Fails::Refused(UNKNOWN_TYPE));
        };
        for ((field, otherwise), of) in self.fields(record).into_iter().zip(types) {
            let meant = folded(field);
            let needs_one = otherwise.is_none() && !matches!(of, Declared::Option(_));
            let count = names.iter().filter(|name| folded(name) == meant).count();
            if count > 1 {
                return Err(Wrong::at(line, format!("two columns are called {field}")).into());
            }
            if count == 0 && needs_one {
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

    /// The value of this type that stands at a place (FILE-61). One can stand deep in others, so that what each step does
    /// lies in a function of its own: this one takes little of the stack.
    fn value(&mut self, part: &Part, of: &Declared) -> Result<Value, Fails> {
        self.depth += 1;
        let value = match of {
            _ if self.depth > DEEPEST => Err(Fails::Refused(DEEP)),
            Declared::List(of) => self.list(part, of),
            Declared::Map(of) => self.map(part, &of[1]),
            Declared::Named(of) => self.defined(part, *of),
            Declared::Option(_) if part.what == What::Null => Ok(case("None", None)),
            Declared::Option(of) => self.value(part, of).map(|value| case("Some", Some(value))),
            Declared::Result(of) => self.result(part, &of[0]),
            _ => self.single(part, of),
        };
        self.depth -= 1;
        value
    }

    fn list(&mut self, part: &Part, of: &Declared) -> Result<Value, Fails> {
        let What::List(parts) = &part.what else {
            return Err(is_no("list", part));
        };
        // A loop needs less of the stack than an iterator.
        let mut values = Vec::with_capacity(parts.len());
        for part in parts {
            values.push(self.value(part, of)?);
        }
        Ok(Value::List(values))
    }

    fn map(&mut self, part: &Part, of: &Declared) -> Result<Value, Fails> {
        let What::Object(there) = &part.what else {
            return Err(is_no("object", part));
        };
        let mut names = HashSet::new();
        if !there.iter().all(|(name, _)| names.insert(name)) {
            return Err(Wrong::at(part.line, "an object names a key twice").into());
        }
        let mut entries = Vec::with_capacity(there.len());
        for (name, part) in there {
            let value = self.value(part, of)?;
            entries.push((Value::String(name.clone()), value));
        }
        Ok(Value::Map(entries))
    }

    /// The value of a record or of an enum of the program.
    fn defined(&mut self, part: &Part, of: usize) -> Result<Value, Fails> {
        let Defined { names, parts, .. } = &self.scoped.types[of];
        match (parts, &part.what) {
            (Parts::Record(types), What::Object(there)) => {
                let fields = self.record(of, types, there, part.line)?;
                let name = names.name.clone();
                Ok(Value::Record { name, fields })
            }
            (Parts::Record(_), _) => Err(is_no(module::written(&names.name), part)),
            (Parts::Enum(_), _) => match case_in(part, &names.parts) {
                Some(name) => Ok(case(name, None)),
                None => Err(is_no(
                    &format!("case of {}", module::written(&names.name)),
                    part,
                )),
            },
        }
    }

    /// What cannot be read is an `Err`, and what stands beside it holds (FILE-46).
    fn result(&mut self, part: &Part, of: &Declared) -> Result<Value, Fails> {
        match self.value(part, of) {
            Ok(value) => Ok(case("Ok", Some(value))),
            Err(Fails::Wrong(wrong)) => Ok(case("Err", Some(self.error(&wrong)))),
            Err(refused) => Err(refused),
        }
    }

    /// The value of a type that holds no other one, or numbers alone.
    fn single(&mut self, part: &Part, of: &Declared) -> Result<Value, Fails> {
        let (value, is) = match of {
            Declared::String => match &part.what {
                What::Cell(text) | What::Text(text) => (Some(Value::String(text.clone())), "text"),
                _ => (None, "text"),
            },
            Declared::Int => (whole_in(part).map(Value::Int), "whole number"),
            Declared::Float => {
                let has_commas = self.separator.is_some_and(|separator| separator != ',');
                (float_in(part, has_commas).map(Value::Float), "number")
            }
            Declared::Bool => (truth_in(part).map(Value::Bool), "truth value"),
            Declared::Vector(vector) => {
                let numbers = match &part.what {
                    What::List(parts) if parts.len() == vector.count => {
                        let numbers = parts.iter();
                        let numbers = numbers.map(|part| self.single(part, &Declared::Float));
                        Some(vector.value(numbers.collect::<Result<_, _>>()?))
                    }
                    _ => None,
                };
                (numbers, vector.name())
            }
            Declared::Civil(of) => {
                let value = match of {
                    Civil::WallTime => self.point_in(part)?,
                    _ => civil::parsed(*of, text_in(part), &UTC),
                };
                (value.map(|value| Value::Civil(*of, value)), of.name())
            }
            _ => return Err(Fails::Refused(UNKNOWN_TYPE)),
        };
        value.ok_or_else(|| is_no(is, part))
    }

    /// What the program gets where a part cannot be read (FAIL-17, FILE-45).
    fn error(&self, wrong: &Wrong) -> Value {
        let text = format!("{}, line {}: {}", self.path, wrong.line, wrong.why);
        let fields = [
            ("text", Value::String(text)),
            ("unfinished", Value::Bool(false)),
        ];
        Value::Record {
            name: "Error".to_string(),
            fields: fields.map(|(name, value)| (name.to_string(), value)).into(),
        }
    }

    /// The point of the wall clock that stands at a place (TIME-40, TIME-41); none where there is none.
    fn point_in(&self, part: &Part) -> Result<Option<i64>, Fails> {
        if let What::Number(number) = &part.what {
            let number = without_a_power(number);
            return Ok(number.and_then(|number| civil::moment_of_a_number(&number)));
        }
        let Some(told) = civil::told(text_in(part)) else {
            return Ok(None);
        };
        match self.zone {
            Some(zone) => Ok(told.point(zone)),
            None if matches!(told, Told::Shown(..)) => Err(Fails::Refused(NO_ZONE)),
            None => Ok(told.point(&UTC)),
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
                        let value = known.map_or_else(|| (self.computes)(node, of), Ok);
                        let value = value.map_err(Fails::Refused)?;
                        self.computed.insert(node, value.clone());
                        value
                    }
                    None if matches!(of, Declared::Option(_)) => case("None", None),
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

/// That what stands at a place is none of these.
fn is_no(what: &str, part: &Part) -> Fails {
    let why = format!("{} is no {what}", standing(part));
    Fails::Wrong(Wrong::at(part.line, why))
}

/// A case of an enum, with what it holds.
fn case(name: &str, holds: Option<Value>) -> Value {
    Value::Case {
        name: name.to_string(),
        payload: holds.into_iter().collect(),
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
fn is_blank(part: &Part, mut of: &Declared) -> bool {
    loop {
        of = match of {
            Declared::Option(held) => held,
            Declared::Result(held) => &held[0],
            _ => break,
        };
    }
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

/// The number that a number of JSON is, without a power of ten; none where it lies far beyond each point of the wall clock.
fn without_a_power(number: &str) -> Option<String> {
    let Some((digits, power)) = number.split_once(['e', 'E']) else {
        return Some(number.to_string());
    };
    let (sign, digits) = match digits.strip_prefix('-') {
        Some(digits) => ("-", digits),
        None => ("", digits),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let digits = [whole, fraction].concat();
    let digits = digits.trim_start_matches('0');
    if digits.is_empty() {
        return Some("0".to_string());
    }
    // How many of the digits stand before the point.
    let far = if power.starts_with('-') {
        i64::MIN
    } else {
        i64::MAX
    };
    let before = digits.len() as i64 - fraction.len() as i64;
    let before = before.saturating_add(power.parse().unwrap_or(far));
    if before > 30 {
        return None;
    }
    Some(match usize::try_from(before) {
        Ok(before) if before >= digits.len() => format!("{sign}{digits:0<before$}"),
        Ok(before) => format!("{sign}{}.{}", &digits[..before], &digits[before..]),
        // So small that it is none, or some zeros behind the point.
        Err(_) if before < -30 => "0".to_string(),
        Err(_) => format!(
            "{sign}0.{}{digits}",
            "0".repeat(before.unsigned_abs() as usize)
        ),
    })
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
    let is_meant = |name: &&String| folded(module::written(name)) == meant;
    let mut cases = names.iter().filter(is_meant);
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

    /// TIME-40: a number is the same point of the wall clock with a power of ten and without one.
    #[test]
    fn a_number_is_the_same_point_however_it_is_written() {
        let point = |number: &str| {
            let number = without_a_power(number);
            number.and_then(|number| civil::moment_of_a_number(&number))
        };
        for n in [
            0_i64,
            1,
            -1,
            1_797_965_241_250_000,
            -86_400_000_001,
            4_000_000,
        ] {
            // So many millionths of a second.
            let (sign, of) = (if n < 0 { "-" } else { "" }, n.unsigned_abs());
            let plain = format!("{sign}{}.{:06}", of / 1_000_000, of % 1_000_000);
            assert!(point(&plain).is_some());
            for form in [
                format!("{n}e-6"),
                format!("{n}.0E-0006"),
                format!("{n}000e-9"),
                format!("{sign}0.{of:020}e14"),
                format!("{sign}0.000{of:020}e+17"),
            ] {
                assert_eq!(point(&form), point(&plain), "{form}");
            }
        }
        assert_eq!(point("1e-99999999999999999999"), point("0"));
        assert_eq!(point("0e99999999999999999999"), point("0"));
        for far in ["1e40", "-1e40", "1e99999999999999999999"] {
            assert_eq!(point(far), None, "{far}");
        }
    }

    /// FILE-45: whoever reads why a file does not fit finds in it what stands there.
    #[test]
    fn a_fault_names_what_stands_there() {
        let text = |of: &str| of.to_string();
        let parts = [
            (What::Cell(text("blau")), "blau"),
            (What::Text(text("rot")), "rot"),
            (What::Number(text("1.50")), "1.50"),
            (What::Truth(true), "true"),
            (What::Truth(false), "false"),
            (What::Null, "null"),
            (What::List(Vec::new()), "list"),
            (What::Object(Vec::new()), "object"),
            (What::LongRow(17), "17"),
        ];
        let mut before = Vec::new();
        for (what, word) in parts {
            let said = standing(&Part { what, line: 3 });
            assert!(said.contains(word), "{word}: {said}");
            assert!(!before.contains(&said), "{said}");
            before.push(said);
        }
    }
}
