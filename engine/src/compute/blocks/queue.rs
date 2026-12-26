//! Which part of a raster a thread computes next.
//!
//! Where a texel needs what is not there yet, the raster is computed once more. So one block of each part goes ahead if
//! the kernel asks for marks: together they find most of what only one region of the raster needs. They
//! go in groups, each as large as all before it, and the raster is given up after a group behind which something is
//! missing, if nothing else is or the group found nothing more. No group begins before the last one has ended, so
//! that which blocks go ahead does not hang on which thread is faster.

use super::Part;

/// So many blocks look for more in any case, unless nothing else can be missing. One thread computes them in less time
/// than others take to begin.
const FEW: usize = 4;

/// At most so many go together where to say what a texel needs takes far longer than to compute it: each of them says
/// so for itself.
const SLOW: usize = 16;

/// What a thread does next.
pub(super) enum Turn<'o> {
    /// It computes the first block of this part and gives the part back ([`Queue::give_back`]).
    Ahead(Part<'o>),
    /// It computes what is left of this part, from this block on.
    Rest(Part<'o>, usize),
    /// Other threads are about to end their blocks: it asks again.
    Wait,
    End,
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
    /// How many blocks of the group no thread has taken, and how many are not computed.
    to_take: usize,
    to_end: usize,
    /// The parts whose first block is computed.
    begun: Vec<Part<'o>>,
    /// How many marks were found before the group.
    found: usize,
    /// How many the kernel asks for.
    marks: usize,
    is_slow: bool,
}

impl<'o> Queue<'o> {
    /// These parts, of which there is one at least, the first one last, for a kernel that asks for so many marks. With
    /// loops it is slow to say what a texel needs.
    pub(super) fn of(parts: Vec<Part<'o>>, marks: usize, is_slow: bool) -> Queue<'o> {
        let ahead = Ahead {
            to_take: 1,
            to_end: 1,
            begun: Vec::new(),
            found: 0,
            marks,
            is_slow,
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
                return Turn::Wait;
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
    pub(super) fn give_back(&mut self, part: Part<'o>, found: usize) {
        let Some(ahead) = &mut self.ahead else {
            return;
        };
        ahead.begun.push(part);
        ahead.to_end -= 1;
        if ahead.to_end > 0 {
            return;
        }
        let looked = ahead.begun.len();
        let nothing_more = found == ahead.found && looked >= FEW;
        if found > 0 && (nothing_more || found == ahead.marks || ahead.is_slow) {
            self.parts.clear();
            self.ahead = None;
            return;
        }
        let most = if ahead.is_slow { SLOW } else { usize::MAX };
        let group = looked.min(most).min(self.parts.len());
        (ahead.found, ahead.to_take, ahead.to_end) = (found, group, group);
        if group == 0 && found == 0 {
            // Nothing is missing so far.
            (self.parts, self.from) = (std::mem::take(&mut ahead.begun), 1);
        }
        if group == 0 {
            self.ahead = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FEW, Part, Queue, SLOW, Turn};

    /// So many parts, of which those from the first number of each region up to the second need another mark, on so
    /// many threads that go on in an order that hangs on the seed: the parts that go ahead and the others.
    fn turns(
        parts: usize,
        regions: &[[usize; 2]],
        (is_slow, threads): (bool, usize),
        mut seed: usize,
    ) -> [Vec<usize>; 2] {
        let part = |first| Part {
            first,
            texels: 1,
            to: Vec::new(),
        };
        let all = (0..parts).rev().map(part).collect();
        let mut queue = Queue::of(all, regions.len(), is_slow);
        let (mut ahead, mut rest) = (Vec::new(), Vec::new());
        let mut found = vec![false; regions.len()];
        let mut threads: Vec<Option<Part<'_>>> = (0..threads).map(|_| None).collect();
        while !threads.is_empty() {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let thread = (seed >> 33) % threads.len();
            if let Some(part) = threads[thread].take() {
                for (found, [from, to]) in found.iter_mut().zip(regions) {
                    *found |= (*from..*to).contains(&part.first);
                }
                ahead.push(part.first);
                queue.give_back(part, found.iter().filter(|&&found| found).count());
                continue;
            }
            match queue.next() {
                Turn::Ahead(part) => threads[thread] = Some(part),
                Turn::Rest(part, from) => {
                    assert_eq!(from, usize::from(!regions.is_empty()));
                    rest.push(part.first);
                }
                Turn::Wait => {}
                Turn::End => {
                    threads.remove(thread);
                }
            }
        }
        ahead.sort_unstable();
        rest.sort_unstable();
        [ahead, rest]
    }

    /// Which blocks go ahead hangs neither on how many threads there are nor on which is faster. They are the first
    /// ones, hardly more than twice as many as it takes to find what is missing. Where nothing is, all parts are
    /// computed, each once.
    #[test]
    fn what_goes_ahead_hangs_on_no_thread() {
        let all = |parts: usize| (0..parts).collect::<Vec<usize>>();
        for (parts, regions) in [
            (1, vec![]),
            (90, vec![]),
            (1, vec![[0, 1]]),
            (3, vec![[9, 9]]),
            (113, vec![[0, 113], [0, 60]]),
            (113, vec![[0, 113], [9, 9]]),
            (113, vec![[9, 9], [50, 60]]),
            (113, vec![[3, 4], [6, 7], [9, 113], [9, 9]]),
            (113, vec![[0, 1], [70, 113]]),
            (113, vec![[9, 9], [9, 9]]),
        ] {
            for is_slow in [false, true] {
                let turns = |threads, seed| turns(parts, &regions, (is_slow, threads), seed);
                let [ahead, rest] = turns(1, 1);
                assert_eq!(ahead, all(ahead.len()), "{regions:?}");
                for seed in 1..40 {
                    let other = turns(2 + seed % 7, seed);
                    assert_eq!(other, [ahead.clone(), rest.clone()], "{regions:?}");
                }
                let missing = regions.iter().filter(|[from, to]| from < to);
                let missing: Vec<usize> = missing.map(|&[from, _]| from).collect();
                let Some(&first) = missing.iter().min() else {
                    let has_ahead = !regions.is_empty();
                    assert_eq!(ahead.len(), if has_ahead { parts } else { 0 });
                    assert_eq!(rest, all(parts));
                    continue;
                };
                assert!(rest.is_empty() && ahead.contains(&first), "{regions:?}");
                let found = missing.iter().filter(|start| ahead.contains(start));
                let last = found.max().expect("it holds the first one");
                let most = 4 * (last + 1).max(FEW);
                assert!(ahead.len() <= most, "{regions:?}: {ahead:?}");
                if is_slow {
                    assert!(ahead.len() <= first + SLOW, "{regions:?}: {ahead:?}");
                }
            }
        }
    }
}
