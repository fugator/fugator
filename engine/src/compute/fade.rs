//! `xfade` (`63-transitions`): each branch with a weight above 0 runs, and the value is the weighted
//! mean of what they give (FADE-10, FADE-13, FADE-17).
//!
//! The weights have an entry for each case that has one. A plain value of the enum is the weight 1 on
//! its case (FADE-06); with a `:time` they come from an operator with state (FADE-29), whose cells lie
//! at the place of the `xfade`. What each branch is, a `match` knows; that it is a context for
//! `(entered?)`, an `if` does (FADE-27).

use super::cells::{Fading, Key};
use super::lifted::Texel;
use super::mixing::Portion;
use super::operators::zip;
use super::taken::{is_finite, lies_never, settled, taken};
use super::{Task, Walk, add, both};
use crate::column::{Column, Data, Mask, Raster};
use crate::island::Lapse;
use crate::part::FAULT;
use crate::scope::Role;
use crate::{Lack, Value, time};

/// The box of the model for what the show has to say on an `xfade`: here an effect in a branch beside
/// another that runs (FADE-39).
const SHOW_ENGINE: &str = "show-engine";

/// A branch that runs.
pub(super) struct Share {
    branch: usize,
    lanes: Vec<bool>,
    /// The sum of the entries that fit its pattern (FADE-10).
    weight: Vec<f32>,
}

/// One entry of the weights in some lanes: a value of one case in each, and its weight.
struct Entry {
    value: Data,
    lanes: Vec<bool>,
    weight: Vec<f32>,
}

impl Walk<'_, '_, '_> {
    /// Once the weights are known, each entry goes to its branch, the bits of all branches are set,
    /// and under `:inactive :reset` one that a lane enters begins anew there (FADE-25).
    pub(super) fn begin_fade(
        &mut self,
        at: Key,
        (value, time): (usize, Option<usize>),
        resets: bool,
        branches: &[usize],
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        let mut given = [value].into_iter().chain(time);
        if !given.all(|node| self.has((instance, node), active)) {
            return Ok(false);
        }
        let entries = match time {
            Some(time) => self.weights(at, value, time, active)?,
            None => match self.weights_of_a_cue(value) {
                Some(weights) => {
                    let each = weights.iter().map(|(value, weight)| Entry {
                        value: Column::of(value, active, &self.scoped.types).data,
                        lanes: active.to_vec(),
                        weight: vec![*weight; active.len()],
                    });
                    each.collect()
                }
                None => vec![Entry {
                    value: self.computed((instance, value)).data.clone(),
                    lanes: active.to_vec(),
                    weight: vec![1.0; active.len()],
                }],
            },
        };
        let mut shares = self.shares.remove(&at).unwrap_or_default();
        let mut taking = vec![vec![false; active.len()]; branches.len()];
        for entry in entries {
            let taken = self.branches_of(instance, &entry.value, branches, &entry.lanes)?;
            let fits = |lane: usize| taken.iter().any(|(_, lanes)| lanes[lane]);
            let lost = (0..active.len()).map(|lane| entry.lanes[lane] && !fits(lane));
            let lost: Vec<bool> = lost.collect();
            if lost.contains(&true) {
                add(self.lost.entry(at).or_default(), &lost);
            }
            for (branch, lanes) in taken {
                let k = branches.iter().position(|&of| of == branch);
                let takes = &mut taking[k.expect("one of them")];
                let share = match shares.iter_mut().position(|of| of.branch == branch) {
                    Some(k) => &mut shares[k],
                    None => {
                        let k = shares.partition_point(|of| of.branch < branch);
                        let share = Share {
                            branch,
                            lanes: Vec::new(),
                            weight: Vec::new(),
                        };
                        shares.insert(k, share);
                        &mut shares[k]
                    }
                };
                add(&mut share.lanes, &lanes);
                share.weight.resize(lanes.len(), 0.0);
                for lane in (0..lanes.len()).filter(|&lane| lanes[lane]) {
                    share.weight[lane] = match takes[lane] {
                        true => share.weight[lane] + entry.weight[lane],
                        false => entry.weight[lane],
                    };
                    takes[lane] = true;
                }
            }
        }
        self.shares.insert(at, shares);
        // No `(entered?)` reads a branch there.
        if self.frames[&instance].is_stateless() {
            return Ok(true);
        }
        for (&branch, taking) in branches.iter().zip(&taking) {
            let entering = self.enter_a_branch((instance, branch), taking, active);
            if resets {
                let expression = self.expression_of(branch);
                let range = expression..self.scoped.ends[expression];
                self.cells.begin_anew(instance, range, &entering);
            }
        }
        Ok(true)
    }

    /// The cases of an enum with their weights, where this node reads the value of a Control that a cue has moved from
    /// one case to another (CUE-29).
    pub(super) fn weights_of_a_cue(&self, node: usize) -> Option<Vec<(Value, f32)>> {
        let Role::Read(read) = self.scoped.roles[node] else {
            return None;
        };
        let read = &self.scoped.outside.reads[read];
        let weights = self.turn.weights(self.scoped, read)?.into_iter();
        let weights = weights.map(|of| match &of {
            Value::Pair(of) => match &**of {
                [value, Value::Float(weight)] => (value.clone(), *weight),
                _ => unreachable!("a weight is a Float"),
            },
            _ => unreachable!("each value has its weight"),
        });
        Some(weights.collect())
    }

    /// The weights that the operator behind `:time` makes of the value, in the order of the enum
    /// (FADE-31 to FADE-36). What it keeps is not divided by the sum.
    fn weights(
        &mut self,
        at: Key,
        value: usize,
        time: usize,
        active: &[bool],
    ) -> Result<Vec<Entry>, &'static str> {
        let (instance, id) = at;
        let value = self.computed((instance, value)).data.clone();
        let Data::Float(time) = &self.computed((instance, time)).data else {
            unreachable!("the checker gives it the type Float")
        };
        let time = time.clone();
        let lapses = self.lapse(instance, id);
        let of_now = value.cases().expect("a value of an enum");
        let lanes = active.len();
        let on = || (0..lanes).filter(|&lane| active[lane]);
        let mut held = self.cells.fades.remove(&at).unwrap_or_default();
        for lane in on() {
            let k = held.partition_point(|fading| fading.case < of_now[lane]);
            if held.get(k).is_none_or(|fading| fading.case != of_now[lane]) {
                let fading = Fading {
                    case: of_now[lane],
                    value: Column::new(value.clone(), vec![false; lanes]),
                    weight: vec![0.0; lanes],
                    last: vec![false; lanes],
                };
                held.insert(k, fading);
            }
        }
        // What a cell takes of a value depends on what it holds of the case (STATE-43).
        let before = match self.is_guarded && !is_finite(&value, active) {
            true => held.iter().map(|fading| fading.value.clone()).collect(),
            false => Vec::new(),
        };
        for lane in on() {
            let ran = held.iter().any(|fading| fading.value.active[lane]);
            let fades = ran && time[lane] > 0.0;
            let goes_on = held
                .iter()
                .any(|of| of.case == of_now[lane] && of.last[lane]);
            let Lapse { whole, beat, .. } = lapses[lane];
            // In a gap the case before went on, and the new one has only the last period (LAG-15).
            if fades && !goes_on && whole > beat {
                let step = time::in_seconds(whole - beat) / time[lane];
                for fading in &mut held {
                    let has = &mut fading.value.lanes_mut()[lane];
                    let weight = &mut fading.weight[lane];
                    match fading.last[lane] {
                        true => *weight = (*weight + step).min(1.0),
                        false => *weight -= step,
                    }
                    *has &= *weight > 0.0;
                }
            }
            // Without a time, and the first time, the case of the value has it all.
            let step = match fades {
                true => time::in_seconds(if goes_on { whole } else { beat }) / time[lane],
                false => 1.0,
            };
            for fading in &mut held {
                fading.last[lane] = fading.case == of_now[lane];
                let (has, weight) = (
                    &mut fading.value.lanes_mut()[lane],
                    &mut fading.weight[lane],
                );
                let before = if *has { *weight } else { 0.0 };
                if fading.case == of_now[lane] {
                    *weight = (before + step).min(1.0);
                    *has = true;
                } else {
                    *weight = before - step;
                    *has &= *weight > 0.0;
                }
            }
        }
        // Each case has the last value it was given.
        let given = |fading: &Fading| -> Vec<bool> {
            let lanes = active.iter().zip(of_now);
            lanes
                .map(|(&on, &case)| on && case == fading.case)
                .collect()
        };
        for (k, fading) in held.iter_mut().enumerate() {
            let given = given(fading);
            if given.contains(&true) {
                let taken = match before.get(k) {
                    Some(before) => {
                        let new = Column::new(value.clone(), given.clone());
                        taken(&new, || Some(before))?
                    }
                    None => None,
                };
                if taken.as_ref().is_some_and(lies_never) {
                    self.cells.partly.insert(at);
                }
                let taken = taken.as_ref().unwrap_or(&value);
                let held = Data::select(&given, taken, &fading.value.data);
                fading.value.data = held.laid(self.cells.ticks).unwrap_or(held);
            }
        }
        held.retain(|fading| fading.value.active.contains(&true));
        for fading in &held {
            self.more_elements(fading.value.data.entries(true))?;
        }
        let mut sum = vec![0.0; lanes];
        for fading in &held {
            for lane in on().filter(|&lane| fading.value.active[lane]) {
                sum[lane] += fading.weight[lane];
            }
        }
        let is_as_held = before.is_empty() && !self.cells.partly.contains(&at);
        let entries = held.iter().map(|fading| Entry {
            value: match is_as_held {
                true => fading.value.data.clone(),
                // The case of now gives its value as it is.
                false => {
                    let held = settled(fading.value.data.clone());
                    Data::select(&given(fading), &value, &held)
                }
            },
            // An entry without a weight falls away, also that of the case of now (FADE-33), which stays the last one.
            lanes: (0..lanes)
                .map(|lane| active[lane] && fading.value.active[lane] && fading.weight[lane] > 0.0)
                .collect(),
            weight: zip(&fading.weight, &sum, |weight, sum| weight / sum),
        });
        let entries = entries.filter(|entry| entry.lanes.contains(&true));
        let entries = entries.collect();
        self.cells.fades.insert(at, held);
        Ok(entries)
    }

    pub(super) fn needs_of_fade(
        &self,
        at: Key,
        (value, time): (usize, Option<usize>),
        active: &Mask,
    ) -> Vec<Task> {
        let (instance, _) = at;
        if !self.has_begun(at, active) {
            return Task::each(instance, [value].into_iter().chain(time), active);
        }
        let tasks = self.shares[&at].iter();
        tasks
            .map(|share| Task {
                at: (instance, self.expression_of(share.branch)),
                active: both(&share.lanes, active).into(),
            })
            .collect()
    }

    /// The branches of an `xfade` that run, each with its lanes.
    pub(super) fn running(&self, at: Key) -> impl Iterator<Item = (usize, &Vec<bool>)> {
        let shares = self.shares.get(&at).into_iter().flatten();
        shares.map(|share| (share.branch, &share.lanes))
    }

    /// Beside another branch that runs, a branch has no effect, also where one of them has no value.
    pub(super) fn acts_alone(&self, at: Key, active: &[bool]) -> Result<(), &'static str> {
        let running = self.running(at);
        let running = running.map(|(branch, lanes)| (branch, both(lanes, active)));
        let running: Vec<_> = running.collect();
        let count = |lane: usize| running.iter().filter(|(_, on)| on[lane]).count();
        let beside: Vec<bool> = (0..active.len()).map(|lane| count(lane) > 1).collect();
        if !beside.contains(&true) {
            return Ok(());
        }
        for (branch, on) in &running {
            let nodes = *branch..self.scoped.ends[*branch];
            if self.acts_in(at, nodes, &both(on, &beside)) {
                return Err(SHOW_ENGINE);
            }
        }
        Ok(())
    }

    /// The mean of the branches that run, in the order of the text: the first, and with each further
    /// one `(lerp m v (/ g s))` (FADE-17). One alone gives its value as it is. It has none where an entry of the
    /// weights fits no branch (FADE-12).
    pub(super) fn compute_fade(
        &mut self,
        at: Key,
        mut active: Mask,
    ) -> Result<Column, &'static str> {
        let (instance, _) = at;
        self.acts_alone(at, &active)?;
        let running = self.running(at);
        let running = running.filter(|(_, on)| both(on, &active).contains(&true));
        let running: Vec<usize> = running.map(|(branch, _)| branch).collect();
        for branch in running {
            self.write_the_names(instance, branch);
        }
        if let Some(lost) = self.lost.get(&at) {
            let lost = both(lost, &active);
            let kept = active.iter().zip(&lost);
            active = kept.map(|(&on, &lost)| on && !lost).collect();
            let none = self.fails(&lost, &Lack::hole());
            if !active.contains(&true) {
                return Ok(none);
            }
        }
        let portions = self.portions_of_the_branches(at, &active);
        let portions = portions.expect("the branches that run are computed");
        self.mean_of(at, &portions, active)
    }

    /// The mean of these values: the first in each lane, and with each further one `(lerp m v share)`.
    pub(super) fn mean_of(
        &mut self,
        at: Key,
        portions: &[Portion],
        active: Mask,
    ) -> Result<Column, &'static str> {
        let lanes = active.len();
        let mean = match self.all_mixed(at) {
            Some(mean) => mean,
            None if portions.iter().any(Portion::is_a_raster) => {
                self.mean_of_rasters(at, portions, &active)?
            }
            // Beside a hole the type of the branches may be one that does not fade (FADE-20, FIND-17), and clips of any type
            // may follow each other (LINE-50).
            None if !portions.iter().all(|of| fades(&of.value.data)) => {
                return alone(portions, &active);
            }
            None => {
                let parts: Vec<&Data> = portions.iter().map(|of| &of.value.data).collect();
                mean(portions, &parts, lanes)
            }
        };
        Ok(Column::new(mean, active))
    }

    /// What each branch that runs gives to the mean, in the order of the text; none while one of them is not
    /// computed.
    pub(super) fn portions_of_the_branches(
        &self,
        at: Key,
        active: &[bool],
    ) -> Option<Vec<Portion>> {
        let (instance, _) = at;
        let mut sum = vec![0.0; active.len()];
        let mut portions = Vec::new();
        for share in &self.shares[&at] {
            let lanes = both(&share.lanes, active);
            let expression = (instance, self.expression_of(share.branch));
            if !lanes.contains(&true) {
                continue;
            }
            if !self.has(expression, &lanes) {
                return None;
            }
            for lane in (0..lanes.len()).filter(|&lane| lanes[lane]) {
                sum[lane] += share.weight[lane];
            }
            let value = self.computed(expression).data.clone();
            let share = zip(&share.weight, &sum, |weight, sum| weight / sum);
            portions.push(Portion::new(value, lanes, share));
        }
        Some(portions)
    }

    /// The same over rasters: in each lane a raster of the mean of each texel (FADE-52).
    fn mean_of_rasters(
        &mut self,
        at: Key,
        portions: &[Portion],
        active: &[bool],
    ) -> Result<Data, &'static str> {
        let mut rasters = vec![Raster::none(); active.len()];
        let values: Vec<&Column> = portions.iter().map(|of| &of.value).collect();
        let fits = self.of_one_size(&values, active);
        for lane in (0..active.len()).filter(|&lane| fits[lane]) {
            let here = portions.iter().filter(|of| of.lanes()[lane]);
            let (shares, values): (Vec<f32>, Vec<&Column>) =
                here.map(|of| (of.of_the_lanes()[lane], &of.value)).unzip();
            rasters[lane] = match (&values[..], values.first().map(|value| &value.data)) {
                // It is a new one, also where one branch alone hands it on (SWAP-69).
                ([_], Some(Data::Raster(rasters))) => rasters[lane].as_another(),
                _ => {
                    let mean = Texel::Mean(shares, self.way_of_the_texels(at));
                    self.raster_over(&mean, None, &values, lane)?
                }
            };
        }
        Ok(Data::Raster(rasters))
    }
}

/// Whether a value like this has a mean with another one (LIB-40, IFACE-28).
fn fades(data: &Data) -> bool {
    match data {
        Data::Record(of) => of.fields().iter().all(fades),
        data => matches!(data, Data::Float(_)),
    }
}

/// The value of the one branch that runs in each lane, as it is (FADE-17). The model takes a mean of any numbers (#940).
fn alone(portions: &[Portion], active: &[bool]) -> Result<Column, &'static str> {
    let mut all: Option<Column> = None;
    let mut taken = vec![false; active.len()];
    for of in portions {
        if of
            .lanes()
            .iter()
            .zip(&taken)
            .any(|(&on, &before)| on && before)
        {
            return Err(FAULT);
        }
        add(&mut taken, of.lanes());
        all = Some(Column::select(
            of.lanes(),
            Some(&of.value),
            all.as_ref(),
            active,
        ));
    }
    Ok(all.expect("a branch runs"))
}

/// The mean of these parts of what the branches give, for each `Float` in them by itself (LIB-40, IFACE-28).
fn mean(portions: &[Portion], parts: &[&Data], lanes: usize) -> Data {
    if let Data::Record(of) = parts[0] {
        let fields = (0..of.fields().len()).map(|k| {
            let parts: Vec<&Data> = parts.iter().map(|part| &part.fields()[k]).collect();
            mean(portions, &parts, lanes)
        });
        return Data::record(of.names(), fields.collect(), lanes);
    }
    let mut mean = vec![0.0; lanes];
    let mut begun = vec![false; lanes];
    for (of, part) in portions.iter().zip(parts) {
        let Data::Float(values) = part else {
            unreachable!("the checker lets only values with Lerp fade")
        };
        let shares = of.of_the_lanes();
        for lane in (0..lanes).filter(|&lane| of.lanes()[lane]) {
            let (value, share) = (values[lane], shares[lane]);
            mean[lane] = match begun[lane] {
                false => value,
                true => (1.0 - share) * mean[lane] + share * value,
            };
        }
        add(&mut begun, of.lanes());
    }
    Data::Float(mean.into())
}
