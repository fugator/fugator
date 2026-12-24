//! A kernel computed on the CPU: the texels in blocks, each step for all texels of a block at once, and
//! the blocks on several threads.
//!
//! It gives the bits that [`Kernel::trace`] gives, which computes the same step by step and stays what
//! this is held against. Where it cannot say what a texel gives, it gives nothing at all, and the walk
//! through the graph computes the raster and says why the engine stops, if it does: where a texel needs
//! a number that is not finite, or what a reader without a value gives; and at more steps than a tick
//! may have. Never does a part of a raster come from here and the rest from there.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::Texels;
use crate::kernel::{Kernel, Kind, Outside, Raster, Scalar, Slice, Step};
use plan::{Plan, Register};
use registers::{Registers, Taken};

mod plan;
mod registers;
#[cfg(test)]
mod tests;

/// How many texels a block has. Its registers lie close enough to the processor that most kernels need
/// no memory beyond them.
const N: usize = 256;

/// One value for each lane of a block.
type Lanes<T> = [T; N];

/// How many texels a thread takes at once.
const PART: usize = 32 * N;

/// How many steps the texels of a tick make at most in blocks: some more than the walk makes
/// ([`Walk::more_steps`](super::Walk::more_steps)), of which one is worth many of these. Where the
/// blocks compute what no texel needs, it ends that.
pub(super) const MOST_STEPS: u64 = 1 << 34;

/// How many steps are worth a thread of its own: to start one takes as long as some ten thousand.
const WORTH_A_THREAD: u64 = 1 << 19;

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
struct Block<'a> {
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
    /// What is still to compute, the first part last.
    parts: Mutex<Vec<Part<'o>>>,
    /// How many steps may still be made.
    left: AtomicU64,
    /// The first texel of the first block that cannot say what its texels give, as far as one is known.
    /// No block behind it matters any more, but each one before it does: so the answer does not hang on
    /// which thread was faster.
    gives_up: AtomicUsize,
    /// What that block says instead.
    needed: Mutex<Needed>,
}

/// For each mark that the kernel asks for whether a texel has needed it.
type Needed = Vec<bool>;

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

/// The texels of a raster with these sides, for each value that the kernel gives. Where the walk has to
/// compute them, it says instead for each mark that the kernel asks for whether a texel has needed it, as
/// far as the texels were computed. The kernel makes about `made` steps for a texel, and all texels may
/// make no more than `left` of them together, from which those are taken that they made.
pub(super) fn texels(
    kernel: &Kernel,
    sides: &[u32],
    outside: Outside<'_>,
    (threads, made): (usize, u64),
    left: &mut u64,
) -> Result<Vec<Texels>, Needed> {
    let (gives, notes) = kernel.gives();
    debug_assert!(notes.is_empty(), "only the elements of a pool have notes");
    let rasters = outside.rasters.iter().map(Image::of);
    let Some(rasters) = rasters.collect::<Option<Vec<_>>>() else {
        return Err(vec![false; kernel.asks().len()]);
    };
    let outside = Around {
        values: outside.values,
        rasters: &rasters,
    };
    let plan = Plan::of(kernel, sides, outside);
    let count = sides.iter().map(|&side| side as usize).product();
    let mut given: Vec<Texels> = gives
        .iter()
        .map(|&step| match plan.registers[step].kind {
            Kind::Int => Texels::Int(vec![0; count]),
            Kind::Float => Texels::Float(vec![0.0; count]),
            Kind::Bool => Texels::Bool(vec![false; count]),
        })
        .collect();
    // What is the same in all texels is computed once, for all threads.
    let mut registers = Registers::of(&plan);
    let of_all = Block {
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
    let parts = in_parts(&mut given, count);
    let worth = made.saturating_mul(count as u64) / WORTH_A_THREAD + 1;
    let threads = threads.min(parts.len()).min(worth as usize);
    let shared = Shared {
        plan,
        leaves,
        parts: Mutex::new(parts),
        left: AtomicU64::new(*left),
        gives_up: AtomicUsize::new(usize::MAX),
        needed: Mutex::new(vec![false; kernel.asks().len()]),
    };
    // Where a texel needs what is not there yet, the raster is computed once more. So one block of each part
    // goes ahead: it finds most of what only one region of the raster needs.
    let ahead = !kernel.asks().is_empty();
    if ahead {
        let mut says: Option<Needed> = None;
        for part in open(&shared.parts).iter_mut().rev() {
            if let Err(needed) = shared.compute(part, 0, (sides, outside), &mut registers) {
                match &mut says {
                    Some(all) => all.iter_mut().zip(needed).for_each(|(all, of)| *all |= of),
                    None => says = Some(needed),
                }
            }
        }
        if let Some(needed) = says {
            *left = shared.left.into_inner();
            return Err(needed);
        }
    }
    let work = &|mut registers: Registers| {
        while let Some(mut part) = shared.next() {
            for at in (0..part.texels).step_by(N).skip(usize::from(ahead)) {
                let first = part.first + at;
                if shared.gives_up.load(Ordering::Relaxed) < first {
                    return;
                }
                let computed = shared.compute(&mut part, at, (sides, outside), &mut registers);
                if let Err(needed) = computed {
                    shared.give_up(first, needed);
                    return;
                }
            }
        }
    };
    std::thread::scope(|scope| {
        for _ in 1..threads {
            let registers = registers.clone();
            // Without that thread the others do its work.
            let _ = std::thread::Builder::new().spawn_scoped(scope, move || work(registers));
        }
        work(registers);
    });
    *left = shared.left.into_inner();
    match shared.gives_up.into_inner() {
        usize::MAX => Ok(given),
        _ => Err(open(&shared.needed).clone()),
    }
}

/// The parts of a raster of so many texels, the first one last, so that it is taken first.
fn in_parts(given: &mut [Texels], count: usize) -> Vec<Part<'_>> {
    let parts = (0..count).step_by(PART).map(|first| Part {
        first,
        texels: PART.min(count - first),
        to: Vec::new(),
    });
    let mut parts: Vec<Part<'_>> = parts.collect();
    for given in given {
        let mut parts = parts.iter_mut();
        let mut add = |of| {
            let part = parts.next().expect("each value has as many texels");
            part.to.push(of);
        };
        match given {
            Texels::Int(of) => of.chunks_mut(PART).for_each(|of| add(Place::Int(of))),
            Texels::Float(of) => of.chunks_mut(PART).for_each(|of| add(Place::Float(of))),
            Texels::Bool(of) => of.chunks_mut(PART).for_each(|of| add(Place::Bool(of))),
            Texels::Others(_) => unreachable!("a kernel gives numbers and Bool"),
        }
    }
    parts.reverse();
    parts
}

fn open<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<'o> Shared<'o, '_> {
    fn next(&self) -> Option<Part<'o>> {
        open(&self.parts).pop()
    }

    /// Computes the block of the part that begins with this texel of it, or says that this does not tell
    /// what each of its texels gives.
    fn compute(
        &self,
        part: &mut Part<'_>,
        at: usize,
        (sides, outside): (&[u32], Around<'_>),
        registers: &mut Registers,
    ) -> Result<(), Needed> {
        let block = Block {
            sides,
            outside,
            first: part.first + at,
            lanes: N.min(part.texels - at),
        };
        block.compute(self, registers)?;
        let (gives, _) = self.plan.kernel.gives();
        for (to, &step) in part.to.iter_mut().zip(gives) {
            to.put(at, block.lanes, self.plan.registers[step], registers);
        }
        Ok(())
    }

    /// The block with this first texel cannot say what its texels give.
    fn give_up(&self, first: usize, says: Needed) {
        let mut needed = open(&self.needed);
        if first < self.gives_up.fetch_min(first, Ordering::Relaxed) {
            *needed = says;
        }
    }

    /// Takes so many steps from those that may be made, if there are as many.
    fn make(&self, steps: u64) -> Result<(), Needed> {
        let left = |left: u64| left.checked_sub(steps);
        let taken = self
            .left
            .try_update(Ordering::Relaxed, Ordering::Relaxed, left);
        match taken {
            Ok(_) => Ok(()),
            Err(_) => Err(vec![false; self.plan.kernel.asks().len()]),
        }
    }
}

impl Place<'_> {
    /// Takes over so many lanes of a register, from this texel of its part on.
    fn put(&mut self, at: usize, lanes: usize, from: Register, registers: &Registers) {
        let to = at..at + lanes;
        match self {
            Place::Int(of) => of[to].copy_from_slice(&registers.ints[from.number][..lanes]),
            Place::Float(of) => of[to].copy_from_slice(&registers.floats[from.number][..lanes]),
            Place::Bool(of) => of[to].copy_from_slice(&registers.bools[from.number][..lanes]),
        }
    }
}

/// A loop in which some lanes of a block make a round.
struct Open {
    running: Lanes<bool>,
}

/// Which lanes a guard lets pass, and whether there are any.
type Pass = (Lanes<bool>, bool);

impl<'a> Block<'a> {
    /// Gives each texel of the block what stands here for its number in this direction: they go along the
    /// rows and then the layers (RASTER-10).
    fn along<T: Copy>(&self, direction: usize, these: &[T], to: &mut Lanes<T>) {
        let before = self.sides[..direction].iter();
        // So many texels have one number, one after another.
        let alike: usize = before.map(|&side| side as usize).product();
        let mut lane = 0;
        while lane < self.lanes {
            let texel = self.first + lane;
            let number = texel / alike % these.len();
            let here = &mut to[lane..self.lanes];
            lane += match direction {
                0 => {
                    let row = here.iter_mut().zip(&these[number..]);
                    row.map(|(to, &of)| *to = of).count()
                }
                _ => {
                    let here = here.iter_mut().take(alike - texel % alike);
                    here.map(|to| *to = these[number]).count()
                }
            };
        }
    }

    /// Computes the block, or says that this does not tell what each of its texels gives.
    fn compute(&self, shared: &Shared<'_, '_>, registers: &mut Registers) -> Result<(), Needed> {
        let plan = &shared.plan;
        let steps = plan.kernel.steps();
        let mut all = [false; N];
        all[..self.lanes].fill(true);
        let mut passes: Vec<Pass> = vec![(all, true); plan.guards.len()];
        let mut loops: Vec<Open> = Vec::new();
        // Whether no texel can need a number that is not finite, or a mark.
        let mut is_sure = true;
        let (mut at, mut made) = (0, 0);
        while at < steps.len() {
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
                }
                Step::While(begin, condition) => {
                    let holds = &registers.bools[plan.registers[*condition].number];
                    let around = loops.last_mut().expect("it stands in its loop");
                    around.running = both(&around.running, holds);
                    if !around.running.contains(&true) {
                        loops.pop();
                        at = plan.ends[*begin];
                    }
                }
                Step::Next(begin, values) => {
                    // The value of a state can be another state: all are taken before one is put.
                    let values = values.iter().map(|&of| registers.take(plan.registers[of]));
                    let values: Vec<Taken> = values.collect();
                    let running = &loops.last().expect("it stands in its loop").running;
                    for (&state, value) in plan.states[*begin].iter().zip(&values) {
                        registers.put(state, value, running);
                    }
                    shared.make(std::mem::take(&mut made))?;
                    at = *begin;
                }
                Step::State(..) | Step::After(..) | Step::With(..) | Step::Give(..) => {}
                _ if !any => {}
                _ if plan.same[at] => is_sure &= !shared.leaves[at],
                _ => {
                    made += N as u64;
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
        match is_sure {
            true => Ok(()),
            false => self.have_what_they_need(&shared.plan, registers),
        }
    }

    /// Says where not each texel has what it needs: numbers that are finite, and no mark.
    fn have_what_they_need(&self, plan: &Plan<'_>, registers: &Registers) -> Result<(), Needed> {
        let (are_finite, marks) = if plan.has_loops {
            // What a round needed is gone.
            let texels = self.first..self.first + self.lanes;
            let rasters: Vec<Raster<'_>> = self.outside.rasters.iter().map(Image::raster).collect();
            let outside = Outside {
                values: self.outside.values,
                rasters: &rasters,
            };
            let traced = plan.kernel.trace(self.sides, outside, texels);
            (!traced.not_finite.contains(&true), traced.given.needed)
        } else {
            let needed = plan.needed(self.lanes, |of| &registers.bools[of.number]);
            let mut rounds = (0..needed.len()).filter(|&step| plan.rounds[step]);
            let are_finite =
                rounds.all(|step| registers.are_finite(plan.registers[step], &needed[step]));
            let marks = plan.kernel.asks().iter();
            let marks = marks.map(|&mark| needed[mark].contains(&true));
            (are_finite, marks.collect())
        };
        match are_finite && !marks.contains(&true) {
            true => Ok(()),
            false => Err(marks),
        }
    }
}

fn both(a: &Lanes<bool>, b: &Lanes<bool>) -> Lanes<bool> {
    let mut both = *a;
    both.iter_mut().zip(b).for_each(|(both, b)| *both &= b);
    both
}
