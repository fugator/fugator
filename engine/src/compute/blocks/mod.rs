//! A kernel computed on the CPU: the texels in blocks, each step for all texels of a block at once, and
//! the blocks on several threads.
//!
//! It gives the bits that [`Kernel::trace`] gives, which computes the same step by step and stays what
//! this is held against. Where it cannot say what a texel gives, it gives nothing at all, and the walk
//! through the graph computes the raster and says why the engine stops, if it does: where a texel needs
//! a number that is not finite, or what a reader without a value gives; and at more steps than a tick
//! may have. Never does a part of a raster come from here and the rest from there.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use super::trace::Guesses;
use crate::column::Data;
use crate::kernel::{Kernel, Kind, Outside, Raster, Scalar, Slice, Step};
use crate::op::Op;
use crate::row::Row;
use plan::{Plan, Register};
use queue::{Queue, Turn, Unsure};
use registers::{Registers, Taken};

mod plan;
mod queue;
mod registers;
#[cfg(test)]
mod tests;

/// How many texels a block of a raster has. Its registers lie close enough to the processor that most kernels
/// need no memory beyond them. One that is all there is, such as what a loop gives, is a block of its own.
const MANY: usize = 256;

/// One value for each of the `N` lanes of a block.
type Lanes<T, const N: usize> = [T; N];

/// How many texels a thread takes at once at most.
const PART: usize = 32 * MANY;

/// How many steps the texels of a tick make at most in blocks: some more than the walk makes
/// ([`Walk::more_steps`](super::Walk::more_steps)), of which one is worth many of these. Where the
/// blocks compute what no texel needs, it ends that.
pub(super) const MOST_STEPS: u64 = 1 << 34;

/// How many of these steps one of a block counts as at least, however few texels the block has: it takes that
/// long to begin it.
const TO_BEGIN: usize = 64;

/// How many of these steps it is to go past one that computes nothing for a block.
const PASSING: u64 = 16;

/// How many of these steps one is worth that [`Kernel::trace`] makes.
const TRACED: u64 = 16;

/// How many steps the blocks make for each one of [`Kernel::trace`], where that shall take little time beside
/// the walk, whose steps take about as long.
const FOR_A_TRACED: u64 = 16;

/// How many steps it is to read a texel of another raster: it can lie anywhere in the memory.
const READING: u64 = 8;

/// As how many steps one of a round counts that a block of a single texel makes: a loop of few texels is computed for
/// each of them alone in less time than in a block of many.
const ALONE: u64 = 32;

/// How many steps are worth a thread of its own: to start one takes as long as some ten thousand.
const WORTH_A_THREAD: u64 = 1 << 19;

/// How many steps one is that calls a function which is rounded once: it computes with far more than its bits.
const ROUNDED_ONCE: usize = 64;

/// As how many steps those of a kernel count for one texel, for the time that they take.
pub(super) fn as_long_as(kernel: &Kernel) -> usize {
    let is_rounded_once =
        |step: &&Step| matches!(step, Step::Call(Op::Library(head), _) if head.is_rounded_once());
    let rounded_once = kernel.steps().iter().filter(is_rounded_once).count();
    kernel.steps().len() + ROUNDED_ONCE * rounded_once
}

/// What a kernel takes from outside ([`Outside`]), all of it on the CPU, where several threads can read it.
#[derive(Clone, Copy)]
struct Around<'a> {
    values: &'a [Scalar],
    rasters: &'a [Image<'a>],
}

#[derive(Clone, Copy)]
struct Image<'a> {
    sides: &'a [u32],
    texels: Here<'a>,
}

/// The texels of a raster.
#[derive(Clone, Copy)]
enum Here<'a> {
    Int(&'a [i32]),
    Float(&'a [f32]),
    Bool(&'a [bool]),
}

impl<'a> Image<'a> {
    /// None where the texels lie on a device.
    fn of(raster: &Raster<'a>) -> Option<Image<'a>> {
        let texels = match raster.texels {
            Slice::Int(texels) => Here::Int(texels),
            Slice::Float(texels) => Here::Float(texels),
            Slice::Bool(texels) => Here::Bool(texels),
            Slice::There(_) => return None,
        };
        Some(Image {
            sides: raster.sides,
            texels,
        })
    }

    fn raster(&self) -> Raster<'a> {
        Raster {
            sides: self.sides,
            texels: match self.texels {
                Here::Int(texels) => Slice::Int(texels),
                Here::Float(texels) => Slice::Float(texels),
                Here::Bool(texels) => Slice::Bool(texels),
            },
        }
    }
}

/// The texels that are computed at once.
struct Block<'a, const N: usize> {
    sides: &'a [u32],
    outside: Around<'a>,
    /// The number of the first one, and how many they are.
    first: usize,
    lanes: usize,
}

/// What the threads have in common.
struct Shared<'o, 'k> {
    plan: Plan<'k>,
    /// The steps that give the same in all texels, but no finite number.
    leaves: Vec<bool>,
    queue: Mutex<Queue<'o>>,
    /// Tells threads that wait for the blocks of others to look at the queue again.
    has_more: Condvar,
    /// As in [`How`].
    traces_all: bool,
    /// How many steps may still be made.
    left: AtomicU64,
    /// As in [`How`].
    idle: Option<AtomicU64>,
    /// Whether a block has said [`Refused::Never`].
    never: AtomicBool,
    /// What the blocks need. One that needs something keeps none of the others from being computed, so that
    /// neither this nor how many steps they make hangs on which thread is faster.
    needed: Mutex<Needed>,
}

/// For each mark that the kernel asks for the first texel of the first block that needs it, as far as one
/// does.
type Needed = Vec<Option<usize>>;

/// Why there are no texels.
#[derive(Debug)]
pub(super) enum Refused {
    /// Some texels surely need these marks ([`Kernel::trace_with`]).
    Needs(Needed),
    /// A texel surely needs a number that is not finite, or together they make more steps than they may.
    Never,
}

/// Where a thread panics, the others end too: they would wait for its block.
struct EndOfAll<'a, 'o, 'k>(&'a Shared<'o, 'k>);

impl Drop for EndOfAll<'_, '_, '_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.never.store(true, Ordering::Relaxed);
            self.0.tell_all(open(&self.0.queue));
        }
    }
}

/// So many texels that one thread takes them at once ([`PART`]).
struct Part<'o> {
    first: usize,
    texels: usize,
    /// Where what they give goes, for each value that the kernel gives.
    to: Vec<Place<'o>>,
}

enum Place<'o> {
    Int(&'o mut [i32]),
    Float(&'o mut [f32]),
    Bool(&'o mut [bool]),
}

/// The middle of this texel in a direction of so many, between 0 and 1 (RASTER-11).
pub(super) fn middle(texel: u32, side: u32) -> f32 {
    // Both numbers are exact in binary64, and their quotient rounded there lies on the same side of
    // every middle between two binary32 as before: it is so near to none, as both are below 2^27.
    ((2.0 * f64::from(texel) + 1.0) / (2.0 * f64::from(side))) as f32
}

/// How the blocks compute a raster.
#[derive(Clone, Copy)]
pub(super) struct How {
    /// How many threads there are at most.
    pub(super) threads: usize,
    /// How many steps the kernel makes about for a texel.
    pub(super) made: u64,
    /// Whether it may take long to find out what a texel needs, or the walk goes on then.
    pub(super) traces_all: bool,
    /// How many steps the rounds of its loops may make at most beyond those that they took if each texel that is
    /// still in a loop was computed alone. None: as many as they do.
    pub(super) idle: Option<u64>,
}

/// The texels of a raster with these sides, for each value that the kernel gives. All texels may make no more
/// than `left` steps together, from which those are taken that they made.
pub(super) fn texels(
    kernel: &Kernel,
    sides: &[u32],
    outside: Outside<'_>,
    how: How,
    left: &mut u64,
) -> Result<Vec<Data>, Refused> {
    #[cfg(test)]
    tests::look(kernel, sides, outside);
    match sides.iter().max() {
        Some(1) => in_blocks::<1>(kernel, sides, outside, how, left),
        _ => in_blocks::<MANY>(kernel, sides, outside, how, left),
    }
}

/// The same with so many texels in a block.
fn in_blocks<const N: usize>(
    kernel: &Kernel,
    sides: &[u32],
    outside: Outside<'_>,
    how: How,
    left: &mut u64,
) -> Result<Vec<Data>, Refused> {
    let (gives, notes) = kernel.gives();
    let rasters = outside.rasters.iter().map(Image::of);
    let Some(rasters) = rasters.collect::<Option<Vec<_>>>() else {
        return Err(Refused::Never);
    };
    let outside = Around {
        values: outside.values,
        rasters: &rasters,
    };
    let plan = Plan::of(kernel, sides, outside);
    // Which texels need a mark that not all of them need, no one knows once a round is gone.
    if plan.has_loops && plan.to_note > 0 {
        return Err(Refused::Never);
    }
    let count = sides.iter().map(|&side| side as usize).product();
    let any = |kind: Kind| match kind {
        Kind::Int => Data::Int(Row::any(0, count)),
        Kind::Float => Data::Float(Row::any(0.0, count)),
        Kind::Bool => Data::Bool(Row::any(false, count)),
    };
    let of_step = |&step: &usize| any(plan.registers[step].kind);
    let mut given: Vec<Data> = gives.iter().map(of_step).collect();
    for note in notes {
        given.push(any(Kind::Bool));
        given.extend(note.gives.iter().map(of_step));
    }
    // What is the same in all texels is computed once, for all threads.
    let mut registers = Registers::<N>::of(&plan);
    let of_all = Block::<N> {
        sides,
        outside,
        first: 0,
        lanes: 0,
    };
    let mut leaves = vec![false; kernel.steps().len()];
    for step in (0..leaves.len()).filter(|&step| plan.same[step]) {
        registers.compute(&plan, step, &of_all);
        leaves[step] = plan.rounds[step] && !registers.are_finite(plan.registers[step], &[true; N]);
    }
    let steps = kernel.steps().len();
    let as_long_as = as_long_as(kernel) as u64;
    let made = how.made.saturating_mul(as_long_as) / steps as u64;
    let worth = (made.saturating_mul(count as u64) / WORTH_A_THREAD + 1) as usize;
    // Several threads shall end at about the same time.
    let part = match worth {
        1 => PART,
        _ => count / worth.saturating_mul(4),
    };
    // One block of each goes ahead if the kernel asks for marks.
    let marks = kernel.asks().len();
    let least = if marks > 0 { 8 * MANY } else { MANY };
    let part = part.next_multiple_of(MANY).clamp(least, PART);
    let parts = in_parts(&mut given, count, part);
    let threads = how.threads.min(parts.len()).min(worth);
    let queue = Queue::of(parts, marks, plan.has_loops);
    let shared = Shared {
        plan,
        leaves,
        traces_all: how.traces_all,
        queue: Mutex::new(queue),
        has_more: Condvar::new(),
        left: AtomicU64::new(*left),
        idle: how.idle.map(AtomicU64::new),
        never: AtomicBool::new(false),
        needed: Mutex::new(vec![None; marks]),
    };
    let around = (sides, outside);
    // Often the first blocks find all that is missing, before another thread would have begun.
    while open(&shared.queue).has_few_ahead() && shared.turn(around, &mut registers) {}
    if open(&shared.queue).goes_on() {
        let work = &|mut registers: Registers<N>| {
            let _all_end = EndOfAll(&shared);
            while shared.turn(around, &mut registers) {}
        };
        std::thread::scope(|scope| {
            for _ in 1..threads {
                let registers = registers.clone();
                // Without that thread the others do its work.
                let _ = std::thread::Builder::new().spawn_scoped(scope, move || work(registers));
            }
            work(registers);
        });
    }
    *left = shared.left.load(Ordering::Relaxed);
    let needs_something = shared.needs_something();
    match shared.never.into_inner() {
        true => Err(Refused::Never),
        false if needs_something => Err(Refused::Needs(open(&shared.needed).clone())),
        false => Ok(given),
    }
}

/// The parts of a raster of so many texels, each of so many, the first one last, so that it is taken first.
fn in_parts(given: &mut [Data], count: usize, part: usize) -> Vec<Part<'_>> {
    let parts = (0..count).step_by(part).map(|first| Part {
        first,
        texels: part.min(count - first),
        to: Vec::new(),
    });
    let mut parts: Vec<Part<'_>> = parts.collect();
    for given in given {
        let mut parts = parts.iter_mut();
        let mut add = |of| {
            let next = parts.next().expect("each value has as many texels");
            next.to.push(of);
        };
        match given {
            Data::Int(of) => of.chunks_mut(part).for_each(|of| add(Place::Int(of))),
            Data::Float(of) => of.chunks_mut(part).for_each(|of| add(Place::Float(of))),
            Data::Bool(of) => of.chunks_mut(part).for_each(|of| add(Place::Bool(of))),
            _ => unreachable!("a kernel gives numbers and Bool"),
        }
    }
    parts.reverse();
    parts
}

fn open<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<'o> Shared<'o, '_> {
    /// Computes some blocks. Whether there may be more, and whether it still matters what their texels give.
    fn turn<const N: usize>(
        &self,
        around: (&[u32], Around<'_>),
        registers: &mut Registers<N>,
    ) -> bool {
        let mut queue = open(&self.queue);
        let turn = loop {
            if self.never.load(Ordering::Relaxed) {
                return false;
            }
            match queue.next() {
                // Blocks with loops take so long that it is worth to sleep.
                Turn::Wait if self.plan.has_loops => {
                    let woken = self.has_more.wait(queue);
                    queue = woken.unwrap_or_else(PoisonError::into_inner);
                }
                turn => break turn,
            }
        };
        drop(queue);
        match turn {
            Turn::Ahead(mut part) => {
                let unsure = self.go(&mut part, 0, around, registers);
                let mut queue = open(&self.queue);
                queue.give_back(part, unsure, self.found());
                self.tell_all(queue);
            }
            Turn::Look(unsure) => {
                self.has_what_it_needs::<N>(unsure, around);
                let mut queue = open(&self.queue);
                queue.has_looked(self.found());
                self.tell_all(queue);
            }
            Turn::Rest(mut part, from) => {
                let mut unsure = (from..part.texels.div_ceil(N))
                    .filter_map(|block| self.go(&mut part, block, around, registers));
                // To say that takes far longer than to compute the blocks.
                unsure.all(|unsure| self.has_what_it_needs::<N>(unsure, around));
            }
            Turn::Wait => std::thread::yield_now(),
            Turn::End => return false,
        }
        true
    }

    /// Lets the threads go on that wait for what has changed in the queue, or for the end.
    fn tell_all(&self, queue: MutexGuard<'_, Queue<'o>>) {
        drop(queue);
        self.has_more.notify_all();
    }

    fn needs_something(&self) -> bool {
        self.found() > 0
    }

    /// How many marks a texel needs.
    fn found(&self) -> usize {
        open(&self.needed).iter().flatten().count()
    }

    /// Computes this block of the part, by its number in it. If it may have needed what is not there, it is given back.
    fn go<const N: usize>(
        &self,
        part: &mut Part<'_>,
        block: usize,
        (sides, outside): (&[u32], Around<'_>),
        registers: &mut Registers<N>,
    ) -> Option<Unsure> {
        if self.never.load(Ordering::Relaxed) {
            return None;
        }
        let at = block * N;
        let (first, lanes) = (part.first + at, N.min(part.texels - at));
        let block = Block {
            sides,
            outside,
            first,
            lanes,
        };
        let unsure = block.compute(self, registers);
        let unsure = unsure.map_err(|refused| self.refuse(refused)).ok()?;
        self.give(part, at, lanes, registers);
        unsure.map(|made| Unsure { first, lanes, made })
    }

    /// Whether a block that is computed had all that its texels need.
    fn has_what_it_needs<const N: usize>(
        &self,
        of: Unsure,
        (sides, outside): (&[u32], Around<'_>),
    ) -> bool {
        let block = Block::<N> {
            sides,
            outside,
            first: of.first,
            lanes: of.lanes,
        };
        let traced = block.traced(self, of.made);
        traced.map_err(|refused| self.refuse(refused)).is_ok()
    }

    /// Writes down why a block cannot give what it has computed.
    fn refuse(&self, refused: Refused) {
        match refused {
            Refused::Never => self.never.store(true, Ordering::Relaxed),
            Refused::Needs(marks) => {
                for (all, of) in open(&self.needed).iter_mut().zip(marks) {
                    *all = [*all, of].into_iter().flatten().min();
                }
            }
        }
    }

    /// Takes over what a block gives, from this texel of the part on.
    fn give<const N: usize>(
        &self,
        part: &mut Part<'_>,
        at: usize,
        lanes: usize,
        registers: &Registers<N>,
    ) {
        let plan = &self.plan;
        let (gives, notes) = plan.kernel.gives();
        let (values, noted) = part.to.split_at_mut(gives.len());
        for (to, &step) in values.iter_mut().zip(gives) {
            to.put(at, lanes, plan.registers[step], registers);
        }
        let mut noted = noted.iter_mut();
        for (note, needed) in notes.iter().zip(plan.noted(lanes, registers)) {
            let by_all = !needed[..lanes].contains(&false);
            let mut next = || noted.next().expect("each value has its place");
            if let Place::Bool(to) = next() {
                to[at..at + lanes].copy_from_slice(&needed[..lanes]);
            }
            for &step in &note.gives {
                let to = next();
                to.put(at, lanes, plan.registers[step], registers);
                if !by_all {
                    to.clear_without(at, &needed[..lanes]);
                }
            }
        }
    }

    /// Takes so many steps from those that may be made. Where there are not as many, none is left for the
    /// other rasters of the tick either, whichever block came last.
    fn make(&self, steps: u64) -> Result<(), Refused> {
        take(&self.left, steps)
    }
}

/// Takes so many steps from these, or all if there are not as many.
fn take(from: &AtomicU64, steps: u64) -> Result<(), Refused> {
    let order = Ordering::Relaxed;
    let before = from.update(order, order, |left| left.saturating_sub(steps));
    match before >= steps {
        true => Ok(()),
        false => Err(Refused::Never),
    }
}

/// How many steps more the rounds of a block have made than its texels took alone ([`How::idle`]).
#[derive(Default)]
struct Idle {
    now: i64,
    /// The most it ever was: rounds in which many texels are pay for later ones with few.
    most: i64,
}

impl Idle {
    /// Counts a round of so many steps, in which so many of `N` texels are. What it comes to does not hang on which
    /// block is faster.
    fn round<const N: usize>(
        &mut self,
        from: &AtomicU64,
        steps: u64,
        running: &Lanes<bool, N>,
    ) -> Result<(), Refused> {
        let texels = running.iter().filter(|&&is_in| is_in).count() as u64;
        let alone = steps * texels * ALONE.min(N as u64) / N as u64;
        self.now += steps as i64 - alone as i64;
        let more = self.now - self.most;
        if more <= 0 {
            return Ok(());
        }
        self.most = self.now;
        take(from, more as u64)
    }
}

impl Place<'_> {
    /// Takes over so many lanes of a register, from this texel of its part on.
    fn put<const N: usize>(
        &mut self,
        at: usize,
        lanes: usize,
        from: Register,
        registers: &Registers<N>,
    ) {
        let to = at..at + lanes;
        match self {
            Place::Int(of) => of[to].copy_from_slice(&registers.ints[from.number][..lanes]),
            Place::Float(of) => of[to].copy_from_slice(&registers.floats[from.number][..lanes]),
            Place::Bool(of) => of[to].copy_from_slice(&registers.bools[from.number][..lanes]),
        }
    }

    /// Puts a 0 or a `false` where these say no, from this texel of its part on.
    fn clear_without(&mut self, at: usize, on: &[bool]) {
        fn clear<T: Copy>(of: &mut [T], on: &[bool], nothing: T) {
            for (of, &on) in of.iter_mut().zip(on) {
                *of = if on { *of } else { nothing };
            }
        }
        match self {
            Place::Int(of) => clear(&mut of[at..], on, 0),
            Place::Float(of) => clear(&mut of[at..], on, 0.0),
            Place::Bool(of) => clear(&mut of[at..], on, false),
        }
    }
}

/// A loop in which some lanes of a block make a round.
struct Open<const N: usize> {
    running: Lanes<bool, N>,
}

/// Which lanes a guard lets pass, and whether there are any.
type Pass<const N: usize> = (Lanes<bool, N>, bool);

impl<'a, const N: usize> Block<'a, N> {
    /// Goes through the lanes whose texels lie one after another in this direction, or have one number there:
    /// `put` gets that of the first one. They go along the rows and then the layers (RASTER-10).
    fn along<T>(&self, direction: usize, to: &mut Lanes<T, N>, mut put: impl FnMut(u32, &mut [T])) {
        let before = self.sides[..direction].iter();
        // So many texels have one number, one after another.
        let alike: usize = before.map(|&side| side as usize).product();
        let side = self.sides[direction] as usize;
        let mut lane = 0;
        while lane < self.lanes {
            let texel = self.first + lane;
            let number = texel / alike % side;
            let more = match direction {
                0 => side - number,
                _ => alike - texel % alike,
            };
            let next = self.lanes.min(lane + more);
            put(number as u32, &mut to[lane..next]);
            lane = next;
        }
    }

    /// Computes the block, if that tells what each of its texels gives. With loops it may not tell whether they have all
    /// that they need: then this gives how many steps each has made, and [`Block::traced`] says it.
    fn compute(
        &self,
        shared: &Shared<'_, '_>,
        registers: &mut Registers<N>,
    ) -> Result<Option<u64>, Refused> {
        let plan = &shared.plan;
        let steps = plan.kernel.steps();
        let mut all = [false; N];
        all[..self.lanes].fill(true);
        let mut passes: Vec<Pass<N>> = vec![(all, true); plan.guards.len()];
        let mut loops: Vec<Open<N>> = Vec::new();
        // Whether no texel can need a number that is not finite, or a mark.
        let mut is_sure = true;
        let step = N.max(TO_BEGIN) as u64;
        let (mut at, mut before) = (0, 0);
        // To say which texels need its marks takes about as long as to compute them.
        let mut made = plan.to_note as u64 * step;
        // How many of them came before the round that is computed.
        let (mut idle, mut earlier) = (Idle::default(), 0);
        while at < steps.len() {
            made += PASSING;
            let (pass, any) = &passes[plan.guard[at]];
            match &steps[at] {
                Step::Loop(_) if !any => at = plan.ends[at],
                Step::Loop(first) => {
                    let running = match loops.last() {
                        Some(around) => both(&around.running, pass),
                        None => *pass,
                    };
                    for (&state, &value) in plan.states[at].iter().zip(first) {
                        let value = registers.take(plan.registers[value]);
                        registers.put(state, &value, &running);
                    }
                    loops.push(Open { running });
                    earlier = made;
                }
                Step::While(begin, condition) => {
                    let holds = &registers.bools[plan.registers[*condition].number];
                    let around = loops.last_mut().expect("it stands in its loop");
                    around.running = both(&around.running, holds);
                    if !around.running.contains(&true) {
                        loops.pop();
                        at = plan.ends[*begin];
                        earlier = made;
                    }
                }
                Step::Next(begin, _) => {
                    let running = &loops.last().expect("it stands in its loop").running;
                    // The value of a state can be another state: all are taken before one is put.
                    let updates = plan.updates[at].iter().filter_map(|update| {
                        let on = match update.under {
                            Some((condition, holding)) => {
                                let holds = &registers.bools[plan.registers[condition].number];
                                both(running, &holds.map(|holds| holds == holding))
                            }
                            None => *running,
                        };
                        let value = || registers.take(update.value);
                        on.contains(&true).then(|| (update.state, value(), on))
                    });
                    let updates: Vec<(Register, Taken<N>, Lanes<bool, N>)> = updates.collect();
                    for (state, value, on) in &updates {
                        registers.put(*state, value, on);
                    }
                    if let Some(of_all) = &shared.idle {
                        idle.round(of_all, made - earlier, running)?;
                    }
                    shared.make(made)?;
                    before += std::mem::take(&mut made);
                    earlier = 0;
                    at = *begin;
                }
                Step::State(..) | Step::After(..) | Step::With(..) | Step::Give(..) => {}
                _ if !any && plan.known[at].is_empty() => {
                    at = plan.behind[at];
                    continue;
                }
                _ if !any => {}
                _ if plan.is_told[at] => {}
                _ if plan.same[at] => is_sure &= !shared.leaves[at],
                _ => {
                    made += match steps[at] {
                        Step::Read(_) => READING * step,
                        _ => step,
                    };
                    registers.compute(plan, at, self);
                    if plan.shows[at] && is_sure {
                        let on = loops.last().map_or(*pass, |of| both(&of.running, pass));
                        is_sure = registers.are_finite(plan.registers[at], &on);
                    }
                }
            }
            if plan.takes_a_mark[at] && is_sure {
                let on = loops.last().map_or(*pass, |of| both(&of.running, pass));
                is_sure = !on.contains(&true);
            }
            for &guard in &plan.known[at] {
                let of = &plan.guards[guard];
                let holds = &registers.bools[plan.registers[of.condition].number];
                let mut pass = passes[of.around].0;
                if let Some(around) = loops.last() {
                    pass = both(&around.running, &pass);
                }
                for (pass, &holds) in pass.iter_mut().zip(holds) {
                    *pass &= holds == of.holding;
                }
                passes[guard] = (pass, pass.contains(&true));
            }
            at += 1;
        }
        shared.make(made)?;
        if is_sure {
            return Ok(None);
        }
        // What a round needed is gone.
        if plan.has_loops {
            return Ok(Some((before + made) / step));
        }
        self.have_what_they_need(plan, registers).map(|()| None)
    }

    /// Says whether each texel has what it needs, numbers that are finite and no mark, by computing them once
    /// more, step by step, after the block has made about so many steps.
    fn traced(&self, shared: &Shared<'_, '_>, made: u64) -> Result<(), Refused> {
        let kernel = shared.plan.kernel;
        let texels = self.first..self.first + self.lanes;
        let rasters: Vec<Raster<'_>> = self.outside.rasters.iter().map(Image::raster).collect();
        let outside = Outside {
            values: self.outside.values,
            rasters: &rasters,
        };
        let guesses = Guesses {
            marks: kernel.asks(),
            briefly: true,
        };
        // A few rounds it makes in any case.
        let least = 4 * kernel.steps().len() as u64;
        let mut left = match shared.traces_all {
            true => u64::MAX,
            false => least.max(made / FOR_A_TRACED),
        };
        let make = |steps: u64| {
            let is_enough = left < steps;
            left = left.saturating_sub(steps);
            !is_enough && shared.make(steps * TRACED * N.max(TO_BEGIN) as u64).is_ok()
        };
        let traced = kernel.trace_with(guesses, self.sides, outside, texels, make);
        let traced = traced.ok_or(Refused::Never)?;
        self.say(!traced.not_finite.contains(&true), traced.given.needed)
    }

    /// The same for a kernel without loops, whose values are all there.
    fn have_what_they_need(
        &self,
        plan: &Plan<'_>,
        registers: &Registers<N>,
    ) -> Result<(), Refused> {
        let holds = |of: Register| &registers.bools[of.number];
        let guessed = plan.guessed(holds);
        let needed = plan.needed(self.lanes, &guessed, holds);
        let mut rounds = (0..needed.len()).filter(|&step| plan.rounds[step]);
        let are_finite = rounds.all(|step| {
            let on = without(&needed[step], &guessed[step]);
            registers.are_finite(plan.registers[step], &on)
        });
        let marks = plan.kernel.asks().iter();
        let marks = marks.map(|&mark| needed[mark].contains(&true));
        self.say(are_finite, marks.collect())
    }

    fn say(&self, are_finite: bool, marks: Vec<bool>) -> Result<(), Refused> {
        let needs = marks.contains(&true);
        let marks = marks.into_iter().map(|of| of.then_some(self.first));
        match are_finite {
            true if needs => Err(Refused::Needs(marks.collect())),
            true => Ok(()),
            false => Err(Refused::Never),
        }
    }
}

fn both<const N: usize>(a: &Lanes<bool, N>, b: &Lanes<bool, N>) -> Lanes<bool, N> {
    let mut both = *a;
    both.iter_mut().zip(b).for_each(|(both, b)| *both &= b);
    both
}

/// The first ones without the others, of which there may be none at all.
fn without<const N: usize>(
    a: &Lanes<bool, N>,
    less: &Option<Box<Lanes<bool, N>>>,
) -> Lanes<bool, N> {
    match less {
        Some(less) => both(a, &less.map(|less| !less)),
        None => *a,
    }
}
