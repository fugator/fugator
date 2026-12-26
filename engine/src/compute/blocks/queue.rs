//! Which part of a raster a thread computes next.
//!
//! Where a texel needs what is not there yet, the raster is computed once more. So one block of each part goes ahead if
//! the kernel asks for marks: together they find most of what only one region of the raster needs. They
//! go in groups, each as large as all before it. Once something is missing, the raster is given up after a group if
//! nothing else can be, or if the blocks have found nothing more for long ([`MORE`]). No group begins before the
//! last one has ended, so that which blocks go ahead does not hang on which thread is faster.
//!
//! With loops, what a texel needs takes far longer to say than to compute. There the blocks of a group only say whether
//! they are sure to have what they need. Behind the group a thread looks at those that are not, one after another,
//! and the raster is given up at the first one that lacks something.

use super::Part;
use std::cmp::Reverse;

/// One thread computes so many blocks in less time than others take to begin. With loops it takes longer, but often one
/// of them lacks something, and the others would begin in vain.
const FEW: usize = 4;

/// So many times as many blocks go ahead as it took to find the last mark, or [`FEW`] if it took less. To compute the
/// raster once more for each region costs more than to look for the next one a little longer.
const MORE: usize = 4;

/// At most so many go together in a kernel with loops: those behind the first one that lacks something are computed in
/// vain, and each takes long.
const SLOW: usize = 16;

/// What a thread does next.
pub(super) enum Turn<'o> {
    /// It computes the first block of this part and gives the part back ([`Queue::give_back`]).
    Ahead(Part<'o>),
    /// It says what this block needs ([`Queue::has_looked`]).
    Look(Unsure),
    /// It computes what is left of this part, from this block on.
    Rest(Part<'o>, usize),
    /// Other threads are about to end their blocks: it asks again.
    Wait,
    End,
}

/// A block that is computed, and may have needed what is not there.
#[derive(Clone, Copy)]
pub(super) struct Unsure {
    /// Its first texel, and how many it has.
    pub(super) first: usize,
    pub(super) lanes: usize,
    /// How many steps each of its texels has made.
    pub(super) made: u64,
}

/// What is still to compute.
pub(super) struct Queue<'o> {
    /// The parts that no thread has taken, the first one last.
    parts: Vec<Part<'o>>,
    ahead: Option<Ahead<'o>>,
    /// The first block that is left of each part.
    from: usize,
}

/// The first blocks of the parts, as long as they go ahead.
struct Ahead<'o> {
    /// How many blocks of the group no thread has taken, and how many are not computed or are looked at.
    to_take: usize,
    to_end: usize,
    /// The parts whose first block is computed.
    begun: Vec<Part<'o>>,
    /// The blocks of the group that are still to look at, the first one last once the group has ended.
    unsure: Vec<Unsure>,
    /// How many marks were found before the group, and how many blocks had gone ahead when the last one was.
    found: usize,
    found_by: usize,
    /// How many the kernel asks for.
    marks: usize,
    has_loops: bool,
}

impl<'o> Queue<'o> {
    /// These parts, of which there is one at least, the first one last, for a kernel that asks for so many marks.
    pub(super) fn of(parts: Vec<Part<'o>>, marks: usize, has_loops: bool) -> Queue<'o> {
        let ahead = Ahead {
            to_take: 1,
            to_end: 1,
            begun: Vec::new(),
            unsure: Vec::new(),
            found: 0,
            found_by: 0,
            marks,
            has_loops,
        };
        Queue {
            parts,
            ahead: (marks > 0).then_some(ahead),
            from: 0,
        }
    }

    /// Whether so few blocks are about to go ahead that no other thread is worth it.
    pub(super) fn has_few_ahead(&self) -> bool {
        self.ahead.as_ref().is_some_and(|of| match of.found {
            // Else what is left of the parts comes next.
            0 => of.begun.len() < FEW,
            _ => of.to_take <= FEW,
        })
    }

    /// Whether anything is still to compute.
    pub(super) fn goes_on(&self) -> bool {
        !self.parts.is_empty() || self.ahead.is_some()
    }

    pub(super) fn next(&mut self) -> Turn<'o> {
        if let Some(ahead) = &mut self.ahead {
            if ahead.to_take == 0 {
                let unsure = match ahead.to_end {
                    0 => ahead.unsure.pop(),
                    _ => None,
                };
                return unsure.map_or(Turn::Wait, |unsure| {
                    ahead.to_end = 1;
                    Turn::Look(unsure)
                });
            }
            ahead.to_take -= 1;
        }
        match (self.parts.pop(), &self.ahead) {
            (Some(part), Some(_)) => Turn::Ahead(part),
            (Some(part), None) => Turn::Rest(part, self.from),
            (None, _) => Turn::End,
        }
    }

    /// The first block of this part is computed, and so many marks are found by now.
    pub(super) fn give_back(&mut self, part: Part<'o>, unsure: Option<Unsure>, found: usize) {
        if let Some(ahead) = &mut self.ahead {
            ahead.begun.push(part);
            ahead.unsure.extend(unsure);
            ahead.unsure.sort_unstable_by_key(|of| Reverse(of.first));
        }
        self.has_looked(found);
    }

    /// A thread has ended its block, and so many marks are found by now.
    pub(super) fn has_looked(&mut self, found: usize) {
        let Some(ahead) = &mut self.ahead else {
            return;
        };
        ahead.to_end -= 1;
        if ahead.to_end > 0 {
            return;
        }
        let looked = ahead.begun.len();
        if found > ahead.found {
            ahead.found_by = looked;
        }
        let nothing_more = looked >= MORE * ahead.found_by.max(FEW);
        if found > 0 && (nothing_more || found == ahead.marks || ahead.has_loops) {
            self.parts.clear();
            self.ahead = None;
            return;
        }
        if !ahead.unsure.is_empty() {
            return;
        }
        let most = if ahead.has_loops { SLOW } else { usize::MAX };
        let group = looked.min(most).min(self.parts.len());
        (ahead.found, ahead.to_take, ahead.to_end) = (found, group, group);
        if group == 0 && found == 0 {
            // Nothing is missing so far.
            (self.parts, self.from) = (std::mem::take(&mut ahead.begun), 1);
            self.parts.sort_unstable_by_key(|part| Reverse(part.first));
        }
        if group == 0 {
            self.ahead = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FEW, MORE, Part, Queue, SLOW, Turn, Unsure};

    /// Which texels need a mark, from the first one up to the second one.
    type Region = [usize; 2];

    /// So many parts of one texel each, where each region needs a mark of its own, on so many threads that go on in an
    /// order that hangs on the seed: the parts that go ahead, those that a thread looks at, and the others.
    fn turns(
        parts: usize,
        regions: &[Region],
        (has_loops, threads): (bool, usize),
        mut seed: usize,
    ) -> [Vec<usize>; 3] {
        let part = |first| Part {
            first,
            texels: 1,
            to: Vec::new(),
        };
        let all = (0..parts).rev().map(part).collect();
        let mut queue = Queue::of(all, regions.len(), has_loops);
        let (mut ahead, mut looked, mut rest) = (Vec::new(), Vec::new(), Vec::new());
        let mut found = vec![false; regions.len()];
        let mut threads: Vec<Option<Turn<'_>>> = (0..threads).map(|_| None).collect();
        while !threads.is_empty() {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let thread = (seed >> 33) % threads.len();
            let mut find = |first: usize| {
                for (found, [from, to]) in found.iter_mut().zip(regions) {
                    *found |= (*from..*to).contains(&first);
                }
                found.iter().filter(|&&found| found).count()
            };
            match threads[thread].take().unwrap_or_else(|| queue.next()) {
                turn @ (Turn::Ahead(_) | Turn::Look(_)) if !(seed >> 21).is_multiple_of(3) => {
                    threads[thread] = Some(turn);
                }
                Turn::Ahead(part) => {
                    let (first, lanes, made) = (part.first, 1, 1);
                    ahead.push(first);
                    // Every third block is not sure without a reason.
                    let lacks = regions
                        .iter()
                        .any(|[from, to]| (*from..*to).contains(&first));
                    let unsure = has_loops && (lacks || first % 3 == 1);
                    let unsure = unsure.then_some(Unsure { first, lanes, made });
                    let found = if has_loops { 0 } else { find(first) };
                    queue.give_back(part, unsure, found);
                }
                Turn::Look(unsure) => {
                    looked.push(unsure.first);
                    queue.has_looked(find(unsure.first));
                }
                Turn::Rest(part, from) => {
                    assert_eq!(from, usize::from(!regions.is_empty()));
                    rest.push(part.first);
                }
                Turn::Wait => {}
                Turn::End => {
                    assert!(!queue.goes_on(), "it leaves work to the others");
                    threads.remove(thread);
                }
            }
        }
        ahead.sort_unstable();
        [ahead, looked, rest]
    }

    /// How many parts go ahead: after each group, whether that is enough follows from what all up to it lack.
    fn ahead_of(parts: usize, regions: &[Region], has_loops: bool) -> usize {
        let missing = regions.iter().filter(|[from, to]| from < to);
        let missing: Vec<usize> = missing.map(|&[from, _]| from).collect();
        let found = |ahead: usize| missing.iter().filter(|&&from| from < ahead).count();
        let (mut ahead, mut found_by) = (1, 0);
        loop {
            if found(ahead) > found(found_by) {
                found_by = ahead;
            }
            let is_enough = has_loops || found(ahead) == regions.len();
            let nothing_more = ahead >= MORE * found_by.max(FEW);
            if ahead == parts || found(ahead) > 0 && (is_enough || nothing_more) {
                return ahead;
            }
            let group = if has_loops { ahead.min(SLOW) } else { ahead };
            ahead = parts.min(ahead + group);
        }
    }

    /// Which blocks go ahead hangs neither on how many threads there are nor on which is faster, and none ends while
    /// there may be more to do. Where nothing is missing, all parts are computed, each once and in their order. With
    /// loops, a thread looks at the blocks that are not sure one after another, up to the first that lacks something.
    #[test]
    fn what_goes_ahead_hangs_on_no_thread() {
        let all = |parts: usize| (0..parts).collect::<Vec<usize>>();
        for (parts, regions) in [
            (1, vec![]),
            (90, vec![]),
            (1, vec![[0, 1]]),
            (3, vec![[9, 9]]),
            (3, vec![[1, 2], [9, 9]]),
            (113, vec![[0, 113], [0, 60]]),
            (113, vec![[0, 113], [9, 9]]),
            (113, vec![[5, 9], [9, 9]]),
            (113, vec![[0, 1], [5, 6], [20, 21], [9, 9]]),
            (113, vec![[9, 9], [50, 60]]),
            (113, vec![[34, 60]]),
            (113, vec![[3, 4], [6, 7], [9, 113], [9, 9]]),
            (113, vec![[0, 1], [70, 113]]),
            (113, vec![[9, 9], [9, 9]]),
        ] {
            for has_loops in [false, true] {
                let named = format!("{parts} parts, {regions:?}, loops: {has_loops}");
                let turns = |threads, seed| turns(parts, &regions, (has_loops, threads), seed);
                let [ahead, looked, rest] = turns(1, 1);
                for seed in 1..40 {
                    let [others, by_others, mut left] = turns(2 + seed % 7, seed);
                    left.sort_unstable();
                    assert_eq!([&others, &by_others], [&ahead, &looked], "{named}");
                    assert_eq!(left, rest, "{named}");
                }
                let missing = regions.iter().filter(|[from, to]| from < to);
                let first = missing.map(|&[from, _]| from).min();
                assert_eq!(
                    rest,
                    all(if first.is_none() { parts } else { 0 }),
                    "{named}"
                );
                let expected = match regions.is_empty() {
                    true => 0,
                    false => ahead_of(parts, &regions, has_loops),
                };
                assert_eq!(ahead, all(expected), "{named}");
                let mut unsure = all(first.map_or(expected, |first| first + 1));
                unsure.retain(|&at| has_loops && (at % 3 == 1 || Some(at) == first));
                assert_eq!(looked, unsure, "{named}");
            }
        }
    }
}
