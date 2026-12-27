//! What is known of a kernel before its first block is computed: in which register each step puts its
//! value, which steps give the same in every texel, which of them can leave the finite numbers, and
//! under which conditions a texel needs them.

use std::collections::BTreeMap;

use super::registers::Registers;
use super::{Around, Here, Lanes};
use crate::kernel::{Field, Kernel, Kind, Need, Scalar, Step};
use crate::library::Head;
use crate::op::Op;

/// Where the values of a step lie: in this one of the registers of its type.
#[derive(Clone, Copy, Debug)]
pub(super) struct Register {
    pub(super) kind: Kind,
    pub(super) number: usize,
}

/// That a condition holds, or that it does not, where another guard lets a texel come to it.
pub(super) struct Guard {
    pub(super) around: usize,
    pub(super) condition: usize,
    pub(super) holding: bool,
    /// The step with which all of its conditions are known.
    known: usize,
}

/// What the end of a round puts into a state for the next one.
pub(super) struct Update {
    pub(super) state: Register,
    pub(super) value: Register,
    /// The step of a condition, where the state stays as it is in the lanes in which that does not hold, or
    /// in which it does.
    pub(super) under: Option<(usize, bool)>,
}

/// The guard of what every texel needs.
pub(super) const ALWAYS: usize = 0;

pub(super) struct Plan<'k> {
    pub(super) kernel: &'k Kernel,
    /// For each step its register; one without a value has one that nothing reads, and one that hands
    /// on what another gives has that of the other.
    pub(super) registers: Vec<Register>,
    /// For each [`Step::Loop`] the registers of its states, for any other step none.
    pub(super) states: Vec<Vec<Register>>,
    /// For each [`Step::Next`] the states that it changes, for any other step none.
    pub(super) updates: Vec<Vec<Update>>,
    /// The steps that only say which value a state keeps: the updates say that, and nothing else reads them.
    pub(super) is_told: Vec<bool>,
    /// For each [`Step::Loop`] its [`Step::Next`].
    pub(super) ends: Vec<usize>,
    /// How many registers there are of each type, in the order of [`Kind`].
    pub(super) counts: [usize; 3],
    /// The steps that give the same in all texels: they are computed once.
    pub(super) same: Vec<bool>,
    /// The steps that can give a `Float` that is not finite from finite ones.
    pub(super) rounds: Vec<bool>,
    /// Of these the ones that no other one shows: where they are not finite, it is not finite either.
    pub(super) shows: Vec<bool>,
    pub(super) has_loops: bool,
    /// The first is [`ALWAYS`]; every other one comes behind the one around it.
    pub(super) guards: Vec<Guard>,
    /// For each step the guard without which no texel needs it, as far as that is known before it: more
    /// texels may pass than need it.
    pub(super) guard: Vec<usize>,
    /// The steps that take a mark for which the kernel asks.
    pub(super) takes_a_mark: Vec<bool>,
    /// For each step the guards that are known with it.
    pub(super) known: Vec<Vec<usize>>,
    /// For each step where to go on where its guard lets no texel pass: behind the steps that then have nothing
    /// to do either.
    pub(super) behind: Vec<usize>,
    needs: Vec<Vec<Need>>,
    /// From which step on one has to know which texels need it, to say that of the marks of the notes; and how
    /// many steps those are. Every texel needs the marks before it.
    noted_from: usize,
    pub(super) to_note: usize,
    /// The middles of the texels along a row (RASTER-11), where the kernel reads them and there are not too
    /// many: it takes longer to compute one than most steps.
    pub(super) middles: Vec<f32>,
}

/// The lanes in which a value hangs on a guess, if there are any.
pub(super) type Guessed<const N: usize> = Option<Box<Lanes<bool, N>>>;

/// How many middles there are at most: more texels than any screen has in a row.
const MOST_MIDDLES: u32 = 1 << 16;

impl<'k> Plan<'k> {
    pub(super) fn of(kernel: &'k Kernel, sides: &[u32], outside: Around<'_>) -> Plan<'k> {
        let steps = kernel.steps();
        let loops = kernel.loops();
        let mut ends = vec![0; steps.len()];
        for of in &loops {
            ends[of.begin] = of.next;
        }
        let mut kinds: Vec<Kind> = Vec::with_capacity(steps.len());
        let mut same: Vec<bool> = Vec::with_capacity(steps.len());
        for step in steps {
            kinds.push(kind(step, steps, &kinds, outside));
            same.push(is_the_same(step, &same));
        }
        let mut counts = [0; 3];
        let mut register = |kind: Kind| {
            let count = &mut counts[kind as usize];
            *count += 1;
            Register {
                kind,
                number: *count - 1,
            }
        };
        let mut registers: Vec<Register> = Vec::with_capacity(steps.len());
        let mut states: Vec<Vec<Register>> = vec![Vec::new(); steps.len()];
        for (k, step) in steps.iter().enumerate() {
            if let Step::Loop(first) = step {
                states[k] = first.iter().map(|&of| register(kinds[of])).collect();
            }
            registers.push(match step {
                Step::State(begin, state) | Step::After(begin, state) => states[*begin][*state],
                Step::With(value, _) => registers[*value],
                _ => register(kinds[k]),
            });
        }
        let needs = kernel.needs();
        let mut updates: Vec<Vec<Update>> = steps.iter().map(|_| Vec::new()).collect();
        let mut is_told = vec![false; steps.len()];
        for of in &loops {
            let Step::Next(_, values) = &steps[of.next] else {
                unreachable!("a loop ends there")
            };
            for (k, &value) in values.iter().enumerate() {
                let is_the_state = |step: usize| steps[step] == Step::State(of.begin, k);
                let (mut last, mut by) = (value, of.next);
                while let Step::With(value, _) = steps[last] {
                    (last, by) = (value, last);
                }
                let mut one = (value, None);
                if let Step::If(condition, then, otherwise) = steps[last]
                    && needs[last].iter().all(|need| need.by == by)
                {
                    if is_the_state(otherwise) {
                        one = (then, Some((condition, true)));
                    } else if is_the_state(then) {
                        one = (otherwise, Some((condition, false)));
                    }
                }
                is_told[last] |= one.1.is_some();
                if !is_the_state(last) {
                    updates[of.next].push(Update {
                        state: states[of.begin][k],
                        value: registers[one.0],
                        under: one.1,
                    });
                }
            }
        }
        // What a note gives is computed for every texel: a guard goes by what the values need.
        let (guards, guard) = match kernel.gives() {
            (_, []) => guards(&needs),
            _ => guards(&kernel.needs_with_the_notes()),
        };
        let mut takes_a_mark = vec![false; steps.len()];
        for by in kernel.asks().iter().flat_map(|&mark| &needs[mark]) {
            takes_a_mark[by.by] = true;
        }
        let mut known = vec![Vec::new(); steps.len()];
        for (number, guard) in guards.iter().enumerate().skip(1) {
            known[guard.known].push(number);
        }
        let mut behind: Vec<usize> = (1..=steps.len()).collect();
        for at in (1..steps.len()).rev() {
            let is_plain = !matches!(steps[at], Step::Loop(_) | Step::While(..) | Step::Next(..));
            if is_plain && guard[at] == guard[at - 1] && known[at].is_empty() {
                behind[at - 1] = behind[at];
            }
        }
        let rounds = steps.iter().zip(&kinds);
        let rounds = rounds.map(|(step, &kind)| kind == Kind::Float && can_leave(step));
        let rounds: Vec<bool> = rounds.collect();
        // Where a round leaves off some texels it is another one from there on. The loops end from the
        // inside out.
        let mut round = vec![0; steps.len()];
        for of in loops.iter().rev() {
            round[of.begin + 1..=of.leave].fill(of.begin);
            round[of.leave + 1..=of.next].fill(of.leave);
        }
        let mut shows = rounds.clone();
        let mut is_seen = rounds.clone();
        for step in (0..steps.len()).rev() {
            let by_another = needs[step].iter().any(|need| {
                need.under.is_none()
                    && is_seen[need.by]
                    && guard[need.by] == guard[step]
                    && round[need.by] == round[step]
                    && hands_on(&steps[need.by], step)
            });
            shows[step] &= !by_another;
            is_seen[step] |= by_another && kinds[step] == Kind::Float;
        }
        let row = match steps.contains(&Step::Place(Field::Uv, 0)) && sides[0] <= MOST_MIDDLES {
            true => sides[0],
            false => 0,
        };
        let middles = (0..row).map(|texel| super::middle(texel, row));
        let (_, notes) = kernel.gives();
        let always = match notes {
            [] => Vec::new(),
            _ => kernel.always_needed(outside.values),
        };
        let marks = notes.iter().map(|note| note.mark);
        let noted_from = marks.filter(|&mark| !always[mark]).min();
        let noted_from = noted_from.unwrap_or(steps.len());
        Plan {
            kernel,
            registers,
            states,
            updates,
            is_told,
            ends,
            counts,
            same,
            rounds,
            shows,
            has_loops: !loops.is_empty(),
            guards,
            guard,
            takes_a_mark,
            known,
            behind,
            needs,
            to_note: steps.len() - noted_from,
            noted_from,
            middles: middles.collect(),
        }
    }

    /// For each step of a kernel without loops the lanes in which its value hangs on a mark that the kernel asks
    /// for, once its values are there; none where there are no such lanes. `holds` gives those of a condition.
    pub(super) fn guessed<'r, const N: usize>(
        &self,
        holds: impl Fn(Register) -> &'r Lanes<bool, N>,
    ) -> Vec<Guessed<N>> {
        let mut guessed: Vec<Guessed<N>> = vec![None; self.needs.len()];
        for &mark in self.kernel.asks() {
            guessed[mark] = Some(Box::new([true; N]));
        }
        for step in 0..self.needs.len() {
            let Some(of) = guessed[step].take() else {
                continue;
            };
            for need in &self.needs[step] {
                let on = self.under(&of, need, &holds);
                let by = guessed[need.by].get_or_insert_with(|| Box::new([false; N]));
                or(by, &on);
            }
            guessed[step] = Some(of);
        }
        guessed
    }

    /// The lanes that surely need each step of a kernel without loops, once its values are there: those that
    /// need it whatever stands for the marks ([`Kernel::trace_with`]).
    pub(super) fn needed<'r, const N: usize>(
        &self,
        lanes: usize,
        guessed: &[Guessed<N>],
        holds: impl Fn(Register) -> &'r Lanes<bool, N>,
    ) -> Vec<Lanes<bool, N>> {
        self.needed_from(0, lanes, guessed, holds)
    }

    /// The same for the steps from this one on; of those before it, it says nothing.
    fn needed_from<'r, const N: usize>(
        &self,
        first: usize,
        lanes: usize,
        guessed: &[Guessed<N>],
        holds: impl Fn(Register) -> &'r Lanes<bool, N>,
    ) -> Vec<Lanes<bool, N>> {
        let last = self.needs.len() - 1;
        let mut needed = vec![[false; N]; last + 1];
        needed[last][..lanes].fill(true);
        for step in (first..last).rev() {
            let mut on = [false; N];
            for need in &self.needs[step] {
                let by = self.under(&needed[need.by], need, &holds);
                match need.under {
                    Some((condition, _)) => or(&mut on, &super::without(&by, &guessed[condition])),
                    None => or(&mut on, &by),
                }
            }
            needed[step] = on;
        }
        needed
    }

    /// For each note the lanes that need its mark, once a block has said that each lane has what it needs.
    pub(super) fn noted<const N: usize>(
        &self,
        lanes: usize,
        registers: &Registers<N>,
    ) -> Vec<Lanes<bool, N>> {
        let (_, notes) = self.kernel.gives();
        let mut all = [false; N];
        all[..lanes].fill(true);
        if self.to_note == 0 {
            return vec![all; notes.len()];
        }
        // No lane needs a guess: what hangs on one is nothing that a lane needs.
        let guessed = vec![None; self.needs.len()];
        let holds = |of: Register| &registers.bools[of.number];
        let needed = self.needed_from(self.noted_from, lanes, &guessed, holds);
        let marks = notes.iter().map(|note| match note.mark < self.noted_from {
            true => all,
            false => needed[note.mark],
        });
        marks.collect()
    }

    /// Those of these lanes in which the condition of the need holds.
    fn under<'r, const N: usize>(
        &self,
        lanes: &Lanes<bool, N>,
        need: &Need,
        holds: impl Fn(Register) -> &'r Lanes<bool, N>,
    ) -> Lanes<bool, N> {
        let Some((condition, holding)) = need.under else {
            return *lanes;
        };
        let holds = holds(self.registers[condition]);
        super::both(lanes, &holds.map(|holds| holds == holding))
    }
}

fn or<const N: usize>(all: &mut Lanes<bool, N>, more: &Lanes<bool, N>) {
    all.iter_mut()
        .zip(more)
        .for_each(|(all, more)| *all |= more);
}

/// The guards of a kernel, and for each step which one it has.
fn guards(needs: &[Vec<Need>]) -> (Vec<Guard>, Vec<usize>) {
    let mut guards = vec![Guard {
        around: ALWAYS,
        condition: 0,
        holding: true,
        known: 0,
    }];
    let mut numbers = BTreeMap::new();
    let mut guard = vec![ALWAYS; needs.len()];
    for (step, needs) in needs.iter().enumerate().rev() {
        let mut of_all: Option<usize> = None;
        for need in needs {
            let around = guard[need.by];
            let mut one = match need.under {
                None => around,
                Some((condition, holding)) => {
                    let number = numbers.entry((around, condition, holding));
                    *number.or_insert_with(|| {
                        guards.push(Guard {
                            around,
                            condition,
                            holding,
                            known: condition.max(guards[around].known),
                        });
                        guards.len() - 1
                    })
                }
            };
            // The one around both: it comes before them.
            let mut other = of_all.unwrap_or(one);
            while one != other {
                match one > other {
                    true => one = guards[one].around,
                    false => other = guards[other].around,
                }
            }
            of_all = Some(one);
        }
        let mut one = of_all.unwrap_or(ALWAYS);
        while one != ALWAYS && guards[one].known >= step {
            one = guards[one].around;
        }
        guard[step] = one;
    }
    (guards, guard)
}

/// The type of the value of this step, where `kinds` are those of the steps before it.
fn kind(step: &Step, steps: &[Step], kinds: &[Kind], outside: Around<'_>) -> Kind {
    let of_texels = |raster: usize| match outside.rasters[raster].texels {
        Here::Int(_) => Kind::Int,
        Here::Float(_) => Kind::Float,
        Here::Bool(_) => Kind::Bool,
    };
    let of_scalar = |value: Scalar| match value {
        Scalar::Int(_) => Kind::Int,
        Scalar::Float(_) => Kind::Float,
        Scalar::Bool(_) => Kind::Bool,
    };
    match step {
        Step::Literal(value) => of_scalar(*value),
        Step::Outside(k) => of_scalar(outside.values[*k]),
        Step::Texel(raster) => of_texels(*raster),
        Step::Read(read) => of_texels(read.raster),
        Step::Side(..)
        | Step::HashFloat(_)
        | Step::Noise(..)
        | Step::Half(_)
        | Step::Place(Field::Uv, _) => Kind::Float,
        Step::Place(..) | Step::Hash(..) => Kind::Int,
        Step::Same(..) => Kind::Bool,
        Step::Call(op, args) => match op {
            Op::Less | Op::Equal | Op::Not => Kind::Bool,
            Op::Library(Head::And | Head::Or | Head::Greater | Head::AtMost | Head::AtLeast) => {
                Kind::Bool
            }
            Op::Library(Head::FloorInt | Head::CeilInt | Head::RoundInt | Head::Int) => Kind::Int,
            Op::Library(Head::Float) => Kind::Float,
            _ => kinds[args[0]],
        },
        Step::If(_, value, _) | Step::With(value, _) => kinds[*value],
        Step::State(begin, state) | Step::After(begin, state) => match &steps[*begin] {
            Step::Loop(first) => kinds[first[*state]],
            _ => unreachable!("a state is one of a loop"),
        },
        // Only a mark has a value.
        Step::Loop(_) | Step::While(..) | Step::Next(..) | Step::Mark | Step::Give(..) => {
            Kind::Bool
        }
    }
}

/// Whether this step gives the same in all texels, and in each round of a loop, where `same` says it of
/// the steps before it.
fn is_the_same(step: &Step, same: &[bool]) -> bool {
    match step {
        Step::Literal(_)
        | Step::Outside(_)
        | Step::Side(..)
        | Step::Mark
        | Step::Place(Field::Size, _) => true,
        Step::With(value, _) => same[*value],
        Step::Call(..)
        | Step::If(..)
        | Step::Hash(..)
        | Step::Same(..)
        | Step::HashFloat(_)
        | Step::Noise(..)
        | Step::Half(_) => step.takes().iter().all(|&(of, _)| same[of]),
        _ => false,
    }
}

/// Whether this step gives no finite number where the other one, which it takes, does not.
fn hands_on(step: &Step, of: usize) -> bool {
    match step {
        Step::Call(Op::Add | Op::Subtract | Op::Multiply, _) => true,
        Step::Call(Op::Divide, args) => args[0] == of && args[1] != of,
        Step::Call(Op::Library(Head::Sqrt | Head::Abs), _) | Step::Half(_) => true,
        _ => false,
    }
}

/// Whether this step can give a `Float` that is not finite where all it takes are.
fn can_leave(step: &Step) -> bool {
    match step {
        Step::Call(Op::Subtract, args) => args.len() > 1,
        Step::Call(Op::Add | Op::Multiply | Op::Divide, _) => true,
        // The root of a negative number is none, and neither is its logarithm; `binary16` has fewer numbers.
        Step::Call(
            Op::Library(
                Head::Sqrt
                | Head::Fract
                | Head::Tan
                | Head::Asin
                | Head::Acos
                | Head::Exp
                | Head::Log
                | Head::Pow,
            ),
            _,
        )
        | Step::Half(_) => true,
        _ => false,
    }
}
