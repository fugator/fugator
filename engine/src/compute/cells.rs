//! What the state of a program holds between two ticks (`40-state`, `42-reset-when`,
//! `44-every-when`, `46-entered`), and how a `reset-when` takes it away.
//!
//! State is found by the number of its instance and then by its written place, never by a place in
//! memory. A cell is that of the leaf of the name it belongs to, or of the `prev` itself where it
//! looks back at no name (PREV-02, PREV-04). The nodes are numbered in reading order, so what lies
//! in a part of the program is a range of numbers, and the state of each kind is kept in that
//! order.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::column::Column;

/// The number of an instance and a written place in the program.
pub(super) type Key = (usize, usize);

/// The way to an instance: the instance the call stands in and the place of the call. What makes
/// several instances of one call, as `for-each` will (#322), adds its key here.
type Way = (usize, usize);

/// What the bit of a branch holds in one lane.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Branch {
    /// It was active at the last activation of the context around it (ENTER-04).
    pub(super) was: bool,
    /// How often it was entered since its state began (ENTER-08).
    pub(super) entries: u64,
}

/// What the state of a program holds between two ticks, each at its place.
#[derive(Default)]
pub(crate) struct Cells {
    /// The number of the instance at the end of each way; 0 is the top level and at no end.
    ways: BTreeMap<Way, usize>,
    /// The cells of names and of `prev`, and the value each `every-when` holds (EVERY-03).
    pub(super) values: BTreeMap<Key, Column>,
    /// How many activations each `pulse-every` has counted (EVERY-14).
    pub(super) counts: BTreeMap<Key, Vec<u64>>,
    /// For each `every-when` the show time since its last run (EVERY-07).
    pub(super) sums: BTreeMap<Key, Vec<i128>>,
    /// The bit of each branch of an `if` (ENTER-04).
    pub(super) branches: BTreeMap<Key, Vec<Branch>>,
    /// For a context and an `every-when` in it, how often the context was entered up to the last
    /// run of the body (ENTER-08); at the place of the context, so a reset around it takes it
    /// away (ENTER-06) and one inside it does not (ENTER-07).
    pub(super) seen: BTreeMap<(Key, Key), Vec<Option<u64>>>,
    /// Whether a tick has been computed: `(entered?)` on the top level (ENTER-03).
    pub(super) ran: bool,
}

impl Cells {
    /// The number of the instance at the end of this way, a new one for a new way.
    pub(super) fn instance(&mut self, way: Way) -> usize {
        let next = self.ways.len() + 1;
        *self.ways.entry(way).or_insert(next)
    }

    /// The lanes of `active` in which the cell at this place holds a value.
    pub(super) fn held(&self, place: Key, active: &[bool]) -> Vec<bool> {
        let cell = self.values.get(&place);
        active
            .iter()
            .enumerate()
            .map(|(lane, &a)| a && cell.is_some_and(|c| c.active[lane]))
            .collect()
    }

    /// Takes away, in the lanes where `lanes` holds, the state of this instance whose place lies
    /// in the range, and all state of the instances that are called from there, however deep
    /// (RESET-02, RESET-03).
    pub(super) fn begin_anew(&mut self, instance: usize, range: Range<usize>, lanes: &[bool]) {
        if !lanes.contains(&true) {
            return;
        }
        let mut inside = vec![(instance, range)];
        while let Some((instance, range)) = inside.pop() {
            let calls = self
                .ways
                .range((instance, range.start)..(instance, range.end));
            inside.extend(calls.map(|(_, &callee)| (callee, 0..usize::MAX)));
            self.take_away((instance, range.start)..(instance, range.end), lanes);
        }
    }

    fn take_away(&mut self, range: Range<Key>, lanes: &[bool]) {
        // Each entry taken away was written before, so a reset costs no more than the writes.
        fn clear<K: Ord + Copy, V>(
            map: &mut BTreeMap<K, V>,
            range: Range<K>,
            mut keep: impl FnMut(&mut V) -> bool,
        ) {
            let inside: Vec<K> = map.range(range).map(|(&k, _)| k).collect();
            for key in inside {
                if !map.get_mut(&key).is_some_and(&mut keep) {
                    map.remove(&key);
                }
            }
        }
        fn off<T: Default>(held: &mut [T], lanes: &[bool]) {
            for (value, &gone) in held.iter_mut().zip(lanes) {
                if gone {
                    *value = T::default();
                }
            }
        }
        clear(&mut self.values, range.clone(), |column| {
            for (active, &gone) in column.active.iter_mut().zip(lanes) {
                *active &= !gone;
            }
            column.active.contains(&true)
        });
        // Where one lane goes on, the others begin with what a place without state has.
        let some_go_on = lanes.contains(&false);
        clear(&mut self.counts, range.clone(), |held| {
            off(held, lanes);
            some_go_on
        });
        clear(&mut self.sums, range.clone(), |held| {
            off(held, lanes);
            some_go_on
        });
        clear(&mut self.branches, range.clone(), |held| {
            off(held, lanes);
            some_go_on
        });
        let contexts = (range.start, (0, 0))..(range.end, (0, 0));
        clear(&mut self.seen, contexts, |held| {
            off(held, lanes);
            some_go_on
        });
    }
}
