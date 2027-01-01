//! `xfade` in a kernel where several branches can run: the mean of them (FADE-17), and their weights. With a
//! `:time` over the elements of a pool these are what `fade` makes of the value on the CPU (FADE-31 to FADE-36), and
//! without one what a cue makes of a Control (CUE-29).
//!
//! An element has for itself which cases have a weight. So the kernel computes with every case that one
//! of the elements has, or had in the tick before, and says of each whether the element has it.

use std::collections::BTreeMap;

use super::cells::{Fading, Key};
use super::held::{Case, Held, What, number_of};
use super::kernel::{At, Branch, Builder, NO_KERNEL, Slower};
use super::taken::{lies_never, taken};
use super::{Walk, both};
use crate::Value;
use crate::column::{Column, Data};
use crate::island::Lapse;
use crate::kernel::{Scalar, Step};
use crate::library::Head;
use crate::op::Op;
use crate::time::in_seconds;

/// What an element keeps of a case: the step that says whether it has the case, none where every one
/// does, the one that says whether that has a weight, that of its weight, and the last value of the case.
#[derive(Clone)]
pub(super) struct Kept {
    pub(super) case: usize,
    pub(super) has: Option<usize>,
    /// Over a time without an end the case of the value has none (FADE-33).
    counts: Option<usize>,
    pub(super) weight: usize,
    pub(super) value: Held,
}

/// The time that ends with a tick at a place: the same for all elements, or that of each.
enum Lapses {
    Same(Lapse),
    Each(Vec<Lapse>),
}

/// The weights that the elements have after this tick.
pub(super) struct Weights {
    pub(super) cases: Vec<Kept>,
    /// For each of them the step that says whether the value is of it in this tick.
    pub(super) is_it: Vec<usize>,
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
    pub(super) is_it: Vec<bool>,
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
            // What stands for the element of a list that has none.
            _ => return Err(NO_KERNEL),
        };
        let time = self.number(time)?;
        self.sees_no_gap(at)?;
        let before = self.cases_before(at, &of)?;
        let [zero, one] = [0.0, 1.0].map(|x| self.push(Step::Literal(Scalar::Float(x))));
        let (zero, one) = (zero?, one?);
        // The first time the case of the value has it all, and without a time.
        let ran = self.any(before.values().map(|before| before.has).collect())?;
        let lasts = self.push(Step::Call(Op::Less, vec![zero, time]))?;
        let goes_on = self.both(ran, lasts)?;
        let length = self.seconds_of_a_tick(at, |lapse| lapse.whole)?;
        let share = self.push(Step::Call(Op::Divide, vec![length, time]))?;
        let step = self.push(Step::If(goes_on, share, one))?;
        let [yes, no] = [true, false].map(|of| self.push(Step::Literal(Scalar::Bool(of))));
        let (yes, no) = (yes?, no?);
        let (mut kept, mut is_now) = (Vec::new(), Vec::new());
        let is_alone = before.len() == 1;
        for (case, before) in before {
            let is_one = of.payload(case).is_some();
            let is_it = match (is_one, of.payloads.len()) {
                (false, _) => no,
                (true, 1) => yes,
                (true, _) => self.is_the_case(of.case, case)?,
            };
            is_now.push(is_it);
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
            let counts = match is_alone {
                true => has,
                false => {
                    let has_one = self.push(Step::Call(Op::Less, vec![zero, weight]))?;
                    Some(self.both(has, has_one)?)
                }
            };
            kept.push(Kept {
                case,
                has,
                counts,
                weight,
                value: self.case(&of.names, number, vec![(case, payload)])?,
            });
        }
        let sum = self.sum_of_the_weights(&kept, zero)?;
        let branches = self.shares(at, &kept, branches, Some(sum))?;
        let weights = Weights {
            cases: kept,
            is_it: is_now,
            step,
        };
        let elements = self.elements.as_mut().expect("it has some");
        elements.weights.insert(at, weights);
        Ok(branches)
    }

    /// The same where a cue moves the Control that this node reads, from one case to another: with these weights of
    /// the cases, which are the same for each texel.
    pub(super) fn fades_by_a_cue(
        &mut self,
        at: At,
        value: usize,
        weights: Vec<(Value, f32)>,
        branches: &[usize],
    ) -> Result<Option<Vec<Branch>>, &'static str> {
        let mut kept = Vec::new();
        for (of, weight) in weights {
            let data = Column::of(&of, &[true], &self.walk.scoped.types).data;
            let case = data.cases().ok_or(NO_KERNEL)?[0];
            let held = self.held_outside(&data, 0, self.type_of(value))?;
            let What::Case(of) = &held.what else {
                return Err(NO_KERNEL);
            };
            // It is of this one case, and has nothing of another one to say.
            let payload = of.payload(case).ok_or(NO_KERNEL)?.clone();
            let number = self.push(Step::Literal(number_of(case)))?;
            let weight = self.outside(Scalar::Float(weight))?;
            kept.push(Kept {
                case,
                has: None,
                counts: None,
                weight: self.number(&weight)?,
                value: self.case(&of.names, number, vec![(case, payload)])?,
            });
        }
        self.shares(at, &kept, branches, None)
    }

    /// The weights of several cases where this node reads a Control that a cue moves from one to another.
    pub(super) fn weights_there(&self, value: usize) -> Option<Vec<(Value, f32)>> {
        let weights = self.walk.now().weights_of_a_cue(value)?;
        (weights.len() > 1).then_some(weights)
    }

    /// The value of the one case that has all the weight, where this node reads a Control that a cue moves: in the tick
    /// in which the way begins, what the Control had before (CUE-28).
    pub(super) fn still_by_a_cue(&mut self, value: usize) -> Result<Option<Held>, &'static str> {
        let weights = self.walk.now().weights_of_a_cue(value).unwrap_or_default();
        let [(still, _)] = &weights[..] else {
            return Ok(None);
        };
        let still = Column::of(still, &[true], &self.walk.scoped.types).data;
        let of = self.type_of(value);
        self.held_outside(&still, 0, of).map(Some)
    }

    /// The sum of these weights.
    fn sum_of_the_weights(&mut self, kept: &[Kept], zero: usize) -> Result<usize, &'static str> {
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
        // It is above 0: a case loses its weight only where another one wins some.
        Ok(sum.expect("the value is of a case"))
    }

    /// The branches to which these cases go, each with the sum of their weights (FADE-10), which are divided by this
    /// sum of all of them if there is one.
    fn shares(
        &mut self,
        (body, _): At,
        kept: &[Kept],
        branches: &[usize],
        sum: Option<usize>,
    ) -> Result<Option<Vec<Branch>>, &'static str> {
        let zero = self.push(Step::Literal(Scalar::Float(0.0)))?;
        let mut shares: BTreeMap<usize, Branch> = BTreeMap::new();
        for of in kept {
            let weight = match sum {
                None => of.weight,
                Some(sum) => self.push(Step::Call(Op::Divide, vec![of.weight, sum]))?,
            };
            let Some(taken) = self.branches(body, &of.value, branches)? else {
                return Ok(None);
            };
            // Whether an element has the case with a weight, and no branch before fits.
            let mut free = of.counts;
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
        let way = self.way_at((body, node));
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
                    let mut next = self.mixed_by(&way, [&mean, &value], &Held::of_step(share))?;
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
        // What a `:time` makes of the weights stops the engine also where none of them is read.
        let elements = self.elements.as_ref();
        let weights = elements.and_then(|of| of.weights.get(&(body, node)));
        let step = weights.map(|of| of.step);
        self.with(mean, step)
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
        let (walk, lanes) = (self.walk.now(), elements.lanes);
        let kept = state
            .instance
            .and_then(|of| walk.cells.fades.get(&(of, node)));
        let kept = kept.into_iter().flatten();
        let place = (state.instance.unwrap_or_default(), node);
        let mut waits = false;
        for of in kept.clone() {
            waits |= self.waits(place, &of.value.data)?;
        }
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
            let mut payload = value.payload(case).expect("each has this case").clone();
            if waits {
                // What was never finite is the neutral value (FINITE-14).
                let first = payload.iter().map(|part| self.as_a_start(part));
                payload = first.collect::<Result<_, _>>()?;
            }
            let [has, weight] = [Data::Bool(has.into()), Data::Float(weight.into())].map(|of| {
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

    /// The step of this time of the tick at this place, in seconds.
    pub(super) fn seconds_of_a_tick(
        &mut self,
        at: At,
        time: fn(&Lapse) -> i128,
    ) -> Result<usize, &'static str> {
        let of = |lapse: &Lapse| in_seconds(time(lapse));
        match self.lapses_at(at)? {
            Lapses::Same(lapse) => {
                let seconds = self.outside(Scalar::Float(of(&lapse)))?;
                self.number(&seconds)
            }
            Lapses::Each(lapses) => {
                let row = self.row(Data::Float(lapses.iter().map(of).collect()))?;
                self.push(Step::Texel(row))
            }
        }
    }

    /// Where ticks were left out before this one, what a place counts of that hangs on what began to compute there only
    /// now (LAG-15): that the walk knows.
    pub(super) fn sees_no_gap(&self, at: At) -> Result<(), &'static str> {
        let has_one = match self.lapses_at(at)? {
            Lapses::Same(lapse) => lapse.gap() > 0,
            Lapses::Each(lapses) => lapses.iter().any(|lapse| lapse.gap() > 0),
        };
        match has_one {
            true => Err(NO_KERNEL),
            false => Ok(()),
        }
    }

    /// The time that ends with this tick at this place.
    fn lapses_at(&self, at: At) -> Result<Lapses, &'static str> {
        // The runs of an `every-when` in a body are the ticks there (EVERY-07), and each element has its
        // own: those around the place, from the inside out.
        let (mut inside, mut around) = (Vec::new(), at);
        let lapse = loop {
            match self.slower(around) {
                None => break self.walk.now().turn.lapse(),
                Some(Slower::Outside(every, lane)) => break self.walk.now().lapses[&every][lane],
                Some(Slower::Inside(every)) => {
                    inside.push(every);
                    around = every;
                }
            }
        };
        if inside.is_empty() {
            return Ok(Lapses::Same(lapse));
        }
        // It is another one in each sample.
        if self.fed.is_some() {
            return Err(NO_KERNEL);
        }
        let lanes = self.elements.as_ref().ok_or(NO_KERNEL)?.lanes;
        let mut lapses = vec![lapse; lanes.len()];
        // Where a `reset-when` takes away what has passed, it takes the weights and what a `smooth` holds
        // as well, and this counts for nothing.
        for (body, node) in inside {
            let state = self.bodies[body].state.ok_or(NO_KERNEL)?;
            // What has passed since it was last due (`Walk::add_up`).
            let sums = &self.walk.now().cells.sums;
            let sums = state.instance.and_then(|of| sums.get(&(of, node)));
            for (lapse, &lane) in lapses.iter_mut().zip(lanes) {
                *lapse = *lapse + sums.and_then(|sums| *sums.get(lane)?).unwrap_or_default();
            }
        }
        Ok(Lapses::Each(lapses))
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
            let [has, is_it] = [&of.has, &of.is_it].map(|of| both(ran, of));
            let k = held.partition_point(|fading| fading.case < of.case);
            if held.get(k).is_none_or(|fading| fading.case != of.case) {
                let fading = Fading {
                    case: of.case,
                    value: Column::new(of.value.clone(), vec![false; ran.len()]),
                    weight: vec![0.0; ran.len()],
                    last: vec![false; ran.len()],
                };
                held.insert(k, fading);
            }
            let fading = &mut held[k];
            let mut value = Column::new(of.value, has.clone());
            // As a cell takes it (STATE-43). In the blocks of the CPU no such number is left.
            let taken = match self.is_guarded {
                true => taken(&value, || Some(&fading.value))?,
                false => None,
            };
            if let Some(taken) = taken {
                if lies_never(&taken) {
                    self.cells.partly.insert(at);
                }
                value.data = taken;
            }
            fading.value.data = Data::select(&has, &value.data, &fading.value.data);
            for lane in (0..ran.len()).filter(|&lane| ran[lane]) {
                fading.value.lanes_mut()[lane] = has[lane];
                fading.weight[lane] = of.weight[lane];
                fading.last[lane] = is_it[lane];
            }
        }
        held.retain(Fading::is_any);
        self.cells.fades.insert(at, held);
        Ok(())
    }
}
