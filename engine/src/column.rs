//! Columns: the engine computes in columns (ADR-0053 sentence 5). A column holds one value for each
//! instance; a program without `for-each` is a column of length 1. Which instances there are
//! comes with `for-each` (#322), so every column built today has one lane.
//!
//! Every column carries two masks. ADR-0053 leaves open which; this is the proposal, and the merge
//! of #305 decides it:
//!
//! - `active`: which lanes compute. An `if` and later a `for-each` (#322) turn lanes off, and a
//!   lane that does not compute keeps what its cells hold (IF-02, PREV-03). In the column of a
//!   cell, it is the lanes that hold a value.
//! - `finite`: which lanes hold a finite number (NUM-02). The engine stops at an active lane that
//!   does not, because no rule says what such a program gives (box `non-finite` of `20-expressions`).
//!
//! There is no mask `valid`: no value among these parts can be missing. A hole comes with the box
//! `holes` and would bring it.

use std::rc::Rc;

use crate::Value;
use crate::identity::Id;
use crate::scope::{Defined, Parts};

/// The values of a column, one for each lane, all of one type. What is made of others keeps each
/// of its parts as a column of its own (ADR-0053 sentence 5), so that an operator over a field runs
/// over values in a row.
#[derive(Clone, Debug)]
pub(crate) enum Data {
    Int(Vec<i32>),
    Float(Vec<f32>),
    Bool(Vec<bool>),
    String(Vec<String>),
    Keyword(Vec<String>),
    Function(Vec<Function>),
    /// The one value of the type `Unit` (EFFECT-03).
    Unit(Vec<()>),
    /// Points of show time, in its units (TIME-02).
    ShowTime(Vec<i128>),
    /// Spans of show time, in its units (TIME-02).
    Duration(Vec<i64>),
    Id(Vec<Id>),
    /// The events that a tick reads from a port, in their order (PORT-05).
    Events(Vec<Vec<Value>>),
    /// Values of a record.
    Record(Rc<Record>),
    /// Values of an enum.
    Case(Rc<Cases>),
}

/// The names that the values of a record or an enum are shown with: its own, and those of its
/// fields or its cases.
#[derive(Debug, PartialEq)]
pub(crate) struct Names {
    pub(crate) name: String,
    pub(crate) parts: Vec<String>,
}

/// The values of a record, for each field those of all lanes in a row.
#[derive(Debug)]
pub(crate) struct Record {
    names: Rc<Names>,
    fields: Vec<Data>,
    size: usize,
}

/// The values of an enum: for each lane the number of its case, and for each case that a lane has,
/// by its number, its payload, for each part the values of all lanes in a row. A lane of another
/// case has a value of no meaning there.
#[derive(Debug)]
pub(crate) struct Cases {
    names: Rc<Names>,
    case: Vec<usize>,
    payloads: Vec<(usize, Vec<Data>)>,
    size: usize,
}

impl Cases {
    fn payload(&self, case: usize) -> Option<&Vec<Data>> {
        let mut payloads = self.payloads.iter();
        payloads
            .find(|(number, _)| *number == case)
            .map(|(_, payload)| payload)
    }
}

impl Data {
    /// One value in each of so many lanes. The walk is as deep as types lie in one another.
    fn of(value: &Value, lanes: usize, types: &[Defined]) -> Data {
        match value {
            Value::Int(x) => Data::Int(vec![*x; lanes]),
            Value::Float(x) => Data::Float(vec![*x; lanes]),
            Value::Bool(x) => Data::Bool(vec![*x; lanes]),
            Value::String(x) => Data::String(vec![x.clone(); lanes]),
            Value::Keyword(x) => Data::Keyword(vec![x.clone(); lanes]),
            Value::Unit => Data::Unit(vec![(); lanes]),
            Value::ShowTime(x) => Data::ShowTime(vec![*x; lanes]),
            Value::Duration(x) => Data::Duration(vec![*x; lanes]),
            Value::Id(x) => Data::Id(vec![x.clone(); lanes]),
            Value::Events(x) => Data::Events(vec![x.clone(); lanes]),
            Value::Record { name, fields } => {
                let records = types
                    .iter()
                    .filter(|of| matches!(of.parts, Parts::Record(_)));
                let names = records.map(|of| &of.names).find(|of| of.name == *name);
                let fields = fields.iter().map(|(_, of)| Data::of(of, lanes, types));
                Data::record(names.expect("the program defines it"), fields.collect())
            }
            Value::Case { name, payload } => {
                let mut enums = types.iter().filter(|of| matches!(of.parts, Parts::Enum(_)));
                let case = enums.find_map(|of| {
                    let case = of.names.parts.iter().position(|part| part == name)?;
                    Some((&of.names, case))
                });
                let (names, case) = case.expect("the program defines it");
                let payload = payload.iter().map(|of| Data::of(of, lanes, types));
                Data::case(names, case, payload.collect(), lanes)
            }
        }
    }

    /// Whether these are values of the record or the enum with these names.
    pub(crate) fn is_of(&self, names: &Rc<Names>) -> bool {
        match self {
            Data::Record(of) => Rc::ptr_eq(&of.names, names),
            Data::Case(of) => Rc::ptr_eq(&of.names, names),
            _ => false,
        }
    }

    /// The values of a record, whose fields have these values.
    pub(crate) fn record(names: &Rc<Names>, fields: Vec<Data>) -> Data {
        Data::Record(Rc::new(Record {
            names: names.clone(),
            size: size(&fields),
            fields,
        }))
    }

    /// The values of an enum, in every lane this case with these values as its payload.
    pub(crate) fn case(names: &Rc<Names>, case: usize, payload: Vec<Data>, lanes: usize) -> Data {
        Data::of_cases(names, vec![case; lanes], vec![(case, payload)])
    }

    fn of_cases(names: &Rc<Names>, case: Vec<usize>, payloads: Vec<(usize, Vec<Data>)>) -> Data {
        Data::Case(Rc::new(Cases {
            names: names.clone(),
            size: payloads.iter().fold(1, |all, (_, payload)| {
                usize::saturating_add(all, size(payload))
            }),
            case,
            payloads,
        }))
    }

    /// Of how many rows of plain values it is made. What two values share counts for each, as a
    /// walk over them meets it twice.
    pub(crate) fn size(&self) -> usize {
        match self {
            Data::Record(of) => of.size,
            Data::Case(of) => of.size,
            _ => 1,
        }
    }

    /// The values of the field of this name (REC-04).
    pub(crate) fn field(&self, name: &str) -> &Data {
        let Data::Record(of) = self else {
            unreachable!("the checker finds fields only in records")
        };
        let number = of.names.parts.iter().position(|part| part == name);
        &of.fields[number.expect("the checker passes only fields of the record")]
    }

    /// The number of the case in each lane, where these are the values of an enum.
    pub(crate) fn cases(&self) -> Option<&[usize]> {
        match self {
            Data::Case(of) => Some(&of.case),
            _ => None,
        }
    }

    /// The number of the case in each lane, and the parts of the payload of this case; nothing
    /// where no lane has the case.
    pub(crate) fn payload(&self, case: usize) -> (&[usize], &[Data]) {
        let Data::Case(of) = self else {
            unreachable!("the checker finds cases only in enums")
        };
        (&of.case, of.payload(case).map_or(&[], Vec::as_slice))
    }

    /// Of how many parts it is made itself: a record of its fields, a case of its payload.
    pub(crate) fn parts(&self) -> usize {
        match self {
            Data::Record(of) => of.fields.len(),
            Data::Case(of) => of.payloads.iter().map(|(_, payload)| payload.len()).sum(),
            _ => 0,
        }
    }

    /// The record with other values in these fields (REC-09).
    pub(crate) fn with<'n>(&self, new: impl IntoIterator<Item = (&'n str, Data)>) -> Data {
        let Data::Record(of) = self else {
            unreachable!("the checker lets with change only records")
        };
        let mut fields = of.fields.clone();
        for (name, data) in new {
            let number = of.names.parts.iter().position(|part| part == name);
            fields[number.expect("the checker passes only fields of the record")] = data;
        }
        Data::record(&of.names, fields)
    }

    /// In each lane whether the two values are equal: numbers, `Bool`, `String` and `Keyword` by
    /// themselves, two values of an enum in one case with equal payloads (IFACE-01), two of a record
    /// field by field (IFACE-14). The walk is as deep as types lie in one another. Every kind of
    /// value has a line here, so that the compiler asks for a new one.
    pub(crate) fn equal(&self, other: &Data, lanes: usize) -> Vec<bool> {
        fn each<T: PartialEq>(a: &[T], b: &[T]) -> Vec<bool> {
            a.iter().zip(b).map(|(a, b)| a == b).collect()
        }
        fn all(lanes: usize, a: &[Data], b: &[Data]) -> Vec<bool> {
            let mut equal = vec![true; lanes];
            for (a, b) in a.iter().zip(b) {
                for (all, one) in equal.iter_mut().zip(a.equal(b, lanes)) {
                    *all &= one;
                }
            }
            equal
        }
        match (self, other) {
            (Data::Int(a), Data::Int(b)) => each(a, b),
            // NUM-17: equal by IEEE 754.
            (Data::Float(a), Data::Float(b)) => each(a, b),
            (Data::Bool(a), Data::Bool(b)) => each(a, b),
            (Data::String(a), Data::String(b)) | (Data::Keyword(a), Data::Keyword(b)) => each(a, b),
            // ID-03.
            (Data::Id(a), Data::Id(b)) => each(a, b),
            // TIME-04.
            (Data::ShowTime(a), Data::ShowTime(b)) => each(a, b),
            (Data::Duration(a), Data::Duration(b)) => each(a, b),
            // IFACE-14.
            (Data::Record(a), Data::Record(b)) => all(lanes, &a.fields, &b.fields),
            (Data::Case(a), Data::Case(b)) => {
                let mut equal = each(&a.case, &b.case);
                for (case, x) in &a.payloads {
                    let Some(y) = b.payload(*case) else {
                        continue;
                    };
                    for (lane, same) in all(lanes, x, y).into_iter().enumerate() {
                        equal[lane] &= same || a.case[lane] != *case;
                    }
                }
                equal
            }
            (Data::Function(_) | Data::Unit(_) | Data::Events(_), _) => {
                unreachable!("the checker compares no functions (FN-27), Unit or events")
            }
            (
                Data::Int(_)
                | Data::Float(_)
                | Data::Bool(_)
                | Data::String(_)
                | Data::Keyword(_)
                | Data::ShowTime(_)
                | Data::Duration(_)
                | Data::Id(_)
                | Data::Record(_)
                | Data::Case(_),
                _,
            ) => unreachable!("the checker gives both sides one type"),
        }
    }

    /// In each lane the value of `a` where the condition holds there and else that of `b`. A lane
    /// takes the other one where its own is missing: it does not compute, and its value has no
    /// meaning. Where all lanes take one of the two, the parts of a value stay the shared ones they
    /// are.
    fn select(condition: &[bool], a: &Data, b: &Data) -> Data {
        fn pick<T: Clone>(condition: &[bool], a: &[T], b: &[T]) -> Vec<T> {
            let lanes = condition.iter().zip(a.iter().zip(b));
            lanes
                .map(|(&c, (a, b))| if c { a } else { b }.clone())
                .collect()
        }
        fn each(condition: &[bool], a: &[Data], b: &[Data]) -> Vec<Data> {
            let parts = a.iter().zip(b);
            parts.map(|(a, b)| Data::select(condition, a, b)).collect()
        }
        if !condition.contains(&false) {
            return a.clone();
        }
        if !condition.contains(&true) {
            return b.clone();
        }
        match (a, b) {
            (Data::Int(a), Data::Int(b)) => Data::Int(pick(condition, a, b)),
            (Data::Float(a), Data::Float(b)) => Data::Float(pick(condition, a, b)),
            (Data::Bool(a), Data::Bool(b)) => Data::Bool(pick(condition, a, b)),
            (Data::String(a), Data::String(b)) => Data::String(pick(condition, a, b)),
            (Data::Keyword(a), Data::Keyword(b)) => Data::Keyword(pick(condition, a, b)),
            (Data::Function(a), Data::Function(b)) => Data::Function(pick(condition, a, b)),
            (Data::Unit(a), Data::Unit(_)) => Data::Unit(a.clone()),
            (Data::ShowTime(a), Data::ShowTime(b)) => Data::ShowTime(pick(condition, a, b)),
            (Data::Duration(a), Data::Duration(b)) => Data::Duration(pick(condition, a, b)),
            (Data::Id(a), Data::Id(b)) => Data::Id(pick(condition, a, b)),
            (Data::Events(a), Data::Events(b)) => Data::Events(pick(condition, a, b)),
            (Data::Record(a), Data::Record(b)) => {
                Data::record(&a.names, each(condition, &a.fields, &b.fields))
            }
            (Data::Case(a), Data::Case(b)) => {
                let case = pick(condition, &a.case, &b.case);
                let mut numbers = case.clone();
                numbers.sort_unstable();
                numbers.dedup();
                let payloads = numbers.into_iter().map(|number| {
                    let payload = match (a.payload(number), b.payload(number)) {
                        (Some(a), Some(b)) => each(condition, a, b),
                        (one, other) => one.or(other).expect("a lane has the case").clone(),
                    };
                    (number, payload)
                });
                let payloads = payloads.collect();
                Data::of_cases(&a.names, case, payloads)
            }
            _ => unreachable!("the checker gives both one type"),
        }
    }

    /// The value in one lane.
    fn value(&self, lane: usize) -> Value {
        let each = |parts: &[Data]| parts.iter().map(|part| part.value(lane)).collect();
        match self {
            Data::Int(v) => Value::Int(v[lane]),
            Data::Float(v) => Value::Float(v[lane]),
            Data::Bool(v) => Value::Bool(v[lane]),
            Data::String(v) => Value::String(v[lane].clone()),
            Data::Keyword(v) => Value::Keyword(v[lane].clone()),
            Data::Unit(_) => Value::Unit,
            Data::ShowTime(v) => Value::ShowTime(v[lane]),
            Data::Duration(v) => Value::Duration(v[lane]),
            Data::Id(v) => Value::Id(v[lane].clone()),
            Data::Events(v) => Value::Events(v[lane].clone()),
            Data::Function(_) => unreachable!("the checker lets no function be a value of main"),
            Data::Record(of) => {
                let values: Vec<Value> = each(&of.fields);
                Value::Record {
                    name: of.names.name.clone(),
                    fields: of.names.parts.iter().cloned().zip(values).collect(),
                }
            }
            Data::Case(of) => {
                let case = of.case[lane];
                Value::Case {
                    name: of.names.parts[case].clone(),
                    payload: each(of.payload(case).expect("a lane has the case")),
                }
            }
        }
    }
}

/// Of how many rows of plain values these are made.
fn size(parts: &[Data]) -> usize {
    parts
        .iter()
        .fold(1, |all, part| usize::saturating_add(all, part.size()))
}

/// A function value (FN-05): the `fn` or the bare name it comes from, and where that stands, where
/// it takes what it captures (FN-03) and reads its context (FN-04, FN-16).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Function {
    /// The `fn`, or the name of a `defop` or a method as a value (FN-16).
    pub(crate) node: usize,
    /// The instance it stands in.
    pub(crate) instance: usize,
    /// The context of `(entered?)` there: the branch and the `every-when`, each with its
    /// instance.
    pub(crate) branch: Option<(usize, usize)>,
    pub(crate) reader: Option<(usize, usize)>,
    /// The innermost `every-when` in whose body it stands, for `tick-dt` (EVERY-07).
    pub(crate) slower: Option<(usize, usize)>,
}

/// A column with its masks.
#[derive(Clone, Debug)]
pub(crate) struct Column {
    pub(crate) data: Data,
    /// The lanes that compute. An operator leaves the others alone, so that what a branch does that
    /// does not run has no effect on the run (IF-02).
    pub(crate) active: Vec<bool>,
    /// The lanes whose value is finite. Only a `Float` can lack it (NUM-02); the engine stops at an
    /// active lane without it, since no rule says what a program with infinity or NaN gives (box
    /// `non-finite` of `20-expressions`).
    pub(crate) finite: Vec<bool>,
}

impl Column {
    /// A column over these lanes.
    pub(crate) fn new(data: Data, active: Vec<bool>) -> Column {
        let finite = match &data {
            Data::Float(values) => values.iter().map(|x| x.is_finite()).collect(),
            Data::Int(_)
            | Data::Bool(_)
            | Data::String(_)
            | Data::Keyword(_)
            | Data::Unit(_)
            | Data::ShowTime(_)
            | Data::Duration(_)
            | Data::Id(_)
            | Data::Events(_)
            | Data::Function(_)
            | Data::Record(_)
            | Data::Case(_) => vec![true; active.len()],
        };
        Column {
            data,
            active,
            finite,
        }
    }

    /// One value in each of these lanes, where these are the types that the program defines.
    pub(crate) fn of(value: &Value, active: &[bool], types: &[Defined]) -> Column {
        Column::new(Data::of(value, active.len(), types), active.to_vec())
    }

    /// In each lane the value of `a` where the condition holds there and else that of `b`, in the
    /// lanes of `active`. A branch that no lane takes is not computed and has no column.
    pub(crate) fn select(
        condition: &[bool],
        a: Option<&Column>,
        b: Option<&Column>,
        active: &[bool],
    ) -> Column {
        let data = match (a, b) {
            (Some(a), Some(b)) => Data::select(condition, &a.data, &b.data),
            // A lane whose branch is not computed does not compute; it takes a value of no
            // meaning.
            (one, other) => one.or(other).expect("a lane takes a branch").data.clone(),
        };
        Column::new(data, active.to_vec())
    }

    /// Takes over the lanes of `new` that compute; the others keep what they hold (PREV-03).
    pub(crate) fn keep(cell: &mut Option<Column>, new: Column) {
        match cell {
            None => *cell = Some(new),
            Some(old) => {
                let active: Vec<bool> = old
                    .active
                    .iter()
                    .zip(&new.active)
                    .map(|(&a, &b)| a || b)
                    .collect();
                *cell = Some(Column::select(&new.active, Some(&new), Some(old), &active));
            }
        }
    }

    /// Whether every lane that computes holds a finite value.
    pub(crate) fn is_finite(&self) -> bool {
        self.active
            .iter()
            .zip(&self.finite)
            .all(|(&active, &finite)| finite || !active)
    }

    /// The value in one lane.
    pub(crate) fn value(&self, lane: usize) -> Value {
        self.data.value(lane)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR-0053 sentence 5: a column has its masks over its lanes; NUM-02: only a `Float` can be
    /// beyond the finite numbers, and a lane that does not compute does not count.
    #[test]
    fn a_column_has_a_mask_for_each_lane() {
        let column = Column::new(Data::Float(vec![1.0, f32::INFINITY]), vec![true, false]);
        assert_eq!((column.active.len(), column.finite.len()), (2, 2));
        assert!(column.is_finite());
        let column = Column::new(Data::Float(vec![f32::NAN]), vec![true]);
        assert!(!column.is_finite());
        let column = Column::new(Data::Int(vec![i32::MIN]), vec![true]);
        assert!(column.is_finite());
    }

    /// PREV-03: a cell keeps what it holds in a lane that does not compute, and takes over the
    /// others.
    #[test]
    fn a_cell_keeps_the_lanes_that_do_not_compute() {
        let mut cell = None;
        Column::keep(
            &mut cell,
            Column::new(Data::Int(vec![1, 2]), vec![true, false]),
        );
        Column::keep(
            &mut cell,
            Column::new(Data::Int(vec![3, 4]), vec![false, true]),
        );
        let cell = cell.expect("it holds");
        assert!(matches!(cell.data, Data::Int(held) if held == [1, 4]));
        assert_eq!(cell.active, [true, true]);
    }
}
