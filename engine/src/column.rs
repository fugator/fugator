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

use crate::Value;
use crate::identity::Id;

/// The values of a column, one for each lane, all of one type.
#[derive(Clone, Debug, PartialEq)]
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
}

/// A function value (FN-05): its code, which is fixed by the text, and where it stands, where it
/// takes what it captures (FN-03) and reads its context (FN-04, FN-16).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Function {
    pub(crate) code: Code,
    /// The instance it stands in.
    pub(crate) instance: usize,
    /// The context of `(entered?)` there: the branch and the `every-when`, each with its
    /// instance.
    pub(crate) branch: Option<(usize, usize)>,
    pub(crate) reader: Option<(usize, usize)>,
    /// The innermost `every-when` in whose body it stands, for `tick-dt` (EVERY-07).
    pub(crate) slower: Option<(usize, usize)>,
}

/// The code of a function value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Code {
    /// The `fn` at this node.
    Fn(usize),
    /// The `defop` of this number, named as a value (FN-16).
    Defop(usize),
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
            | Data::Function(_) => vec![true; active.len()],
        };
        Column {
            data,
            active,
            finite,
        }
    }

    /// One value in each of these lanes.
    pub(crate) fn of(value: &Value, active: &[bool]) -> Column {
        let lanes = active.len();
        let data = match value {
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
        };
        Column::new(data, active.to_vec())
    }

    /// In each lane the value of `a` where the condition holds there and else that of `b`, in the
    /// lanes of `active`. A branch that no lane takes is not computed and has no column.
    pub(crate) fn select(
        condition: &[bool],
        a: Option<&Column>,
        b: Option<&Column>,
        active: &[bool],
    ) -> Column {
        fn pick<T: Clone>(condition: &[bool], a: Option<&[T]>, b: Option<&[T]>) -> Vec<T> {
            condition
                .iter()
                .enumerate()
                .map(|(lane, &c)| {
                    let (first, second) = if c { (a, b) } else { (b, a) };
                    // A lane whose branch is not computed does not compute; it takes a value
                    // of no meaning.
                    first.or(second).expect("a lane takes a branch")[lane].clone()
                })
                .collect()
        }
        macro_rules! of {
            ($variant:ident) => {
                Data::$variant(pick(
                    condition,
                    a.map(|c| match &c.data {
                        Data::$variant(v) => v.as_slice(),
                        _ => unreachable!("the checker gives both one type"),
                    }),
                    b.map(|c| match &c.data {
                        Data::$variant(v) => v.as_slice(),
                        _ => unreachable!("the checker gives both one type"),
                    }),
                ))
            };
        }
        let data = match &a.or(b).expect("a lane takes a branch").data {
            Data::Int(_) => of!(Int),
            Data::Float(_) => of!(Float),
            Data::Bool(_) => of!(Bool),
            Data::String(_) => of!(String),
            Data::Keyword(_) => of!(Keyword),
            Data::Function(_) => of!(Function),
            Data::Unit(_) => of!(Unit),
            Data::ShowTime(_) => of!(ShowTime),
            Data::Duration(_) => of!(Duration),
            Data::Id(_) => of!(Id),
            Data::Events(_) => of!(Events),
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
        match &self.data {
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
        }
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
        assert_eq!(cell.data, Data::Int(vec![1, 4]));
        assert_eq!(cell.active, [true, true]);
    }
}
