//! What the functions over clips and scores give (`95-timeline`, SCORE-04 to SCORE-35).
//!
//! A `play` calls its function once for each clip whose value comes into its own, all at once: each call is a lane.

use std::sync::Arc;

use super::Walk;
use super::cells::Key;
use super::collections::{Loop, empty_lists};
use super::mixing::{Portion, Portions};
use super::{Task, taken};
use crate::column::{Column, Data, Function, Lists, Mask, Piece};
use crate::library::{INSERT, OverScores, REMOVE, REPLACE};
use crate::scope::ScoreCall;
use crate::score::{self, Holding, Score, Written};
use crate::time;

/// A `play` that has called its function.
pub(super) struct Playing {
    /// The clips whose values come into that of the `play`, lane by lane, in each the lowest first; each is a lane of the
    /// call: the lane it is of, and what its blends leave of it (SCORE-15), none where it covers all below it.
    layers: Vec<(usize, Option<f32>)>,
    /// What comes into the value, once the function has computed.
    portions: Option<Vec<Portion>>,
}

impl Playing {
    /// For each call the lane that it is of; none where there is nothing to wait for.
    pub(super) fn lanes_of_the_calls(&self) -> Option<Vec<usize>> {
        let is_calling = self.portions.is_none() && !self.layers.is_empty();
        is_calling.then(|| self.layers.iter().map(|of| of.0).collect())
    }
}

/// What the blends of a clip leave of its value; none where it is in none.
fn share(clip: &Holding<'_>) -> Option<f32> {
    let shares = clip.blends.iter().flatten();
    let mut shares = shares.map(|&[gone, whole]| time::part_of(gone, whole));
    let first = shares.next()?;
    Some(shares.fold(first, |all, share| all * share))
}

/// The clips of a score whose values come into what a `play` gives at `k`, the lowest first (SCORE-12, SCORE-14).
fn layers(score: &Score, k: i64) -> Vec<(Holding<'_>, Option<f32>)> {
    let mut layers = Vec::new();
    for clip in score.holding(k) {
        let share = share(&clip);
        let covers = share.is_none();
        layers.push((clip, share));
        if covers {
            break;
        }
    }
    layers.reverse();
    layers
}

impl Walk<'_, '_, '_> {
    fn scores(&self, at: Key) -> &[Arc<Score>] {
        match &self.computed(at).data {
            Data::Score(scores) => scores,
            _ => unreachable!("the checker gives a score"),
        }
    }

    fn durations(&self, at: Key) -> &[i64] {
        match &self.computed(at).data {
            Data::Duration(times) => times,
            _ => unreachable!("the checker gives a Duration"),
        }
    }

    /// Calls the function of a `play` once its arguments are computed.
    pub(super) fn begin_a_play(
        &mut self,
        at: Key,
        call: &ScoreCall,
        active: &Mask,
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        if call.parts().any(|part| !self.has((instance, part), active)) {
            return Ok(false);
        }
        let [score, k, function] = [0, 1, 2].map(|part| (instance, call.args[part]));
        let (scores, places) = (self.scores(score), self.durations(k));
        let on = (0..active.len()).filter(|&lane| active[lane]);
        let clips = on.flat_map(|lane| {
            let layers = layers(&scores[lane], places[lane]).into_iter();
            layers.map(move |layer| (lane, layer))
        });
        let clips: Vec<(usize, (Holding<'_>, Option<f32>))> = clips.collect();
        let calls = clips.len();
        if calls > 0 {
            let what = clips
                .iter()
                .map(|(_, (clip, _))| (clip.what(), clip.lane, 1));
            let what: Vec<Piece<'_>> = what.collect();
            let times = clips.iter().map(|(_, (clip, _))| clip.time).collect();
            let all = vec![true; calls];
            let given = [Data::joined(&what), Data::Duration(times)];
            let given = given.map(|of| Column::new(of, all.clone())).to_vec();
            let functions = self.functions(function);
            let functions = clips.iter().map(|&(lane, _)| functions[lane]);
            let functions: Vec<Function> = functions.collect();
            let layers = clips.iter().map(|&(lane, (_, share))| (lane, share));
            let layers = layers.collect();
            self.more_elements(calls)?;
            self.apply(at, &functions, given, &all)?;
            self.plays(at, layers);
        } else {
            self.plays(at, Vec::new());
        }
        Ok(true)
    }

    fn plays(&mut self, at: Key, layers: Vec<(usize, Option<f32>)>) {
        let playing = Playing {
            layers,
            portions: None,
        };
        self.loops.insert(at, Loop::Playing(playing));
    }

    /// What it needs: its arguments, and then what its function gives.
    pub(super) fn needs_of_a_play(&self, at: Key, call: &ScoreCall, active: &Mask) -> Vec<Task> {
        match self.loops.get(&at) {
            Some(Loop::Playing(playing)) => match playing.lanes_of_the_calls() {
                Some(lanes) => self.needs_of_the_applied(at, &vec![true; lanes.len()]),
                None => Vec::new(),
            },
            _ => Task::each(at.0, call.parts(), active),
        }
    }

    /// Mixes the layers once they are computed, where a method of the program has a part in it.
    pub(super) fn begin_to_mix_the_layers(
        &mut self,
        at: Key,
        call: &ScoreCall,
        active: &[bool],
    ) -> Result<(), &'static str> {
        let Some(mixer) = self.mixer_at(at) else {
            return Ok(());
        };
        let Some(Loop::Playing(Playing { portions: None, .. })) = self.loops.get(&at) else {
            return Ok(());
        };
        let Some(all) = self.portions_of_a_play(at, call, active) else {
            return Ok(());
        };
        // The methods are called from the same place.
        self.leave(at);
        let playing = Playing {
            layers: Vec::new(),
            portions: Some(all.clone()),
        };
        self.loops.insert(at, Loop::Playing(playing));
        let of_a_smooth = false;
        self.begin_a_mean(at, mixer, Portions { all, of_a_smooth })?;
        Ok(())
    }

    /// What comes into the value of a `play`: what stands behind `:else` where no clip covers it, and the clips from the
    /// lowest on (SCORE-13, SCORE-14); none while one of them is not computed.
    fn portions_of_a_play(
        &self,
        at: Key,
        call: &ScoreCall,
        active: &[bool],
    ) -> Option<Vec<Portion>> {
        let Some(Loop::Playing(playing)) = self.loops.get(&at) else {
            unreachable!("it has begun")
        };
        if let Some(portions) = &playing.portions {
            return Some(portions.clone());
        }
        let layers = &playing.layers;
        let mut of_a_lane: Vec<Vec<usize>> = vec![Vec::new(); active.len()];
        let mut below = active.to_vec();
        for (call, &(lane, share)) in layers.iter().enumerate() {
            of_a_lane[lane].push(call);
            below[lane] &= share.is_some();
        }
        let mut portions = Vec::new();
        if below.contains(&true) {
            let otherwise = call.option(0).expect("a play says it");
            let value = self.computed((at.0, otherwise)).data.clone();
            portions.push(Portion::new(value, below, vec![1.0; active.len()]));
        }
        if layers.is_empty() {
            return Some(portions);
        }
        let all = vec![true; layers.len()];
        if !self.has_applied(at, &all) {
            return None;
        }
        let given = self.applied(at, &all).data;
        let highest = of_a_lane.iter().map(Vec::len).max().unwrap_or(0);
        for k in 0..highest {
            // What a lane has that has no such layer means nothing.
            let calls = of_a_lane.iter().map(|calls| calls.get(k).copied());
            let calls: Vec<Option<usize>> = calls.collect();
            let lanes = calls.iter().map(Option::is_some).collect();
            let picked: Vec<usize> = calls.iter().map(|call| call.unwrap_or(0)).collect();
            let shares = picked.iter().map(|&call| layers[call].1.unwrap_or(1.0));
            portions.push(Portion::new(given.pick(&picked), lanes, shares.collect()));
        }
        Some(portions)
    }

    fn compute_a_play(
        &mut self,
        at: Key,
        call: &ScoreCall,
        active: Mask,
    ) -> Result<Column, &'static str> {
        if let Some(Loop::Mixing(_)) = self.loops.get(&at) {
            return self.mean_of(at, &[], active);
        }
        let portions = self.portions_of_a_play(at, call, &active);
        let portions = portions.expect("what counts is computed");
        self.loops.remove(&at);
        self.leave(at);
        self.mean_of(at, &portions, active)
    }

    /// The value of a call of one of these functions, once its arguments are computed.
    pub(super) fn compute_over_scores(
        &mut self,
        at: Key,
        call: &ScoreCall,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let args: Vec<Key> = call.args.iter().map(|&arg| (at.0, arg)).collect();
        let options = [0, 1, 2, 3].map(|word| Some((at.0, call.option(word)?)));
        let column = match (call.of, &args[..]) {
            (OverScores::Clip, &[what, begins]) => {
                let of = |at: Key| self.computed(at).data.clone();
                let [until, times @ ..] = options.map(|option| option.map(of));
                let begins = self.durations(begins).to_vec();
                Column::new(score::clips(of(what), begins, until, times), active)
            }
            (OverScores::Score, &[clips]) => {
                let lists = self.elements_in(clips);
                let score = |lane: usize| {
                    let (_, _, length) = lists.piece(lane);
                    match active[lane] && length > 0 {
                        true => Arc::new(Score::of(&Data::joined(&[lists.piece(lane)]))),
                        false => Arc::default(),
                    }
                };
                let scores = (0..active.len()).map(score).collect();
                Column::new(Data::Score(scores), active)
            }
            (OverScores::Clips, &[score]) => {
                let scores = self.scores(score);
                let on = |lane: &usize| active[*lane];
                let lengths = (0..active.len()).map(|lane| match on(&lane) {
                    true => scores[lane].len(),
                    false => 0,
                });
                let lengths: Vec<usize> = lengths.collect();
                let pieces = (0..active.len()).filter(on);
                let pieces = pieces.flat_map(|lane| scores[lane].pieces());
                let pieces: Vec<Piece<'_>> = pieces.map(|of| (of, 0, of.len())).collect();
                match pieces.is_empty() {
                    true => empty_lists(active),
                    false => {
                        let lists = Lists::of_lengths(lengths, Data::joined(&pieces));
                        Column::new(Data::List(lists), active)
                    }
                }
            }
            (OverScores::At, &[score, k]) => {
                let (scores, places) = (self.scores(score), self.durations(k));
                let mut clips: Vec<Piece<'_>> = Vec::new();
                let mut found = vec![None; active.len()];
                for lane in (0..active.len()).filter(|&lane| active[lane]) {
                    if let Some(clip) = scores[lane].holding(places[lane]).next() {
                        found[lane] = Some(clips.len());
                        clips.push((clip.clips, clip.lane, 1));
                    }
                }
                self.options(&Data::joined(&clips), found, active)
            }
            (OverScores::Play, _) => self.compute_a_play(at, call, active)?,
            (OverScores::Record, &[score, k, what]) => {
                let (scores, places) = (self.scores(score), self.durations(k));
                let what = &self.computed(what).data;
                let from = options[0].map(|from| self.durations(from));
                let recorded = |lane: usize| {
                    if !active[lane] {
                        return Arc::default();
                    }
                    let one = what.pick(&[lane]);
                    let score = &scores[lane];
                    // SCORE-26.
                    if !taken::is_finite(&one, &[true]) {
                        return Arc::clone(score);
                    }
                    let new = Written {
                        at: places[lane],
                        what: &one,
                        from: from.map(|from| from[lane]),
                    };
                    // SCORE-27.
                    let holds = |held: &Data, lane: usize| held.pick(&[lane]).equal(&one, 1)[0];
                    Arc::new(score.recorded(&new, holds))
                };
                let scores = (0..active.len()).map(recorded).collect();
                Column::new(Data::Score(scores), active)
            }
            (OverScores::Edit, &[score, edits]) => {
                let (scores, lists) = (self.scores(score), self.elements_in(edits));
                let edited = |lane: usize| match active[lane] {
                    true => edited(&scores[lane], lists.piece(lane)),
                    false => Arc::default(),
                };
                let scores = (0..active.len()).map(edited).collect();
                Column::new(Data::Score(scores), active)
            }
            _ => unreachable!("the walk through the scope counts the arguments"),
        };
        if matches!(call.of, OverScores::Clips) {
            self.more_elements(column.data.entries(false))?;
        }
        Ok(column)
    }
}

/// A score after these edits, one after the other (SCORE-29).
fn edited(score: &Arc<Score>, (edits, begin, length): Piece<'_>) -> Arc<Score> {
    if length == 0 {
        return Arc::clone(score);
    }
    let mut score = Score::clone(score);
    for edit in begin..begin + length {
        let (cases, _) = edits.payload(INSERT);
        let case = cases[edit];
        let (_, payload) = edits.payload(case);
        let number = |of: &Data| match of {
            Data::Int(numbers) => numbers[edit],
            _ => unreachable!("the number of a clip is an Int"),
        };
        match (case, payload) {
            (INSERT, [clip]) => score.with_one_more(&clip.pick(&[edit])),
            (REMOVE, [n]) => score.without(number(n)),
            (REPLACE, [n, clip]) => score.with_another(number(n), &clip.pick(&[edit])),
            _ => unreachable!("an edit is one of the three"),
        }
    }
    Arc::new(score)
}
