//! Columns: the engine computes in columns (ADR-0053 sentence 5). A column holds one value for each
//! lane: the top level has one, and what computes for many places at once has a lane for each
//! (`compute/instances.rs`).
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

use std::ops::Range;
use std::rc::Rc;

use crate::kernel::Slice;
use crate::{Texels, Value};

/// The values of a column, one for each lane, all of one type.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Data {
    Int(Vec<i32>),
    Float(Vec<f32>),
    Bool(Vec<bool>),
    String(Vec<String>),
    Keyword(Vec<String>),
    Function(Vec<Function>),
    Size(Vec<Extent>),
    Place(Vec<Place>),
    Raster(Vec<Raster>),
}

impl Data {
    /// How many lanes it has.
    pub(crate) fn len(&self) -> usize {
        match self {
            Data::Int(v) => v.len(),
            Data::Float(v) => v.len(),
            Data::Bool(v) => v.len(),
            Data::String(v) => v.len(),
            Data::Keyword(v) => v.len(),
            Data::Function(v) => v.len(),
            Data::Size(v) => v.len(),
            Data::Place(v) => v.len(),
            Data::Raster(v) => v.len(),
        }
    }

    /// Puts the values of more texels behind these.
    pub(crate) fn append(&mut self, more: Data) {
        match (self, more) {
            (Data::Int(texels), Data::Int(more)) => texels.extend(more),
            (Data::Float(texels), Data::Float(more)) => texels.extend(more),
            (Data::Bool(texels), Data::Bool(more)) => texels.extend(more),
            _ => unreachable!("the checker gives the texels of a raster one type"),
        }
    }
}

impl Data {
    /// The texels at these places of a raster.
    pub(crate) fn part(&self, texels: Range<usize>) -> Data {
        match self {
            Data::Int(of) => Data::Int(of[texels].to_vec()),
            Data::Float(of) => Data::Float(of[texels].to_vec()),
            Data::Bool(of) => Data::Bool(of[texels].to_vec()),
            _ => unreachable!("a texel is a number or a Bool"),
        }
    }

    /// The texels of a raster.
    pub(crate) fn slice(&self) -> Slice<'_> {
        match self {
            Data::Int(of) => Slice::Int(of),
            Data::Float(of) => Slice::Float(of),
            Data::Bool(of) => Slice::Bool(of),
            _ => unreachable!("a texel is a number or a Bool"),
        }
    }
}

/// A size: how many texels in each of its two or three directions (RASTER-04).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Extent {
    /// The sides, 0 where there is no third one.
    sides: [u32; 3],
}

impl Extent {
    /// A size of these two or three sides, each at least 1.
    pub(crate) fn of(sides: &[u32]) -> Extent {
        let mut all = [0; 3];
        all[..sides.len()].copy_from_slice(sides);
        Extent { sides: all }
    }

    pub(crate) fn sides(&self) -> &[u32] {
        let volume = self.sides[2] > 0;
        &self.sides[..if volume { 3 } else { 2 }]
    }

    /// How many texels a raster of this size has.
    pub(crate) fn texels(&self) -> u128 {
        self.sides().iter().map(|&side| u128::from(side)).product()
    }
}

/// The place `p` of a texel that the delegate of a `generate` gets (RASTER-09).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    /// The size of the raster.
    pub(crate) size: Extent,
    /// Which texel it is in each direction, counted from 0 (RASTER-10).
    pub(crate) texel: [u32; 3],
}

/// A raster (RASTER-01).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Raster {
    pub(crate) size: Extent,
    /// Its texels in the order of [`Value::Raster`].
    pub(crate) texels: Rc<Data>,
}

impl Raster {
    /// What stands in a lane that computes none.
    pub(crate) fn none() -> Raster {
        Raster {
            size: Extent::default(),
            texels: Rc::new(Data::Int(Vec::new())),
        }
    }
}

/// A function value (FN-05): its code, which is fixed by the text, and where it stands: there it
/// takes what it captures (FN-03) and reads its context (FN-04, FN-16).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Function {
    pub(crate) code: Code,
    /// The instance it stands in, and the lane there.
    pub(crate) instance: usize,
    pub(crate) lane: usize,
    /// The context of `(entered?)` there: the branch and the `every-when`, each with its
    /// instance.
    pub(crate) branch: Option<(usize, usize)>,
    pub(crate) reader: Option<(usize, usize)>,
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
            | Data::Function(_)
            | Data::Size(_)
            | Data::Place(_) => vec![true; active.len()],
            // Each texel was a value of a column of its own before.
            Data::Raster(_) => vec![true; active.len()],
        };
        Column {
            data,
            active,
            finite,
        }
    }

    /// A column with a lane for each entry of `lanes`: the value and the masks that this one has in
    /// the lane the entry names.
    pub(crate) fn over(&self, lanes: &[usize]) -> Column {
        fn pick<T: Clone>(values: &[T], lanes: &[usize]) -> Vec<T> {
            lanes.iter().map(|&lane| values[lane].clone()).collect()
        }
        let data = match &self.data {
            Data::Int(v) => Data::Int(pick(v, lanes)),
            Data::Float(v) => Data::Float(pick(v, lanes)),
            Data::Bool(v) => Data::Bool(pick(v, lanes)),
            Data::String(v) => Data::String(pick(v, lanes)),
            Data::Keyword(v) => Data::Keyword(pick(v, lanes)),
            Data::Function(v) => Data::Function(pick(v, lanes)),
            Data::Size(v) => Data::Size(pick(v, lanes)),
            Data::Place(v) => Data::Place(pick(v, lanes)),
            Data::Raster(v) => Data::Raster(pick(v, lanes)),
        };
        Column {
            data,
            active: pick(&self.active, lanes),
            finite: pick(&self.finite, lanes),
        }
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
            Data::Size(_) => of!(Size),
            Data::Place(_) => of!(Place),
            Data::Raster(_) => of!(Raster),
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
            Data::Size(v) => Value::Size(v[lane].sides().to_vec()),
            Data::Raster(v) => Value::Raster {
                size: v[lane].size.sides().to_vec(),
                texels: match &*v[lane].texels {
                    Data::Int(v) => Texels::Int(v.clone()),
                    Data::Float(v) => Texels::Float(v.clone()),
                    Data::Bool(v) => Texels::Bool(v.clone()),
                    _ => unreachable!("the checker gives a raster its texels"),
                },
            },
            Data::Place(_) => unreachable!("the checker lets no place out of its delegate"),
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
