//! Buffers of passes that read much that stands, such as all pictures of a folder. They stay as they were filled, and the
//! device copies only what is another one than before.

use std::cmp::Reverse;
use std::sync::{Arc, Weak};

use crate::card::{Lent, Said};

/// From so many bytes on it is worth to look whether they stand.
const MUCH: u64 = 1 << 20;

/// How many bytes such buffers have together at most, and how many fillings are known.
const MOST_KEPT: u64 = 1 << 30;
const MOST_KNOWN: usize = 256;

/// One that no pass has read for so many ticks goes, and from so many on it makes room for others. The islands of a program have
/// ticks of their own, which count, too.
const LONG: u64 = 60;
const A_WHILE: u64 = 8;

/// Words that a buffer has from another one: so many, from which one on, and to which one. What a pass has given never
/// changes, so what it says, of which each pass has its own, stands for it.
#[derive(Clone, Debug)]
pub(crate) struct Lies {
    pub(crate) of: Weak<Said>,
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) words: usize,
}

/// What a pass of these ticks has read, in a buffer of so many bytes, and this buffer where it stays.
#[derive(Debug)]
pub(crate) struct Filling {
    pub(crate) bytes: u64,
    pub(crate) lies: Vec<Lies>,
    pub(crate) there: Option<Arc<Lent>>,
}

/// Those of the last ticks, each with the tick in which a pass read it last, in the order in which they did.
#[derive(Debug)]
pub(crate) struct Standing {
    tick: u64,
    known: Vec<(u64, Filling)>,
    /// How many bytes stay at most.
    most: u64,
    /// In which tick memory has run out the last time, and how many bytes others had then.
    ran_out: Option<(u64, u64)>,
}

impl Default for Standing {
    fn default() -> Standing {
        Standing {
            tick: 0,
            known: Vec::new(),
            most: MOST_KEPT,
            ran_out: None,
        }
    }
}

impl Lies {
    /// Whether the same words lie at the same place.
    pub(crate) fn is(&self, other: &Lies) -> bool {
        self.of.ptr_eq(&other.of) && self.from == other.from && self.is_as_long(other)
    }

    fn is_as_long(&self, other: &Lies) -> bool {
        (self.to, self.words) == (other.to, other.words)
    }
}

impl Filling {
    fn kept(&self) -> u64 {
        self.there.as_ref().map_or(0, |there| there.size())
    }
}

fn is_much(words: usize) -> bool {
    4 * words as u64 >= MUCH
}

fn words(lies: &[Lies]) -> usize {
    lies.iter().map(|of| of.words).sum()
}

impl Standing {
    /// The filling of which the most is the same as in one of so many bytes with this in it, if at least half of it is. Its
    /// buffer is here no more: whoever fills it brings it back. What lay in it stays known, as another pass may read that in
    /// each tick: that one then has a buffer of its own.
    pub(crate) fn take(&mut self, bytes: u64, lies: &[Lies]) -> Option<Filling> {
        let all = words(lies);
        if !is_much(all) {
            return None;
        }
        let same = |of: &Filling| {
            let both = || of.lies.iter().zip(lies);
            let is_alike = of.bytes == bytes && of.lies.len() == lies.len();
            let is_alike = is_alike && both().all(|(a, b)| a.is_as_long(b));
            let same = both().filter(|(a, b)| is_alike && a.is(b));
            same.map(|(of, _)| of.words).sum::<usize>()
        };
        // Of those that are equally good it is the one that was read the longest time ago, as passes come in the same order in
        // each tick.
        let same = self.known.iter().enumerate().map(|(place, (_, of))| {
            let same = same(of);
            (same, of.there.is_some(), Reverse(place))
        });
        let (same, _, Reverse(place)) = same.max()?;
        if same == all {
            return Some(self.known.remove(place).1);
        }
        let (_, of) = &mut self.known[place];
        (2 * same >= all).then(|| Filling {
            bytes,
            lies: of.lies.clone(),
            there: of.there.take(),
        })
    }

    /// Knows of this one from now on. Where there is no room, that of older ones is taken, but none that a pass has read a
    /// while ago or later: else none would be found again where all together are too many.
    pub(crate) fn put(&mut self, mut filling: Filling) {
        if !is_much(words(&filling.lies)) {
            return;
        }
        if !self.has_room(filling.kept()) {
            filling.there = None;
        }
        while filling.there.is_some() && self.kept() + filling.kept() > self.most {
            let oldest = self.known.iter().position(|(_, of)| of.there.is_some());
            self.known.remove(oldest.expect("some are old"));
        }
        if self.known.len() >= MOST_KNOWN {
            let goes = self.known.iter().position(|(last, of)| {
                self.is_old(*last) || of.there.is_none() && filling.there.is_some()
            });
            let Some(goes) = goes else {
                return;
            };
            self.known.remove(goes);
        }
        self.known.push((self.tick, filling));
    }

    /// Whether one of so many bytes can stay beside those that a pass has read a while ago or later. In the tick in which
    /// memory has run out none can, as it may take a while until what went is there again.
    pub(crate) fn has_room(&self, bytes: u64) -> bool {
        if self.has_run_out() {
            return false;
        }
        let stay = self.known.iter().filter(|(last, _)| !self.is_old(*last));
        stay.map(|(_, of)| of.kept()).sum::<u64>() + bytes <= self.most
    }

    /// Whether memory has run out in this tick.
    fn has_run_out(&self) -> bool {
        self.ran_out.is_some_and(|(tick, _)| tick == self.tick)
    }

    fn is_old(&self, last: u64) -> bool {
        last + A_WHILE < self.tick
    }

    /// How many bytes the buffers have that stay.
    pub(crate) fn kept(&self) -> u64 {
        self.known.iter().map(|(_, of)| of.kept()).sum()
    }

    /// The next tick begins, and others have so many bytes. Gives those that no pass has read for long: they are here no more.
    pub(crate) fn end_a_tick(&mut self, others: u64) -> Vec<Filling> {
        self.tick += 1;
        if self.ran_out.is_some_and(|(_, had)| others < had / 2) {
            (self.most, self.ran_out) = (MOST_KEPT, None);
        }
        let is_old = |(last, _): &mut (u64, Filling)| *last + LONG < self.tick;
        let old = self.known.extract_if(.., is_old);
        old.map(|(_, of)| of).collect()
    }

    /// Gives all of them: they are here no more.
    pub(crate) fn all(&mut self) -> Vec<Filling> {
        self.known.drain(..).map(|(_, of)| of).collect()
    }

    /// Gives all of them, as memory has run out where others have so many bytes. From now on half as much stays at most as did,
    /// until these have less than half: to try it again and again would hold up a show each time.
    pub(crate) fn give_up(&mut self, others: u64) -> Vec<Filling> {
        if !self.has_run_out() {
            self.most = self.kept() / 2;
            self.ran_out = Some((self.tick, others));
        }
        self.all()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

    use fugator::{Outcome, Program, Recording, Size, run, run_on};

    use super::{LONG, MOST_KEPT};
    use crate::gpu::{Gpu, Then, finds_no_memory};

    /// A program that knows these rasters, each of a mebibyte. Each texel of a kernel chooses between them, so that they have
    /// to lie in one buffer.
    fn over(kernels: &[&[&str]]) -> String {
        let kernels = kernels.iter().map(|rasters| {
            let (first, count) = (rasters[0], rasters.len());
            let reads = (0..count).map(|k| {
                format!(
                    " (texel (or-else (at all (mod (+ {k} p.px.x) {count})) {first})
                        (ivec2 (* 9 p.px.x) (+ t (* 9 p.px.y))) :edge :wrap)"
                )
            });
            let reads: String = reads.collect();
            let all = rasters.join(" ");
            format!(" (let [all [{all}]] (generate (pixels 16 8) (fn [p] (+ 0.25{reads}))))")
        });
        let kernels: String = kernels.collect();
        let stand = "abcd".chars().zip(1..).map(|(name, k)| {
            format!(
                " {name} (generate (pixels 512 512) (fn [p] (float (+ p.px.x (* {k} p.px.y)))))"
            )
        });
        let stand: String = stand.collect();
        format!("(let [t (+ (prev t 0) 1) even (= (mod t 2) 0){stand}] [{kernels}])")
    }

    fn program(text: &str) -> Program<'_> {
        Program {
            size: Size::Of(5, 3),
            ..Program::new(text)
        }
    }

    /// How many rasters of a mebibyte a tick copies at the end of so many.
    fn copies(gpu: &mut Gpu, text: &str) -> u64 {
        let [some, more] = [16, 19].map(|ticks| {
            // What a program before it has left would take room.
            gpu.card.standing().known.clear();
            let begun = gpu.copied();
            let ticks = Recording::ticks(ticks);
            assert_eq!(
                run_on(&program(text), &ticks, gpu),
                run(&program(text), &ticks)
            );
            gpu.copied() - begun
        });
        (more - some) / (3 << 20)
    }

    /// GPU-09: where work goes that was to fill a buffer, nothing is said to stand there.
    #[test]
    fn what_was_never_copied_does_not_stand() {
        let text = over(&[&["a", "(if even b c)"]]);
        for gpu in Gpu::all() {
            let kernels = Arc::new(AtomicU32::new(0));
            let asked = Arc::clone(&kernels);
            let forgets = move |gpu: &mut Gpu, kept| {
                // The first two ticks make the rasters.
                if asked.fetch_add(1, Relaxed) < 5 {
                    return Some(kept);
                }
                finds_no_memory(gpu);
                None
            };
            let ticks = Recording::ticks(12);
            let given = run_on(&program(&text), &ticks, &mut Then(gpu.unwrap(), forgets));
            assert_eq!(given, run(&program(&text), &ticks));
            assert_eq!(kernels.load(Relaxed), 5 + 10);
        }
    }

    /// Where there is no room for all, those stay that are there, in place of none.
    #[test]
    fn there_is_room_for_so_many() {
        let kernels: [&[&str]; 3] = [&["a", "b"], &["c", "d"], &["a", "b", "c", "d"]];
        for gpu in Gpu::all() {
            let mut gpu = gpu.unwrap();
            for (mebibytes, copied) in [(16, 0), (6, 4), (4, 2 + 4), (1, 2 + 2 + 4)] {
                let text = over(&kernels);
                gpu.card.standing().most = mebibytes << 20;
                assert_eq!(copies(&mut gpu, &text), copied, "{mebibytes} MiB");
            }
        }
    }

    /// Where memory runs out, all that stands goes, and less stays from then on.
    #[test]
    fn less_stays_where_memory_runs_out() {
        for gpu in Gpu::all() {
            let mut gpu = gpu.unwrap();
            let text = over(&[&["a", "b"], &["c", "d"]]);
            run_on(&program(&text), &Recording::ticks(4), &mut gpu);
            let kept = gpu.card.standing().kept();
            assert!((4 << 20..8 << 20).contains(&kept));
            gpu.card.let_go().unwrap();
            assert_eq!(gpu.card.standing().kept(), 0);
            assert_eq!(copies(&mut gpu, &text), 2);
            assert_eq!(gpu.card.standing().kept(), kept / 2);
            // Once others have let go of much, all that stands may stay again.
            let mut standing = gpu.card.standing();
            standing.give_up(8);
            for (others, most) in [(9, kept / 4), (4, kept / 4), (3, MOST_KEPT)] {
                standing.end_a_tick(others);
                assert_eq!(standing.most, most);
            }
        }
    }

    /// What no pass reads any more is given back.
    #[test]
    fn what_nobody_reads_goes() {
        let small = "(let [t (+ (prev t 0) 1)] (generate (rel 1.0) (fn [p] (+ p.uv.x (float t)))))";
        for gpu in Gpu::all() {
            let mut gpu = gpu.unwrap();
            assert_eq!(copies(&mut gpu, &over(&[&["a", "b"], &["c", "d"]])), 0);
            assert_eq!(gpu.card.standing().most, MOST_KEPT);
            for (ticks, stays) in [(LONG - 1, true), (2, false)] {
                let given = run_on(&program(small), &Recording::ticks(ticks as usize), &mut gpu);
                assert!(matches!(given, Outcome::Values { .. }), "{given:?}");
                assert_eq!(gpu.card.standing().kept() > 0, stays);
            }
            assert!(gpu.card.holds() < 1 << 20, "{} bytes", gpu.card.holds());
        }
    }
}
