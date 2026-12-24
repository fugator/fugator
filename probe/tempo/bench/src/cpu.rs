//! Scratch: a device that computes kernels on the CPU, in blocks of lanes and on several threads.
//! It gives the bits that `Kernel::trace` gives; where a number leaves the finite ones, or a mark is
//! reached in a loop, the block goes to `trace`, which says exactly what that means.
use std::sync::Mutex;

use fugator::kernel::{Device, Edge, Field, Given, Kernel, Outside, Raster, Read, Refusal, Scalar, Slice, Step};
use fugator::{Head, Op, Texels};

pub const N: usize = 256;
type F = [f32; N];
type I = [i32; N];
type B = [bool; N];

#[derive(Clone, Copy, PartialEq, Debug)]
enum K { I, F, B }

pub struct Cpu { pub threads: usize, pub slow: usize, pub blocks: usize, pub hoist: bool }

/// Where a step puts its value: the kind, and which register of that kind.
#[derive(Clone, Copy, Debug)]
struct Reg(K, usize);

struct Plan<'k> {
    kernel: &'k Kernel,
    regs: Vec<Reg>,
    /// For each loop's begin the registers of its states.
    states: Vec<Vec<Reg>>,
    ends: Vec<(usize, usize)>, // (next) by begin
    uniform: Vec<bool>,
    /// Float steps whose value can leave the finite numbers.
    rounded: Vec<bool>,
    in_loop: Vec<bool>,
    count: [usize; 3],
    /// steps that lead to a mark, from the last on
    leads: Vec<usize>,
    needs: Vec<Vec<fugator::kernel::Need>>,
    all_slow: bool,
    uv: Vec<Vec<f32>>,
}

#[derive(Clone)]
struct Regs { f: Vec<F>, i: Vec<I>, b: Vec<B> }

fn pcg(word: u32) -> u32 {
    let s = word.wrapping_mul(747796405).wrapping_add(2891336453);
    let t = ((s >> ((s >> 28) + 4)) ^ s).wrapping_mul(277803737);
    (t >> 22) ^ t
}

#[inline(always)]
fn floor(x: f32) -> f32 {
    let t = x as i32 as f32;
    let r = if t > x { t - 1.0 } else { t };
    let r = r.copysign(x);
    if x.abs() < 8388608.0 { r } else { x }
}
#[inline(always)]
fn ceil(x: f32) -> f32 { -floor(-x) }

fn kind_of(s: Scalar) -> K { match s { Scalar::Int(_) => K::I, Scalar::Float(_) => K::F, Scalar::Bool(_) => K::B } }

impl<'k> Plan<'k> {
    fn new(kernel: &'k Kernel, sides: &[u32], outside: Outside<'_>, hoist: bool) -> Plan<'k> {
        let steps = kernel.steps();
        let n = steps.len();
        let mut kinds = vec![K::B; n];
        let of = |r: &Raster<'_>| match r.texels { Slice::Int(_) => K::I, Slice::Float(_) => K::F, Slice::Bool(_) => K::B };
        let mut rounded = vec![false; n];
        let mut uniform = vec![false; n];
        let mut in_loop = vec![false; n];
        for l in kernel.loops() { in_loop[l.begin..=l.next].fill(true) }
        for (k, step) in steps.iter().enumerate() {
            let first = |begin: usize, s: usize| match &steps[begin] { Step::Loop(first) => first[s], _ => unreachable!() };
            kinds[k] = match step {
                Step::Literal(v) => kind_of(*v),
                Step::Outside(o) => kind_of(outside.values[*o]),
                Step::Texel(r) => of(&outside.rasters[*r]),
                Step::Side(..) | Step::HashFloat(_) => K::F,
                Step::Read(r) => of(&outside.rasters[r.raster]),
                Step::Place(Field::Uv, _) => K::F,
                Step::Place(..) | Step::Hash(..) => K::I,
                Step::Call(op, a) => {
                    let ka = kinds[a[0]];
                    let kk = match op {
                        Op::Less | Op::Equal | Op::Not => K::B,
                        Op::Library(h) => match h {
                            Head::And | Head::Or | Head::Greater | Head::AtMost | Head::AtLeast => K::B,
                            Head::FloorInt | Head::CeilInt | Head::RoundInt | Head::Int => K::I,
                            Head::Float => K::F,
                            _ => ka,
                        },
                        _ => ka,
                    };
                    rounded[k] = kk == K::F && !matches!(op, Op::Library(Head::Min | Head::Max | Head::Clamp | Head::Abs | Head::Floor | Head::Ceil | Head::Round | Head::Float)) && !(matches!(op, Op::Subtract) && a.len() == 1);
                    kk
                }
                Step::If(_, a, _) | Step::With(a, _) => kinds[*a],
                Step::State(b, s) | Step::After(b, s) => kinds[first(*b, *s)],
                Step::Loop(_) | Step::While(..) | Step::Next(..) | Step::Mark | Step::Give(..) => K::B,
            };
            uniform[k] = hoist && match step {
                Step::Literal(_) | Step::Outside(_) | Step::Side(..) | Step::Mark | Step::Place(Field::Size, _) => true,
                Step::Call(..) | Step::If(..) | Step::With(..) | Step::Hash(..) | Step::HashFloat(_) => step.takes().iter().all(|(t, _)| uniform[*t]),
                _ => false,
            };
        }
        let mut count = [0usize; 3];
        let mut reg = |k: K| { let c = &mut count[k as usize]; *c += 1; Reg(k, *c - 1) };
        let mut regs = Vec::with_capacity(n);
        let mut states = vec![Vec::new(); n];
        for (k, step) in steps.iter().enumerate() {
            regs.push(match step {
                Step::Loop(first) => {
                    states[k] = first.iter().map(|&f| reg(kinds[f])).collect();
                    Reg(K::B, usize::MAX)
                }
                Step::State(b, s) | Step::After(b, s) => states[*b][*s],
                Step::While(..) | Step::Next(..) | Step::Give(..) => Reg(K::B, usize::MAX),
                _ => reg(kinds[k]),
            });
        }
        let mut ends = vec![(0, 0); n];
        for l in kernel.loops() { ends[l.begin] = (l.leave, l.next) }
        let has_marks = !kernel.asks().is_empty() || !kernel.gives().1.is_empty();
        let (mut leads, mut all_slow, mut needs) = (Vec::new(), false, Vec::new());
        if has_marks {
            needs = kernel.needs();
            let mut lead = vec![false; n];
            for k in 0..n {
                lead[k] |= matches!(steps[k], Step::Mark);
                if lead[k] {
                    all_slow |= in_loop[k] || matches!(steps[k], Step::Next(..));
                    for need in &needs[k] { lead[need.by] = true }
                }
            }
            leads = (0..n).rev().filter(|&k| lead[k]).collect();
        }
        let uv = sides.iter().map(|&side| (0..side).map(|t| ((2.0 * f64::from(t) + 1.0) / (2.0 * f64::from(side))) as f32).collect()).collect();
        Plan { kernel, regs, states, ends, uniform, rounded, in_loop, count, leads, needs, all_slow, uv }
    }
}

macro_rules! map2 { ($d:expr, $a:expr, $b:expr, $f:expr) => {{ let (d, a, b) = ($d, $a, $b); for k in 0..N { d[k] = $f(a[k], b[k]) } }} }
macro_rules! map1 { ($d:expr, $a:expr, $f:expr) => {{ let (d, a) = ($d, $a); for k in 0..N { d[k] = $f(a[k]) } }} }

/// The register that is written and those before it.
fn split<T>(all: &mut [T], at: usize) -> (&[T], &mut T) {
    let (before, after) = all.split_at_mut(at);
    (before, &mut after[0])
}

struct Block<'a> { sides: &'a [u32], outside: Outside<'a>, first: usize, lanes: usize }

impl Regs {
    fn new(plan: &Plan<'_>) -> Regs {
        Regs { i: vec![[0; N]; plan.count[0]], f: vec![[0.0; N]; plan.count[1]], b: vec![[true; N]; plan.count[2]] }
    }

    fn copy(&mut self, to: Reg, from: Reg) {
        match to.0 {
            K::F => { let v = self.f[from.1]; self.f[to.1] = v }
            K::I => { let v = self.i[from.1]; self.i[to.1] = v }
            K::B => { let v = self.b[from.1]; self.b[to.1] = v }
        }
    }

    fn copy_where(&mut self, to: Reg, from: Reg, on: &B) {
        match to.0 {
            K::F => { let v = self.f[from.1]; let d = &mut self.f[to.1]; for k in 0..N { d[k] = if on[k] { v[k] } else { d[k] } } }
            K::I => { let v = self.i[from.1]; let d = &mut self.i[to.1]; for k in 0..N { d[k] = if on[k] { v[k] } else { d[k] } } }
            K::B => { let v = self.b[from.1]; let d = &mut self.b[to.1]; for k in 0..N { d[k] = if on[k] { v[k] } else { d[k] } } }
        }
    }

    fn step(&mut self, plan: &Plan<'_>, k: usize, of: &Block<'_>, xyz: &[[i32; N]; 3]) {
        let Reg(kind, to) = plan.regs[k];
        let r = |s: usize| plan.regs[s].1;
        let kk = |s: usize| plan.regs[s].0;
        match &plan.kernel.steps()[k] {
            Step::Literal(v) => self.fill(kind, to, *v),
            Step::Outside(o) => self.fill(kind, to, of.outside.values[*o]),
            Step::Mark => self.b[to] = [true; N],
            Step::Side(ras, d) => self.f[to] = [of.outside.rasters[*ras].sides[*d] as f32; N],
            Step::Texel(ras) => {
                let range = of.first..of.first + of.lanes;
                match of.outside.rasters[*ras].texels {
                    Slice::Int(t) => self.i[to][..of.lanes].copy_from_slice(&t[range]),
                    Slice::Float(t) => self.f[to][..of.lanes].copy_from_slice(&t[range]),
                    Slice::Bool(t) => self.b[to][..of.lanes].copy_from_slice(&t[range]),
                }
            }
            Step::Place(field, d) => match field {
                Field::Px => self.i[to] = xyz[*d],
                Field::Size => self.i[to] = [of.sides[*d] as i32; N],
                Field::Uv => { let t = &plan.uv[*d]; let d_ = &mut self.f[to]; for l in 0..of.lanes { d_[l] = t[xyz[*d][l] as usize] } }
            },
            Step::Read(read) => self.read(plan, read, to, of),
            Step::With(a, _) => self.copy(Reg(kind, to), plan.regs[*a]),
            Step::If(c, a, b) => {
                let c = self.b[r(*c)];
                match kind {
                    K::F => { let (all, d) = split(&mut self.f, to); let (a, b) = (&all[r(*a)], &all[r(*b)]); for k in 0..N { d[k] = if c[k] { a[k] } else { b[k] } } }
                    K::I => { let (all, d) = split(&mut self.i, to); let (a, b) = (&all[r(*a)], &all[r(*b)]); for k in 0..N { d[k] = if c[k] { a[k] } else { b[k] } } }
                    K::B => { let (all, d) = split(&mut self.b, to); let (a, b) = (&all[r(*a)], &all[r(*b)]); for k in 0..N { d[k] = if c[k] { a[k] } else { b[k] } } }
                }
            }
            Step::Hash(a, v) => {
                let words: [u32; N] = match kk(*v) {
                    K::I => self.i[r(*v)].map(|x| x as u32),
                    K::F => self.f[r(*v)].map(|x| if x == 0.0 { 0 } else { x.to_bits() }),
                    K::B => self.b[r(*v)].map(u32::from),
                };
                let (all, d) = split(&mut self.i, to);
                let a = &all[r(*a)];
                for k in 0..N { d[k] = pcg(a[k] as u32 ^ words[k]) as i32 }
            }
            Step::HashFloat(a) => map1!(&mut self.f[to], &self.i[r(*a)], |x: i32| (x as u32 >> 8) as f32 / (1 << 24) as f32),
            Step::Call(op, args) => self.call(plan, *op, args, kind, to),
            _ => unreachable!(),
        }
    }

    fn fill(&mut self, kind: K, to: usize, v: Scalar) {
        match (kind, v) {
            (K::I, Scalar::Int(x)) => self.i[to] = [x; N],
            (K::F, Scalar::Float(x)) => self.f[to] = [x; N],
            (K::B, Scalar::Bool(x)) => self.b[to] = [x; N],
            _ => unreachable!(),
        }
    }

    fn call(&mut self, plan: &Plan<'_>, op: Op, args: &[usize], kind: K, to: usize) {
        let r = |s: usize| plan.regs[args[s]].1;
        let from = plan.regs[args[0]].0;
        match (from, kind) {
            (K::F, K::F) => {
                let (all, d) = split(&mut self.f, to);
                let a = &all[r(0)];
                match op {
                    Op::Subtract if args.len() == 1 => map1!(d, a, |x: f32| -x),
                    Op::Add => map2!(d, a, &all[r(1)], |a: f32, b: f32| a + b),
                    Op::Subtract => map2!(d, a, &all[r(1)], |a: f32, b: f32| a - b),
                    Op::Multiply => map2!(d, a, &all[r(1)], |a: f32, b: f32| a * b),
                    Op::Divide => map2!(d, a, &all[r(1)], |a: f32, b: f32| a / b),
                    Op::Library(Head::Min) => map2!(d, a, &all[r(1)], |a: f32, b: f32| if b < a { b } else { a }),
                    Op::Library(Head::Max) => map2!(d, a, &all[r(1)], |a: f32, b: f32| if a < b { b } else { a }),
                    Op::Library(Head::Clamp) => { let (lo, hi) = (&all[r(1)], &all[r(2)]); for k in 0..N { let x = if a[k] < lo[k] { lo[k] } else { a[k] }; d[k] = if hi[k] < x { hi[k] } else { x } } }
                    Op::Library(Head::Abs) => map1!(d, a, |x: f32| x.abs()),
                    Op::Library(Head::Sqrt) => map1!(d, a, |x: f32| x.sqrt()),
                    Op::Library(Head::Floor) => map1!(d, a, floor),
                    Op::Library(Head::Ceil) => map1!(d, a, ceil),
                    Op::Library(Head::Round) => map1!(d, a, |x: f32| x.round_ties_even()),
                    Op::Library(Head::Fract) => map1!(d, a, |x: f32| x - floor(x)),
                    _ => unreachable!("{op:?}"),
                }
            }
            (K::F, K::B) => {
                let (d, a, b) = (&mut self.b[to], &self.f[r(0)], &self.f[r(1)]);
                match op {
                    Op::Less => map2!(d, a, b, |a, b| a < b),
                    Op::Equal => map2!(d, a, b, |a, b| a == b),
                    Op::Library(Head::Greater) => map2!(d, a, b, |a, b| a > b),
                    Op::Library(Head::AtMost) => map2!(d, a, b, |a, b| a <= b),
                    Op::Library(Head::AtLeast) => map2!(d, a, b, |a, b| a >= b),
                    _ => unreachable!("{op:?}"),
                }
            }
            (K::F, K::I) => {
                let (d, a) = (&mut self.i[to], &self.f[r(0)]);
                match op {
                    Op::Library(Head::FloorInt) => map1!(d, a, |x: f32| floor(x) as i32),
                    Op::Library(Head::CeilInt) => map1!(d, a, |x: f32| ceil(x) as i32),
                    Op::Library(Head::RoundInt) => map1!(d, a, |x: f32| x.round_ties_even() as i32),
                    Op::Library(Head::Int) => map1!(d, a, |x: f32| x as i32),
                    _ => unreachable!("{op:?}"),
                }
            }
            (K::I, K::F) => map1!(&mut self.f[to], &self.i[r(0)], |x: i32| x as f32),
            (K::I, K::I) => {
                let (all, d) = split(&mut self.i, to);
                let a = &all[r(0)];
                match op {
                    Op::Subtract if args.len() == 1 => map1!(d, a, |x: i32| x.wrapping_neg()),
                    Op::Add => map2!(d, a, &all[r(1)], |a: i32, b: i32| a.wrapping_add(b)),
                    Op::Subtract => map2!(d, a, &all[r(1)], |a: i32, b: i32| a.wrapping_sub(b)),
                    Op::Multiply => map2!(d, a, &all[r(1)], |a: i32, b: i32| a.wrapping_mul(b)),
                    Op::Divide => map2!(d, a, &all[r(1)], |a: i32, b: i32| if b == 0 { 0 } else { a.wrapping_div(b) }),
                    Op::Modulo => map2!(d, a, &all[r(1)], |a: i32, b: i32| if b == 0 { 0 } else { a.wrapping_rem(b) }),
                    Op::Library(Head::Min) => map2!(d, a, &all[r(1)], |a: i32, b: i32| a.min(b)),
                    Op::Library(Head::Max) => map2!(d, a, &all[r(1)], |a: i32, b: i32| a.max(b)),
                    Op::Library(Head::Clamp) => { let (lo, hi) = (&all[r(1)], &all[r(2)]); for k in 0..N { d[k] = a[k].max(lo[k]).min(hi[k]) } }
                    Op::Library(Head::Abs) => map1!(d, a, |x: i32| x.wrapping_abs()),
                    _ => unreachable!("{op:?}"),
                }
            }
            (K::I, K::B) => {
                let (d, a, b) = (&mut self.b[to], &self.i[r(0)], &self.i[r(1)]);
                match op {
                    Op::Less => map2!(d, a, b, |a, b| a < b),
                    Op::Equal => map2!(d, a, b, |a, b| a == b),
                    Op::Library(Head::Greater) => map2!(d, a, b, |a, b| a > b),
                    Op::Library(Head::AtMost) => map2!(d, a, b, |a, b| a <= b),
                    Op::Library(Head::AtLeast) => map2!(d, a, b, |a, b| a >= b),
                    _ => unreachable!("{op:?}"),
                }
            }
            (K::B, _) => {
                let (all, d) = split(&mut self.b, to);
                let a = &all[r(0)];
                match op {
                    Op::Not => map1!(d, a, |x: bool| !x),
                    Op::Equal => map2!(d, a, &all[r(1)], |a: bool, b: bool| a == b),
                    Op::Library(Head::And) => map2!(d, a, &all[r(1)], |a: bool, b: bool| a & b),
                    Op::Library(Head::Or) => map2!(d, a, &all[r(1)], |a: bool, b: bool| a | b),
                    _ => unreachable!("{op:?}"),
                }
            }
        }
    }

    fn read(&mut self, plan: &Plan<'_>, read: &Read, to: usize, of: &Block<'_>) {
        let raster = &of.outside.rasters[read.raster];
        let (mut at, mut step) = ([0i32; N], 1i32);
        let mut inside = [true; N];
        for (&(from, next), &side) in read.at.iter().zip(raster.sides) {
            let Reg(kind, from) = plan.regs[from];
            let n = side as i32;
            let next = i32::from(next);
            // An index in a direction, near enough that no sum leaves an i32.
            let mut index = [0i32; N];
            match kind {
                K::I if matches!(read.edge, Edge::Clamp | Edge::Zero) => { let a = &self.i[from]; for k in 0..N { index[k] = a[k].clamp(-2, n + 1) + next } }
                K::I => { let a = &self.i[from]; for k in 0..N { index[k] = (i64::from(a[k]) + i64::from(next)).rem_euclid(2 * i64::from(n)) as i32 } }
                K::F if matches!(read.edge, Edge::Clamp | Edge::Zero) => { let a = &self.f[from]; for k in 0..N { index[k] = a[k].clamp(-2.0, n as f32 + 1.0) as i32 + next } }
                K::F => { let a = &self.f[from]; for k in 0..N { index[k] = (f64::from(a[k]).rem_euclid(2.0 * f64::from(n)) as i64 + i64::from(next)).rem_euclid(2 * i64::from(n)) as i32 } }
                K::B => unreachable!(),
            }
            match read.edge {
                Edge::Clamp => for k in 0..N { at[k] += index[k].clamp(0, n - 1) * step },
                Edge::Zero => for k in 0..N { inside[k] &= index[k] >= 0 && index[k] < n; at[k] += index[k].clamp(0, n - 1) * step },
                Edge::Wrap => for k in 0..N { at[k] += (index[k] % n) * step },
                Edge::Mirror => for k in 0..N { at[k] += (if index[k] < n { index[k] } else { 2 * n - 1 - index[k] }) * step },
            }
            step *= n;
        }
        match raster.texels {
            Slice::Float(t) => { let d = &mut self.f[to]; for k in 0..of.lanes { d[k] = if inside[k] { t[at[k] as usize] } else { 0.0 } } }
            Slice::Int(t) => { let d = &mut self.i[to]; for k in 0..of.lanes { d[k] = if inside[k] { t[at[k] as usize] } else { 0 } } }
            Slice::Bool(t) => { let d = &mut self.b[to]; for k in 0..of.lanes { d[k] = inside[k] && t[at[k] as usize] } }
        }
    }

    fn holds_only_finite(&self, reg: usize, on: Option<&B>, lanes: usize) -> bool {
        let f = &self.f[reg];
        let mut bad = false;
        match on {
            None if lanes == N => for k in 0..N { bad |= !(f[k].abs() < f32::INFINITY) },
            None => for k in 0..lanes { bad |= !(f[k].abs() < f32::INFINITY) },
            Some(on) => for k in 0..lanes { bad |= on[k] & !(f[k].abs() < f32::INFINITY) },
        }
        !bad
    }

    /// Computes a block. Whether every number was finite.
    fn block(&mut self, plan: &Plan<'_>, of: &Block<'_>) -> bool {
        let steps = plan.kernel.steps();
        let mut xyz = [[0i32; N]; 3];
        let (mut x, mut left) = (of.first % of.sides[0] as usize, of.first / of.sides[0] as usize);
        let mut y = left % of.sides[1] as usize;
        left /= of.sides[1] as usize;
        for k in 0..of.lanes {
            xyz[0][k] = x as i32; xyz[1][k] = y as i32; xyz[2][k] = left as i32;
            x += 1;
            if x == of.sides[0] as usize { x = 0; y += 1; if y == of.sides[1] as usize { y = 0; left += 1 } }
        }
        let mut open: Vec<(usize, B)> = Vec::new();
        let mut at = 0;
        while at < steps.len() {
            match &steps[at] {
                Step::Loop(first) => {
                    for (s, &f) in first.iter().enumerate() { self.copy(plan.states[at][s], plan.regs[f]) }
                    let on = open.last().map_or([true; N], |(_, on)| *on);
                    let mut all = on;
                    for on in &mut all[of.lanes..] { *on = false }
                    open.push((at, all));
                }
                Step::While(begin, c) => {
                    let (_, on) = open.last_mut().unwrap();
                    let c = &self.b[plan.regs[*c].1];
                    let mut any = false;
                    for k in 0..N { on[k] &= c[k]; any |= on[k] }
                    if !any { open.pop(); at = plan.ends[*begin].1 }
                }
                Step::Next(begin, values) => {
                    let on = open.last().unwrap().1;
                    // A state can be the value of another: take all, then put them.
                    let states = &plan.states[*begin];
                    if values.len() == 1 { self.copy_where(states[0], plan.regs[values[0]], &on) } else {
                        let taken: Vec<Taken> = values.iter().map(|&v| self.take(plan.regs[v])).collect();
                        for (s, v) in states.iter().zip(&taken) { self.put_where(*s, v, &on) }
                    }
                    at = *begin;
                }
                Step::Give(..) | Step::State(..) | Step::After(..) => {}
                _ if plan.uniform[at] => {}
                _ => {
                    self.step(plan, at, of, &xyz);
                    if plan.rounded[at] && !self.holds_only_finite(plan.regs[at].1, open.last().filter(|_| plan.in_loop[at]).map(|(_, on)| on), of.lanes) { return false }
                }
            }
            at += 1;
        }
        true
    }

    fn take(&self, r: Reg) -> Taken { match r.0 { K::F => Taken::F(self.f[r.1]), K::I => Taken::I(self.i[r.1]), K::B => Taken::B(self.b[r.1]) } }
    fn put_where(&mut self, r: Reg, v: &Taken, on: &B) {
        match v {
            Taken::F(v) => { let d = &mut self.f[r.1]; for k in 0..N { d[k] = if on[k] { v[k] } else { d[k] } } }
            Taken::I(v) => { let d = &mut self.i[r.1]; for k in 0..N { d[k] = if on[k] { v[k] } else { d[k] } } }
            Taken::B(v) => { let d = &mut self.b[r.1]; for k in 0..N { d[k] = if on[k] { v[k] } else { d[k] } } }
        }
    }

    /// Which lanes need each step that leads to a mark, by its number.
    fn marks(&self, plan: &Plan<'_>, needed: &mut Vec<B>) {
        let last = plan.kernel.steps().len() - 1;
        needed.resize(last + 1, [false; N]);
        for &k in &plan.leads {
            if k == last { needed[k] = [true; N]; continue }
            let mut on = [false; N];
            for need in &plan.needs[k] {
                let by = if need.by == last { [true; N] } else { needed[need.by] };
                match need.under {
                    None => for l in 0..N { on[l] |= by[l] },
                    Some((c, holds)) => { let c = &self.b[plan.regs[c].1]; for l in 0..N { on[l] |= by[l] & (c[l] == holds) } }
                }
            }
            needed[k] = on;
        }
    }
}

enum Taken { F(F), I(I), B(B) }

enum Out<'o> { F(&'o mut [f32]), I(&'o mut [i32]), B(&'o mut [bool]) }

impl<'o> Out<'o> {
    fn split(self, at: usize) -> (Out<'o>, Out<'o>) {
        match self {
            Out::F(o) => { let (a, b) = o.split_at_mut(at); (Out::F(a), Out::F(b)) }
            Out::I(o) => { let (a, b) = o.split_at_mut(at); (Out::I(a), Out::I(b)) }
            Out::B(o) => { let (a, b) = o.split_at_mut(at); (Out::B(a), Out::B(b)) }
        }
    }
    fn put(&mut self, at: usize, lanes: usize, regs: &Regs, r: Reg, on: Option<&B>) {
        match (self, r.0) {
            (Out::F(o), K::F) => { o[at..at + lanes].copy_from_slice(&regs.f[r.1][..lanes]); if let Some(on) = on { for k in 0..lanes { if !on[k] { o[at + k] = 0.0 } } } }
            (Out::I(o), K::I) => { o[at..at + lanes].copy_from_slice(&regs.i[r.1][..lanes]); if let Some(on) = on { for k in 0..lanes { if !on[k] { o[at + k] = 0 } } } }
            (Out::B(o), K::B) => { o[at..at + lanes].copy_from_slice(&regs.b[r.1][..lanes]); if let Some(on) = on { for k in 0..lanes { if !on[k] { o[at + k] = false } } } }
            _ => unreachable!(),
        }
    }
    fn put_texels(&mut self, at: usize, t: &Texels) {
        match (self, t) {
            (Out::F(o), Texels::Float(t)) => o[at..at + t.len()].copy_from_slice(t),
            (Out::I(o), Texels::Int(t)) => o[at..at + t.len()].copy_from_slice(t),
            (Out::B(o), Texels::Bool(t)) => o[at..at + t.len()].copy_from_slice(t),
            _ => unreachable!(),
        }
    }
}

struct Said { finite: bool, needed: Vec<bool>, slow: usize }

/// How many texels a thread takes at once.
const TAKE: usize = 32 * N;

impl Device for Cpu {
    fn texels(&mut self, kernel: &Kernel, sides: &[u32], outside: Outside<'_>) -> Result<Given, Refusal> {
        let total: usize = sides.iter().map(|&s| s as usize).product();
        let plan = Plan::new(kernel, sides, outside, self.hoist);
        let (gives, notes) = kernel.gives();
        // For each result the register it comes from, and the mark under which it counts.
        let mut from: Vec<(Option<usize>, Option<usize>)> = gives.iter().map(|&g| (Some(g), None)).collect();
        for note in notes {
            from.push((None, Some(note.mark)));
            from.extend(note.gives.iter().map(|&g| (Some(g), Some(note.mark))));
        }
        let mut results: Vec<Texels> = from.iter().map(|(g, _)| match g.map_or(K::B, |g| plan.regs[g].0) {
            K::F => Texels::Float(vec![0.0; total]),
            K::I => Texels::Int(vec![0; total]),
            K::B => Texels::Bool(vec![false; total]),
        }).collect();
        let mut rest: Vec<Out<'_>> = results.iter_mut().map(|t| match t {
            Texels::Float(t) => Out::F(t), Texels::Int(t) => Out::I(t), Texels::Bool(t) => Out::B(t), _ => unreachable!(),
        }).collect();
        let mut chunks = Vec::new();
        for first in (0..total).step_by(TAKE) {
            let len = TAKE.min(total - first);
            let (now, later): (Vec<_>, Vec<_>) = rest.into_iter().map(|o| o.split(len)).unzip();
            rest = later;
            chunks.push((first, len, now));
        }
        drop(rest);
        chunks.reverse();
        // What is the same in all texels, once.
        let mut regs = Regs::new(&plan);
        let mut finite_same = true;
        let same = Block { sides, outside, first: 0, lanes: N };
        for k in 0..kernel.steps().len() {
            if plan.uniform[k] {
                regs.step(&plan, k, &same, &[[0; N]; 3]);
                finite_same &= !plan.rounded[k] || regs.holds_only_finite(plan.regs[k].1, None, N);
            }
        }
        let threads = self.threads.min(chunks.len()).max(1);
        let work = kernel.steps().len() * total;
        let threads = if work < 400_000 { 1 } else { threads };
        let queue = Mutex::new(chunks);
        let run = |mut regs: Regs| -> Said {
            let mut said = Said { finite: true, needed: vec![false; kernel.asks().len()], slow: 0 };
            let mut needed: Vec<B> = Vec::new();
            loop {
                let Some((begin, len, mut out)) = queue.lock().unwrap().pop() else { return said };
                for first in (0..len).step_by(N) {
                    let lanes = N.min(len - first);
                    let block = Block { sides, outside, first: begin + first, lanes };
                    if plan.all_slow || !finite_same || !regs.block(&plan, &block) {
                        said.slow += 1;
                        let traced = kernel.trace(sides, outside, block.first..block.first + lanes);
                        said.finite &= !traced.not_finite.contains(&true);
                        for (a, b) in said.needed.iter_mut().zip(&traced.given.needed) { *a |= b }
                        for (o, t) in out.iter_mut().zip(&traced.given.texels) { o.put_texels(first, t) }
                        continue;
                    }
                    if !plan.leads.is_empty() {
                        regs.marks(&plan, &mut needed);
                        for (a, &m) in said.needed.iter_mut().zip(kernel.asks()) { *a |= needed[m][..lanes].contains(&true) }
                    }
                    for (o, (g, m)) in out.iter_mut().zip(&from) {
                        match (g, m) {
                            (Some(g), None) => o.put(first, lanes, &regs, plan.regs[*g], None),
                            (Some(g), Some(m)) => o.put(first, lanes, &regs, plan.regs[*g], Some(&needed[*m])),
                            (None, Some(m)) => if let Out::B(o) = o { o[first..first + lanes].copy_from_slice(&needed[*m][..lanes]) },
                            _ => unreachable!(),
                        }
                    }
                }
            }
        };
        let said: Vec<Said> = if threads == 1 { vec![run(regs)] } else {
            std::thread::scope(|scope| {
                let all: Vec<_> = (0..threads).map(|_| { let regs = regs.clone(); let run = &run; scope.spawn(move || run(regs)) }).collect();
                all.into_iter().map(|t| t.join().unwrap()).collect()
            })
        };
        let mut needed = vec![false; kernel.asks().len()];
        let mut finite = true;
        for s in &said { finite &= s.finite; self.slow += s.slow; for (a, b) in needed.iter_mut().zip(&s.needed) { *a |= b } }
        self.blocks += total.div_ceil(N);
        match finite { true => Ok(Given { texels: results, needed }), false => Err(Refusal::NotFinite(needed)) }
    }
}

/// The CPU fast and step by step, compared bit by bit.
pub struct Both(pub Cpu, pub usize);
impl Device for Both {
    fn texels(&mut self, kernel: &Kernel, sides: &[u32], outside: Outside<'_>) -> Result<Given, Refusal> {
        let fast = self.0.texels(kernel, sides, outside);
        let total: usize = sides.iter().map(|&s| s as usize).product();
        let mut finite = true;
        let mut needed = vec![false; kernel.asks().len()];
        for first in (0..total).step_by(4096) {
            let t = kernel.trace(sides, outside, first..total.min(first + 4096));
            finite &= !t.not_finite.contains(&true);
            for (a, b) in needed.iter_mut().zip(&t.given.needed) { *a |= b }
            if let Ok(f) = &fast {
                for (n, (f, t)) in f.texels.iter().zip(&t.given.texels).enumerate() {
                    let same = match (f, t) {
                        (Texels::Float(f), Texels::Float(t)) => f[first..].iter().zip(t).all(|(a, b)| a.to_bits() == b.to_bits()),
                        (Texels::Int(f), Texels::Int(t)) => f[first..first + t.len()] == t[..],
                        (Texels::Bool(f), Texels::Bool(t)) => f[first..first + t.len()] == t[..],
                        _ => false,
                    };
                    assert!(same, "result {n} differs from texel {first} on: {kernel:?}");
                }
            }
        }
        let said = match &fast { Ok(f) => (&f.needed, true), Err(Refusal::NotFinite(n)) => (n, false), _ => unreachable!() };
        assert_eq!(said, (&needed, finite), "{kernel:?}");
        self.1 += 1;
        fast
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn floor_is_floor() {
        std::thread::scope(|s| for part in 0..4u64 { s.spawn(move || for b in (part << 30)..((part + 1) << 30) {
            let x = f32::from_bits(b as u32);
            if x.is_nan() { continue }
            assert_eq!(super::floor(x).to_bits(), x.floor().to_bits(), "{x}");
            assert_eq!(super::ceil(x).to_bits(), x.ceil().to_bits(), "{x}");
        }); });
    }
}
