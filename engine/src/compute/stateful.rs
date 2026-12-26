//! The operators with state of the library (`83-state-operators`): one step at each activation, from what the cell at
//! the place of the call holds and the values of the arguments.
//!
//! What a tick writes comes to the cell at its end, like that of a `prev`. `added` and `removed` keep the elements of
//! their list as `retain` does ([`super::retain`]).

use std::collections::HashSet;
use std::rc::Rc;

use super::cells::{Entry, Key, Retained};
use super::collections::Loop;
use super::each::keys_of;
use super::lifted::{Texel, like_lanes, smoothed};
use super::mixing::{Mixer, Way};
use super::retain::{held_ones, there};
use super::taken::{
    as_the_first, holds_nothing, is_finite, last, lies_never, settled, taken, taken_beside,
};
use super::{Walk, both};
use crate::check::LARGE_TYPES;
use crate::column::{Column, Data, Lists, Mask, Names, Of, Piece, Raster};
use crate::effect::SIGNATURES;
use crate::exact;
use crate::scope::{Declared, RASTER_SIGNATURES};
use crate::stateful::Stateful;
use crate::time::{self, LONG};

/// In a body on the GPU the text does not show whether that value comes from outside as one on the GPU, or whether the
/// body has read it as its number (GPU-79, #694).
const HELD: &str = "what a compared value holds";
/// Whether two pools are one value where their places show the same, but were filled in another way, no rule says
/// (#642).
pub(super) const POOLS_THAT_SHOW_THE_SAME: &str = "pools that show the same";

/// What the cell of a `time-true` holds where its condition did not: it has run, and no time goes on.
const NONE: i64 = i64::MIN;

/// What the cell of a `debounce` holds: the last value, how long it stands, and the last result.
const PARTS: [&str; 3] = ["last", "stood", "result"];

impl Walk<'_, '_, '_> {
    /// What it gives over these arguments, once they are computed, and what its cell holds then.
    pub(super) fn compute_stateful(
        &mut self,
        at: Key,
        of: Stateful,
        args: &[usize],
        (branch, reader): (Option<usize>, Option<usize>),
        active: Mask,
    ) -> Result<Column, &'static str> {
        if of.compares_lists() {
            return self.compute_compared(at, of);
        }
        if self.cells.resized.contains(&at) {
            self.goes_on_after_a_swap(at, of, args[0], &active)?;
        }
        let (instance, _) = at;
        let given = args.iter().map(|&k| self.computed((instance, k)).clone());
        let given: Vec<Column> = given.collect();
        if of.keeps_any_value() {
            self.can_be_kept(of, (instance, args[0]), &given[0].data, &active)?;
        }
        let before = self.cells.values.get(&at).cloned();
        let ran = |lane: usize| before.as_ref().is_some_and(|cell| cell.active[lane]);
        let ran: Vec<bool> = (0..active.len()).map(ran).collect();
        let before = before.map(|cell| cell.data.clone());
        let lanes = || 0..active.len();
        let (data, held) = match of {
            Stateful::Rising | Stateful::Falling | Stateful::Became => {
                let now = bools(&given[0].data);
                let is_an_edge = |lane: usize| {
                    let was = before.as_ref().map(|before| bools(before)[lane]);
                    ran[lane] && was != Some(now[lane]) && now[lane] == (of != Stateful::Falling)
                };
                (
                    Data::Bool(lanes().map(is_an_edge).collect()),
                    given[0].data.clone(),
                )
            }
            Stateful::Changed => {
                let now = &given[0].data;
                let same = self.same_as_before(before.as_ref(), now, &both(&ran, &active))?;
                let changed = lanes().map(|lane| ran[lane] && !same[lane]).collect();
                (Data::Bool(changed), now.clone())
            }
            Stateful::First => {
                let first = Data::Bool(ran.iter().map(|&ran| !ran).collect());
                (first.clone(), first)
            }
            Stateful::TimeTrue => {
                let holds = bools(&given[0].data);
                let goes_on = |lane: usize, before: i64| holds[lane] && before != NONE;
                let spans = self.longer(at, before.as_ref(), (&ran, &active), goes_on)?;
                let held = lanes().map(|lane| if holds[lane] { spans[lane] } else { NONE });
                (
                    Data::Duration(spans.clone()),
                    Data::Duration(held.collect()),
                )
            }
            Stateful::SinceEnter => {
                let entered = self.compute_entered(instance, branch, reader, active.clone());
                let entered = bools(&entered.data).to_vec();
                let goes_on = |lane: usize, _| !entered[lane];
                let spans = self.longer(at, before.as_ref(), (&ran, &active), goes_on)?;
                (Data::Duration(spans.clone()), Data::Duration(spans))
            }
            Stateful::PulseRate => {
                let rate = floats(&given[0].data);
                let spans = self.longer(at, before.as_ref(), (&ran, &active), |_, _| true)?;
                let beats = lanes().map(|lane| {
                    let from = || match &before {
                        Some(Data::Duration(before)) => before[lane],
                        _ => unreachable!("its cell holds a time"),
                    };
                    !ran[lane] || time::reaches_another(from(), spans[lane], rate[lane])
                });
                (Data::Bool(beats.collect()), Data::Duration(spans))
            }
            Stateful::Smooth => {
                let value = self.compute_smooth(at, args, &active)?;
                // The next tick goes on from what this one gives, and so from a value of the GPU in its format.
                let value = self.in_its_format(at, Column::new(value, active.clone()))?;
                (value.data.clone(), value.data)
            }
            Stateful::Debounce => self.compute_debounce(at, before, &ran, &given, &active)?,
            Stateful::History => {
                let depth = ints(&given[1].data);
                let depth = lanes().map(|lane| if active[lane] { count(depth[lane]) } else { 0 });
                let depth: Vec<usize> = depth.collect();
                let held = lists_in(before.as_ref());
                match self.cells.partly.contains(&at)
                    || self.is_guarded && !is_finite(&given[0].data, &active)
                {
                    true => self.compute_history_in_parts(held, &ran, &given[0], &depth)?,
                    false => self.compute_history(held, &ran, &given[0].data, &depth)?,
                }
            }
            Stateful::Gather => {
                let ends = bools(&given[0].data);
                let events = self.elements_in((instance, args[1]));
                let held = lists_in(before.as_ref());
                // What a swap brings into an island with a guard may have come without one.
                let held = held.map(|held| match self.cells.partly.contains(&at) {
                    true => held.only(&last(&held.of, self.is_guarded)),
                    false => held.clone(),
                });
                self.compute_gather(held.as_ref(), &ran, ends, &events, &active)?
            }
            Stateful::Added | Stateful::Removed => unreachable!("they compare lists"),
        };
        // Also what the cell has gathered in the ticks before.
        self.more_elements(held.entries(true))?;
        let held = Column::new(held, active.clone());
        match of {
            Stateful::Smooth => self.write(at, held),
            // What is only compared it holds as it is (STATE-43), and of the others each takes the parts itself.
            _ => self.write_as_it_is(at, held),
        }
        Ok(Column::new(data, active))
    }

    /// What a cell keeps for a later tick holds no events (STATE-29); and what is compared then, nothing on the GPU.
    fn can_be_kept(
        &self,
        of: Stateful,
        (instance, id): Key,
        data: &Data,
        active: &[bool],
    ) -> Result<(), &'static str> {
        let lanes: Vec<usize> = (0..active.len()).filter(|&lane| active[lane]).collect();
        let types = &self.scoped.types;
        let on_the_gpu = self.is_on_the_gpu((instance, id));
        let is_there = |data: &Data, lanes: &[usize], of: Option<&Declared>| match data {
            Data::Raster(_) => true,
            Data::Pool(pools) => lanes.iter().any(|&lane| pools.kinds[lane].on_the_gpu),
            _ => matches!(of, Some(Declared::Raster(..))),
        };
        let is_a_pool = |data: &Data, _: &[usize], _: Option<&_>| matches!(data, Data::Pool(_));
        match data {
            Data::Events(_) => Err(SIGNATURES),
            _ if of == Stateful::History => Ok(()),
            Data::Raster(_) => Err(RASTER_SIGNATURES),
            _ if data.any_within(&lanes, None, types, &is_there) => Err(RASTER_SIGNATURES),
            // A single value on the GPU is known by its type alone.
            _ => match self.typed.compared.get(&id) {
                _ if lanes.is_empty() => Ok(()),
                None => Ok(()),
                Some(compared) if on_the_gpu && compared.made_there => Ok(()),
                Some(compared) => match self.stands_for(instance, &compared.of) {
                    Declared::Raster(..) if on_the_gpu => Ok(()),
                    Declared::Raster(..) => Err(RASTER_SIGNATURES),
                    // The type here, or what a call gives a type variable, was too deep to be written, or has a
                    // pool in it, which says itself where it lies.
                    Declared::Untyped if !data.any_within(&lanes, None, types, &is_a_pool) => {
                        Err(LARGE_TYPES)
                    }
                    of if !data.any_within(&lanes, Some(&of), types, &is_there) => Ok(()),
                    _ if on_the_gpu => Err(HELD),
                    _ => Err(RASTER_SIGNATURES),
                },
            },
        }
    }

    /// In each of these lanes whether the value is the one before bit for bit (STATE-06, STATE-27).
    fn same_as_before(
        &mut self,
        before: Option<&Data>,
        now: &Data,
        lanes: &[bool],
    ) -> Result<Vec<bool>, &'static str> {
        let Some(before) = before.filter(|_| lanes.contains(&true)) else {
            return Ok(vec![false; lanes.len()]);
        };
        let same = self.compare(|left| like_lanes(before, now, lanes, true, left))?;
        let is_a_pool = |data: &Data, _: &[usize], _: Option<&_>| matches!(data, Data::Pool(_));
        let others: Vec<usize> = (0..lanes.len()).filter(|&k| lanes[k] && !same[k]).collect();
        if now.any_within(&others, None, &self.scoped.types, &is_a_pool)
            && self.compare(|left| like_lanes(before, now, lanes, false, left))? != same
        {
            return Err(POOLS_THAT_SHOW_THE_SAME);
        }
        Ok(same)
    }

    /// The time that a cell counts with that of this tick, where it goes on from what was there before, and else none
    /// (STATE-20, STATE-22, STATE-34). It wraps around like any `Duration` (TIME-07).
    fn longer(
        &self,
        (instance, id): Key,
        before: Option<&Data>,
        (ran, active): (&[bool], &[bool]),
        goes_on: impl Fn(usize, i64) -> bool,
    ) -> Result<Vec<i64>, &'static str> {
        let length = self.length(instance, id);
        let mut spans = vec![0; active.len()];
        let Some(before) = before else {
            return Ok(spans);
        };
        let Data::Duration(before) = before else {
            unreachable!("its cell holds a time")
        };
        for lane in (0..active.len()).filter(|&lane| active[lane] && ran[lane]) {
            if goes_on(lane, before[lane]) {
                let length = i64::try_from(length[lane]).map_err(|_| LONG)?;
                spans[lane] = before[lane].wrapping_add(length);
            }
        }
        Ok(spans)
    }

    /// The value before of a `smooth` with these arguments, in the lanes in which it goes on from there, and how much of
    /// the way it goes (STATE-24 to STATE-26); none where no lane does. A time that is NaN counts as none (STATE-42).
    pub(super) fn on_the_way(
        &self,
        at: Key,
        args: &[usize],
        active: &[bool],
    ) -> Result<Option<[Column; 2]>, &'static str> {
        let (instance, id) = at;
        let time = floats(&self.computed((instance, args[1])).data);
        let Some(before) = self.cells.values.get(&at) else {
            return Ok(None);
        };
        let goes = self.cells.holds_a_value(at, active).into_iter().zip(time);
        let goes: Vec<bool> = goes.map(|(ran, &time)| ran && time > 0.0).collect();
        if !goes.contains(&true) {
            return Ok(None);
        }
        let length = self.length(instance, id);
        let mut share = vec![1.0; active.len()];
        for lane in (0..active.len()).filter(|&lane| goes[lane]) {
            share[lane] = covered(length[lane], time[lane]);
        }
        let share = Column::new(Data::Float(share.into()), goes.clone());
        let before = match self.cells.partly.contains(&at) {
            true => {
                let start = self.computed((instance, args[0]));
                settled(self.filled_in(&before.data, start)?)
            }
            false => before.data.clone(),
        };
        Ok(Some([Column::new(before, goes), share]))
    }

    /// `(smooth x t)` (STATE-24 to STATE-27).
    fn compute_smooth(
        &mut self,
        at: Key,
        args: &[usize],
        active: &[bool],
    ) -> Result<Data, &'static str> {
        let mut value = self.computed((at.0, args[0])).clone();
        let mixed = self.all_mixed(at);
        let mixer = self.mixer_at(at);
        let (texel, mixed) = match (mixed, mixer) {
            // A method that mixes whole rasters leaves the texels that are there (STATE-27).
            (Some(mixed), Some(Mixer { of_rasters, .. })) if of_rasters => {
                (Texel::ThereOr, Some(Column::new(mixed, active.to_vec())))
            }
            (Some(mixed), _) => return Ok(mixed),
            (None, mixer) => {
                let way = mixer.map_or(Way::Library, |mixer| mixer.way);
                (Texel::Smoothed(way), None)
            }
        };
        // The library gives other rasters also where they have the same texels, an own method those that it was given.
        let is_from_the_library = matches!(texel, Texel::Smoothed(_));
        if let Some(others) = is_from_the_library
            .then(|| value.data.as_others())
            .flatten()
        {
            value.data = others;
        }
        let Some([before, share]) = self.on_the_way(at, args, active)? else {
            return Ok(value.data);
        };
        let goes = before.active.clone();
        let args = [&before, &value, mixed.as_ref().unwrap_or(&share)];
        let data = match &value.data {
            Data::Raster(now) => {
                let mut rasters: Vec<Raster> = now.clone();
                for lane in (0..active.len()).filter(|&lane| goes[lane]) {
                    rasters[lane] = self.raster_over(&texel, &args, lane)?;
                }
                Data::Raster(rasters)
            }
            now => {
                let smoothed = smoothed(&args, goes.clone());
                Data::select(&goes, &smoothed.data, now)
            }
        };
        Ok(data)
    }

    /// `(debounce x t)` (STATE-28).
    fn compute_debounce(
        &mut self,
        (instance, id): Key,
        before: Option<Data>,
        ran: &[bool],
        given: &[Column],
        active: &[bool],
    ) -> Result<(Data, Data), &'static str> {
        let (value, time) = (&given[0].data, floats(&given[1].data));
        let lanes = active.len();
        let (last, stood, result) = match before.as_ref().map(Data::fields) {
            Some([last, Data::Duration(stood), result]) => {
                (Some(last), stood.clone(), result.clone())
            }
            _ => (None, vec![0; lanes], value.clone()),
        };
        let same = self.same_as_before(last, value, &both(ran, active))?;
        let length = self.length(instance, id);
        let mut spans = vec![0; lanes];
        for lane in (0..lanes).filter(|&lane| same[lane]) {
            let length = i64::try_from(length[lane]).map_err(|_| LONG)?;
            spans[lane] = i64::wrapping_add(stood[lane], length);
        }
        let is_partly = self.cells.partly.contains(&(instance, id));
        let takes = |lane: usize| {
            let is_none = !ran[lane] || is_partly && holds_nothing(&result, lane);
            is_none || time::is_at_least(spans[lane], time[lane])
        };
        let takes: Vec<bool> = (0..lanes).map(takes).collect();
        let new = Column::new(value.clone(), both(&takes, active));
        let taken = match self.is_guarded {
            true => {
                let result = Column::new(result.clone(), ran.to_vec());
                taken(&new, Some(&result))?
            }
            false => None,
        };
        // What a part shows that was never finite comes from the value of now (STATE-44).
        let result = match is_partly {
            true => self.filled_in(&result, &given[0])?,
            false => result,
        };
        let shown = Data::select(&takes, value, &settled(result.clone()));
        let result = Data::select(&takes, taken.as_ref().unwrap_or(value), &result);
        let names = Names {
            name: String::from("Debounced"),
            parts: PARTS.map(String::from).to_vec(),
            of: Of::Named,
        };
        let fields = vec![value.clone(), Data::Duration(spans), result];
        Ok((shown, Data::record(&Rc::new(names), fields, lanes)))
    }

    /// `(history x :depth n)`: the values, the newest first, and on what is left of the places the oldest (STATE-29,
    /// STATE-30). The cell holds only those that there were.
    fn compute_history(
        &mut self,
        held: Option<&Lists>,
        ran: &[bool],
        value: &Data,
        depth: &[usize],
    ) -> Result<(Data, Data), &'static str> {
        let all = depth.iter().fold(0usize, |all, &n| all.saturating_add(n));
        self.more_elements(all)?;
        let mut pieces: Vec<Piece<'_>> = Vec::new();
        let (mut kept, mut given, mut begin) = (Vec::new(), Vec::new(), 0);
        for (lane, &depth) in depth.iter().enumerate() {
            let mut values = 0;
            if depth > 0 {
                pieces.push((value, lane, 1));
                values = 1;
                let mut oldest = (value, lane, 1);
                if let Some(held) = held.filter(|_| ran[lane]) {
                    let (of, first, length) = held.piece(lane);
                    let more = length.min(depth - 1);
                    if more > 0 {
                        pieces.push((of, first, more));
                        oldest = (of, first + more - 1, 1);
                    }
                    values += more;
                }
                pieces.extend(vec![oldest; depth - values]);
            }
            kept.push((begin, values));
            given.push((begin, depth));
            begin += depth;
        }
        let of = match pieces.is_empty() {
            true => Rc::new(value.pick(&[])),
            false => Rc::new(Data::joined(&pieces)),
        };
        let lists = |spans| {
            Data::List(Lists {
                spans,
                of: Rc::clone(&of),
            })
        };
        Ok((lists(given), lists(kept)))
    }

    /// The same where a part of the value or of what the cell holds is not finite. Of what it holds nothing counts that never
    /// was as a whole (FINITE-12), and for the other parts the value of now is the start value (STATE-44); that itself comes
    /// beside the newest one of before (STATE-46).
    fn compute_history_in_parts(
        &mut self,
        held: Option<&Lists>,
        ran: &[bool],
        value: &Column,
        depth: &[usize],
    ) -> Result<(Data, Data), &'static str> {
        let all = depth.iter().fold(0usize, |all, &n| all.saturating_add(n));
        self.more_elements(all.saturating_mul(2))?;
        // Those before, one after the other: which of the held ones each is, and where those of each lane lie.
        let (mut older, mut spans) = (Vec::new(), Vec::new());
        for (lane, _) in depth.iter().enumerate().filter(|&(_, &depth)| depth > 0) {
            let begin = older.len();
            if let Some(held) = held.filter(|_| ran[lane]) {
                let (of, first, length) = held.piece(lane);
                older.extend((first..first + length).filter(|&k| !holds_nothing(of, k)));
            }
            spans.push((lane, begin, older.len() - begin));
        }
        let of_lanes = spans
            .iter()
            .flat_map(|&(lane, _, length)| vec![lane; length]);
        let of_lanes: Vec<usize> = of_lanes.collect();
        let older = match held.filter(|_| !older.is_empty()) {
            Some(held) => self.filled_in(&held.of.pick(&older), &value.over(&of_lanes))?,
            None => value.data.pick(&[]),
        };
        let taken = match self.is_guarded {
            true => {
                let mut newest = vec![None; depth.len()];
                for &(lane, begin, _) in spans.iter().filter(|(_, _, length)| *length > 0) {
                    newest[lane] = Some(begin);
                }
                taken_beside(&value.data, &older, &newest)?
            }
            false => value.data.clone(),
        };
        let shown = settled(older.clone());
        let mut lengths = [vec![0; depth.len()], vec![0; depth.len()]];
        let mut pieces: [Vec<Piece<'_>>; 2] = [Vec::new(), Vec::new()];
        for &(lane, begin, length) in &spans {
            let more = length.min(depth[lane] - 1);
            pieces[0].push((&value.data, lane, 1));
            pieces[1].push((&taken, lane, 1));
            let mut oldest = (&value.data, lane, 1);
            if more > 0 {
                pieces[0].push((&shown, begin, more));
                pieces[1].push((&older, begin, more));
                oldest = (&shown, begin + more - 1, 1);
            }
            pieces[0].extend(vec![oldest; depth[lane] - 1 - more]);
            [lengths[0][lane], lengths[1][lane]] = [depth[lane], 1 + more];
        }
        let [given, kept] = [0, 1].map(|k| {
            let of = match pieces[k].is_empty() {
                true => value.data.pick(&[]),
                false => Data::joined(&pieces[k]),
            };
            Data::List(Lists::of_lengths(lengths[k].clone(), of))
        });
        Ok((given, kept))
    }

    /// `(gather c events)`: the events since the last activation in which `c` held, those of this one included
    /// (STATE-33). Beyond this tick only those last that a cell takes as they are (STATE-47).
    fn compute_gather(
        &mut self,
        held: Option<&Lists>,
        ran: &[bool],
        ends: &[bool],
        events: &Lists,
        active: &[bool],
    ) -> Result<(Data, Data), &'static str> {
        let mut pieces: Vec<Piece<'_>> = Vec::new();
        let mut lengths = Vec::new();
        for lane in 0..active.len() {
            let mut length = 0;
            if active[lane] {
                let held = held.filter(|_| ran[lane]).map(|held| held.piece(lane));
                for piece in held.into_iter().chain([events.piece(lane)]) {
                    // Where there is no element, its kind of data says nothing.
                    if piece.2 > 0 {
                        pieces.push(piece);
                    }
                    length += piece.2;
                }
            }
            lengths.push(length);
        }
        self.more_elements(lengths.iter().sum())?;
        let of = match pieces.is_empty() {
            true => Data::Unit(Vec::new()),
            false => Data::joined(&pieces),
        };
        let given = Lists::of_lengths(lengths, of);
        let mut kept = given.clone();
        for (span, _) in kept.spans.iter_mut().zip(ends).filter(|&(_, &ends)| ends) {
            *span = (0, 0);
        }
        if self.is_guarded {
            let last = last(&kept.of, true);
            if last.contains(&false) {
                kept = kept.only(&last);
            }
        }
        Ok((Data::List(given), Data::List(kept)))
    }

    /// `added` and `removed` begin once their list and their function are computed.
    pub(super) fn begin_compared(
        &mut self,
        at: Key,
        args: &[usize],
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        if args.iter().any(|&k| !self.has((instance, k), active)) {
            return Ok(false);
        }
        self.begin_retain(at, (instance, args[0]), (instance, args[1]), active)?;
        Ok(true)
    }

    /// `(added xs :key f)` and `(removed xs :key f)`, once each element has its key: those that were not there before, or
    /// those that are there no more, as they were (STATE-11, STATE-12, STATE-14).
    fn compute_compared(&mut self, at: Key, of: Stateful) -> Result<Column, &'static str> {
        let Some(Loop::Retain {
            active,
            lists,
            calls,
        }) = self.loops.remove(&at)
        else {
            unreachable!("it has begun")
        };
        let mut keys = Vec::new();
        if calls > 0 {
            let given = self.applied(at, &vec![true; calls]).data;
            self.more_steps(given.text())?;
            keys = keys_of(&given);
        }
        self.leave(at);
        let mut keys = keys.into_iter();
        let mut before = self.cells.retained.remove(&at);
        if let Some(before) = before.as_mut().filter(|_| self.cells.resized.contains(&at)) {
            self.compares_after_a_swap(at, &mut before.values, &lists, &active)?;
        }
        let values = before.as_ref().map(|before| &before.values);
        let held = lists_in(values.map(|values| &values.data));
        let mut entries: Vec<Vec<Entry>> = Vec::new();
        let mut pieces: Vec<Piece<'_>> = Vec::new();
        let mut lengths = Vec::new();
        for lane in 0..active.len() {
            let is_held = values.is_some_and(|values| values.active[lane]);
            let was = match &before {
                Some(before) if is_held => &before.entries[lane][..],
                _ => &[],
            };
            if !active[lane] {
                entries.push(was.to_vec());
                lengths.push(0);
                continue;
            }
            let now = there(keys.by_ref().take(lists.length(lane)));
            // Before the first time there are none.
            let ((ones, others), of) = match (of, held.filter(|_| is_held)) {
                (_, None) => ((&[][..], &[][..]), lists.piece(lane)),
                (Stateful::Added, Some(_)) => ((&now[..], was), lists.piece(lane)),
                (_, Some(held)) => ((was, &now[..]), held.piece(lane)),
            };
            let others: HashSet<_> = others
                .iter()
                .map(|other| (&other.key, other.rank))
                .collect();
            let before = pieces.len();
            for (k, one) in ones.iter().enumerate() {
                if !others.contains(&(&one.key, one.rank)) {
                    pieces.push((of.0, of.1 + k, 1));
                }
            }
            lengths.push(pieces.len() - before);
            entries.push(now);
        }
        let of = match pieces.is_empty() {
            true => Data::Unit(Vec::new()),
            false => settled(Data::joined(&pieces)),
        };
        let given = Lists::of_lengths(lengths, of);
        let mut now = Data::List(lists);
        if self.is_guarded && !is_finite(&now, &active) {
            let Data::List(lists) = &now else {
                unreachable!("they are a list")
            };
            // Each beside the one before with its key (STATE-45), so no two lanes share one any more.
            let (mut laid, mut places) = (Vec::new(), Vec::new());
            for lane in (0..active.len()).filter(|&lane| active[lane]) {
                let (_, first, length) = lists.piece(lane);
                laid.extend(first..first + length);
                let was = before.as_ref().zip(held);
                let was = was.filter(|(before, _)| before.values.active[lane]);
                places.extend(match was {
                    Some((before, held)) => {
                        let (_, first, _) = held.piece(lane);
                        held_ones(&entries[lane], &before.entries[lane], first)
                    }
                    None => vec![None; length],
                });
            }
            let lengths = (0..active.len()).map(|lane| match active[lane] {
                true => lists.length(lane),
                false => 0,
            });
            let new = lists.of.pick(&laid);
            let taken = match held {
                Some(held) => taken_beside(&new, &held.of, &places)?,
                None => as_the_first(new),
            };
            if lies_never(&taken) {
                self.cells.partly.insert(at);
            }
            now = Data::List(Lists::of_lengths(lengths, taken));
        }
        let now = Column::new(now.laid(self.cells.ticks).unwrap_or(now), active.clone());
        let mut kept = values.cloned();
        Column::keep(&mut kept, now);
        let values = kept.expect("the elements of this tick");
        self.more_elements(values.data.entries(true))?;
        let retained = Retained { values, entries };
        self.cells.retained.insert(at, retained);
        Ok(Column::new(Data::List(given), active))
    }
}

/// How much of the way a `smooth` that takes this many seconds goes in a tick of this length (STATE-24).
pub(super) fn covered(length: i128, time: f32) -> f32 {
    1.0 - exact::exp(-time::in_seconds(length) / time)
}

/// How deep a `history` is: the number stands in the text, from 1 on (STATE-31).
fn count(depth: i32) -> usize {
    usize::try_from(depth).expect("the checker passes no other depth")
}

fn bools(data: &Data) -> &[bool] {
    match data {
        Data::Bool(values) => values,
        _ => unreachable!("the checker gives it the type Bool"),
    }
}

fn floats(data: &Data) -> &[f32] {
    match data {
        Data::Float(values) => values,
        _ => unreachable!("the checker gives it the type Float"),
    }
}

fn ints(data: &Data) -> &[i32] {
    match data {
        Data::Int(values) => values,
        _ => unreachable!("the checker gives it the type Int"),
    }
}

/// The lists that a cell holds.
fn lists_in(data: Option<&Data>) -> Option<&Lists> {
    match data {
        Some(Data::List(lists)) => Some(lists),
        None => None,
        Some(_) => unreachable!("its cell holds a list"),
    }
}
