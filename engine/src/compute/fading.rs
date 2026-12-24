//! `xfade` with a `:time` in a kernel over the elements of a pool: the weights that `fade` makes of the
//! value on the CPU (FADE-31 to FADE-36), and the mean of the branches that run (FADE-17).
//!
//! An element has for itself which cases have a weight. So the kernel computes with every case that one
//! of the elements has, or had in the tick before, and says of each whether the element has it.

use std::collections::BTreeMap;

use super::cells::{Fading, Key};
use super::held::{Case, Held, What, number_of};
use super::kernel::{At, Branch, Builder, NO_KERNEL, Slower};
use super::{Walk, both};
use crate::column::{Column, Data};
use crate::kernel::{Scalar, Step};
use crate::library::Head;
use crate::op::Op;
use crate::part::FAULT;
use crate::time::in_seconds;

/// What an element keeps of a case: the step that says whether it has the case, none where every one
/// does, that of its weight, and the last value of the case.
#[derive(Clone)]
pub(super) struct Kept {
    pub(super) case: usize,
    pub(super) has: Option<usize>,
    pub(super) weight: usize,
    pub(super) value: Held,
}

/// The weights that the elements have after this tick.
pub(super) struct Weights {
    pub(super) cases: Vec<Kept>,
    /// What each element adds to one of them and takes from the others.
    step: usize,
}

/// What the elements kept of a case in the tick before. The weight is 0 where an element had none.
struct Before {
    has: usize,
    weight: usize,
    payload: Vec<Held>,
}

/// A [`Kept`] once the kernel has given it, for each lane.
pub(super) struct KeptByLane {
    pub(super) case: usize,
    pub(super) has: Vec<bool>,
    pub(super) weight: Vec<f32>,
    pub(super) value: Data,
}

impl Builder<'_, '_, '_, '_> {
    /// The branches of an `xfade` over this value with this `:time` that can run, in the order of the
    /// text, each with its weight; none while something of these is not computed yet.
    pub(super) fn fades(
        &mut self,
        at: At,
        [value, time]: [&Held; 2],
        branches: &[usize],
    ) -> Result<Option<Vec<Branch>>, &'static str> {
        let of = match (&value.what, &time.what) {
            (What::Unknown, _) | (_, What::Unknown) => return Ok(None),
            (What::Case(of), _) => of.clone(),
            _ => unreachable!("the checker gives the weights to an enum"),
        };
        let time = self.number(time)?;
        let before = self.cases_before(at, &of)?;
        let [zero, one] = [0.0, 1.0].map(|x| self.push(Step::Literal(Scalar::Float(x))));
        let (zero, one) = (zero?, one?);
        // The first time the case of the value has it all, and without a time.
        let ran = self.any(before.values().map(|before| before.has).collect())?;
        let lasts = self.push(Step::Call(Op::Less, vec![zero, time]))?;
        let goes_on = self.both(ran, lasts)?;
        let length = self.seconds_of_a_tick(at)?;
        let share = self.push(Step::Call(Op::Divide, vec![length, time]))?;
        let step = self.push(Step::If(goes_on, share, one))?;
        let mut kept = Vec::new();
        for (case, before) in before {
            // What becomes of the weight where the value is of another case.
            let rest = Step::Call(Op::Subtract, vec![before.weight, step]);
            let rest = self.push(rest)?;
            let some = self.push(Step::Call(Op::Less, vec![zero, rest]))?;
            let still = self.both(Some(before.has), some)?;
            let (has, weight, payload) = match of.payload(case) {
                None => (Some(still), rest, before.payload),
                Some(payload) => {
                    let sum = self.push(Step::Call(Op::Add, vec![before.weight, step]))?;
                    let rises = Step::Call(Op::Library(Head::Min), vec![sum, one]);
                    let rises = self.push(rises)?;
                    match of.payloads.len() {
                        1 => (None, rises, payload.clone()),
                        _ => {
                            let is_it = self.is_the_case(of.case, case)?;
                            let parts = payload.iter().zip(&before.payload);
                            let parts = parts.map(|(now, last)| self.either(is_it, now, last));
                            let parts = parts.collect::<Result<_, _>>()?;
                            let weight = self.push(Step::If(is_it, rises, rest))?;
                            (self.any(vec![is_it, still])?, weight, parts)
                        }
                    }
                }
            };
            let number = self.push(Step::Literal(number_of(case)))?;
            kept.push(Kept {
                case,
                has,
                weight,
                value: self.case(&of.names, number, vec![(case, payload)])?,
            });
        }
        let branches = self.shares(at, &kept, branches, [zero, one])?;
        let weights = Weights { cases: kept, step };
        let elements = self.elements.as_mut().expect("it has some");
        elements.weights.insert(at, weights);
        Ok(branches)
    }

    /// The branches to which these cases go, each with the sum of their weights (FADE-10).
    fn shares(
        &mut self,
        (body, _): At,
        kept: &[Kept],
        branches: &[usize],
        [zero, one]: [usize; 2],
    ) -> Result<Option<Vec<Branch>>, &'static str> {
        let mut sum = None;
        for of in kept {
            let weight = match of.has {
                None => of.weight,
                Some(has) => self.push(Step::If(has, of.weight, zero))?,
            };
            sum = Some(match sum {
                None => weight,
                Some(sum) => self.push(Step::Call(Op::Add, vec![sum, weight]))?,
            });
        }
        // It is 0 only where the tick is too short to give the case a weight: there the engine stops
        // once it sees that (`Walk::keep_the_cases`), and not for the division.
        let sum = sum.expect("the value is of a case");
        let some = self.push(Step::Call(Op::Less, vec![zero, sum]))?;
        let sum = self.push(Step::If(some, sum, one))?;
        let mut shares: BTreeMap<usize, Branch> = BTreeMap::new();
        for of in kept {
            let weight = self.push(Step::Call(Op::Divide, vec![of.weight, sum]))?;
            let Some(taken) = self.branches(body, &of.value, branches)? else {
                return Ok(None);
            };
            // Whether an element has the case, and no branch before fits.
            let mut free = of.has;
            for mut taken in taken {
                let runs = match taken.fits {
                    None => free,
                    Some(fits) => {
                        let runs = self.both(free, fits)?;
                        let not = self.push(Step::Call(Op::Not, vec![fits]))?;
                        free = Some(self.both(free, not)?);
                        Some(runs)
                    }
                };
                let share = match runs {
                    None => weight,
                    Some(runs) => self.push(Step::If(runs, weight, zero))?,
                };
                (taken.fits, taken.weight) = match shares.get(&taken.branch) {
                    None => (runs, Some(share)),
                    Some(more) => {
                        let sum = more.weight.expect("it has one");
                        let sum = self.push(Step::Call(Op::Add, vec![sum, share]))?;
                        let runs = match (more.fits, runs) {
                            (Some(a), Some(b)) => self.any(vec![a, b])?,
                            _ => None,
                        };
                        (runs, Some(sum))
                    }
                };
                shares.insert(taken.branch, taken);
            }
        }
        Ok(Some(shares.into_values().collect()))
    }

    /// The mean of these branches where they run: the first, and with each further one
    /// `(lerp m v (/ g s))`. One alone gives its value as it is.
    pub(super) fn mean_of_the_branches(
        &mut self,
        (body, node): At,
        branches: &[Branch],
    ) -> Result<Held, &'static str> {
        let mut all: Option<(Held, usize, Option<usize>)> = None;
        for branch in branches {
            let value = self.given((body, branch.expression));
            let weight = branch.weight.expect("it has one");
            all = Some(match all {
                None => (value, weight, branch.fits),
                Some((mean, sum, begun)) => {
                    // The weight of a branch that does not run is 0.
                    let sum = self.push(Step::Call(Op::Add, vec![sum, weight]))?;
                    let share = self.push(Step::Call(Op::Divide, vec![weight, sum]))?;
                    let mut next = self.lerp(&mean, &value, share)?;
                    if let Some(begun) = begun {
                        next = self.either(begun, &next, &value)?;
                    }
                    if let Some(runs) = branch.fits {
                        next = self.either(runs, &next, &mean)?;
                    }
                    let begun = match (begun, branch.fits) {
                        (Some(begun), Some(runs)) => self.any(vec![begun, runs])?,
                        _ => None,
                    };
                    (next, sum, begun)
                }
            });
        }
        let (mean, ..) = all.expect("a value of a case goes to a branch");
        // It stops the engine also where no weight is read.
        let elements = self.elements.as_ref().expect("it has some");
        let step = elements.weights[&(body, node)].step;
        self.with(mean, [step])
    }

    /// The first and the second by this share of the second, for each component (LIB-40).
    fn lerp(&mut self, a: &Held, b: &Held, share: usize) -> Result<Held, &'static str> {
        match (&a.what, &b.what) {
            (What::Unknown, _) | (_, What::Unknown) => Ok(What::Unknown.into()),
            (What::Record(x), What::Record(y)) => {
                let parts = x.fields.iter().zip(&y.fields);
                let parts = parts.map(|(x, y)| self.lerp(x, y, share));
                let parts = parts.collect::<Result<_, _>>()?;
                let held = self.record(x.names.clone(), parts)?;
                self.with(held, a.step.into_iter().chain(b.step))
            }
            _ => {
                let [a, b] = [self.number(a)?, self.number(b)?];
                let one = self.push(Step::Literal(Scalar::Float(1.0)))?;
                let rest = self.push(Step::Call(Op::Subtract, vec![one, share]))?;
                let first = self.push(Step::Call(Op::Multiply, vec![rest, a]))?;
                let second = self.push(Step::Call(Op::Multiply, vec![share, b]))?;
                self.value(Step::Call(Op::Add, vec![first, second]))
            }
        }
    }

    /// What the elements kept of each case that one of them had, and of each that the value of this enum
    /// can have: so the kernel stays the same when a case comes or goes.
    fn cases_before(
        &mut self,
        at: At,
        now: &Case,
    ) -> Result<BTreeMap<usize, Before>, &'static str> {
        let elements = self.elements.as_ref().ok_or(NO_KERNEL)?;
        let (body, node) = at;
        let state = self.bodies[body].state.ok_or(NO_KERNEL)?;
        let (walk, lanes) = (self.walk, elements.lanes);
        let kept = state
            .instance
            .and_then(|of| walk.cells.fades.get(&(of, node)));
        let kept = kept.into_iter().flatten();
        let some = |of: &Fading| lanes.iter().copied().find(|&lane| of.has(lane));
        let kept = kept.filter_map(|of| Some((of.case, Some((of, some(of)?)))));
        let mut all: BTreeMap<usize, Option<(&Fading, usize)>> = kept.collect();
        for &(case, _) in &now.payloads {
            all.entry(case).or_insert(None);
        }
        let mut cases = BTreeMap::new();
        for (case, kept) in all {
            // Of an element that does not have the case the value is any one of it.
            let (has, weight, value) = match kept {
                Some((of, some)) => {
                    let has: Vec<bool> = lanes.iter().map(|&lane| of.has(lane)).collect();
                    let of_each = lanes.iter().zip(&has);
                    let of_each = of_each.map(|(&lane, &has)| if has { lane } else { some });
                    let of_each: Vec<usize> = of_each.collect();
                    let weight = of_each.iter().map(|&lane| of.weight[lane]).collect();
                    (has, weight, of.value.data.pick(&of_each))
                }
                None => {
                    let payload = now.payload(case).expect("the value can have it");
                    let payload = self.all_like(payload)?.ok_or(NO_KERNEL)?;
                    let any = Data::case(&now.names, case, payload, 1);
                    let any = any.pick(&vec![0; lanes.len()]);
                    (vec![false; lanes.len()], vec![0.0; lanes.len()], any)
                }
            };
            let value = self.of_each_element(&value)?;
            let What::Case(value) = &value.what else {
                unreachable!("the checker gives the weights to an enum")
            };
            let payload = value.payload(case).expect("each has this case").clone();
            let [has, weight] = [Data::Bool(has), Data::Float(weight)].map(|of| {
                let row = self.row(of)?;
                self.push(Step::Texel(row))
            });
            let (has, weight) = (self.unless_reset(at, has?, false)?, weight?);
            let zero = self.push(Step::Literal(Scalar::Float(0.0)))?;
            let before = Before {
                has,
                weight: self.push(Step::If(has, weight, zero))?,
                payload,
            };
            cases.insert(case, before);
        }
        Ok(cases)
    }

    /// The step of the length of the tick at this place, in seconds.
    fn seconds_of_a_tick(&mut self, at: At) -> Result<usize, &'static str> {
        // The runs of an `every-when` in a body are the ticks there (EVERY-07), and each element has its
        // own: those around the place, from the inside out.
        let (mut inside, mut around) = (Vec::new(), at);
        let length = loop {
            match self.slower(around) {
                None => break self.walk.turn.tick_dt(),
                Some(Slower::Outside(every, lane)) => break self.walk.lengths[&every][lane],
                Some(Slower::Inside(every)) => {
                    inside.push(every);
                    around = every;
                }
            }
        };
        let seconds = self.outside(Scalar::Float(in_seconds(length)))?;
        let mut step = self.number(&seconds)?;
        let lanes = self.elements.as_ref().ok_or(NO_KERNEL)?.lanes;
        let mut lengths = vec![length; lanes.len()];
        for every in inside.into_iter().rev() {
            let (body, node) = every;
            let state = self.bodies[body].state.ok_or(NO_KERNEL)?;
            // What has passed since it was last due (`Walk::add_up`).
            let sums = &self.walk.cells.sums;
            let sums = state.instance.and_then(|of| sums.get(&(of, node)));
            for (length, &lane) in lengths.iter_mut().zip(lanes) {
                *length += sums.and_then(|sums| sums.get(lane)).unwrap_or(&0);
            }
            let seconds = lengths.iter().map(|&length| in_seconds(length)).collect();
            let row = self.row(Data::Float(seconds))?;
            let since = self.push(Step::Texel(row))?;
            step = match self.resets(every)? {
                None => since,
                Some(resets) => self.push(Step::If(resets, step, since))?,
            };
        }
        Ok(step)
    }

    /// Whether one of these steps holds; none where there is none.
    pub(super) fn any(&mut self, steps: Vec<usize>) -> Result<Option<usize>, &'static str> {
        let mut any = None;
        for step in steps {
            any = Some(match any {
                None => step,
                Some(any) => self.push(Step::Call(Op::Library(Head::Or), vec![any, step]))?,
            });
        }
        Ok(any)
    }
}

impl Walk<'_, '_, '_> {
    /// Keeps what a kernel gave of each case for the lanes that ran, as if [`Walk::weights`] had
    /// computed it. The others go on with what they have.
    pub(super) fn keep_the_cases(
        &mut self,
        at: Key,
        cases: Vec<KeptByLane>,
        ran: &[bool],
    ) -> Result<(), &'static str> {
        let mut held = self.cells.fades.remove(&at).unwrap_or_default();
        for of in cases {
            let has = both(ran, &of.has);
            // An entry without a weight falls away (FADE-33); the model keeps this one.
            if (0..ran.len()).any(|lane| has[lane] && of.weight[lane] == 0.0) {
                return Err(FAULT);
            }
            let k = held.partition_point(|fading| fading.case < of.case);
            if held.get(k).is_none_or(|fading| fading.case != of.case) {
                let fading = Fading {
                    case: of.case,
                    value: Column::new(of.value.clone(), vec![false; ran.len()]),
                    weight: vec![0.0; ran.len()],
                };
                held.insert(k, fading);
            }
            let fading = &mut held[k];
            fading.value.data = Data::select(&has, &of.value, &fading.value.data);
            for lane in (0..ran.len()).filter(|&lane| ran[lane]) {
                fading.value.active[lane] = has[lane];
                fading.weight[lane] = of.weight[lane];
            }
        }
        held.retain(Fading::is_any);
        self.cells.fades.insert(at, held);
        Ok(())
    }
}
