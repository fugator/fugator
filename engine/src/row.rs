//! The numbers and bits of a column, one after the other, in memory that a later column takes over.
//!
//! A program needs about as much memory in each tick as in the one before. The system takes back what a tick
//! gives away, and gives it again page by page, each of them cleared: for a long list that takes as long as
//! to compute what lies in it. So the memory of a long row stays here when the row goes, for the next one of
//! about this length. What no row takes for some ticks goes back.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};
use std::thread::LocalKey;

use Row::{Many, One};

/// From so many values on a row is long. The memory of a shorter one comes and goes quickly.
const LONG: usize = 1 << 10;

/// For so many ticks of `main` memory stays that no row takes.
const TICKS: u32 = 8;

/// Numbers or bits, one after the other. Most of a program computes one at a time, and that one needs no memory of its own.
#[derive(Debug)]
pub(crate) enum Row<T: InRows> {
    One(T),
    Many(Vec<T>),
}

/// What lies in rows.
pub(crate) trait InRows: Copy + Default + 'static {
    /// The memory of the rows of this thread that are gone.
    fn left() -> &'static LocalKey<RefCell<Left<Self>>>;
}

/// Memory that no row has: by the number of values it holds, each with the ticks for which it has been here,
/// the one that came last at the end.
pub(crate) type Left<T> = BTreeMap<usize, Vec<(Vec<T>, u32)>>;

macro_rules! lie_in_rows {
    ($($of:ty),*) => {$(
        impl InRows for $of {
            fn left() -> &'static LocalKey<RefCell<Left<$of>>> {
                thread_local!(static LEFT: RefCell<Left<$of>> = const { RefCell::new(Left::new()) });
                &LEFT
            }
        }
    )*};
}
lie_in_rows!(i32, f32, bool);

/// Memory for so many values, with those in it of the row that had it before.
fn memory<T: InRows>(many: usize) -> Vec<T> {
    match many {
        LONG.. => memory_of_a_long_row(many),
        _ => Vec::with_capacity(many),
    }
}

#[cold]
fn memory_of_a_long_row<T: InRows>(many: usize) -> Vec<T> {
    // While the thread ends, nothing is left.
    let left = T::left().try_with(|left| {
        let mut left = left.borrow_mut();
        // One that holds far more stays for a longer row.
        let of = left.range(many..=many + many / 4).next();
        let of = of.map(|(&many, _)| many);
        of.and_then(|of| take(&mut left, of))
    });
    let left = left.ok().flatten();
    left.unwrap_or_else(|| {
        // A list that grows by a few elements in each tick finds memory, too.
        let new = many + many / 16;
        make_room::<T>(new);
        Vec::with_capacity(new)
    })
}

/// Memory for exactly so many. Of several the one that came last is still close to the processor.
fn take<T>(left: &mut Left<T>, many: usize) -> Option<Vec<T>> {
    let of = left.get_mut(&many)?;
    let last = of.pop();
    if of.is_empty() {
        left.remove(&many);
    }
    last.map(|(memory, _)| memory)
}

/// The system gives memory for so many values, so as much of what is left goes back, first of the same kind of
/// number. In this way long rows, with what is left of them, hold no more than they once held together: each round of
/// a loop may make a list that is a little longer.
fn make_room<T: InRows>(many: usize) {
    let mut bytes = give_back::<T>(many * size_of::<T>());
    for give_back in [give_back::<i32>, give_back::<f32>, give_back::<bool>] {
        bytes = give_back(bytes);
    }
}

/// Gives back what is left of this kind until it is so many bytes: how many are missing.
fn give_back<T: InRows>(bytes: usize) -> usize {
    let many = bytes.div_ceil(size_of::<T>());
    let given = T::left().try_with(|left| {
        let mut left = left.borrow_mut();
        let mut room = 0;
        while room < many {
            // That of the last round is among those that are somewhat shorter.
            let shorter = left.range(..many).next_back();
            let Some((&of, _)) = shorter.or_else(|| left.range(many..).next()) else {
                break;
            };
            take(&mut left, of);
            room += of;
        }
        room * size_of::<T>()
    });
    bytes.saturating_sub(given.unwrap_or(0))
}

impl<T: InRows> Row<T> {
    /// So often this value.
    pub(crate) fn all(value: T, many: usize) -> Row<T> {
        match many {
            LONG.. => std::iter::repeat_n(value, many).collect(),
            1 => One(value),
            _ => Many(vec![value; many]),
        }
    }

    /// So many values, whichever they are, for one who puts another in the place of each. Where it takes no
    /// memory of a row, they are this one.
    pub(crate) fn any(value: T, many: usize) -> Row<T> {
        if many == 1 {
            return One(value);
        }
        let mut values = memory(many);
        values.resize(many, value);
        Many(values)
    }

    /// These parts, one after the other.
    pub(crate) fn joined(parts: &[&[T]]) -> Row<T> {
        let many = parts.iter().map(|part| part.len()).sum();
        if let (1, Some(one)) = (many, parts.iter().find_map(|part| part.first())) {
            return One(*one);
        }
        let mut memory = memory(many);
        memory.clear();
        for part in parts {
            memory.extend_from_slice(part);
        }
        Many(memory)
    }

    /// So many values, the new ones this one.
    pub(crate) fn resize(&mut self, many: usize, value: T) {
        match self {
            _ if many == 1 => *self = One(self.first().copied().unwrap_or(value)),
            Many(values) if many <= values.capacity() => values.resize(many, value),
            _ => {
                let mut memory = memory(many);
                memory.clear();
                memory.extend(self.iter().take(many));
                memory.resize(many, value);
                *self = Many(memory);
            }
        }
    }
}

/// A tick of `main` is over: memory that no row took for long goes back to the system.
pub(crate) fn a_tick_is_over() {
    fn of<T: InRows>() {
        T::left().with_borrow_mut(|left| {
            left.retain(|_, of| {
                for (_, ticks) in of.iter_mut() {
                    *ticks += 1;
                }
                of.retain(|&(_, ticks)| ticks <= TICKS);
                !of.is_empty()
            });
        });
    }
    of::<i32>();
    of::<f32>();
    of::<bool>();
}

impl<T: InRows> Drop for Row<T> {
    fn drop(&mut self) {
        if let Many(values) = self
            && values.capacity() >= LONG
        {
            leave(std::mem::take(values));
        }
    }
}

/// The memory of a long row stays. Most rows are short: what only a long one needs lies apart from their way.
#[cold]
fn leave<T: InRows>(memory: Vec<T>) {
    // While the thread ends, it goes back to the system.
    let _ = T::left().try_with(|left| {
        let mut left = left.borrow_mut();
        left.entry(memory.capacity()).or_default().push((memory, 0));
    });
}

impl<T: InRows> Default for Row<T> {
    fn default() -> Row<T> {
        Many(Vec::new())
    }
}

impl<T: InRows + PartialEq> PartialEq for Row<T> {
    fn eq(&self, other: &Row<T>) -> bool {
        self[..] == other[..]
    }
}

impl<T: InRows> Clone for Row<T> {
    fn clone(&self) -> Row<T> {
        Row::from(&self[..])
    }
}

impl<T: InRows> Deref for Row<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        match self {
            One(value) => std::slice::from_ref(value),
            Many(values) => values,
        }
    }
}

impl<T: InRows> DerefMut for Row<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        match self {
            One(value) => std::slice::from_mut(value),
            Many(values) => values,
        }
    }
}

impl<T: InRows> FromIterator<T> for Row<T> {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Row<T> {
        let mut values = values.into_iter();
        let (many, at_most) = values.size_hint();
        if at_most == Some(1) {
            return values.next().map_or_else(Row::default, One);
        }
        if many < LONG {
            // They can still be more than they say.
            return Row::from(values.collect::<Vec<T>>());
        }
        let mut memory = memory(many);
        let had = memory.capacity();
        memory.clear();
        memory.extend(values);
        match memory.capacity() == had {
            true => Many(memory),
            // They were more than they said.
            false => Row::from(memory),
        }
    }
}

/// The system gave this memory to no row, so there is less room for what is left.
#[cold]
fn comes_from_elsewhere<T: InRows>(values: &Vec<T>) {
    make_room::<T>(values.capacity());
}

impl<T: InRows> From<&[T]> for Row<T> {
    fn from(values: &[T]) -> Row<T> {
        if let [one] = values {
            return One(*one);
        }
        let mut memory = memory(values.len());
        memory.clear();
        memory.extend_from_slice(values);
        Many(memory)
    }
}

impl<T: InRows> From<Vec<T>> for Row<T> {
    fn from(values: Vec<T>) -> Row<T> {
        if let [one] = values[..] {
            return One(one);
        }
        if values.capacity() >= LONG {
            comes_from_elsewhere(&values);
        }
        Many(values)
    }
}

impl<T: InRows> From<Row<T>> for Vec<T> {
    fn from(mut row: Row<T>) -> Vec<T> {
        match &mut row {
            One(value) => vec![*value],
            Many(values) => std::mem::take(values),
        }
    }
}

impl<'a, T: InRows> IntoIterator for &'a Row<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> std::slice::Iter<'a, T> {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// For how many numbers there is memory in what is left, piece by piece.
    fn left() -> Vec<usize> {
        i32::left().with_borrow(|left| {
            let of = left.iter();
            of.flat_map(|(&many, of)| vec![many; of.len()]).collect()
        })
    }

    fn row(many: usize) -> Row<i32> {
        Row::from(vec![1; many])
    }

    fn capacity(of: &Row<i32>) -> usize {
        match of {
            One(_) => 0,
            Many(values) => values.capacity(),
        }
    }

    /// One, none and some give the same, whichever way they came.
    #[test]
    fn a_row_holds_what_it_was_made_of() {
        for many in [0, 1, 2, 5, LONG] {
            let values: Vec<i32> = (0..many as i32).map(|_| 7).collect();
            let mut grown = Row::all(7, 1);
            grown.resize(many, 7);
            let mut shrunk = Row::all(7, LONG + 1);
            shrunk.resize(many, 7);
            for row in [
                Row::from(values.clone()),
                Row::from(&values[..]),
                Row::all(7, many),
                Row::any(7, many),
                Row::joined(&[&values[..many / 2], &[], &values[many / 2..]]),
                values.iter().copied().collect(),
                values.iter().copied().filter(|&of| of == 7).collect(),
                grown,
                shrunk,
            ] {
                assert_eq!(row[..], values[..]);
                assert_eq!(row, row.clone());
                assert_eq!(Vec::from(row), values);
            }
        }
    }

    #[test]
    fn a_long_row_takes_the_memory_of_one_that_is_gone() {
        i32::left().take();
        let many = 3 * LONG;
        let numbers = |from: i32| (from..).take(many);
        let first: Row<i32> = numbers(0).collect();
        let at = first.as_ptr();
        drop(first);
        assert_eq!(left().len(), 1);

        let second: Row<i32> = numbers(7).collect();
        assert_eq!(left(), []);
        assert_eq!(second.as_ptr(), at);
        assert!(second.iter().copied().eq(numbers(7)));
        let third = second.clone();
        assert_ne!(third.as_ptr(), at);
        assert_eq!(third, second);

        // Whoever takes the values takes their memory along.
        drop(second);
        let any = Row::any(5, many);
        assert_eq!((any.as_ptr(), any.len()), (at, many));
        drop(Vec::from(any));
        assert_eq!(left(), []);
    }

    #[test]
    fn rows_and_what_is_left_of_them_hold_no_more_than_rows_once_held() {
        i32::left().take();
        // One that is far shorter does not take it, and what it needs goes back before.
        drop(row(8 * LONG));
        let short: Row<i32> = Row::all(1, LONG);
        assert_eq!(left(), []);
        drop(short);

        // Each round of a loop makes a longer one and gives back the last.
        let more_than_it_says = |many: usize| (0..LONG).chain((LONG..many).filter(|_| true));
        let ways: [&dyn Fn(usize) -> Row<i32>; 4] = [
            &|many| Row::all(1, many),
            &|many| Row::joined(&[&vec![1; LONG], &vec![1; many - LONG]]),
            &row,
            &|many| more_than_it_says(many).map(|_| 1).collect(),
        ];
        i32::left().take();
        let mut last = row(LONG);
        for make in ways {
            for many in (LONG..64 * LONG).step_by(LONG / 2) {
                let before = capacity(&last);
                last = make(many);
                let held: usize = left().iter().sum();
                assert!(held <= before, "{held} beside {many}");
                assert!(last.len() == many && last.iter().all(|&x| x == 1));
            }
        }

        // So does one that grows.
        for many in (64 * LONG..128 * LONG).step_by(LONG / 2) {
            let before = capacity(&last);
            last.resize(many, 1);
            let held: usize = left().iter().sum();
            assert!(held <= before, "{held} beside {many}");
            assert_eq!(last.len(), many);
        }
        assert!(last.iter().all(|&x| x == 1));
    }

    #[test]
    fn one_kind_makes_room_for_another() {
        fn left<T: InRows>() -> usize {
            T::left().with_borrow(|left| left.iter().map(|(many, of)| many * of.len()).sum())
        }
        i32::left().take();
        f32::left().take();
        drop(Row::all(1.0f32, 4 * LONG));
        let floats = left::<f32>();
        assert!(floats >= 4 * LONG);
        let first = Row::all(1, 4 * LONG);
        assert_eq!(left::<f32>(), 0);

        // What is left of the same kind goes back first, and of the others only as much as is missing.
        drop(Row::all(1.0f32, 4 * LONG));
        drop(first);
        let bits = Row::all(true, 4 * LONG);
        assert_eq!((left::<i32>(), left::<f32>()), (0, floats));
        drop(bits);
        let _longer = Row::all(true, 32 * LONG);
        assert_eq!((left::<bool>(), left::<f32>()), (0, 0));
    }

    #[test]
    fn memory_that_no_row_takes_goes_back() {
        i32::left().take();
        drop(row(LONG));
        for _ in 0..TICKS {
            a_tick_is_over();
            assert_eq!(left(), [LONG]);
        }
        a_tick_is_over();
        assert_eq!(left(), []);
        // That of a short row does not stay.
        drop(row(LONG - 1));
        assert_eq!(left(), []);
    }
}
