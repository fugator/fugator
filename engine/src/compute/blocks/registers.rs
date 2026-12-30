//! The registers of a block, and what each step puts into its own. Every loop here runs over all lanes
//! of a register, whatever it says of a single one, so that the compiler makes several at once.

use super::plan::{Plan, Register};
use super::{Block, Here, Lanes, middle};
use crate::arithmetic;
use crate::exact;
use crate::half::half;
use crate::identity::{Hash, bits, word_of};
use crate::kernel::{Chosen, Field, Kind, Read, Scalar, Step};
use crate::library::Head;
use crate::noise::noise;
use crate::op::Op;
use crate::reading::{self, Edge};

/// How many arguments an operator of a kernel has at most: `clamp` has three.
const MOST_ARGS: usize = 3;

#[derive(Clone)]
pub(super) struct Registers<const N: usize> {
    pub(super) ints: Vec<Lanes<i32, N>>,
    pub(super) floats: Vec<Lanes<f32, N>>,
    pub(super) bools: Vec<Lanes<bool, N>>,
}

/// The values of a register beside the others.
pub(super) enum Taken<const N: usize> {
    Int(Lanes<i32, N>),
    Float(Lanes<f32, N>),
    Bool(Lanes<bool, N>),
}

impl<const N: usize> Registers<N> {
    pub(super) fn of(plan: &Plan<'_>) -> Registers<N> {
        let [ints, floats, bools] = plan.counts;
        Registers {
            ints: vec![[0; N]; ints],
            floats: vec![[0.0; N]; floats],
            bools: vec![[true; N]; bools],
        }
    }

    pub(super) fn take(&self, of: Register) -> Taken<N> {
        match of.kind {
            Kind::Int => Taken::Int(self.ints[of.number]),
            Kind::Float => Taken::Float(self.floats[of.number]),
            Kind::Bool => Taken::Bool(self.bools[of.number]),
        }
    }

    /// Puts these values there, in the lanes that are `on`.
    pub(super) fn put(&mut self, to: Register, values: &Taken<N>, on: &Lanes<bool, N>) {
        fn put<T: Copy, const N: usize>(
            to: &mut Lanes<T, N>,
            values: &Lanes<T, N>,
            on: &Lanes<bool, N>,
        ) {
            for ((to, &value), &on) in to.iter_mut().zip(values).zip(on) {
                *to = if on { value } else { *to };
            }
        }
        match values {
            Taken::Int(values) => put(&mut self.ints[to.number], values, on),
            Taken::Float(values) => put(&mut self.floats[to.number], values, on),
            Taken::Bool(values) => put(&mut self.bools[to.number], values, on),
        }
    }

    /// Computes a step that has a register of its own.
    pub(super) fn compute(&mut self, plan: &Plan<'_>, at: usize, block: &Block<'_, N>) {
        let to = plan.registers[at];
        let of = |step: usize| plan.registers[step].number;
        let outside = block.outside;
        match &plan.kernel.steps()[at] {
            Step::Literal(value) => self.fill(to, *value),
            Step::Outside(k) => self.fill(to, outside.values[*k]),
            // It lies in the register of the value.
            Step::With(..) => {}
            Step::Mark => self.fill(to, Scalar::Bool(true)),
            Step::Side(raster, direction, None) => {
                let side = outside.rasters[*raster].sides[*direction];
                self.fill(to, Scalar::Float(side as f32));
            }
            Step::Side(first, direction, Some(chosen)) => {
                let side = |place| outside.rasters[first + chosen.behind(place)].sides[*direction];
                let places = &self.ints[of(chosen.place)];
                each(&mut self.floats[to.number], places, |place| {
                    side(place) as f32
                });
            }
            Step::Texel(raster) => {
                let texels = block.first..block.first + block.lanes;
                match outside.rasters[*raster].texels {
                    Here::Int(all) => put(&mut self.ints[to.number], &all[texels]),
                    Here::Float(all) => put(&mut self.floats[to.number], &all[texels]),
                    Here::Bool(all) => put(&mut self.bools[to.number], &all[texels]),
                }
            }
            Step::Read(read) => match read.chosen {
                None => self.read(plan, read, read.raster, to.number, block),
                Some(chosen) => {
                    let places = &self.ints[of(chosen.place)][..block.lanes];
                    let first = places[0];
                    match places.iter().all(|&place| place == first) {
                        true => {
                            let raster = read.raster + chosen.behind(first);
                            self.read(plan, read, raster, to.number, block);
                        }
                        false => self.read_one_by_one(plan, read, chosen, to.number, block),
                    }
                }
            },
            Step::Place(Field::Px, k) => {
                block.along(*k, &mut self.ints[to.number], |first, to| match k {
                    0 => to
                        .iter_mut()
                        .zip(first..)
                        .for_each(|(to, n)| *to = n as i32),
                    _ => to.fill(first as i32),
                });
            }
            Step::Place(Field::Size, k) => self.ints[to.number] = [block.sides[*k] as i32; N],
            Step::Place(Field::Uv, k) => {
                let side = block.sides[*k];
                block.along(*k, &mut self.floats[to.number], |first, to| {
                    match (k, plan.middles.get(first as usize..)) {
                        (0, Some(middles)) if !plan.middles.is_empty() => {
                            to.copy_from_slice(&middles[..to.len()]);
                        }
                        (0, _) => {
                            let to = to.iter_mut().zip(first..);
                            to.for_each(|(to, n)| *to = middle(n, side));
                        }
                        _ => to.fill(middle(first, side)),
                    }
                });
            }
            Step::If(condition, then, otherwise) => {
                fn choose<T: Copy, const N: usize>(
                    all: &mut [Lanes<T, N>],
                    [to, a, b]: [usize; 3],
                    on: &Lanes<bool, N>,
                ) {
                    let (all, to) = split(all, to);
                    for (((to, &a), &b), &on) in to.iter_mut().zip(&all[a]).zip(&all[b]).zip(on) {
                        *to = if on { a } else { b };
                    }
                }
                let on = self.bools[of(*condition)];
                let three = [to.number, of(*then), of(*otherwise)];
                match to.kind {
                    Kind::Int => choose(&mut self.ints, three, &on),
                    Kind::Float => choose(&mut self.floats, three, &on),
                    Kind::Bool => choose(&mut self.bools, three, &on),
                }
            }
            Step::Hash(before, value) => {
                let value = plan.registers[*value];
                let words: Lanes<u32, N> = match value.kind {
                    Kind::Int => self.ints[value.number].map(|x| x as u32),
                    Kind::Float => self.floats[value.number].map(word_of),
                    Kind::Bool => self.bools[value.number].map(u32::from),
                };
                let (all, to) = split(&mut self.ints, to.number);
                for ((to, &before), &word) in to.iter_mut().zip(&all[of(*before)]).zip(&words) {
                    let mut hash = Hash::after(before);
                    hash.word(word);
                    *to = hash.int();
                }
            }
            Step::Same(a, b) => {
                let [a, b] = [a, b].map(|&k| plan.registers[k]);
                match a.kind {
                    Kind::Int => {
                        let [a, b] = [a, b].map(|of| &self.ints[of.number]);
                        both(&mut self.bools[to.number], a, b, |a, b| a == b);
                    }
                    Kind::Float => {
                        let [a, b] = [a, b].map(|of| &self.floats[of.number]);
                        let to = &mut self.bools[to.number];
                        both(to, a, b, |a, b| bits(a) == bits(b));
                    }
                    Kind::Bool => {
                        let (all, to) = split(&mut self.bools, to.number);
                        both(to, &all[a.number], &all[b.number], |a, b| a == b);
                    }
                }
            }
            Step::HashFloat(hash) => {
                let (to, hash) = (&mut self.floats[to.number], &self.ints[of(*hash)]);
                each(to, hash, |hash| Hash::after(hash).float());
            }
            Step::Noise(place, seed) => {
                let seeds = &self.ints[of(*seed)];
                let (all, to) = split(&mut self.floats, to.number);
                let place: Vec<&Lanes<f32, N>> = place.iter().map(|&k| &all[of(k)]).collect();
                let lanes = to.iter_mut().zip(seeds).enumerate();
                match place[..] {
                    [x, y] => lanes.for_each(|(k, (to, &seed))| *to = noise([x[k], y[k]], seed)),
                    [x, y, z] => {
                        lanes.for_each(|(k, (to, &seed))| *to = noise([x[k], y[k], z[k]], seed));
                    }
                    _ => unreachable!("a place has two components or three"),
                }
            }
            Step::Half(value) => {
                let (all, to) = split(&mut self.floats, to.number);
                each(to, &all[of(*value)], half);
            }
            Step::Call(op, args) => {
                let mut registers = [to; MOST_ARGS];
                let registers = &mut registers[..args.len()];
                for (register, &arg) in registers.iter_mut().zip(args) {
                    *register = plan.registers[arg];
                }
                self.call(*op, registers, to);
            }
            Step::State(..)
            | Step::After(..)
            | Step::Loop(_)
            | Step::While(..)
            | Step::Next(..)
            | Step::Give(..) => unreachable!("it computes nothing"),
        }
    }

    fn fill(&mut self, to: Register, value: Scalar) {
        match value {
            Scalar::Int(x) => self.ints[to.number] = [x; N],
            Scalar::Float(x) => self.floats[to.number] = [x; N],
            Scalar::Bool(x) => self.bools[to.number] = [x; N],
        }
    }

    /// An operator, as `compute/operators.rs` and `compute/library.rs` compute it.
    fn call(&mut self, op: Op, args: &[Register], to: Register) {
        let of = |k: usize| args[k].number;
        let one = args.len() == 1;
        match (args[0].kind, to.kind) {
            (Kind::Float, Kind::Float) => {
                let (all, to) = split(&mut self.floats, to.number);
                let a = &all[of(0)];
                match op {
                    Op::Subtract if one => each(to, a, |x| -x),
                    Op::Add => both(to, a, &all[of(1)], |a, b| a + b),
                    Op::Subtract => both(to, a, &all[of(1)], |a, b| a - b),
                    Op::Multiply => both(to, a, &all[of(1)], |a, b| a * b),
                    Op::Divide => both(to, a, &all[of(1)], |a, b| a / b),
                    Op::Library(Head::Min) => both(to, a, &all[of(1)], arithmetic::smaller),
                    Op::Library(Head::Max) => both(to, a, &all[of(1)], arithmetic::larger),
                    Op::Library(Head::Clamp) => {
                        both(to, a, &all[of(1)], arithmetic::larger);
                        over(to, &all[of(2)], arithmetic::smaller);
                    }
                    Op::Library(Head::Abs) => each(to, a, f32::abs),
                    Op::Library(Head::Sqrt) => each(to, a, f32::sqrt),
                    Op::Library(Head::Floor) => each(to, a, floor),
                    Op::Library(Head::Ceil) => each(to, a, |x| -floor(-x)),
                    Op::Library(Head::Round) => each(to, a, f32::round_ties_even),
                    Op::Library(Head::Fract) => each(to, a, |x| x - floor(x)),
                    Op::Library(Head::Sin) => each(to, a, exact::sin),
                    Op::Library(Head::Cos) => each(to, a, exact::cos),
                    Op::Library(Head::Tan) => each(to, a, exact::tan),
                    Op::Library(Head::Asin) => each(to, a, exact::asin),
                    Op::Library(Head::Acos) => each(to, a, exact::acos),
                    Op::Library(Head::Atan) => each(to, a, exact::atan),
                    Op::Library(Head::Exp) => each(to, a, exact::exp),
                    Op::Library(Head::Log) => each(to, a, exact::log),
                    Op::Library(Head::Atan2) => both(to, a, &all[of(1)], exact::atan2),
                    Op::Library(Head::Pow) => both(to, a, &all[of(1)], exact::pow),
                    _ => unreachable!("no operator from Float to Float"),
                }
            }
            (Kind::Float, Kind::Int) => {
                let (to, a) = (&mut self.ints[to.number], &self.floats[of(0)]);
                match op {
                    Op::Library(Head::FloorInt) => each(to, a, |x| arithmetic::whole(floor(x))),
                    Op::Library(Head::CeilInt) => each(to, a, |x| arithmetic::whole(-floor(-x))),
                    Op::Library(Head::RoundInt) => {
                        each(to, a, |x| arithmetic::whole(x.round_ties_even()));
                    }
                    Op::Library(Head::Int) => each(to, a, arithmetic::whole),
                    _ => unreachable!("no operator from Float to Int"),
                }
            }
            (Kind::Float, Kind::Bool) => {
                let (a, b) = (&self.floats[of(0)], &self.floats[of(1)]);
                compare(op, &mut self.bools[to.number], a, b);
            }
            (Kind::Int, Kind::Float) => {
                each(&mut self.floats[to.number], &self.ints[of(0)], |x| x as f32)
            }
            (Kind::Int, Kind::Int) => {
                let (all, to) = split(&mut self.ints, to.number);
                let a = &all[of(0)];
                match op {
                    Op::Subtract if one => each(to, a, arithmetic::negate),
                    Op::Add => both(to, a, &all[of(1)], arithmetic::add),
                    Op::Subtract => both(to, a, &all[of(1)], arithmetic::subtract),
                    Op::Multiply => both(to, a, &all[of(1)], arithmetic::multiply),
                    Op::Divide => both(to, a, &all[of(1)], arithmetic::quotient),
                    Op::Modulo => both(to, a, &all[of(1)], arithmetic::remainder),
                    Op::Library(Head::Min) => both(to, a, &all[of(1)], i32::min),
                    Op::Library(Head::Max) => both(to, a, &all[of(1)], i32::max),
                    Op::Library(Head::Clamp) => {
                        both(to, a, &all[of(1)], i32::max);
                        over(to, &all[of(2)], i32::min);
                    }
                    Op::Library(Head::Abs) => each(to, a, arithmetic::magnitude),
                    _ => unreachable!("no operator from Int to Int"),
                }
            }
            (Kind::Int, Kind::Bool) => {
                let (a, b) = (&self.ints[of(0)], &self.ints[of(1)]);
                compare(op, &mut self.bools[to.number], a, b);
            }
            (Kind::Bool, _) => {
                let (all, to) = split(&mut self.bools, to.number);
                let a = &all[of(0)];
                match op {
                    Op::Not => each(to, a, |x| !x),
                    Op::Equal => both(to, a, &all[of(1)], |a, b| a == b),
                    Op::Library(Head::And) => both(to, a, &all[of(1)], |a, b| a & b),
                    Op::Library(Head::Or) => both(to, a, &all[of(1)], |a, b| a | b),
                    _ => unreachable!("no operator over Bool"),
                }
            }
        }
    }

    /// What each lane reads of the raster that it chooses, where they do not all choose the same one.
    fn read_one_by_one(
        &mut self,
        plan: &Plan<'_>,
        read: &Read,
        chosen: Chosen,
        to: usize,
        block: &Block<'_, N>,
    ) {
        let place = plan.registers[chosen.place].number;
        for lane in 0..block.lanes {
            let behind = chosen.behind(self.ints[place][lane]);
            let raster = &block.outside.rasters[read.raster + behind];
            let index = read.at.iter().map(|&(step, next)| {
                let from = plan.registers[step];
                let index = match from.kind {
                    Kind::Int => self.ints[from.number][lane].into(),
                    _ => reading::index(self.floats[from.number][lane]),
                };
                index + i64::from(next)
            });
            let texel = reading::texel(index, raster.sides, read.edge);
            match raster.texels {
                Here::Int(of) => self.ints[to][lane] = texel.map_or(0, |texel| of[texel]),
                Here::Float(of) => self.floats[to][lane] = texel.map_or(0.0, |texel| of[texel]),
                Here::Bool(of) => self.bools[to][lane] = texel.is_some_and(|texel| of[texel]),
            }
        }
    }

    /// Which texel of this raster each lane reads, as [`reading::texel`] finds it, and what stands there.
    fn read(
        &mut self,
        plan: &Plan<'_>,
        read: &Read,
        raster: usize,
        to: usize,
        block: &Block<'_, N>,
    ) {
        let raster = &block.outside.rasters[raster];
        let mut at = [0_i32; N];
        let mut inside = [true; N];
        let mut row = 1;
        for (&(step, next), &side) in read.at.iter().zip(raster.sides) {
            let from = plan.registers[step];
            // No raster has more texels than an `Int` counts.
            let (n, next) = (side as i32, i32::from(next));
            let mut index = [0; N];
            match (read.edge, from.kind) {
                // What lies outside stays there, and no sum leaves an `Int`.
                (Edge::Clamp | Edge::Zero, Kind::Int) => {
                    each(&mut index, &self.ints[from.number], |x| {
                        x.clamp(-2, n + 1) + next
                    });
                }
                (Edge::Clamp | Edge::Zero, _) => {
                    each(&mut index, &self.floats[from.number], |x| {
                        x.clamp(-2.0, (n + 1) as f32) as i32 + next
                    });
                }
                (edge, kind) => {
                    let texel = |index: i64| {
                        let texel = edge.texel(index + i64::from(next), side);
                        texel.expect("this edge has a texel for each index") as i32
                    };
                    match kind {
                        Kind::Int => each(&mut index, &self.ints[from.number], |x| texel(x.into())),
                        _ => each(&mut index, &self.floats[from.number], |x| {
                            texel(reading::index(x))
                        }),
                    }
                }
            }
            if read.edge == Edge::Zero {
                over(&mut inside, &index, |inside, index| {
                    inside & (index >= 0) & (index < n)
                });
            }
            over(&mut at, &index, |at, index| {
                at + index.clamp(0, n - 1) * row
            });
            row *= n;
        }
        fn put<T: Copy>(to: &mut [T], texels: &[T], at: &[i32], inside: &[bool], zero: T) {
            for ((to, &at), &inside) in to.iter_mut().zip(at).zip(inside) {
                *to = if inside { texels[at as usize] } else { zero };
            }
        }
        let lanes = ..block.lanes;
        let (at, inside) = (&at[lanes], &inside[lanes]);
        match raster.texels {
            Here::Int(of) => put(&mut self.ints[to][lanes], of, at, inside, 0),
            Here::Float(of) => put(&mut self.floats[to][lanes], of, at, inside, 0.0),
            Here::Bool(of) => put(&mut self.bools[to][lanes], of, at, inside, false),
        }
    }
}

/// The registers before this one, and it.
fn split<T>(all: &mut [T], at: usize) -> (&[T], &mut T) {
    let (before, after) = all.split_at_mut(at);
    (before, &mut after[0])
}

fn put<T: Copy, const N: usize>(to: &mut Lanes<T, N>, values: &[T]) {
    to[..values.len()].copy_from_slice(values);
}

#[inline(always)]
fn each<A: Copy, R, const N: usize>(to: &mut Lanes<R, N>, a: &Lanes<A, N>, of: impl Fn(A) -> R) {
    for (to, &a) in to.iter_mut().zip(a) {
        *to = of(a);
    }
}

#[inline(always)]
fn both<A: Copy, R, const N: usize>(
    to: &mut Lanes<R, N>,
    a: &Lanes<A, N>,
    b: &Lanes<A, N>,
    of: impl Fn(A, A) -> R,
) {
    for ((to, &a), &b) in to.iter_mut().zip(a).zip(b) {
        *to = of(a, b);
    }
}

/// The same with what stands there as the first of the two.
#[inline(always)]
fn over<A: Copy, B: Copy, const N: usize>(
    to: &mut Lanes<A, N>,
    b: &Lanes<B, N>,
    of: impl Fn(A, B) -> A,
) {
    for (to, &b) in to.iter_mut().zip(b) {
        *to = of(*to, b);
    }
}

fn compare<T: Copy + PartialOrd, const N: usize>(
    op: Op,
    to: &mut Lanes<bool, N>,
    a: &Lanes<T, N>,
    b: &Lanes<T, N>,
) {
    match op {
        Op::Less => both(to, a, b, |a, b| a < b),
        Op::Equal => both(to, a, b, |a, b| a == b),
        Op::Library(Head::Greater) => both(to, a, b, |a, b| a > b),
        Op::Library(Head::AtMost) => both(to, a, b, |a, b| a <= b),
        Op::Library(Head::AtLeast) => both(to, a, b, |a, b| a >= b),
        _ => unreachable!("no operator that compares"),
    }
}

/// `f32::floor`, bit for bit, in steps that the compiler makes for several lanes at once. The other one
/// is a call for each of them, where a program is built for any x86-64.
#[inline(always)]
pub(super) fn floor(x: f32) -> f32 {
    /// From here on every `Float` is a whole number.
    const WHOLE: f32 = 8_388_608.0;
    let whole = arithmetic::whole(x) as f32;
    let below = if whole > x { whole - 1.0 } else { whole };
    if x.abs() < WHOLE {
        below.copysign(x)
    } else {
        x
    }
}
