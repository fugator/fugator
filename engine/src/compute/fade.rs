//! `xfade` (`63-transitions`): each branch with a weight above 0 runs, and the value is the weighted
//! mean of what they give (FADE-10, FADE-13, FADE-17).
//!
//! The weights have an entry for each case that has one. A plain value of the enum is the weight 1 on
//! its case (FADE-06); with a `:time` they come from an operator with state (FADE-29), whose cells lie
//! at the place of the `xfade`. What each branch is, a `match` knows; that it is a context for
//! `(entered?)`, an `if` does (FADE-27).

use super::cells::{Fading, Key};
use super::lifted::Texel;
use super::operators::zip;
use super::{Task, Walk, add, both};
use crate::check::NON_FINITE;
use crate::column::{Column, Data, Raster};
use crate::part::FAULT;
use crate::time;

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
            None => vec![Entry {
                value: self.computed((instance, value)).data.clone(),
                lanes: active.to_vec(),
                weight: vec![1.0; active.len()],
            }],
        };
        let mut shares = self.shares.remove(&at).unwrap_or_default();
        let mut taking = vec![vec![false; active.len()]; branches.len()];
        for entry in entries {
            for (branch, lanes) in self.branches_of(instance, &entry.value, branches, &entry.lanes)
            {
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
        // Each branch that runs has asked for its bit.
        self.asked |= resets;
        self.cells.entered |= resets;
        Ok(true)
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
        let length = self.length(instance, id);
        let of = value.cases().expect("a value of an enum");
        let lanes = active.len();
        let on = || (0..lanes).filter(|&lane| active[lane]);
        let mut held = self.cells.fades.remove(&at).unwrap_or_default();
        for lane in on() {
            let k = held.partition_point(|fading| fading.case < of[lane]);
            if held.get(k).is_none_or(|fading| fading.case != of[lane]) {
                let fading = Fading {
                    case: of[lane],
                    value: Column::new(value.clone(), vec![false; lanes]),
                    weight: vec![0.0; lanes],
                };
                held.insert(k, fading);
            }
        }
        for lane in on() {
            let ran = held.iter().any(|fading| fading.value.active[lane]);
            // Without a time, and the first time, the case of the value has it all.
            let step = match ran && time[lane] > 0.0 {
                true => time::in_seconds(length[lane]) / time[lane],
                false => 1.0,
            };
            if !step.is_finite() {
                return Err(NON_FINITE);
            }
            for fading in &mut held {
                let (has, weight) = (&mut fading.value.active[lane], &mut fading.weight[lane]);
                let before = if *has { *weight } else { 0.0 };
                if fading.case == of[lane] {
                    *weight = (before + step).min(1.0);
                    *has = true;
                    // An entry without a weight falls away (FADE-33); the model keeps this one.
                    if *weight == 0.0 {
                        return Err(FAULT);
                    }
                } else {
                    *weight = before - step;
                    *has &= *weight > 0.0;
                }
            }
        }
        // Each case has the last value it was given.
        for fading in &mut held {
            let given: Vec<bool> = (0..lanes)
                .map(|lane| active[lane] && of[lane] == fading.case)
                .collect();
            if given.contains(&true) {
                fading.value.data = Data::select(&given, &value, &fading.value.data);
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
        let entries = held.iter().map(|fading| Entry {
            value: fading.value.data.clone(),
            lanes: both(&fading.value.active, active),
            weight: zip(&fading.weight, &sum, |weight, sum| weight / sum),
        });
        let entries = entries.collect();
        self.cells.fades.insert(at, held);
        Ok(entries)
    }

    pub(super) fn needs_of_fade(
        &self,
        at: Key,
        (value, time): (usize, Option<usize>),
        active: &[bool],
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

    /// The mean of the branches that run, in the order of the text: the first, and with each further
    /// one `(lerp m v (/ g s))` (FADE-17). One alone gives its value as it is.
    pub(super) fn compute_fade(
        &mut self,
        at: Key,
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let (instance, _) = at;
        let lanes = active.len();
        let shares = self.shares[&at].iter();
        let shares = shares.map(|share| (share.branch, both(&share.lanes, &active)));
        let running: Vec<_> = shares.filter(|(_, on)| on.contains(&true)).collect();
        // Beside another branch that runs, no effect.
        let count = |lane: usize| running.iter().filter(|(_, on)| on[lane]).count();
        let beside: Vec<bool> = (0..lanes).map(|lane| count(lane) > 1).collect();
        if beside.contains(&true) {
            for (branch, on) in &running {
                let nodes = *branch..self.scoped.ends[*branch];
                if self.acts_in(at, nodes, &both(on, &beside)) {
                    return Err(SHOW_ENGINE);
                }
            }
        }
        let value = |branch: usize| {
            let expression = self.expression_of(branch);
            &self.computed((instance, expression)).data
        };
        let vector = running
            .iter()
            .find_map(|&(branch, _)| value(branch).vector());
        if (running.iter()).any(|&(branch, _)| matches!(value(branch), Data::Raster(_))) {
            let mean = self.mean_of_rasters(at, &running, &active)?;
            for (branch, _) in running {
                self.write_the_names(instance, branch);
            }
            return Ok(mean);
        }
        // A vector has a mean for each component (LIB-40).
        let components = (0..vector.map_or(1, |names| names.parts.len())).map(|k| {
            let (mut mean, mut sum) = (vec![0.0; lanes], vec![0.0; lanes]);
            let mut begun = vec![false; lanes];
            for (branch, on) in &running {
                let values = match vector {
                    Some(_) => &value(*branch).fields()[k],
                    None => value(*branch),
                };
                let Data::Float(values) = values else {
                    unreachable!("the checker lets only values with Lerp fade")
                };
                let share = self.shares[&at]
                    .iter()
                    .find(|share| share.branch == *branch);
                let weight = &share.expect("it runs").weight;
                for lane in (0..lanes).filter(|&lane| on[lane]) {
                    (mean[lane], sum[lane]) = match begun[lane] {
                        false => (values[lane], weight[lane]),
                        true => {
                            let sum = sum[lane] + weight[lane];
                            let share = weight[lane] / sum;
                            let first = (1.0 - share) * mean[lane];
                            (first + share * values[lane], sum)
                        }
                    };
                }
                add(&mut begun, on);
            }
            Data::Float(mean)
        });
        let mut components: Vec<Data> = components.collect();
        let mean = match vector {
            Some(names) => Data::record(names, components, lanes),
            None => components.swap_remove(0),
        };
        for (branch, _) in running {
            self.write_the_names(instance, branch);
        }
        Ok(Column::new(mean, active))
    }

    /// The same over rasters: in each lane a raster of the mean of each texel (FADE-52).
    fn mean_of_rasters(
        &mut self,
        at: Key,
        running: &[(usize, Vec<bool>)],
        active: &[bool],
    ) -> Result<Column, &'static str> {
        let (instance, _) = at;
        let columns = running.iter().map(|&(branch, _)| {
            let expression = self.expression_of(branch);
            self.computed((instance, expression)).clone()
        });
        let columns: Vec<Column> = columns.collect();
        let mut rasters = vec![Raster::none(); active.len()];
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            let here = running.iter().zip(&columns).filter(|((_, on), _)| on[lane]);
            let mut sum = 0.0;
            let (mut shares, mut values) = (Vec::new(), Vec::new());
            for (&(branch, _), value) in here {
                let mut all = self.shares[&at].iter();
                let share = all.find(|share| share.branch == branch).expect("it runs");
                sum += share.weight[lane];
                shares.push(share.weight[lane] / sum);
                values.push(value);
            }
            rasters[lane] = match (&values[..], values.first().map(|value| &value.data)) {
                ([_], Some(Data::Raster(rasters))) => rasters[lane].clone(),
                _ => self.raster_over(&Texel::Mean(shares), &values, lane)?,
            };
        }
        Ok(Column::new(Data::Raster(rasters), active.to_vec()))
    }
}
