//! A kernel as a list of small steps for one value ([`super::small`]), which one after the other computes: the ticks and
//! the samples of an island ([`super::samples`]), and a long loop of the walk ([`super::long`]). The blocks
//! ([`super::blocks`]) go through the same steps for many texels at once and keep in mind which of them are in a loop. One
//! value is either in it or not, so that here a loop is a jump back, and what the value does not need is jumped over.
//!
//! It gives the bits that [`Kernel::trace`] gives.

use std::collections::BTreeMap;
use std::ops::Range;

use super::blocks::{ALWAYS, Guard, Refused, guards, middle};
use super::kernel::NO_KERNEL;
use super::small::{Code, Small, bits_of, compute, go, kind_of, small_of};
use super::trace::Guesses;
use crate::column::Data;
use crate::kernel::{Chosen, Field, Kernel, Kind, Outside, Raster, Scalar, Slice, Step, Words};
use crate::reading;

/// Where the row has the number of a step, of which kind it is, and whether it is the same however often the list is gone
/// through.
pub(super) type Place = (u32, Kind, bool);

const NOWHERE: Place = (0, Kind::Bool, false);

/// How many steps it takes to be worth a jump over them, and as how many one counts that calls a function which is rounded
/// once.
const WORTH_A_JUMP: usize = 4;
const ROUNDED_ONCE: usize = 16;

/// As how many steps of a block one counts here (`MOST_STEPS`), and as how many one that [`Kernel::trace`] makes.
const ALONE: u64 = 64;
const TRACED: u64 = 1024;

/// How many steps there are for each one of [`Kernel::trace`], where that shall take little time beside the walk.
const FOR_A_TRACED: u64 = 16;

/// The list while it is written, and the row of its numbers.
#[derive(Default)]
pub(super) struct List<'k> {
    pub(super) row: Vec<u32>,
    /// What gives the same however often the list is gone through.
    pub(super) once: Vec<Small>,
    pub(super) each: Vec<Small>,
    /// The steps that read a raster, and where what they take lies.
    reads: Vec<(&'k Step, Vec<(u32, Kind)>)>,
    /// Where it says that the value may have needed one of the marks that the kernel asks for.
    in_doubt: Option<u32>,
}

/// A loop that is being written: its jump over all of it, the steps that say how many rounds it makes, and its jump out of
/// it, by their numbers, and where its rounds begin.
struct Open {
    over: Option<usize>,
    begins: Range<usize>,
    out: usize,
    round: usize,
}

/// What is known of the steps of a kernel before they are written down.
struct Guards {
    of: Vec<Guard>,
    /// For each step the guard without which no one needs it.
    guard: Vec<usize>,
    /// For each step those that are known with it and that a jump asks for.
    known: Vec<Vec<usize>>,
    /// Of each of these where the row says whether it lets the value pass.
    passes: Vec<Option<u32>>,
}

impl Guards {
    /// Those of a kernel, of which these steps ask for theirs.
    fn of(kernel: &Kernel, asks: impl Fn(usize) -> bool) -> Guards {
        let (of, guard) = guards(&kernel.needs_with_the_notes());
        let mut wanted = vec![false; of.len()];
        for (step, &guard) in guard.iter().enumerate() {
            wanted[guard] |= asks(step);
        }
        let mut known = vec![Vec::new(); guard.len()];
        for number in (1..of.len()).rev() {
            if wanted[number] {
                wanted[of[number].around] = true;
                known[of[number].known].insert(0, number);
            }
        }
        let passes = vec![None; of.len()];
        Guards {
            of,
            guard,
            known,
            passes,
        }
    }
}

impl<'k> List<'k> {
    pub(super) fn place(&mut self, value: u32) -> u32 {
        self.row.push(value);
        (self.row.len() - 1) as u32
    }

    pub(super) fn each(&mut self, code: Code, [a, b, c]: [u32; 3]) -> u32 {
        let to = self.place(0);
        self.puts(code, [a, b, c], to);
        to
    }

    fn puts(&mut self, code: Code, [a, b, c]: [u32; 3], to: u32) {
        let from = [a, b, c, 0, 0, 0];
        self.each.push(Small { code, from, to });
    }

    /// A jump over what comes behind it up to where [`List::lands`] says, where this is 0.
    fn jump(&mut self, unless: u32) -> usize {
        self.puts(Code::Unless, [unless, 0, 0], 0);
        self.each.len() - 1
    }

    fn lands(&mut self, jump: usize) {
        self.each[jump].to = (self.each.len() - jump - 1) as u32;
    }

    /// Ends the steps that this jump goes over; without it, if they are too few.
    fn end_the_run(&mut self, run: &mut Option<(usize, usize)>) {
        let Some((_, jump)) = run.take() else {
            return;
        };
        let weight = |of: &Small| match of.code.is_rounded_once() {
            true => ROUNDED_ONCE,
            false => 1,
        };
        match self.each[jump + 1..].iter().map(weight).sum::<usize>() < WORTH_A_JUMP {
            true => {
                self.each.remove(jump);
            }
            false => self.lands(jump),
        }
    }

    /// Writes down the steps of this kernel that something asks for, and says where their numbers lie. What comes from
    /// outside this gives a place, and none for any other step; for one that reads a raster only the kind counts. Outside of loops what the value does not need is jumped
    /// over only where it says so.
    pub(super) fn take(
        &mut self,
        kernel: &'k Kernel,
        jumps_outside: bool,
        mut outside: impl FnMut(&mut Self, &Step) -> Result<Option<Place>, &'static str>,
    ) -> Result<Vec<Place>, &'static str> {
        let steps = kernel.steps();
        let used = kernel.used();
        let loops = kernel.loops();
        let mut in_a_loop = vec![false; steps.len()];
        for of in &loops {
            in_a_loop[of.begin..=of.next].fill(true);
        }
        let mut in_doubt = vec![false; steps.len()];
        if !kernel.asks().is_empty() {
            let needs = kernel.needs();
            let by = kernel.asks().iter().flat_map(|&mark| &needs[mark]);
            by.for_each(|need| in_doubt[need.by] = true);
            self.in_doubt = Some(self.place(0));
        }
        let may_jump = |step: usize| jumps_outside || in_a_loop[step];
        let mut guards = match jumps_outside || !loops.is_empty() {
            true => Some(Guards::of(kernel, |step| may_jump(step) || in_doubt[step])),
            false => None,
        };
        let mut places: Vec<Place> = Vec::with_capacity(steps.len());
        let mut states: BTreeMap<usize, Vec<Place>> = BTreeMap::new();
        let mut open: Vec<Open> = Vec::new();
        // The guard of the steps that are written now, and the jump over them.
        let mut run: Option<(usize, usize)> = None;
        for (k, step) in steps.iter().enumerate() {
            if !used[k] {
                places.push(NOWHERE);
                continue;
            }
            let guard = guards.as_ref().map_or(ALWAYS, |of| of.guard[k]);
            let pass = guards.as_ref().and_then(|of| of.passes[guard]);
            let of = |step: usize| places[step];
            let place = match step {
                Step::Loop(first) => {
                    self.end_the_run(&mut run);
                    let over = pass.map(|pass| self.jump(pass));
                    let firsts = first.iter().map(|&value| {
                        let (value, kind, _) = of(value);
                        (self.each(Code::Copy, [value, 0, 0]), kind, false)
                    });
                    states.insert(k, firsts.collect());
                    let begins = self.each.len();
                    let of_it = loops.iter().find(|of| of.begin == k);
                    let rounds = of_it.and_then(|of| kernel.rounds(of)).unwrap_or_default();
                    for bound in rounds {
                        self.puts(Code::Begins, [of(bound).0, 0, 0], 0);
                    }
                    open.push(Open {
                        over,
                        begins: begins..self.each.len(),
                        out: 0,
                        round: self.each.len(),
                    });
                    NOWHERE
                }
                Step::While(_, condition) => {
                    self.end_the_run(&mut run);
                    let out = self.jump(of(*condition).0);
                    open.last_mut().expect("it stands in its loop").out = out;
                    NOWHERE
                }
                Step::Next(begin, values) => {
                    self.end_the_run(&mut run);
                    let values: Vec<u32> = values.iter().map(|&value| of(value).0).collect();
                    let states: Vec<u32> = states[begin].iter().map(|state| state.0).collect();
                    self.next_round(values, &states);
                    let Open {
                        over,
                        begins,
                        out,
                        round,
                    } = open.pop().expect("it stands in its loop");
                    let back = self.each.len() + 1 - round;
                    self.puts(Code::Back, [0; 3], back as u32);
                    self.each[begins]
                        .iter_mut()
                        .for_each(|of| of.to = back as u32);
                    self.lands(out);
                    over.into_iter().for_each(|jump| self.lands(jump));
                    NOWHERE
                }
                Step::State(begin, state) | Step::After(begin, state) => states[begin][*state],
                Step::With(value, _) => of(*value),
                Step::Give(..) => NOWHERE,
                step => match (outside(self, step)?, step) {
                    (Some(place), of) if !reads_a_raster(of) => place,
                    (reads, _) => {
                        let to = self.place(0);
                        // What stands in a source is not there yet as the list is made.
                        let mut is_the_same = !reads_a_raster(step)
                            && !matches!(step, Step::Words(Words::Sound(..), _));
                        let small = match step {
                            step if reads_a_raster(step) => {
                                let (_, kind, _) = reads.ok_or(NO_KERNEL)?;
                                let takes = step.takes().into_iter();
                                let takes = takes.map(|(step, _)| (of(step).0, of(step).1));
                                self.reads.push((step, takes.collect()));
                                let from = [(self.reads.len() - 1) as u32, 0, 0, 0, 0, 0];
                                let code = Code::Read;
                                Some((Small { code, from, to }, kind))
                            }
                            step => small_of(step, |step| (of(step).0, of(step).1), to),
                        };
                        let (small, kind) = small.ok_or(NO_KERNEL)?;
                        is_the_same &= step.takes().iter().all(|&(step, _)| of(step).2);
                        if is_the_same {
                            self.once.push(small);
                        } else {
                            if run.is_some_and(|(of, _)| of != guard) {
                                self.end_the_run(&mut run);
                            }
                            if let Some(pass) = pass.filter(|_| may_jump(k))
                                && run.is_none()
                            {
                                run = Some((guard, self.jump(pass)));
                            }
                            self.each.push(small);
                        }
                        (to, kind, is_the_same)
                    }
                },
            };
            places.push(place);
            if in_doubt[k] {
                self.end_the_run(&mut run);
                let needs = pass.unwrap_or_else(|| self.place(1));
                let all = self.in_doubt.expect("the kernel asks for a mark");
                self.puts(Code::Or, [all, needs, 0], all);
            }
            let Some(guards) = guards.as_mut().filter(|of| !of.known[k].is_empty()) else {
                continue;
            };
            self.end_the_run(&mut run);
            for number in std::mem::take(&mut guards.known[k]) {
                let guard = &guards.of[number];
                let condition = places[guard.condition].0;
                let around = guards.passes[guard.around];
                guards.passes[number] = Some(match (around, guard.holding) {
                    (None, true) => condition,
                    (None, false) => self.each(Code::Not, [condition, 0, 0]),
                    (Some(around), true) => self.each(Code::And, [around, condition, 0]),
                    (Some(around), false) => self.each(Code::AndNot, [around, condition, 0]),
                });
            }
        }
        self.end_the_run(&mut run);
        Ok(places)
    }

    /// Puts these numbers into the states of a loop, all at once: one of them can be another state.
    fn next_round(&mut self, mut values: Vec<u32>, states: &[u32]) {
        let is_one_before = |k: usize| states[..k].contains(&values[k]);
        if (0..values.len()).any(is_one_before) {
            for (value, state) in values.iter_mut().zip(states) {
                if value != state {
                    *value = self.each(Code::Copy, [*value, 0, 0]);
                }
            }
        }
        for (&value, &state) in values.iter().zip(states) {
            if value != state {
                self.puts(Code::Copy, [value, 0, 0], state);
            }
        }
    }
}

/// Whether the step reads something of a raster that only its numbers say.
fn reads_a_raster(step: &Step) -> bool {
    matches!(step, Step::Read(_) | Step::Side(_, _, Some(_)))
}

/// Goes through these steps. Each round of a loop takes from `left` how many it has; where there are not as many, it gives
/// up, and before the first round where the loop says that it makes too many. `read` gives what a [`Code::Read`] reads.
pub(super) fn run(
    steps: &[Small],
    row: &mut [u32],
    left: &mut u64,
    read: impl Fn(&Small, &[[u32; 1]]) -> u32,
) -> bool {
    let row = row.as_chunks_mut().0;
    let mut at = 0;
    while let Some(step) = steps.get(at) {
        at += 1;
        match step.code {
            Code::Unless => {
                let [holds] = row[step.from[0] as usize];
                at += if holds == 0 { step.to as usize } else { 0 };
            }
            Code::Begins => {
                if *left < all_rounds(step, row) {
                    *left = 0;
                    return false;
                }
            }
            Code::Back => {
                let many = u64::from(step.to);
                if *left < many {
                    *left = 0;
                    return false;
                }
                *left -= many;
                at -= step.to as usize;
            }
            Code::Read => row[step.to as usize] = [read(step, row)],
            _ => compute(step, row),
        }
    }
    true
}

/// How many steps a loop makes that begins, in all of its rounds.
fn all_rounds(step: &Small, row: &[[u32; 1]]) -> u64 {
    let [rounds] = row[step.from[0] as usize];
    let rounds = rounds.cast_signed().max(0).unsigned_abs();
    u64::from(rounds) * u64::from(step.to)
}

/// How often each of these steps is made, from this row on, up to where [`run`] with so much `left` gives up. `read` as there.
pub(super) fn counted(
    steps: &[Small],
    row: &mut [u32],
    mut left: u64,
    read: impl Fn(&Small, &[[u32; 1]]) -> u32,
) -> Vec<u32> {
    let row = row.as_chunks_mut().0;
    let mut times = vec![0; steps.len()];
    let mut at = 0;
    while let Some(step) = steps.get(at) {
        times[at] += 1;
        at += 1;
        match step.code {
            Code::Unless => {
                let [holds] = row[step.from[0] as usize];
                at += if holds == 0 { step.to as usize } else { 0 };
            }
            Code::Begins => {
                if left < all_rounds(step, row) {
                    break;
                }
            }
            Code::Back => {
                let many = u64::from(step.to);
                if left < many {
                    break;
                }
                left -= many;
                at -= step.to as usize;
            }
            Code::Read => row[step.to as usize] = [read(step, row)],
            _ => compute(step, row),
        }
    }
    times
}

/// What a kernel with loops gives for the only texel of a raster, for each of its values, where it may make no more than
/// `left` steps, from which those are taken that it made. It says what it needs, whatever it takes to find that out, or
/// gives up.
pub(super) fn one(
    kernel: &Kernel,
    outside: Outside<'_>,
    traces_all: bool,
    left: &mut u64,
) -> Result<Vec<Data>, Refused> {
    #[cfg(test)]
    super::blocks::tests::look(kernel, &[1, 1], outside);
    let (gives, notes) = kernel.gives();
    let is_there = |raster: &Raster<'_>| !matches!(raster.texels, Slice::There(_));
    if !notes.is_empty() || !outside.rasters.iter().all(is_there) {
        return Err(Refused::Never);
    }
    let texel = |raster: usize, texel: usize| match outside.rasters[raster].texels {
        Slice::Int(of) => Scalar::Int(of[texel]),
        Slice::Float(of) => Scalar::Float(of[texel]),
        Slice::Bool(of) => Scalar::Bool(of[texel]),
        Slice::There(_) => unreachable!("they lie here"),
    };
    let mut list = List::default();
    let places = list.take(kernel, true, |list, step| {
        let value = match step {
            Step::Literal(value) => *value,
            Step::Outside(k) => outside.values[*k],
            Step::Mark => Scalar::Bool(true),
            Step::Texel(raster) => texel(*raster, 0),
            Step::Side(raster, direction, None) => {
                Scalar::Float(outside.rasters[*raster].sides[*direction] as f32)
            }
            Step::Side(_, _, Some(_)) => return Ok(Some((0, Kind::Float, false))),
            Step::Place(Field::Px, _) => Scalar::Int(0),
            Step::Place(Field::Size, _) => Scalar::Int(1),
            Step::Place(Field::Uv, _) => Scalar::Float(middle(0, 1)),
            Step::Read(read) => {
                let kind = match outside.rasters[read.raster].texels {
                    Slice::Int(_) => Kind::Int,
                    Slice::Bool(_) => Kind::Bool,
                    _ => Kind::Float,
                };
                return Ok(Some((0, kind, false)));
            }
            _ => return Ok(None),
        };
        let place = list.place(bits_of(value));
        Ok(Some((place, kind_of(value), true)))
    });
    let places = places.map_err(|_| Refused::Never)?;
    let List {
        mut row,
        once,
        each,
        reads,
        in_doubt,
    } = list;
    go::<1>(&once, row.as_chunks_mut().0);
    let read = |step: &Small, row: &[[u32; 1]]| {
        let (step, takes) = &reads[step.from[0] as usize];
        // The place of the raster that it chooses comes behind what it takes else.
        let raster_of = |first: usize, chosen: Option<Chosen>| {
            let behind = chosen.zip(takes.last()).map_or(0, |(chosen, &(place, _))| {
                let [bits] = row[place as usize];
                chosen.behind(bits.cast_signed())
            });
            first + behind
        };
        let (read, at) = match step {
            Step::Read(read) => (read, takes),
            Step::Side(first, direction, chosen) => {
                let raster = &outside.rasters[raster_of(*first, *chosen)];
                return (raster.sides[*direction] as f32).to_bits();
            }
            _ => unreachable!("no other step reads a raster"),
        };
        let number = raster_of(read.raster, read.chosen);
        let raster = &outside.rasters[number];
        let index = at.iter().zip(&read.at).map(|(&(place, kind), &(_, next))| {
            let [bits] = row[place as usize];
            let index = match kind {
                Kind::Int => i64::from(bits.cast_signed()),
                _ => reading::index(f32::from_bits(bits)),
            };
            index + i64::from(next)
        });
        let at = reading::texel(index, raster.sides, read.edge);
        at.map_or(0, |at| bits_of(texel(number, at)))
    };
    let had = *left / ALONE;
    let mut may = had;
    let ends = run(&each, &mut row, &mut may, read);
    let made = had - may;
    *left -= made * ALONE;
    if !ends {
        *left = 0;
        return Err(Refused::Never);
    }
    if in_doubt.is_some_and(|place| row[place as usize] != 0) {
        needs_nothing(kernel, outside, (traces_all, made), left)?;
    }
    let given = gives.iter().map(|&step| {
        let (place, kind, _) = places[step];
        let bits = row[place as usize];
        match kind {
            Kind::Int => Data::Int(vec![bits.cast_signed()].into()),
            Kind::Float => Data::Float(vec![f32::from_bits(bits)].into()),
            Kind::Bool => Data::Bool(vec![bits != 0].into()),
        }
    });
    Ok(given.collect())
}

/// Says whether the texel needs none of the marks that the kernel asks for, by computing it once more, step by step, after
/// so many steps here.
fn needs_nothing(
    kernel: &Kernel,
    outside: Outside<'_>,
    (traces_all, made): (bool, u64),
    left: &mut u64,
) -> Result<(), Refused> {
    let guesses = Guesses {
        marks: kernel.asks(),
        briefly: true,
    };
    // A few rounds it makes in any case.
    let least = 4 * kernel.steps().len() as u64;
    let mut may = match traces_all {
        true => u64::MAX,
        false => least.max(made / FOR_A_TRACED),
    };
    let make = |steps: u64| {
        let is_enough = may < steps;
        may = may.saturating_sub(steps);
        let steps = steps * TRACED;
        let there_are = *left >= steps;
        *left = left.saturating_sub(steps);
        !is_enough && there_are
    };
    let traced = kernel.trace_with(guesses, &[1, 1], outside, 0..1, make);
    let needed = traced.ok_or(Refused::Never)?.given.needed;
    match needed.contains(&true) {
        true => {
            let first = needed.into_iter().map(|needed| needed.then_some(0));
            Err(Refused::Needs(first.collect()))
        }
        false => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// To count how often steps are made ends where a loop does not, as what it waits for may never come.
    #[test]
    fn a_loop_without_an_end_is_counted_up_to_a_bound() {
        let back = Small {
            code: Code::Back,
            from: [0; _],
            to: 1,
        };
        assert!(!run(&[back], &mut [0], &mut 9, |_, _| 0));
        assert_eq!(counted(&[back], &mut [0], 9, |_, _| 0), [10]);
    }
}
