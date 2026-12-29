//! The registers of a block: the rows of numbers of its small steps ([`crate::compute::small`]), and what the steps put
//! there that ask where a texel lies. Every loop here runs over all lanes
//! of a register, whatever it says of a single one, so that the compiler makes several at once.

use super::plan::{Plan, Register};
use super::{Block, Here, middle};
use crate::compute::small::{self, Lanes, bits_of};
use crate::kernel::{Field, Kind, Read, Scalar, Step};
use crate::reading::{self, Edge};

#[derive(Clone)]
pub(super) struct Registers<const N: usize> {
    pub(super) rows: Vec<Lanes<N>>,
}

impl<const N: usize> Registers<N> {
    pub(super) fn of(plan: &Plan<'_>) -> Registers<N> {
        Registers {
            rows: vec![[0; N]; plan.count],
        }
    }

    /// The numbers of this register.
    pub(super) fn row(&self, of: Register) -> &Lanes<N> {
        &self.rows[of.number]
    }

    /// The lanes in which this condition is so.
    pub(super) fn where_it_is(&self, condition: Register, holding: bool) -> [bool; N] {
        let holding = u32::from(holding);
        let mut on = [false; N];
        each(&mut on, self.row(condition), |of| of == holding);
        on
    }

    /// Puts these numbers there, in the lanes that are `on`.
    pub(super) fn put(&mut self, to: Register, values: &Lanes<N>, on: &[bool; N]) {
        let to = self.rows[to.number].iter_mut();
        for ((to, &value), &on) in to.zip(values).zip(on) {
            *to = if on { value } else { *to };
        }
    }

    /// Computes a step that has a register of its own.
    pub(super) fn compute(&mut self, plan: &Plan<'_>, at: usize, block: &Block<'_, N>) {
        if let Some(step) = &plan.small[at] {
            return small::compute(step, &mut self.rows);
        }
        let to = plan.registers[at].number;
        let outside = block.outside;
        match &plan.kernel.steps()[at] {
            Step::Literal(value) => self.fill(to, *value),
            Step::Outside(k) => self.fill(to, outside.values[*k]),
            // It lies in the register of the value.
            Step::With(..) => {}
            Step::Mark => self.fill(to, Scalar::Bool(true)),
            Step::Side(raster, direction) => {
                let side = outside.rasters[*raster].sides[*direction];
                self.fill(to, Scalar::Float(side as f32));
            }
            Step::Texel(raster) => {
                let texels = block.first..block.first + block.lanes;
                let to = &mut self.rows[to];
                match outside.rasters[*raster].texels {
                    Here::Int(all) => put(to, &all[texels], i32::cast_unsigned),
                    Here::Float(all) => put(to, &all[texels], f32::to_bits),
                    Here::Bool(all) => put(to, &all[texels], u32::from),
                }
            }
            Step::Read(read) => self.read(plan, read, to, block),
            Step::Place(Field::Px, k) => {
                block.along(*k, &mut self.rows[to], |first, to| match k {
                    0 => to.iter_mut().zip(first..).for_each(|(to, n)| *to = n),
                    _ => to.fill(first),
                });
            }
            Step::Place(Field::Size, k) => self.rows[to] = [block.sides[*k]; N],
            Step::Place(Field::Uv, k) => {
                let side = block.sides[*k];
                block.along(*k, &mut self.rows[to], |first, to| {
                    match (k, plan.middles.get(first as usize..)) {
                        (0, Some(middles)) if !plan.middles.is_empty() => {
                            put(to, &middles[..to.len()], f32::to_bits);
                        }
                        (0, _) => {
                            let to = to.iter_mut().zip(first..);
                            to.for_each(|(to, n)| *to = middle(n, side).to_bits());
                        }
                        _ => to.fill(middle(first, side).to_bits()),
                    }
                });
            }
            Step::Call(..)
            | Step::If(..)
            | Step::Hash(..)
            | Step::Same(..)
            | Step::HashFloat(_)
            | Step::Noise(..)
            | Step::Half(_) => unreachable!("it is a small step"),
            Step::State(..)
            | Step::After(..)
            | Step::Loop(_)
            | Step::While(..)
            | Step::Next(..)
            | Step::Give(..) => unreachable!("it computes nothing"),
            Step::Words(..) => unreachable!("only a sample has a time in words"),
        }
    }

    fn fill(&mut self, to: usize, value: Scalar) {
        self.rows[to] = [bits_of(value); N];
    }

    /// Which texel each lane reads, as [`reading::texel`] finds it, and what stands there.
    fn read(&mut self, plan: &Plan<'_>, read: &Read, to: usize, block: &Block<'_, N>) {
        let raster = &block.outside.rasters[read.raster];
        let mut at = [0_i32; N];
        let mut inside = [true; N];
        let mut row = 1;
        for (&(step, next), &side) in read.at.iter().zip(raster.sides) {
            let kind = plan.registers[step].kind;
            let from = self.row(plan.registers[step]);
            // No raster has more texels than an `Int` counts.
            let (n, next) = (side as i32, i32::from(next));
            let mut index = [0; N];
            match (read.edge, kind) {
                // What lies outside stays there, and no sum leaves an `Int`.
                (Edge::Clamp | Edge::Zero, Kind::Int) => {
                    each(&mut index, from, |x| {
                        let x = x.cast_signed();
                        x.clamp(-2, n + 1) + next
                    });
                }
                (Edge::Clamp | Edge::Zero, _) => {
                    each(&mut index, from, |x| {
                        let x = f32::from_bits(x);
                        x.clamp(-2.0, (n + 1) as f32) as i32 + next
                    });
                }
                (edge, kind) => {
                    let texel = |index: i64| {
                        let texel = edge.texel(index + i64::from(next), side);
                        texel.expect("this edge has a texel for each index") as i32
                    };
                    match kind {
                        Kind::Int => each(&mut index, from, |x| texel(x.cast_signed().into())),
                        _ => each(&mut index, from, |x| {
                            texel(reading::index(f32::from_bits(x)))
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
        fn put<T: Copy>(
            to: &mut [u32],
            texels: &[T],
            (at, inside): (&[i32], &[bool]),
            bits: impl Fn(T) -> u32,
        ) {
            for ((to, &at), &inside) in to.iter_mut().zip(at).zip(inside) {
                *to = if inside { bits(texels[at as usize]) } else { 0 };
            }
        }
        let lanes = ..block.lanes;
        let at = (&at[lanes], &inside[lanes]);
        let to = &mut self.rows[to][lanes];
        match raster.texels {
            Here::Int(of) => put(to, of, at, i32::cast_unsigned),
            Here::Float(of) => put(to, of, at, f32::to_bits),
            Here::Bool(of) => put(to, of, at, u32::from),
        }
    }
}

fn put<T: Copy>(to: &mut [u32], values: &[T], bits: impl Fn(T) -> u32) {
    for (to, &value) in to.iter_mut().zip(values) {
        *to = bits(value);
    }
}

#[inline(always)]
fn each<A: Copy, R, const N: usize>(to: &mut [R; N], a: &[A; N], of: impl Fn(A) -> R) {
    for (to, &a) in to.iter_mut().zip(a) {
        *to = of(a);
    }
}

/// The same with what stands there as the first of the two.
#[inline(always)]
fn over<A: Copy, B: Copy, const N: usize>(to: &mut [A; N], b: &[B; N], of: impl Fn(A, B) -> A) {
    for (to, &b) in to.iter_mut().zip(b) {
        *to = of(*to, b);
    }
}
