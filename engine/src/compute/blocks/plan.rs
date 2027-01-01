//! What is known of a kernel before its first block is computed: in which register each step puts its
//! value, which steps give the same in every texel, and under which conditions a texel needs them.

use std::collections::BTreeMap;

use super::registers::Registers;
use super::{Around, Here, MANY, On};
use crate::compute::small::{Small, kind_of, small_of};
use crate::kernel::{Field, Kernel, Kind, Need, Step};

/// Where the values of a step lie, and of which type they are.
#[derive(Clone, Copy, Debug)]
pub(super) struct Register {
    pub(super) kind: Kind,
    pub(super) number: usize,
}

/// That a condition holds, or that it does not, where another guard lets a texel come to it.
pub(in crate::compute) struct Guard {
    pub(in crate::compute) around: usize,
    pub(in crate::compute) condition: usize,
    pub(in crate::compute) holding: bool,
    /// The step with which all of its conditions are known.
    pub(in crate::compute) known: usize,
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
pub(in crate::compute) const ALWAYS: usize = 0;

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
    /// For each [`Step::Loop`] the steps of which the largest says how many rounds it makes ([`Kernel::rounds`]), if any do.
    pub(super) rounds: Vec<Vec<usize>>,
    pub(super) count: usize,
    /// For each step that is a small one what it computes.
    pub(super) small: Vec<Option<Small>>,
    /// The steps that give the same in all texels: they are computed once.
    pub(super) same: Vec<bool>,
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
pub(super) type Guessed = Option<Box<On>>;

/// How many middles there are at most: more texels than any screen has in a row.
const MOST_MIDDLES: u32 = 1 << 16;

impl<'k> Plan<'k> {
    pub(super) fn of(kernel: &'k Kernel, sides: &[u32], outside: Around<'_>) -> Plan<'k> {
        let steps = kernel.steps();
        let loops = kernel.loops();
        let mut ends = vec![0; steps.len()];
        let mut rounds = vec![Vec::new(); steps.len()];
        for of in &loops {
            ends[of.begin] = of.next;
            rounds[of.begin] = kernel.rounds(of).unwrap_or_default();
        }
        let values: Vec<Kind> = outside.values.iter().map(|&value| kind_of(value)).collect();
        let rasters = outside.rasters.iter().map(|raster| match raster.texels {
            Here::Int(_) => Kind::Int,
            Here::Float(_) => Kind::Float,
            Here::Bool(_) => Kind::Bool,
        });
        let kinds = kinds(steps, &values, &rasters.collect::<Vec<_>>());
        let mut same: Vec<bool> = Vec::with_capacity(steps.len());
        for step in steps {
            same.push(is_the_same(step, &same));
        }
        let mut count = 0;
        let mut register = |kind: Kind| {
            count += 1;
            Register {
                kind,
                number: count - 1,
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
        let small = steps.iter().zip(&registers).map(|(step, to)| {
            let lies = |step: usize| {
                let Register { kind, number } = registers[step];
                (number as u32, kind)
            };
            small_of(step, lies, to.number as u32).map(|(small, _)| small)
        });
        let small = small.collect();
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
            rounds,
            count,
            small,
            same,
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
    /// for, once its values are there; none where there are no such lanes.
    pub(super) fn guessed(&self, registers: &Registers) -> Vec<Guessed> {
        let mut guessed: Vec<Guessed> = vec![None; self.needs.len()];
        for &mark in self.kernel.asks() {
            guessed[mark] = Some(Box::new([true; MANY]));
        }
        for step in 0..self.needs.len() {
            let Some(of) = guessed[step].take() else {
                continue;
            };
            for need in &self.needs[step] {
                let on = self.under(&of, need, registers);
                let by = guessed[need.by].get_or_insert_with(|| Box::new([false; MANY]));
                or(by, &on);
            }
            guessed[step] = Some(of);
        }
        guessed
    }

    /// The lanes that surely need each step of a kernel without loops, once its values are there: those that
    /// need it whatever stands for the marks ([`Kernel::trace_with`]).
    pub(super) fn needed(
        &self,
        lanes: usize,
        guessed: &[Guessed],
        registers: &Registers,
    ) -> Vec<On> {
        self.needed_from(0, lanes, guessed, registers)
    }

    /// The same for the steps from this one on; of those before it, it says nothing.
    fn needed_from(
        &self,
        first: usize,
        lanes: usize,
        guessed: &[Guessed],
        registers: &Registers,
    ) -> Vec<On> {
        let last = self.needs.len() - 1;
        let mut needed = vec![[false; MANY]; last + 1];
        needed[last][..lanes].fill(true);
        for step in (first..last).rev() {
            let mut on = [false; MANY];
            for need in &self.needs[step] {
                let by = self.under(&needed[need.by], need, registers);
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
    pub(super) fn noted(&self, lanes: usize, registers: &Registers) -> Vec<On> {
        let (_, notes) = self.kernel.gives();
        let mut all = [false; MANY];
        all[..lanes].fill(true);
        if self.to_note == 0 {
            return vec![all; notes.len()];
        }
        // No lane needs a guess: what hangs on one is nothing that a lane needs.
        let guessed = vec![None; self.needs.len()];
        let needed = self.needed_from(self.noted_from, lanes, &guessed, registers);
        let marks = notes.iter().map(|note| match note.mark < self.noted_from {
            true => all,
            false => needed[note.mark],
        });
        marks.collect()
    }

    /// Those of these lanes in which the condition of the need holds.
    fn under(&self, lanes: &On, need: &Need, registers: &Registers) -> On {
        let Some((condition, holding)) = need.under else {
            return *lanes;
        };
        super::both(
            lanes,
            &registers.where_it_is(self.registers[condition], holding),
        )
    }
}

fn or(all: &mut On, more: &On) {
    all.iter_mut()
        .zip(more)
        .for_each(|(all, more)| *all |= more);
}

/// The guards of a kernel, and for each step which one it has.
pub(in crate::compute) fn guards(needs: &[Vec<Need>]) -> (Vec<Guard>, Vec<usize>) {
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

/// The types of the values of these steps, where those are the types of the values and of the rasters from outside.
pub(in crate::compute) fn kinds(steps: &[Step], values: &[Kind], rasters: &[Kind]) -> Vec<Kind> {
    let mut kinds = Vec::with_capacity(steps.len());
    for step in steps {
        kinds.push(kind(step, steps, &kinds, [values, rasters]));
    }
    kinds
}

/// The type of the value of this step, where `kinds` are those of the steps before it.
fn kind(step: &Step, steps: &[Step], kinds: &[Kind], [values, rasters]: [&[Kind]; 2]) -> Kind {
    match step {
        Step::Literal(value) => kind_of(*value),
        Step::Outside(k) => values[*k],
        Step::Texel(raster) => rasters[*raster],
        Step::Read(read) => rasters[read.raster],
        Step::Side(..) | Step::Place(Field::Uv, _) => Kind::Float,
        Step::Place(..) => Kind::Int,
        Step::With(value, _) => kinds[*value],
        Step::State(begin, state) | Step::After(begin, state) => match &steps[*begin] {
            Step::Loop(first) => kinds[first[*state]],
            _ => unreachable!("a state is one of a loop"),
        },
        // Only a mark has a value.
        Step::Loop(_) | Step::While(..) | Step::Next(..) | Step::Mark | Step::Give(..) => {
            Kind::Bool
        }
        step => {
            let (_, kind) = small_of(step, |step| (0, kinds[step]), 0).expect("it is a small step");
            kind
        }
    }
}

/// Whether this step gives the same in all texels, and in each round of a loop, where `same` says it of
/// the steps before it.
fn is_the_same(step: &Step, same: &[bool]) -> bool {
    match step {
        Step::Literal(_)
        | Step::Outside(_)
        | Step::Side(_, _, None)
        | Step::Mark
        | Step::Place(Field::Size, _) => true,
        Step::With(value, _) => same[*value],
        Step::Side(..)
        | Step::Call(..)
        | Step::If(..)
        | Step::Hash(..)
        | Step::Same(..)
        | Step::HashFloat(_)
        | Step::Noise(..)
        | Step::Half(_) => step.takes().iter().all(|&(of, _)| same[of]),
        _ => false,
    }
}
