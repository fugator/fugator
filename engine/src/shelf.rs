//! A place where things are put one after the other and stay as long as it does, so that what stands there
//! can be lent out while more is put beside it.

use std::cell::{Cell, OnceCell};

/// Things of one type. The part with number `n` has room for 2^n of them.
pub(crate) struct Shelf<T> {
    parts: [OnceCell<Box<[OnceCell<T>]>>; usize::BITS as usize],
    held: Cell<usize>,
}

impl<T> Shelf<T> {
    pub(crate) fn new() -> Self {
        Shelf {
            parts: [const { OnceCell::new() }; usize::BITS as usize],
            held: Cell::new(0),
        }
    }

    /// Puts it there.
    pub(crate) fn keep(&self, of: T) -> &T {
        let number = self.held.get() + 1;
        self.held.set(number);
        let part = number.ilog2();
        let room = 1 << part;
        let places = || (0..room).map(|_| OnceCell::new()).collect();
        let places = self.parts[part as usize].get_or_init(places);
        places[number - room].get_or_init(|| of)
    }
}

#[test]
fn what_is_put_there_stays() {
    let shelf = Shelf::new();
    let lent: Vec<&usize> = (0..100).map(|k| shelf.keep(k)).collect();
    assert!(lent.into_iter().copied().eq(0..100));
}
