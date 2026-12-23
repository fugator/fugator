//! Columns: the engine computes in columns (ADR-0053 sentence 5). A column holds one value for each
//! lane: the top level has one, and what computes for many places at once has a lane for each
//! (`compute/instances.rs`).
//!
//! Every column carries two masks. ADR-0053 leaves open which; this is the proposal, and the merge
//! of #305 decides it:
//!
//! - `active`: which lanes compute. An `if` and a `for-each` turn lanes off, and a lane that does
//!   not compute keeps what its cells hold (IF-02, PREV-03). In the column of a cell, it is the
//!   lanes that hold a value.
//! - `finite`: which lanes hold a finite number (NUM-02). The engine stops at an active lane that
//!   does not, because no rule says what such a program gives (box `non-finite` of `20-expressions`).
//!
//! There is no mask `valid`: no value among these parts can be missing. A hole comes with the box
//! `holes` and would bring it.

use std::collections::HashMap;
use std::rc::Rc;

use crate::Value;

/// The values of a column, one for each lane, all of one type.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Data {
    Int(Vec<i32>),
    Float(Vec<f32>),
    Bool(Vec<bool>),
    /// Lanes share a text and do not each hold a copy.
    String(Vec<Rc<str>>),
    Keyword(Vec<Rc<str>>),
    Function(Vec<Function>),
    List(Lists),
    Pool(Pools),
}

/// The lists of a column (COLL-05): the elements of all of them in one, and for each lane where its
/// own begin there and how many they are. Several columns can share the elements.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Lists {
    pub(crate) spans: Vec<(usize, usize)>,
    /// Where there is no element, its kind of data says nothing.
    pub(crate) of: Rc<Data>,
}

/// The pools of a column (COLL-14): what is in their places, and for each lane where its own places
/// begin in `places` and how many they are.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pools {
    /// The values of the filled places, in the order of the places.
    pub(crate) values: Lists,
    pub(crate) spans: Vec<(usize, usize)>,
    pub(crate) places: Rc<Vec<Place>>,
    /// Whether a new value replaces the oldest where the pool is full (COLL-26).
    pub(crate) rings: Vec<bool>,
}

/// A place of a pool.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Place {
    pub(crate) filled: bool,
    /// How often it was filled: its generation (COLL-24).
    pub(crate) generation: u32,
    /// When it was filled last, among the places of its pool (COLL-26).
    pub(crate) since: u64,
}

impl Pools {
    /// The places of the pool in one lane.
    pub(crate) fn places(&self, lane: usize) -> &[Place] {
        let (begin, length) = self.spans[lane];
        &self.places[begin..begin + length]
    }

    /// Some lanes of some pools, one after the other.
    fn joined(pieces: &[(&Pools, usize, usize)]) -> Pools {
        let lanes = pieces.iter().flat_map(|&(pools, begin, length)| {
            let spans = pools.spans[begin..begin + length].iter();
            spans.map(|&span| (&pools.places, span))
        });
        let (spans, rows) = laid_out(lanes, Vec::len);
        let places = match rows[..] {
            [(places, _)] => Rc::clone(places),
            _ => {
                let parts = rows
                    .iter()
                    .map(|&(places, (begin, length))| &places[begin..begin + length]);
                Rc::new(parts.flatten().copied().collect())
            }
        };
        let rings = pieces
            .iter()
            .map(|&(pools, begin, length)| &pools.rings[begin..begin + length]);
        let values = pieces
            .iter()
            .map(|&(pools, begin, length)| (&pools.values, begin, length));
        Pools {
            values: Lists::joined(&values.collect::<Vec<_>>()),
            spans,
            places,
            rings: rings.flatten().copied().collect(),
        }
    }

    /// The number of each filled place of the pool in one lane.
    pub(crate) fn filled(&self, lane: usize) -> impl Iterator<Item = usize> {
        let places = self.places(lane).iter().enumerate();
        places.filter(|(_, place)| place.filled).map(|(k, _)| k)
    }
}

/// Some values in a row of some data: where they begin, and how many they are.
pub(crate) type Piece<'d> = (&'d Data, usize, usize);

impl Lists {
    /// Lists of these lengths, whose elements lie one after the other in `of`.
    pub(crate) fn of_lengths(lengths: impl IntoIterator<Item = usize>, of: Data) -> Lists {
        Lists {
            spans: one_after_the_other(lengths),
            of: Rc::new(of),
        }
    }

    /// The lists in the lanes these entries name, one after the other.
    fn pick(&self, lanes: &[usize]) -> Lists {
        Lists {
            spans: lanes.iter().map(|&lane| self.spans[lane]).collect(),
            of: Rc::clone(&self.of),
        }
    }

    /// Some lanes of some lists, one after the other.
    fn joined(pieces: &[(&Lists, usize, usize)]) -> Lists {
        let lanes = pieces.iter().flat_map(|&(lists, begin, length)| {
            let spans = lists.spans[begin..begin + length].iter();
            spans.map(|&span| (&lists.of, span))
        });
        let (spans, rows) = laid_out(lanes, Data::len);
        let of = match rows[..] {
            [(of, _)] => Rc::clone(of),
            _ => {
                let pieces: Vec<Piece<'_>> = rows
                    .iter()
                    .map(|&(of, (begin, length))| (&**of, begin, length))
                    .collect();
                Rc::new(Data::joined(&pieces))
            }
        };
        Lists { spans, of }
    }

    /// The elements of the list in one lane.
    pub(crate) fn piece(&self, lane: usize) -> Piece<'_> {
        let (begin, length) = self.spans[lane];
        (&self.of, begin, length)
    }

    /// How many elements the list in this lane has.
    pub(crate) fn length(&self, lane: usize) -> usize {
        self.spans[lane].1
    }
}

/// A part of a row: where it begins, and how many entries it has.
type Span = (usize, usize);

/// Parts of these lengths, which lie one after the other.
pub(crate) fn one_after_the_other(lengths: impl IntoIterator<Item = usize>) -> Vec<Span> {
    let mut begin = 0;
    let span = |length| {
        let span = (begin, length);
        begin += length;
        span
    };
    lengths.into_iter().map(span).collect()
}

/// Lays the rows in which these lanes lie one after the other: where each lane lies then, and the
/// parts of the rows to put there. Rows are copied whole, each once, where that is less than a copy
/// for each lane; a single one needs no copy.
fn laid_out<'r, T>(
    lanes: impl Iterator<Item = (&'r Rc<T>, Span)> + Clone,
    length: impl Fn(&T) -> usize,
) -> (Vec<Span>, Vec<(&'r Rc<T>, Span)>) {
    // Where each row begins once they lie one after the other.
    let mut begins: HashMap<*const T, usize> = HashMap::new();
    let (mut rows, mut whole) = (Vec::new(), 0usize);
    for (row, _) in lanes.clone() {
        begins.entry(Rc::as_ptr(row)).or_insert_with(|| {
            let begin = whole;
            rows.push((row, (0, length(row))));
            whole += length(row);
            begin
        });
    }
    let needed = lanes
        .clone()
        .fold(0, |all: usize, (_, (_, length))| all.saturating_add(length));
    if rows.len() == 1 || whole <= needed {
        let there = lanes.map(|(row, (begin, length))| (begins[&Rc::as_ptr(row)] + begin, length));
        return (there.collect(), rows);
    }
    let lengths = lanes.clone().map(|(_, (_, length))| length);
    (one_after_the_other(lengths), lanes.collect())
}

impl Data {
    /// How many lanes it has.
    fn len(&self) -> usize {
        match self {
            Data::Int(v) => v.len(),
            Data::Float(v) => v.len(),
            Data::Bool(v) => v.len(),
            Data::String(v) => v.len(),
            Data::Keyword(v) => v.len(),
            Data::Function(v) => v.len(),
            Data::List(v) => v.spans.len(),
            Data::Pool(v) => v.spans.len(),
        }
    }

    /// How many entries the rows have in which the elements of its collections and the places of
    /// its pools lie: all of them, or those of the rows that nothing else holds.
    pub(crate) fn entries(&self, all: bool) -> usize {
        let of = |lists: &Lists| match all || Rc::strong_count(&lists.of) == 1 {
            true => lists.of.len() + lists.of.entries(all),
            false => 0,
        };
        match self {
            Data::List(v) => of(v),
            Data::Pool(v) => {
                let places = match all || Rc::strong_count(&v.places) == 1 {
                    true => v.places.len(),
                    false => 0,
                };
                of(&v.values) + places
            }
            _ => 0,
        }
    }

    /// The lanes these entries name, one after the other.
    pub(crate) fn pick(&self, lanes: &[usize]) -> Data {
        fn pick<T: Clone>(values: &[T], lanes: &[usize]) -> Vec<T> {
            lanes.iter().map(|&lane| values[lane].clone()).collect()
        }
        match self {
            Data::Int(v) => Data::Int(pick(v, lanes)),
            Data::Float(v) => Data::Float(pick(v, lanes)),
            Data::Bool(v) => Data::Bool(pick(v, lanes)),
            Data::String(v) => Data::String(pick(v, lanes)),
            Data::Keyword(v) => Data::Keyword(pick(v, lanes)),
            Data::Function(v) => Data::Function(pick(v, lanes)),
            Data::List(v) => Data::List(v.pick(lanes)),
            Data::Pool(v) => Data::Pool(Pools {
                values: v.values.pick(lanes),
                spans: pick(&v.spans, lanes),
                places: Rc::clone(&v.places),
                rings: pick(&v.rings, lanes),
            }),
        }
    }

    /// So many lanes, the new ones with a value of no meaning.
    fn grow(&mut self, lanes: usize) {
        fn grow<T: Clone>(values: &mut Vec<T>, lanes: usize) {
            if let Some(first) = values.first().cloned() {
                values.resize(lanes, first);
            }
        }
        match self {
            Data::Int(v) => grow(v, lanes),
            Data::Float(v) => grow(v, lanes),
            Data::Bool(v) => grow(v, lanes),
            Data::String(v) => grow(v, lanes),
            Data::Keyword(v) => grow(v, lanes),
            Data::Function(v) => grow(v, lanes),
            Data::List(v) => grow(&mut v.spans, lanes),
            Data::Pool(v) => {
                grow(&mut v.values.spans, lanes);
                grow(&mut v.spans, lanes);
                grow(&mut v.rings, lanes);
            }
        }
    }

    /// These pieces one after the other, all of one type where they have values. A list in a list
    /// is another level, of which the checker allows few (`LARGE_TYPES`).
    pub(crate) fn joined(pieces: &[Piece<'_>]) -> Data {
        let mut whole = pieces.iter().filter(|&&(_, _, length)| length > 0);
        macro_rules! of {
            ($variant:ident) => {{
                let mut all = Vec::new();
                for &(data, begin, length) in pieces.iter().filter(|&&(_, _, n)| n > 0) {
                    let Data::$variant(values) = data else {
                        unreachable!("the checker gives the elements one type")
                    };
                    all.extend_from_slice(&values[begin..begin + length]);
                }
                Data::$variant(all)
            }};
        }
        match whole.next().map(|&(data, _, _)| data) {
            None => Data::Int(Vec::new()),
            Some(Data::Int(_)) => of!(Int),
            Some(Data::Float(_)) => of!(Float),
            Some(Data::Bool(_)) => of!(Bool),
            Some(Data::String(_)) => of!(String),
            Some(Data::Keyword(_)) => of!(Keyword),
            Some(Data::Function(_)) => of!(Function),
            Some(Data::List(_)) => {
                let mut lists = Vec::new();
                for &(data, begin, length) in pieces.iter().filter(|&&(_, _, n)| n > 0) {
                    let Data::List(of) = data else {
                        unreachable!("the checker gives the elements one type")
                    };
                    lists.push((of, begin, length));
                }
                Data::List(Lists::joined(&lists))
            }
            Some(Data::Pool(_)) => {
                let mut pools = Vec::new();
                for &(data, begin, length) in pieces.iter().filter(|&&(_, _, n)| n > 0) {
                    let Data::Pool(of) = data else {
                        unreachable!("the checker gives the elements one type")
                    };
                    pools.push((of, begin, length));
                }
                Data::Pool(Pools::joined(&pools))
            }
        }
    }

    /// How many bytes the texts in its lanes have together.
    pub(crate) fn text(&self) -> usize {
        match self {
            Data::String(v) | Data::Keyword(v) => v.iter().map(|text| text.len()).sum(),
            _ => 0,
        }
    }

    /// For each lane how much its value is once it is written out: itself, the bytes of a text, and
    /// what lies in it, however many share that.
    fn sizes(&self) -> Vec<usize> {
        // For each entry of a row how much lies before it, and at the end how much is in all.
        let before = |of: &Data| -> Vec<usize> {
            let mut all = 0usize;
            let mut before = vec![0];
            before.extend(of.sizes().into_iter().map(|size| {
                all = all.saturating_add(size);
                all
            }));
            before
        };
        match self {
            Data::String(v) | Data::Keyword(v) => v.iter().map(|text| 1 + text.len()).collect(),
            Data::List(v) => {
                let before = before(&v.of);
                let size = |&(begin, length): &Span| {
                    (before[begin + length] - before[begin]).saturating_add(1)
                };
                v.spans.iter().map(size).collect()
            }
            Data::Pool(v) => {
                let before = before(&v.values.of);
                let size = |(&(begin, length), &(_, places)): (&Span, &Span)| {
                    (before[begin + length] - before[begin]).saturating_add(1 + places)
                };
                v.values.spans.iter().zip(&v.spans).map(size).collect()
            }
            _ => vec![1; self.len()],
        }
    }

    /// The value in one lane.
    fn value(&self, lane: usize) -> Value {
        match self {
            Data::Int(v) => Value::Int(v[lane]),
            Data::Float(v) => Value::Float(v[lane]),
            Data::Bool(v) => Value::Bool(v[lane]),
            Data::String(v) => Value::String(v[lane].to_string()),
            Data::Keyword(v) => Value::Keyword(v[lane].to_string()),
            Data::Function(_) => unreachable!("the checker lets no function be a value of main"),
            Data::List(v) => {
                let (of, begin, length) = v.piece(lane);
                Value::List((begin..begin + length).map(|k| of.value(k)).collect())
            }
            Data::Pool(v) => {
                let (of, begin, _) = v.values.piece(lane);
                let mut values = begin..;
                let mut value = || values.next().map(|k| of.value(k));
                let places = v.places(lane).iter();
                Value::Pool(
                    places
                        .map(|p| if p.filled { value() } else { None })
                        .collect(),
                )
            }
        }
    }
}

/// A function value (FN-05): its code, which is fixed by the text, and where it stands: there it
/// takes what it captures (FN-03) and reads its context (FN-04, FN-16).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Function {
    pub(crate) origin: Origin,
    /// The lane it stands in, in its instance.
    pub(crate) lane: usize,
}

/// What two function values have in common that one instance can compute.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Origin {
    pub(crate) code: Code,
    /// The instance it stands in.
    pub(crate) instance: usize,
    /// The context of `(entered?)` there: the branch and the `every-when`, each with its
    /// instance.
    pub(crate) branch: Option<(usize, usize)>,
    pub(crate) reader: Option<(usize, usize)>,
}

/// The code of a function value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
            // What lies in it was finite where it was computed.
            | Data::List(_)
            | Data::Pool(_) => vec![true; active.len()],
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
        let mask = |mask: &[bool]| lanes.iter().map(|&lane| mask[lane]).collect();
        Column {
            data: self.data.pick(lanes),
            active: mask(&self.active),
            finite: mask(&self.finite),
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
            Data::List(_) | Data::Pool(_) => {
                let lanes = condition.iter().enumerate();
                let pieces: Vec<Piece<'_>> = lanes
                    .map(|(lane, &c)| {
                        let (first, second) = if c { (a, b) } else { (b, a) };
                        let of = first.or(second).expect("a lane takes a branch");
                        (&of.data, lane, 1)
                    })
                    .collect();
                Data::joined(&pieces)
            }
        };
        Column::new(data, active.to_vec())
    }

    /// So many lanes, of which the new ones do not compute.
    pub(crate) fn grow(&mut self, lanes: usize) {
        self.data.grow(lanes);
        self.active.resize(lanes, false);
        self.finite.resize(lanes, true);
    }

    /// Takes over the lanes of `new` that compute; the others keep what they hold (PREV-03).
    pub(crate) fn keep(cell: &mut Option<Column>, mut new: Column) {
        match cell {
            None => *cell = Some(new),
            Some(old) => {
                // What a `for-each` computes can get more lanes while a tick runs.
                let lanes = old.active.len().max(new.active.len());
                old.grow(lanes);
                new.grow(lanes);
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

    /// How much the value in one lane is once it is written out.
    pub(crate) fn size(&self, lane: usize) -> usize {
        self.data.sizes()[lane]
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
        assert_eq!(cell.data, Data::Int(vec![1, 4]));
        assert_eq!(cell.active, [true, true]);
    }

    /// ADR-0053 sentence 5: what many lanes share is copied once and not once for each lane, and
    /// what a few lanes take out of long rows is copied without the rest.
    #[test]
    fn shared_elements_are_copied_once() {
        let row = |of: std::ops::Range<i32>| Rc::new(Data::Int(of.collect()));
        let lists = |of: &Rc<Data>, spans: &[(usize, usize)]| Lists {
            spans: spans.to_vec(),
            of: Rc::clone(of),
        };
        let (a, b) = (row(0..100), row(100..200));
        let element = |of: &Lists, lane: usize, at: usize| match &*of.of {
            Data::Int(all) => all[of.spans[lane].0 + at],
            _ => unreachable!("numbers"),
        };
        let shared = lists(&a, &[(0, 100); 50]);
        let one = Lists::joined(&[(&shared, 0, 50), (&shared, 7, 9)]);
        assert!(Rc::ptr_eq(&one.of, &a));
        assert_eq!(one.spans.len(), 59);

        let other = lists(&b, &[(10, 90); 50]);
        let both = Lists::joined(&[(&shared, 0, 50), (&other, 0, 50)]);
        assert_eq!(both.of.len(), 200);
        assert_eq!((element(&both, 49, 3), element(&both, 50, 3)), (3, 113));

        let short = lists(&b, &[(10, 2)]);
        let few = Lists::joined(&[(&lists(&a, &[(5, 1)]), 0, 1), (&short, 0, 1)]);
        assert_eq!(few.of.len(), 3);
        assert_eq!((element(&few, 0, 0), element(&few, 1, 1)), (5, 111));
    }
}
