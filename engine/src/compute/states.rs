//! `states` (`94-states`): in each lane a state holds, and an event, a time or a condition leads to the next one,
//! at most once in a tick (STATES-11).
//!
//! In each tick what stands behind the lines without `:on` of the state that holds is computed first (STATES-30).
//! Then the events count, one after the other, until one leads somewhere, and else the lines without `:on` in the
//! order of the text (STATES-12). At last what stands behind the lines of a new state is computed, whose state in
//! it begins anew (STATES-18). The lanes go through that together, under masks. Only a line with `:on` can be
//! asked more than once in a tick, for each event that waits: it computes in an instance of its own each time, and
//! nothing in it has state (STATES-25).
//!
//! It needs only its `start`: without that it has no value and does not begin (STATES-33). A line that lacks a value
//! does not count (STATES-31), and without what stands behind `:events` no event comes (STATES-32).

use std::sync::Arc as Rc;

use super::cells::{Automaton, Key};
use super::collections::{EXPRESSION, Loop};
use super::instances::{Callee, Types};
use super::lacking::Lacks;
use super::lifted::like_lanes;
use super::taken::{is_finite, settled};
use super::{Task, Walk, both};
use crate::Value;
use crate::column::{Column, Counts, Data, Mask, Piece};
use crate::finite;
use crate::island::Lapse;
use crate::part::FAULT;
use crate::row::Row;
use crate::scope::{Line, Role, Timing};
use crate::time;

/// A line of a `states`, and the number of its group.
#[derive(Clone, Copy)]
struct Arrow {
    node: usize,
    group: usize,
    line: Line,
}

/// A `states` in a tick.
pub(super) struct Turning {
    /// The lanes in which it computes, and those of them in which it begins with this tick (STATES-05).
    active: Vec<bool>,
    begins: Vec<bool>,
    /// Why it has no value in each lane whose `start` has none; those are not active any more.
    lacks: Lacks,
    /// What the tick takes in each lane, and what the lines had left of a gap before it (LAG-16).
    lapses: Vec<Lapse>,
    owed: Vec<i128>,
    /// What is computed now, and what for.
    needs: Vec<Task>,
    stage: Stage,
    /// The state that holds when the tick begins; for how long it does with this tick; the events that wait, with those
    /// of this tick.
    state: Data,
    time: Vec<i128>,
    waiting: Vec<Vec<Value>>,
    /// For each group the lanes whose state it fits.
    fits: Vec<Vec<bool>>,
    /// The lines with `:on`, and those without.
    by_event: Vec<Arrow>,
    others: Vec<Arrow>,
    /// In the lanes that have come to another state, that, for how long it holds, and whether they have gone back to it.
    to: Option<Column>,
    since: Vec<i128>,
    back: Vec<bool>,
    /// The line that has led each lane there.
    taken: Vec<Option<usize>>,
    /// How far the lanes are that look for an event that leads somewhere.
    search: Search,
}

/// What is computed.
enum Stage {
    /// The `start` and the events.
    Given,
    /// What stands behind the lines without `:on` of the state with which the tick begins.
    Asked,
    /// A line with `:on`.
    Visit(Visit),
    /// The aim of a line without: its number, and the lanes in which it is true.
    Aim(usize, Vec<bool>),
    /// What stands behind the lines of the new state.
    Entered,
}

/// How far each lane is with its events (STATES-12).
#[derive(Default)]
struct Search {
    open: Vec<bool>,
    event: Vec<usize>,
    /// The number of the next line with `:on` for this event.
    line: Vec<usize>,
}

/// A line with `:on` that computes for an event in some lanes, each with its own one.
struct Visit {
    arrow: Arrow,
    callee: usize,
    lanes: Vec<bool>,
    /// What stands behind its `:when` is computed, and not the aim yet.
    is_asked: bool,
}

/// The numbers of the lanes that are on.
fn on(lanes: &[bool]) -> impl Iterator<Item = usize> {
    let lanes = lanes.iter().enumerate();
    lanes.filter(|&(_, &on)| on).map(|(lane, _)| lane)
}

/// The lanes of `these` that are off in `those`.
fn without(these: &[bool], those: &[bool]) -> Vec<bool> {
    these.iter().zip(those).map(|(&a, &b)| a && !b).collect()
}

/// A value for each of these lanes, and one of no meaning in the others.
fn spread(values: &[(usize, Data)], lanes: usize) -> Column {
    let pieces: Vec<Piece<'_>> = values.iter().map(|(_, of)| (of, 0, 1)).collect();
    let (mut place, mut active) = (vec![0; lanes], vec![false; lanes]);
    for (k, &(lane, _)) in values.iter().enumerate() {
        (place[lane], active[lane]) = (k, true);
    }
    Column::new(Data::joined(&pieces).pick(&place), active)
}

/// Whether every pattern that fits one of the two values fits the other one: they are of one case, all the way down
/// (STATES-19).
fn are_alike((a, i): (&Data, usize), (b, j): (&Data, usize)) -> bool {
    let (Some(case), Some(other)) = (a.cases(), b.cases()) else {
        return true;
    };
    let case = case[i];
    case == other[j] && {
        let parts = a.payload(case).1.iter().zip(b.payload(case).1);
        parts.into_iter().all(|(a, b)| are_alike((a, i), (b, j)))
    }
}

impl<'t> Walk<'t, '_, '_> {
    /// It begins with its `start` and the events of the tick.
    pub(super) fn begin_states(&mut self, at: Key, active: &Mask) -> Result<bool, &'static str> {
        let (instance, id) = at;
        let (start, events, groups) = self.parts_of_the_states(id);
        let held = self.cells.automata.get(&at);
        let has_begun = |lane: usize| held.is_some_and(|held| held.state.active[lane]);
        let begins = (0..active.len()).map(|lane| active[lane] && !has_begun(lane));
        let begins: Vec<bool> = begins.collect();
        let mut needs = Task::each(instance, events, active);
        if begins.contains(&true) {
            needs.extend(Task::each(instance, [start], &begins.as_slice().into()));
        }
        let (mut by_event, mut others) = (Vec::new(), Vec::new());
        for (group, &node) in groups.iter().enumerate() {
            let Role::Group { lines, .. } = &self.scoped.roles[node] else {
                unreachable!("a group")
            };
            for &node in lines {
                let Role::Line(line) = self.scoped.roles[node] else {
                    unreachable!("a line")
                };
                let arrow = Arrow { node, group, line };
                match line.on {
                    Some(_) => by_event.push(arrow),
                    None => others.push(arrow),
                }
            }
        }
        let turning = Turning {
            active: active.to_vec(),
            begins,
            lacks: vec![None; active.len()],
            lapses: self.lapse(instance, id),
            owed: vec![0; active.len()],
            needs,
            stage: Stage::Given,
            state: Data::Unit(Vec::new()),
            time: vec![0; active.len()],
            waiting: vec![Vec::new(); active.len()],
            fits: Vec::new(),
            by_event,
            others,
            to: None,
            since: vec![0; active.len()],
            back: vec![false; active.len()],
            taken: vec![None; active.len()],
            search: Search::default(),
        };
        self.loops.insert(at, Loop::States(Box::new(turning)));
        self.advance_states(at)?;
        Ok(true)
    }

    fn parts_of_the_states(&self, id: usize) -> (usize, Option<usize>, &'t [usize]) {
        match &self.scoped.roles[id] {
            Role::States {
                start,
                events,
                groups,
            } => (*start, *events, groups),
            _ => unreachable!("a states"),
        }
    }

    pub(super) fn needs_of_states(&self, at: Key) -> Vec<Task> {
        match self.loops.get(&at) {
            Some(Loop::States(turning)) => turning.needs.clone(),
            _ => unreachable!("it has begun"),
        }
    }

    /// Goes on as far as it can without what is still to compute.
    pub(super) fn advance_states(&mut self, at: Key) -> Result<(), &'static str> {
        let Some(Loop::States(mut turning)) = self.loops.remove(&at) else {
            unreachable!("it has begun")
        };
        let has_all = |walk: &Walk<'_, '_, '_>, needs: &[Task]| {
            needs.iter().all(|task| walk.is_done(task.at, &task.active))
        };
        while has_all(self, &turning.needs) && !matches!(turning.stage, Stage::Entered) {
            self.next_stage(at, &mut turning)?;
        }
        self.loops.insert(at, Loop::States(turning));
        Ok(())
    }

    /// What there was to compute is computed: what comes next.
    fn next_stage(&mut self, at: Key, turning: &mut Turning) -> Result<(), &'static str> {
        turning.needs = Vec::new();
        let line = match std::mem::replace(&mut turning.stage, Stage::Entered) {
            Stage::Given => {
                self.take_the_given(at, turning)?;
                turning.stage = Stage::Asked;
                return Ok(());
            }
            Stage::Asked => {
                let waits = turning.waiting.iter().map(|waiting| !waiting.is_empty());
                let open: Vec<bool> = waits.collect();
                turning.search = Search {
                    open: without(&open, &turning.begins),
                    event: vec![0; turning.active.len()],
                    line: vec![0; turning.active.len()],
                };
                if self.look_for_an_event(at, turning)? {
                    return Ok(());
                }
                turning.use_up_the_rest();
                0
            }
            Stage::Visit(visit) => {
                if self.end_a_visit(at, turning, visit)? || self.look_for_an_event(at, turning)? {
                    return Ok(());
                }
                turning.use_up_the_rest();
                0
            }
            Stage::Aim(number, lanes) => {
                self.end_an_aim(at, turning, number, &lanes)?;
                number + 1
            }
            Stage::Entered => unreachable!("it is at its end"),
        };
        if !self.look_at_the_others(at, turning, line)? {
            self.enter_the_new(at, turning)?;
        }
        Ok(())
    }

    /// The state that holds when the tick begins, and the events that wait; and what is to compute behind the lines
    /// without `:on` of its groups.
    fn take_the_given(&mut self, at: Key, turning: &mut Turning) -> Result<(), &'static str> {
        let (instance, id) = at;
        let (start, events, _) = self.parts_of_the_states(id);
        for lane in on(&turning.begins.clone()) {
            turning.lacks[lane] = self.lack((instance, start), lane);
            if turning.lacks[lane].is_some() {
                (turning.active[lane], turning.begins[lane]) = (false, false);
            }
        }
        turning.fits =
            vec![vec![false; turning.active.len()]; self.parts_of_the_states(id).2.len()];
        if !turning.active.contains(&true) {
            return Ok(());
        }
        let start = turning.begins.contains(&true).then_some((instance, start));
        if let Some(start) = start {
            self.can_be_a_state(&self.computed(start).data, &turning.begins)?;
        }
        let new = events.and_then(|events| self.column((instance, events)).cloned());
        let held = self.cells.automata.get_mut(&at);
        if let Some(held) = held {
            for lane in on(&without(&turning.active, &turning.begins)) {
                turning.time[lane] = held.time[lane] + turning.lapses[lane].whole;
                turning.owed[lane] = held.owed[lane];
                turning.waiting[lane] = std::mem::take(&mut held.waiting[lane]);
            }
        }
        if let Some(new) = new {
            let mut waiting = 0;
            for lane in on(&without(&turning.active, &turning.begins)) {
                let all = &mut turning.waiting[lane];
                match &new.data {
                    Data::Events(of) if new.active[lane] => all.extend_from_slice(&of[lane].values),
                    Data::Events(_) => {}
                    _ => unreachable!("the checker gives events"),
                }
                waiting += all.len();
            }
            self.more_elements(waiting)?;
        }
        let held = self.cells.automata.get(&at).map(|held| &held.state);
        let start = start.map(|start| self.computed(start));
        turning.state = Column::select(&turning.begins, start, held, &turning.active).data;
        // What the cell has gathered in the ticks before counts too.
        self.more_elements(turning.state.entries(true))?;
        let (state, active, time) = (
            turning.state.clone(),
            turning.active.clone(),
            turning.time.clone(),
        );
        let none = vec![false; active.len()];
        let fits = self.ask(at, turning, &state, &time, [&active, &none])?;
        turning.fits = fits;
        Ok(())
    }

    /// A state is held over ticks, so no function (FN-27) and no events (PREV-13) lie in it; the model lets both in.
    fn can_be_a_state(&self, state: &Data, lanes: &[bool]) -> Result<(), &'static str> {
        let cannot = |data: &Data, _: &[usize], _: Option<&_>| {
            matches!(data, Data::Function(_) | Data::Events(_))
        };
        let lanes: Vec<usize> = on(lanes).collect();
        match state.any_within(&lanes, None, &self.scoped.types, &cannot) {
            true => Err(FAULT),
            false => Ok(()),
        }
    }

    /// What stands behind the lines without `:on` of each group that fits this state in these lanes is to compute,
    /// where it is not yet (STATES-30): the names of its pattern have their values, and it knows for how long the state
    /// holds. In the lanes `anew` the state in the group begins anew (STATES-18). The lanes that each group fits.
    fn ask(
        &mut self,
        (instance, id): Key,
        turning: &mut Turning,
        state: &Data,
        time: &[i128],
        [lanes, anew]: [&[bool]; 2],
    ) -> Result<Vec<Vec<bool>>, &'static str> {
        let (_, _, groups) = self.parts_of_the_states(id);
        self.more_steps(groups.len() * (EXPRESSION / 4 + lanes.len()))?;
        let times = self.times(id, time, lanes);
        let mut fits = Vec::with_capacity(groups.len());
        for (&group, asked) in groups.iter().zip(&turning.fits) {
            let Role::Group { pattern, lines } = &self.scoped.roles[group] else {
                unreachable!("a group")
            };
            let Some((fitting, caught)) = self.fitting(*pattern, state, lanes) else {
                fits.push(vec![false; lanes.len()]);
                continue;
            };
            let new = without(&fitting, asked);
            fits.push(fitting);
            if !new.contains(&true) {
                continue;
            }
            let inside = group..self.scoped.ends[group];
            self.cells.begin_anew(instance, inside, &both(&new, anew));
            for (leaf, data) in caught {
                let column = Rc::new(Column::new(data, new.clone()));
                if let Some(name) = self.scoped.cell_of(leaf) {
                    // The cell of this name takes everything in the model, against FINITE-05.
                    if self.is_guarded && !is_finite(&column.data, &column.active) {
                        return Err(FAULT);
                    }
                    self.write((instance, name), Rc::clone(&column));
                }
                let frame = self.frames.get_mut(&instance).expect("it computes");
                frame.set(leaf, column);
            }
            let frame = self.frames.get_mut(&instance).expect("it computes");
            if let Some(times) = &times {
                frame.set(group, Column::new(times.clone(), new.clone()));
            }
            let new = new.into();
            for &line in lines {
                let Role::Line(line) = self.scoped.roles[line] else {
                    unreachable!("a line")
                };
                if line.on.is_none() {
                    let nodes = line.after.into_iter().chain(line.when);
                    turning.needs.extend(Task::each(instance, nodes, &new));
                }
            }
        }
        Ok(fits)
    }

    /// These times as what a `(state-time)` in this `states`, or one of it, gives, never below zero (STATES-29); none
    /// where nobody asks.
    fn times(&self, id: usize, time: &[i128], lanes: &[bool]) -> Option<Data> {
        if !self.scoped.timed.contains(&id) {
            return None;
        }
        let of = time.iter().zip(lanes).map(|(&time, &on)| match on {
            // TIME-49.
            true => time::bounded(time.max(0)),
            false => 0,
        });
        Some(Data::Duration(of.collect()))
    }

    /// Goes through the events that wait until a line is to compute, and says whether one is; else no lane looks for an
    /// event any more.
    fn look_for_an_event(&mut self, at: Key, turning: &mut Turning) -> Result<bool, &'static str> {
        let (instance, _) = at;
        let lanes = turning.active.len();
        loop {
            // The line that stands first in the text comes next, so that most lanes compute together.
            let search = &mut turning.search;
            let next = on(&search.open).map(|lane| search.line[lane]).min();
            let Some(number) = next else {
                return Ok(false);
            };
            self.more_steps(EXPRESSION / 4 + lanes)?;
            let mut here = search.open.clone();
            for lane in on(&search.open) {
                here[lane] = search.line[lane] == number;
            }
            let Some(&arrow) = turning.by_event.get(number) else {
                // This event is used up (STATES-06).
                for lane in on(&here) {
                    (search.event[lane], search.line[lane]) = (search.event[lane] + 1, 0);
                    search.open[lane] = search.event[lane] < turning.waiting[lane].len();
                }
                continue;
            };
            for lane in on(&here) {
                search.line[lane] += 1;
            }
            let here = both(&here, &turning.fits[arrow.group]);
            if !here.contains(&true) {
                continue;
            }
            let types = &self.scoped.types;
            let events = on(&here).map(|lane| {
                let event = &turning.waiting[lane][search.event[lane]];
                (lane, Data::of(event, 1, types))
            });
            let events = spread(&events.collect::<Vec<_>>(), lanes);
            let pattern = arrow.line.on.expect("it asks for an event");
            let Some((here, caught)) = self.fitting(pattern, &events.data, &here) else {
                continue;
            };
            if arrow.line.when.is_none() && arrow.line.goes_back {
                self.go_back(at, turning, arrow, &here)?;
                continue;
            }
            let frame = &self.frames[&instance];
            let of = Callee {
                base: arrow.node,
                types: Types::default(),
                stateless: true,
                around: Some((instance, (0..lanes).collect())),
                branch: frame.branch().cloned(),
                reader: frame.reader().cloned(),
                slower: frame.slower().cloned(),
                name: None,
                owed: Vec::new(),
            };
            let place = (instance, arrow.node);
            let callee = self.make(place, of, lanes)?;
            self.calls(place, callee);
            let frame = self.frames.get_mut(&callee).expect("it is made");
            for (leaf, data) in caught {
                frame.set(leaf, Column::new(data, here.clone()));
            }
            let node = arrow.line.when.unwrap_or(arrow.line.aim);
            turning.needs = Task::each(callee, [node], &here.as_slice().into());
            turning.stage = Stage::Visit(Visit {
                arrow,
                callee,
                lanes: here,
                is_asked: arrow.line.when.is_some(),
            });
            return Ok(true);
        }
    }

    /// Those of these lanes in which the node has a value.
    fn having(&self, at: Key, lanes: &[bool]) -> Vec<bool> {
        let column = self.column(at);
        column.map_or_else(
            || vec![false; lanes.len()],
            |column| both(lanes, &column.active),
        )
    }

    /// Those of these lanes in which what stands behind a `:when` is true.
    fn holding(&self, when: Key, lanes: &[bool]) -> Vec<bool> {
        let lanes = self.having(when, lanes);
        if !lanes.contains(&true) {
            return lanes;
        }
        let [holding, _] = self.taken(when, &lanes).expect("it has a value there");
        holding
    }

    /// What there was to compute for an event is computed. Whether the aim is still to compute.
    fn end_a_visit(
        &mut self,
        at: Key,
        turning: &mut Turning,
        visit: Visit,
    ) -> Result<bool, &'static str> {
        let Visit { arrow, callee, .. } = visit;
        let mut lanes = visit.lanes;
        let is_any = |lanes: &[bool]| lanes.contains(&true);
        if let Some(when) = arrow.line.when.filter(|_| visit.is_asked) {
            lanes = self.holding((callee, when), &lanes);
            if is_any(&lanes) && !arrow.line.goes_back {
                let aim = [arrow.line.aim];
                turning.needs = Task::each(callee, aim, &lanes.as_slice().into());
                turning.stage = Stage::Visit(Visit {
                    arrow,
                    callee,
                    lanes,
                    is_asked: false,
                });
                return Ok(true);
            }
        }
        if is_any(&lanes) && arrow.line.goes_back {
            self.go_back(at, turning, arrow, &lanes)?;
        } else {
            let aim = (callee, arrow.line.aim);
            let lanes = self.having(aim, &lanes);
            if is_any(&lanes) {
                let aim = self.computed(aim).data.clone();
                self.go_to(turning, arrow, Column::new(aim, lanes))?;
            }
        }
        self.leave((at.0, arrow.node));
        Ok(false)
    }

    /// Goes through the lines without `:on` from this one on (STATES-11), until an aim is to compute, and says whether
    /// one is.
    fn look_at_the_others(
        &mut self,
        at: Key,
        turning: &mut Turning,
        from: usize,
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        let rest = without(&turning.active, &turning.begins);
        for number in from..turning.others.len() {
            let arrow = turning.others[number];
            let mut here = both(&rest, &turning.fits[arrow.group]);
            if let Some(to) = &turning.to {
                here = without(&here, &to.active);
            }
            if !here.contains(&true) {
                continue;
            }
            self.more_steps(EXPRESSION / 4 + here.len())?;
            if let Some(when) = arrow.line.when {
                here = self.holding((instance, when), &here);
            }
            if let Some(after) = arrow.line.after {
                here = self.having((instance, after), &here);
            }
            for lane in on(&here.clone()) {
                // The time is over once at most half a period is missing (STATES-10, LAG-17).
                here[lane] = self
                    .missing_time(at, turning, arrow, lane)
                    .is_none_or(|missing| 2 * missing <= turning.lapses[lane].beat);
            }
            if !here.contains(&true) {
                continue;
            }
            if arrow.line.goes_back {
                self.go_back(at, turning, arrow, &here)?;
                continue;
            }
            let aim = [arrow.line.aim];
            turning.needs = Task::each(instance, aim, &here.as_slice().into());
            turning.stage = Stage::Aim(number, here);
            return Ok(true);
        }
        Ok(false)
    }

    /// How much is missing in this lane until the state has held for as long as the line says; none where it does not
    /// say so.
    fn missing_time(
        &self,
        (instance, _): Key,
        turning: &Turning,
        arrow: Arrow,
        lane: usize,
    ) -> Option<i128> {
        match &self.computed((instance, arrow.line.after?)).data {
            Data::Float(seconds) => {
                Some(i128::from(time::of_float(seconds[lane])) - turning.time[lane])
            }
            _ => unreachable!("the checker gives a time the type Float"),
        }
    }

    /// The aim of a line without `:on` that is true in these lanes is computed. One with `:when` alone does not lead to
    /// the state that holds (STATES-16).
    fn end_an_aim(
        &mut self,
        at: Key,
        turning: &mut Turning,
        number: usize,
        lanes: &[bool],
    ) -> Result<(), &'static str> {
        let arrow = turning.others[number];
        let aim = (at.0, arrow.line.aim);
        let mut lanes = self.having(aim, lanes);
        if !lanes.contains(&true) {
            return Ok(());
        }
        let aim = self.computed(aim).data.clone();
        if arrow.line.after.is_none() {
            lanes = without(&lanes, &self.are_the_same(&turning.state, &aim, &lanes)?);
        }
        for lane in on(&lanes) {
            // What is over of the tick already counts for the new state (STATES-15), also what the state had left of a gap
            // (LAG-16).
            let missing = self.missing_time(at, turning, arrow, lane);
            let most = turning.lapses[lane].whole + turning.owed[lane];
            turning.since[lane] = missing.map_or(0, |missing| (-missing).min(most));
        }
        match lanes.contains(&true) {
            true => self.go_to(turning, arrow, Column::new(aim, lanes)),
            false => Ok(()),
        }
    }

    /// In which of these lanes the two states are one value.
    fn are_the_same(
        &mut self,
        a: &Data,
        b: &Data,
        lanes: &[bool],
    ) -> Result<Row<bool>, &'static str> {
        for data in [a, b] {
            data.bring_in(lanes)?;
        }
        let same = self.compare(|left| like_lanes(a, b, lanes, Counts::Value, left))?;
        // To the model two pools are two states also where only what was in them before came in another order, against
        // INCR-41.
        if self.compare(|left| like_lanes(a, b, lanes, Counts::ValueAndPast, left))? != same {
            return Err(FAULT);
        }
        Ok(same.into())
    }

    /// The line leads to these states, for as long as `since` says.
    fn go_to(
        &mut self,
        turning: &mut Turning,
        arrow: Arrow,
        to: Column,
    ) -> Result<(), &'static str> {
        self.can_be_a_state(&to.data, &to.active)?;
        turning.use_up(arrow, &to.active);
        Column::keep(&mut turning.to, to);
        Ok(())
    }

    /// The line leads back to the last state that its pattern fits, where there is one and it does not fit the one that
    /// holds (STATES-19); that goes on with its time.
    fn go_back(
        &mut self,
        at: Key,
        turning: &mut Turning,
        arrow: Arrow,
        lanes: &[bool],
    ) -> Result<(), &'static str> {
        let pattern = arrow.line.aim;
        let fits = self.fitting(pattern, &turning.state, lanes);
        let lanes = fits.map_or_else(|| lanes.to_vec(), |(fits, _)| without(lanes, &fits));
        let Some(held) = self.cells.automata.get(&at) else {
            return Ok(());
        };
        let (mut found, mut steps) = (Vec::new(), 0);
        for lane in on(&lanes) {
            let past = held.past[lane].iter();
            let mut past = past.inspect(|_| steps += 1);
            let last = past.find(|(state, _)| self.fitting(pattern, state, &[true]).is_some());
            if let Some((state, time)) = last {
                // In a gap it did not hold (LAG-15).
                turning.since[lane] = time + turning.lapses[lane].beat;
                turning.back[lane] = true;
                found.push((lane, state.clone()));
            }
        }
        self.more_steps(steps * EXPRESSION / 8)?;
        if !found.is_empty() {
            let to = spread(&found, lanes.len());
            turning.use_up(arrow, &to.active);
            Column::keep(&mut turning.to, to);
        }
        Ok(())
    }

    /// What stands behind the lines of the states to which lanes have come is to compute (STATES-30).
    fn enter_the_new(&mut self, at: Key, turning: &mut Turning) -> Result<(), &'static str> {
        turning.stage = Stage::Entered;
        let Some(to) = &turning.to else {
            return Ok(());
        };
        let (state, lanes) = (to.data.clone(), to.active.clone());
        let anew = without(&lanes, &turning.back);
        let since = turning.since.clone();
        self.ask(at, turning, &state, &since, [&lanes, &anew])?;
        Ok(())
    }

    /// The state that holds after the tick (STATES-03), which the cell holds from here on.
    pub(super) fn compute_states(&mut self, at: Key) -> Result<Column, &'static str> {
        let (instance, id) = at;
        let Some(Loop::States(mut turning)) = self.loops.remove(&at) else {
            unreachable!("it has begun")
        };
        let lanes = turning.active.len();
        if turning.lacks.iter().any(Option::is_some) {
            self.failed = Some(std::mem::take(&mut turning.lacks));
        }
        let active: Mask = turning.active.as_slice().into();
        if !active.contains(&true) {
            return Ok(Column::new(Data::Unit(vec![(); lanes]), active));
        }
        let before = turning.time.clone();
        let state = match &turning.to {
            None => Column::new(turning.state.clone(), active.clone()),
            Some(to) => {
                for lane in on(&to.active) {
                    turning.time[lane] = turning.since[lane];
                }
                let held = Column::new(turning.state.clone(), active.clone());
                Column::select(&to.active, Some(to), Some(&held), &active)
            }
        };
        if let Some(times) = self.times(id, &turning.time, &active) {
            let head = self.head_of(id);
            let frame = self.frames.get_mut(&instance).expect("it computes");
            frame.set(head, Column::new(times, active.clone()));
        }
        let goes_back = |arrow: &Arrow| arrow.line.goes_back;
        let keeps = self.cells.keeps
            || turning.by_event.iter().any(goes_back)
            || turning.others.iter().any(goes_back);
        let held = self.cells.automata.remove(&at);
        let (mut held, [mut time, mut owed], mut waiting, mut past) = match held {
            Some(of) => (Some(of.state), [of.time, of.owed], of.waiting, of.past),
            None => (
                None,
                [vec![0; lanes], vec![0; lanes]],
                vec![Vec::new(); lanes],
                vec![Vec::new(); lanes],
            ),
        };
        for lane in on(&active) {
            time[lane] = turning.time[lane];
            let to = turning.to.as_ref();
            owed[lane] = match to.is_some_and(|to| to.active[lane]) && !turning.back[lane] {
                true => (time[lane] - turning.lapses[lane].beat).max(0),
                false => 0,
            };
            waiting[lane] = std::mem::take(&mut turning.waiting[lane]);
            if self.is_guarded {
                // An event does not wait with a number that is not finite (FINITE-27).
                waiting[lane].retain(finite::is_finite);
            }
            if turning.begins[lane] {
                past[lane] = Vec::new();
            }
        }
        if let Some(to) = turning.to.as_ref().filter(|_| keeps) {
            for lane in on(&to.active) {
                // For how long it had held when the last tick ended.
                let last = before[lane] - turning.lapses[lane].whole;
                past[lane].insert(0, (turning.state.pick(&[lane]), last));
                past[lane].retain(|(state, _)| !are_alike((state, 0), (&to.data, lane)));
            }
        }
        let tick = self.cells.ticks;
        let taken = self.cells.taken.entry(at).or_default();
        taken.resize(lanes, None);
        for lane in on(&active) {
            match turning.taken[lane] {
                Some(line) => taken[lane] = Some((line, tick)),
                None if turning.begins[lane] => taken[lane] = None,
                None => {}
            }
        }
        let mut holds = state.clone();
        if self.is_guarded
            && let Some(data) = super::taken::taken(&state, || held.as_ref())?
        {
            // Its start value is computed only once, so nothing but the neutral value is left for a part that was never
            // finite (FINITE-28).
            holds.data = settled(data);
        }
        Column::keep(&mut held, holds);
        let automaton = Automaton {
            state: held.expect("it holds one now"),
            time,
            waiting,
            past,
            owed,
        };
        self.cells.automata.insert(at, automaton);
        Ok(state)
    }

    /// The word with which it begins, where the time of its state after the tick stands.
    fn head_of(&self, id: usize) -> usize {
        self.tree.children(id)[0]
    }

    pub(super) fn needs_of_a_time(
        &self,
        instance: usize,
        timing: Timing,
        active: &Mask,
    ) -> Vec<Task> {
        match timing {
            Timing::Of(used) => Task::each(instance, [self.expression(used)], active),
            Timing::Open(name) => Task::each(instance, [name], active),
            _ => Vec::new(),
        }
    }

    /// For how long the state holds with which the group around it computes (STATES-20), or that of a `states` after the
    /// tick (STATES-21). What a step of a `sequence` has bound goes on without its `states` (STEP-22): no rule says the
    /// time then.
    pub(super) fn compute_state_time(
        &mut self,
        instance: usize,
        timing: Timing,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let node = match timing {
            Timing::Here(group) => group,
            Timing::Of(used) => self.head_of(self.expression(used)),
            // No lane has a value of the hole.
            Timing::Open(_) => return Ok(self.fails_so(vec![None; active.len()])),
            Timing::Nothing => unreachable!("the checker finds it"),
        };
        let (owner, lanes) = self.owner(instance, node);
        let there = |lane: usize| lanes.as_ref().map_or(lane, |lanes| lanes[lane]);
        let times = self
            .column((owner, node))
            .filter(|times| on(&active).all(|lane| times.active[there(lane)]))
            .ok_or(FAULT)?;
        let data = match &lanes {
            None => times.data.clone(),
            Some(lanes) => times.data.pick(lanes),
        };
        Ok(Column::new(data, active))
    }
}

impl Turning {
    /// This line has led somewhere in these lanes. Where an event did it, those behind it wait for the next tick
    /// (STATES-13).
    fn use_up(&mut self, arrow: Arrow, lanes: &[bool]) {
        for lane in on(lanes) {
            self.taken[lane] = Some(arrow.node);
        }
        for lane in on(lanes).filter(|_| arrow.line.on.is_some()) {
            self.waiting[lane].drain(..=self.search.event[lane]);
            self.search.open[lane] = false;
        }
    }

    /// Where no event has led anywhere, all are used up (STATES-06).
    fn use_up_the_rest(&mut self) {
        for (lane, waiting) in self.waiting.iter_mut().enumerate() {
            if !self.to.as_ref().is_some_and(|to| to.active[lane]) {
                waiting.clear();
            }
        }
    }
}
