//! What was made for something and is needed again when that comes the next time.

use std::collections::HashMap;
use std::hash::Hash;

/// How much is kept, however long nobody has asked for it.
const FEW: usize = 256;
/// For how many ticks the rest is.
const TICKS: u64 = 256;
/// How much there is at most. Who asks for so much in so few ticks may as well make it again.
const MOST: usize = 1 << 13;

/// Whoever changes a program leaves much behind. So what nobody has asked for lately goes, once there is much of it. But what
/// each tick needs stays, however much that is.
#[derive(Debug)]
pub(crate) struct Lately<K, V> {
    /// Each with the tick in which someone asked for it the last time.
    all: HashMap<K, (V, u64)>,
    tick: u64,
    /// At how many it looks for what may go.
    full: usize,
}

impl<K, V> Default for Lately<K, V> {
    fn default() -> Self {
        Lately {
            all: HashMap::new(),
            tick: 0,
            full: FEW,
        }
    }
}

impl<K: Eq + Hash, V> Lately<K, V> {
    pub(crate) fn get(&mut self, key: &K) -> Option<&V> {
        let (value, last) = self.all.get_mut(key)?;
        *last = self.tick;
        Some(value)
    }

    pub(crate) fn put(&mut self, key: K, value: V) {
        if self.all.len() >= self.full {
            let tick = self.tick;
            self.all.retain(|_, (_, last)| *last + TICKS > tick);
            if self.all.len() >= MOST {
                self.all.clear();
            }
            self.full = (2 * self.all.len()).clamp(FEW, MOST);
        }
        self.all.insert(key, (value, self.tick));
    }

    pub(crate) fn end_a_tick(&mut self) {
        self.tick += 1;
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.all.len()
    }

    #[cfg(test)]
    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.all.iter_mut().map(|(key, (value, _))| (key, value))
    }
}

/// A show with more passes than are kept however old they are has every one of them again in each tick. Of a program that asks
/// for others in each tick the old ones go.
#[test]
fn what_each_tick_needs_stays() {
    let mut of = Lately::default();
    let mut made = 0;
    for tick in 0..2000_u64 {
        let one_alone = 1 << 20 | tick;
        for key in (0..3 * FEW as u64).chain([one_alone]) {
            if of.get(&key).is_none() {
                made += 1;
                of.put(key, ());
            }
        }
        of.end_a_tick();
    }
    assert_eq!(made, 3 * FEW + 2000);
    assert!(of.len() < 2 * (3 * FEW + TICKS as usize), "{}", of.len());
    // Nor is there ever too much of it, where all are asked for in one tick.
    (0..10 * MOST as u64).for_each(|key| of.put(1 << 30 | key, ()));
    assert!(of.len() <= MOST);
}
