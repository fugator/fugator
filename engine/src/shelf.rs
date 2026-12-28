//! A place where things are put one after the other and stay as long as it does, so that what stands there
//! can be lent out while more is put beside it, also by another thread.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Things of one type. The part with number `n` has room for 2^n of them.
pub(crate) struct Shelf<T> {
    parts: [OnceLock<Box<[OnceLock<T>]>>; usize::BITS as usize],
    held: AtomicUsize,
}

impl<T> Shelf<T> {
    pub(crate) fn new() -> Self {
        Shelf {
            parts: [const { OnceLock::new() }; usize::BITS as usize],
            held: AtomicUsize::new(0),
        }
    }

    /// Puts it there.
    pub(crate) fn keep(&self, of: T) -> &T {
        // Only the number has to be another one for each: what stands there comes with the place.
        let number = self.held.fetch_add(1, Ordering::Relaxed) + 1;
        let part = number.ilog2();
        let room = 1 << part;
        let places = || (0..room).map(|_| OnceLock::new()).collect();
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

#[test]
fn what_two_threads_put_there_stays_apart() {
    let shelf = Shelf::new();
    let puts = |from: usize| (from..from + 1000).map(|k| shelf.keep(k)).collect();
    let lent: [Vec<&usize>; 2] = std::thread::scope(|scope| {
        let there = scope.spawn(|| puts(0));
        let here = puts(1000);
        [there.join().expect("no fault"), here]
    });
    assert!(lent.concat().into_iter().copied().eq(0..2000));
}
