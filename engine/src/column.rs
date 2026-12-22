//! Columns: the engine computes in columns (ADR-0053 sentence 5). A column holds one value for each
//! instance; a program without `for-each` is a column of length 1. Which instances there are
//! comes with `for-each` (#322), so every column built today has one lane.
//!
//! Every column carries two masks. ADR-0053 leaves open which; this is the proposal, and the merge
//! of #305 decides it:
//!
//! - `active`: which lanes compute. An `if` (#307) and later a `for-each` (#322) turn lanes off, and
//!   a lane that does not compute keeps what it holds (IF-02, PREV-03). Today every lane is active.
//! - `finite`: which lanes hold a finite number (NUM-02). The engine stops at an active lane that
//!   does not, because no rule says what such a program gives (box `non-finite` of `20-expressions`).
//!
//! There is no mask `valid`: no value among these parts can be missing. A hole comes with the box
//! `holes` and would bring it.

use crate::Value;

/// The values of a column, one for each lane, all of one type.
#[derive(Clone, Debug)]
pub(crate) enum Data {
    Int(Vec<i32>),
    Float(Vec<f32>),
    Bool(Vec<bool>),
    String(Vec<String>),
    Keyword(Vec<String>),
}

/// A column with its masks.
#[derive(Clone, Debug)]
pub(crate) struct Column {
    pub(crate) data: Data,
    /// The lanes that compute. An operator leaves the others alone, so that what a branch does that
    /// does not run has no effect on the run (IF-02, which comes with #307). Without `if` and
    /// `for-each` every lane is active.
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
            _ => vec![true; active.len()],
        };
        Column {
            data,
            active,
            finite,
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
}
