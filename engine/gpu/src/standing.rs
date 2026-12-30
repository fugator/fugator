//! Buffers of passes that read much that stands, such as all pictures of a folder. They stay as they were filled, and the
//! device copies only what is another one than before.

use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use crate::card::{Lent, Said};

/// From so many bytes on it is worth to look whether they stand.
const MUCH: u64 = 1 << 20;

/// How many bytes such buffers have together at most, and how many fillings are known. The one that was read the longest time
/// ago goes first.
const MOST_KEPT: u64 = 1 << 30;
const MOST_KNOWN: usize = 64;

/// One that no pass has read for so long goes.
const LONG: Duration = Duration::from_secs(1);

/// Words that a buffer has from another one: so many, from which one on, and to which one. What a pass has given never
/// changes, so what it says, of which each pass has its own, stands for it.
#[derive(Clone, Debug)]
pub(crate) struct Lies {
    pub(crate) of: Weak<Said>,
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) words: usize,
}

/// What lies in the buffer of a pass, and this buffer once most of that was found again.
#[derive(Debug)]
pub(crate) struct Filling {
    pub(crate) bytes: u64,
    pub(crate) lies: Vec<Lies>,
    pub(crate) there: Option<Arc<Lent>>,
}

/// Those of the last passes, each with the time when one read it.
#[derive(Debug, Default)]
pub(crate) struct Standing(Vec<(Instant, Filling)>);

impl Lies {
    /// Whether the same words lie at the same place.
    pub(crate) fn is(&self, other: &Lies) -> bool {
        self.of.ptr_eq(&other.of) && self.from == other.from && self.is_as_long(other)
    }

    fn is_as_long(&self, other: &Lies) -> bool {
        (self.to, self.words) == (other.to, other.words)
    }
}

impl Standing {
    /// The filling of which the most is the same as in one of so many bytes with this in it, if at least half of it is. It is
    /// here no more: whoever fills it brings it back.
    pub(crate) fn take(&mut self, bytes: u64, lies: &[Lies]) -> Option<Filling> {
        let all: usize = lies.iter().map(|of| of.words).sum();
        if 4 * (all as u64) < MUCH {
            return None;
        }
        let same = |of: &Filling| {
            let both = || of.lies.iter().zip(lies);
            let is_alike = of.bytes == bytes && of.lies.len() == lies.len();
            let is_alike = is_alike && both().all(|(a, b)| a.is_as_long(b));
            let same = both().filter(|(a, b)| is_alike && a.is(b));
            same.map(|(of, _)| of.words).sum::<usize>()
        };
        let same = self.0.iter().map(|(_, of)| same(of));
        let (place, same) = same.enumerate().max_by_key(|&(_, same)| same)?;
        (2 * same >= all).then(|| self.0.swap_remove(place).1)
    }

    /// Knows of this one from now on.
    pub(crate) fn put(&mut self, filling: Filling) {
        let words: usize = filling.lies.iter().map(|of| of.words).sum();
        if 4 * (words as u64) < MUCH {
            return;
        }
        self.0.push((Instant::now(), filling));
        self.0.sort_by_key(|(last, _)| *last);
        let bytes = |all: &[(Instant, Filling)]| {
            let there = all.iter().filter_map(|(_, of)| of.there.as_ref());
            there.map(|of| of.size()).sum::<u64>()
        };
        while self.0.len() > MOST_KNOWN || bytes(&self.0) > MOST_KEPT {
            self.0.remove(0);
        }
    }

    /// Those that were not read for long are here no more.
    pub(crate) fn forget(&mut self) -> Vec<(Instant, Filling)> {
        let now = Instant::now();
        let is_old = |last: Instant| now.duration_since(last) > LONG;
        self.0.extract_if(.., |(last, _)| is_old(*last)).collect()
    }
}
