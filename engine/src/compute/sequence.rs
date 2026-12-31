//! `sequence` (`91-sequences`): in each lane it stands in a step, and goes on from there in the ticks that
//! follow, once this one is over.
//!
//! What it comes to in a tick, the walk computes one expression after the other, each in an instance of its own,
//! for it can come to one twice: a `repeat` begins its next round in the tick in which the last one ended. A step
//! begins without state and leaves none (STEP-18), and only a waiting step and one that lasts are computed over
//! ticks. The lanes go through the steps each for itself, but those that come to the same expression wait for
//! each other: the one that stands first in the text comes next, and so most lanes compute together.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::cells::{Key, Standing};
use super::collections::{EXPRESSION, Loop};
use super::instances::{Callee, INSTANCES, Types};
use super::lacking::Lacks;
use super::{Task, Walk, both};
use crate::column::{Column, Data};
use crate::effect::SIGNATURES;
use crate::island::Lapse;
use crate::library::{NONE, SOME};
use crate::part::{FAULT, NEVER_WAITS};
use crate::row::Row;
use crate::scope::{Limited, Role, Waiting, What};
use crate::{Lack, time};

/// How far one lane is.
struct Thread {
    /// How long before this tick it has come to where it is now; none where it stands there since an earlier one.
    ago: Option<i128>,
    /// The forms around, from outside.
    levels: Vec<Level>,
    /// The steps in which it stood when the tick began, in the order of the text.
    stands: Vec<usize>,
    /// The branch of the `match` whose value it has just asked for.
    taken: usize,
    /// The action through which it goes behind the part that it has done.
    behind: Option<Behind>,
}

/// An action with a hole in it, whose last part the sequence did before a swap. It goes on behind that part, and nothing of
/// this happens where a value is missing because of the hole (STEP-31, STEP-50).
struct Behind {
    node: usize,
    /// How many forms are around it.
    depth: usize,
    /// The first of the visits that come behind that part.
    visit: usize,
    /// How it stood in the action when the tick began.
    stood: Vec<(usize, Standing)>,
}

/// A form through which a sequence goes, and how far it is there.
enum Level {
    /// The steps on one of the ways on from this form.
    Steps {
        form: usize,
        way: usize,
        next: usize,
    },
    /// The expressions that a `let` binds.
    Let { node: usize, next: usize },
    /// An `if`, a `when` or a `match`.
    Choice(usize),
    Repeat {
        node: usize,
        /// Whether it may have come through a waiting step in this round.
        has_waited: bool,
    },
    Together {
        node: usize,
        next: usize,
        ago: Option<i128>,
        /// How long ago the last part has ended, of those that have.
        last: Option<i128>,
        /// Whether one of them has in this tick, and whether one has not yet.
        has_ended: bool,
        is_standing: bool,
    },
}

/// What happens to a lane next.
enum Event {
    /// It comes to this step, or to what a form asks.
    Come(usize),
    /// The form around goes on.
    Next,
    /// What it has come to last is over.
    Past,
    /// All steps on a way through the form around are over.
    Over,
    /// It stands there for the rest of the tick.
    Stand,
}

/// A `sequence` in a tick.
pub(super) struct Running {
    threads: Vec<Option<Thread>>,
    /// The expressions to which lanes come next, each with these.
    next: BTreeMap<usize, Vec<bool>>,
    /// The one that is computed.
    visit: Option<Visit>,
    /// How many have been, and with that the place of their effects (STEP-32).
    visits: usize,
    /// The length of the tick in each lane.
    lengths: Vec<i128>,
    /// What the sequence is worth in the lanes that are done.
    value: Option<Column>,
    /// Why it has no value in some of them.
    lacks: Lacks,
    /// The names that lanes have got in this tick, by their leaves: the expression, and these lanes.
    names: BTreeMap<usize, (usize, Vec<bool>)>,
    /// For each lane that has come to the end of the sequence, how long before the tick.
    ended: Vec<Option<i128>>,
    /// The lanes that stand in a step that only something without a value could end (FALLBACK-21).
    hangs: Vec<bool>,
}

/// An expression that a sequence computes in some lanes.
struct Visit {
    node: usize,
    callee: usize,
    lanes: Vec<bool>,
    /// How much the tick had written before.
    before: [usize; 3],
    /// Once it is known which lanes stand in a `stay`, these.
    stays: Option<Vec<bool>>,
    /// The sequence with which it ends (STEP-27).
    lasting: Option<Key>,
}

/// A sequence with which a step of another one ends.
pub(super) struct Lasting {
    /// For each lane, how long before the tick it begins, if it does.
    ago: Vec<i128>,
    /// For each lane that has come to its end, how long before the tick.
    ended: Vec<Option<i128>>,
    /// See [`Running::hangs`].
    hangs: Vec<bool>,
}

/// Turns the lanes off that are on in `gone`.
fn off(lanes: &mut [bool], gone: &[bool]) {
    for (lane, &gone) in lanes.iter_mut().zip(gone) {
        *lane &= !gone;
    }
}

/// The lanes that are on.
fn on(lanes: &[bool]) -> impl Iterator<Item = usize> {
    let lanes = lanes.iter().enumerate();
    lanes.filter(|&(_, &on)| on).map(|(lane, _)| lane)
}

impl<'t> Walk<'t, '_, '_> {
    /// Each of these lanes goes on from where it stands, or begins with the first step (STEP-01).
    pub(super) fn begin_sequence(
        &mut self,
        at: Key,
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, id) = at;
        let sequences = &self.scoped.sequences;
        let steps = &sequences.all[sequences.number(id)].steps;
        let mut stands = vec![Vec::new(); active.len()];
        for &(node, what) in steps {
            if let Some(held) = self.cells.steps.get(&(instance, node)) {
                for lane in on(active) {
                    if !matches!(held[lane], Standing::Not | Standing::Rounds(_)) {
                        stands[lane].push(node);
                    }
                }
            }
            if what != What::Through {
                continue;
            }
            // The names that it holds have their values (STEP-22).
            for &(leaf, expression) in sequences.names(node) {
                let Some(cell) = self.cells.values.get(&(instance, leaf)) else {
                    continue;
                };
                let active = both(&cell.active, active).into();
                // A part that was never finite is the neutral one from now on (STEP-60).
                let held = Column {
                    active,
                    ..Column::clone(&self.of_a_cell((instance, leaf), cell))
                };
                let frame = self.frames.get_mut(&instance).expect("it computes");
                frame.set(expression, held);
            }
        }
        let since = self.lasting.get(&at).map(|of| &of.ago);
        let threads = stands.into_iter().enumerate();
        let threads = threads.map(|(lane, stands)| {
            let begins = || since.map_or(0, |ago| ago[lane]);
            active[lane].then(|| Thread {
                ago: stands.is_empty().then(begins),
                levels: vec![Level::Steps {
                    form: id,
                    way: 0,
                    next: 0,
                }],
                stands,
                taken: 0,
                behind: None,
            })
        });
        let mut running = Running {
            threads: threads.collect(),
            next: BTreeMap::new(),
            visit: None,
            visits: 0,
            lengths: self.whole_time(instance, id),
            value: None,
            lacks: vec![None; active.len()],
            names: BTreeMap::new(),
            ended: vec![None; active.len()],
            hangs: vec![false; active.len()],
        };
        let nothing = vec![None; active.len()];
        self.advance_steps(at, &mut running, active, (None, nothing), |_| Event::Next)?;
        self.loops.insert(at, Loop::Sequence(running));
        self.advance_sequence(at)?;
        Ok(true)
    }

    /// Goes on as far as it can without what is still to compute.
    pub(super) fn advance_sequence(&mut self, at: Key) -> Result<(), &'static str> {
        let Some(Loop::Sequence(mut running)) = self.loops.remove(&at) else {
            unreachable!("it has begun")
        };
        loop {
            let Some(visit) = &running.visit else {
                match self.next_visit(at, &mut running)? {
                    true => continue,
                    false => break,
                }
            };
            let mut needs = self.needs_of_a_visit(visit).into_iter();
            if needs.any(|task| !self.is_done(task.at, &task.active)) {
                break;
            }
            self.end_visit(at, &mut running)?;
        }
        self.loops.insert(at, Loop::Sequence(running));
        Ok(())
    }

    pub(super) fn needs_of_sequence(&self, at: Key) -> Vec<Task> {
        match self.loops.get(&at) {
            Some(Loop::Sequence(Running {
                visit: Some(visit), ..
            })) => self.needs_of_a_visit(visit),
            _ => Vec::new(),
        }
    }

    /// What it is worth in this tick (STEP-15 to STEP-17); and the names that it holds now, their cells hold
    /// from here on.
    pub(super) fn compute_sequence(
        &mut self,
        at: Key,
        active: &[bool],
    ) -> Result<Column, &'static str> {
        let (instance, _) = at;
        let Some(Loop::Sequence(running)) = self.loops.remove(&at) else {
            unreachable!("it has begun")
        };
        for (leaf, (expression, lanes)) in running.names {
            if lanes.contains(&true) {
                let of = Column {
                    active: lanes.into(),
                    ..self.computed((instance, expression)).clone()
                };
                self.write((instance, leaf), of);
            }
        }
        if let Some(lasting) = self.lasting.get_mut(&at) {
            for lane in on(active) {
                lasting.ended[lane] = running.ended[lane];
                lasting.hangs[lane] = running.hangs[lane];
            }
        }
        if running.lacks.iter().any(Option::is_some) {
            self.failed = Some(running.lacks);
        }
        Ok(running.value.unwrap_or_else(|| {
            let lanes = active.len();
            Column::new(Data::Unit(vec![(); lanes]), vec![false; lanes])
        }))
    }

    /// Whether what stands here is a waiting step, and what it says.
    fn waiting(&self, node: usize) -> Option<Waiting> {
        match self.scoped.roles[node] {
            Role::Waits(waiting) => Some(waiting),
            _ => None,
        }
    }

    /// What is to compute for a visit. A `stay` is computed last, and only where the sequence stands in it
    /// (STEP-16).
    fn needs_of_a_visit(&self, visit: &Visit) -> Vec<Task> {
        let lanes = visit.lanes.as_slice().into();
        let Some(waiting) = self.waiting(visit.node) else {
            return Task::each(visit.callee, [visit.node], &lanes);
        };
        match &visit.stays {
            Some(stays) => Task::each(visit.callee, waiting.value, &stays.as_slice().into()),
            None => {
                let first = waiting.until.into_iter().chain(waiting.limit);
                Task::each(visit.callee, first, &lanes)
            }
        }
    }

    /// Begins with the next expression, if there is one: in an instance that lies in the one of the sequence.
    fn next_visit(&mut self, at: Key, running: &mut Running) -> Result<bool, &'static str> {
        let (instance, id) = at;
        let Some((node, lanes)) = running.next.pop_first() else {
            return Ok(false);
        };
        let place = (instance, node);
        let ago = |lane: usize| running.threads[lane].as_ref().and_then(|of| of.ago);
        let ago: Vec<Option<i128>> = (0..lanes.len()).map(ago).collect();
        if self.cells.called_at(place).is_some() {
            let arriving = lanes.iter().zip(&ago);
            let arriving: Vec<bool> = arriving.map(|(&on, ago)| on && ago.is_some()).collect();
            let range = node..self.scoped.ends[node];
            self.cells.begin_anew(instance, range, &arriving);
        }
        // Where a function that it gave still stands in one.
        if self.called(place).is_some() {
            return Err(INSTANCES);
        }
        let frame = &self.frames[&instance];
        let stateless = !self.scoped.state_inside[node] && !self.cells.keeps;
        let of = Callee {
            base: node,
            types: Types::default(),
            stateless,
            around: Some((instance, (0..lanes.len()).collect())),
            branch: None,
            reader: None,
            slower: frame.slower().cloned(),
            name: None,
            owed: Vec::new(),
        };
        let callee = self.make(place, of, lanes.len())?;
        self.calls(place, callee);
        let frame = self.frames.get_mut(&callee).expect("it is made");
        frame.is_a_step(id, running.visits);
        running.visits += 1;
        // It is a context of its own (STEP-37).
        if !stateless {
            self.enter_a_branch((callee, node), &lanes, &lanes);
            // Where a hole makes one computation of a form with steps, each of these is one, too.
            if self.scoped.sequences.what(node) == Some(What::Unknown) {
                let inside = self
                    .scoped
                    .sequences
                    .computed_in(node, self.scoped.ends[node]);
                for step in inside.collect::<Vec<usize>>() {
                    self.enter_a_branch((callee, step), &lanes, &lanes);
                }
            }
        }
        let lasting = match self.scoped.sequences.what(node) {
            Some(What::Lasts(_)) => {
                let place = self.with_which_it_ends((callee, node));
                let of = Lasting {
                    ago: ago.iter().map(|ago| ago.unwrap_or(0)).collect(),
                    ended: vec![None; lanes.len()],
                    hangs: vec![false; lanes.len()],
                };
                self.lasting.insert(place, of);
                Some(place)
            }
            _ => None,
        };
        running.visit = Some(Visit {
            node,
            callee,
            lanes,
            before: [
                self.written.len(),
                self.read_back.len(),
                self.written_late.len(),
            ],
            stays: None,
            lasting,
        });
        Ok(true)
    }

    /// The place of the sequence with which this expression ends (STEP-27).
    fn with_which_it_ends(&mut self, (mut instance, mut node): Key) -> Key {
        loop {
            let body = match &self.scoped.roles[node] {
                Role::Body { body, .. } | Role::ResetWhen { body, .. } => body,
                Role::Call { defop, .. } => {
                    instance = self.cells.instance((instance, node));
                    &self.scoped.defops[*defop].body
                }
                _ => return (instance, node),
            };
            node = *body.last().expect("a body has an expression");
        }
    }

    /// Why the sequence stays before what it has come to, in each lane where it does (STEP-31): a hole leaves that
    /// unfinished, and so does all that has no value where a form asks for one (STEP-30).
    fn stays_before(&self, visit: &Visit) -> Lacks {
        let (at, lanes) = ((visit.callee, visit.node), visit.lanes.len());
        let is_asked = self.scoped.sequences.what(visit.node) == Some(What::Asked);
        let mut why: Lacks = (0..lanes).map(|lane| self.lack(at, lane)).collect();
        for why in &mut why {
            why.take_if(|why| !is_asked && !why.unfinished);
        }
        if !self.left_open.is_empty() {
            for (lane, place) in self.places(at, lanes).iter().enumerate() {
                let around = &place[..place.len() - 1];
                let mut inside = self.left_open.iter();
                if visit.lanes[lane] && inside.any(|of| of.starts_with(around)) {
                    why[lane].get_or_insert_with(Lack::hole);
                }
            }
        }
        why
    }

    /// Nothing of this visit has happened in these lanes.
    fn take_back(&mut self, visit: &Visit, lanes: &[bool]) {
        if self.acts.is_empty() || !lanes.contains(&true) {
            return;
        }
        let places = self.places((visit.callee, visit.node), lanes.len());
        for lane in on(lanes) {
            let place = &places[lane];
            let around = &place[..place.len() - 1];
            self.acts.retain(|act| !act.is_around(around));
        }
    }

    /// The answer of a waiting step with a `:timeout`: what it waits for, which has not come where nobody knows it
    /// (STEP-57).
    fn answer_in_time(&self, visit: &Visit, until: usize) -> Data {
        let lanes = visit.lanes.len();
        let column = self.column((visit.callee, until));
        let is_there = |lane: usize| column.is_some_and(|of| of.active[lane]);
        let there: Vec<bool> = (0..lanes)
            .map(|lane| !visit.lanes[lane] || is_there(lane))
            .collect();
        let nothing = || match self.typed.options.contains(&visit.node) {
            true => {
                let names = &self.scoped.types[self.scoped.option].names;
                Data::case(names, NONE, Vec::new(), lanes)
            }
            false => Data::Bool(Row::all(false, lanes)),
        };
        match column {
            Some(column) if !there.contains(&false) => column.data.clone(),
            Some(column) => Data::select(&there, &column.data, &nothing()),
            None => nothing(),
        }
    }

    /// What there is to compute for a visit is computed: some lanes go on, and the others stand there.
    fn end_visit(&mut self, at: Key, running: &mut Running) -> Result<(), &'static str> {
        let (instance, _) = at;
        let mut visit = running.visit.take().expect("it is computed");
        let place = (instance, visit.node);
        let what = self.scoped.sequences.what(visit.node);
        let lanes = visit.lanes.len();
        if visit.lasting.is_some() || matches!(what, Some(What::Waits)) {
            for lane in on(&visit.lanes) {
                let thread = running.threads[lane].as_mut().expect("it waits");
                for level in &mut thread.levels {
                    if let Level::Repeat { has_waited, .. } = level {
                        *has_waited = true;
                    }
                }
            }
        }
        // Before it stand the lanes in which this says why, and in a `stay` those in which its value lacks something.
        let (mut before, mut lacks) = (vec![false; lanes], vec![None; lanes]);
        let value = match (what, self.waiting(visit.node), &visit.stays) {
            (Some(What::Waits), Some(waiting), None) => {
                let stands = self.waits(place, running, &visit, waiting);
                // What could end it (FALLBACK-21).
                let ends = [waiting.until, waiting.limit].into_iter().flatten();
                let lacks = |of: usize, lane: usize| self.lack((visit.callee, of), lane).is_some();
                let is_broken = |lane: usize| {
                    ends.clone().count() > 0 && ends.clone().all(|of| lacks(of, lane))
                };
                let stand = stands.iter().enumerate();
                let hangs: Vec<bool> = stand.map(|(k, &on)| on && is_broken(k)).collect();
                self.hangs(at, running, &hangs, false);
                let unit = || Data::Unit(vec![(); lanes]);
                let answer = match (waiting.limited, waiting.until) {
                    (Limited::Timeout, Some(until)) => self.answer_in_time(&visit, until),
                    // What is in the `Some`; where there is none, no lane has ended.
                    (Limited::Plainly, Some(until)) => {
                        match self.column((visit.callee, until)).map(|of| &of.data) {
                            Some(data @ Data::Case(_)) => data.payload(SOME).1.first().cloned(),
                            _ => None,
                        }
                        .unwrap_or_else(unit)
                    }
                    _ => unit(),
                };
                let is_a_stay = waiting.value.is_some() && stands.contains(&true);
                let mut ended = visit.lanes.clone();
                off(&mut ended, &stands);
                visit.stays = Some(stands);
                self.answer(place, ended, answer)?;
                if is_a_stay {
                    running.visit = Some(visit);
                    return Ok(());
                }
                None
            }
            (_, Some(waiting), Some(stays)) => {
                let value = waiting.value.expect("a stay has a value");
                for lane in on(stays) {
                    lacks[lane] = self.lack((visit.callee, value), lane);
                }
                self.column((visit.callee, value)).cloned()
            }
            _ => {
                let mut stands = vec![false; lanes];
                if let Some(lasting) = visit.lasting {
                    let of = self.lasting.remove(&lasting).expect("it is computed");
                    self.hangs(at, running, &both(&visit.lanes, &of.hangs), false);
                    for lane in on(&visit.lanes) {
                        let thread = running.threads[lane].as_mut().expect("it waits");
                        stands[lane] = of.ended[lane].is_none();
                        if stands[lane] {
                            self.cells.stand(place, (lane, lanes), Standing::Lasting);
                        } else {
                            thread.ago = of.ended[lane];
                        }
                    }
                } else if self.lacks_any {
                    lacks = self.stays_before(&visit);
                    for lane in on(&visit.lanes) {
                        let thread = running.threads[lane].as_ref().expect("it waits");
                        before[lane] = lacks[lane].is_some() && thread.ago.is_some();
                    }
                    stands.clone_from(&before);
                }
                let mut ended = visit.lanes.clone();
                off(&mut ended, &stands);
                visit.stays = Some(stands);
                // A name that a swap has brought has no value in this tick (STEP-35).
                let is_missing = |lane: usize| ended[lane] && lacks[lane].is_some();
                let missing: Vec<bool> = (0..lanes).map(is_missing).collect();
                if missing.contains(&true) {
                    let why = missing.iter().zip(&mut lacks);
                    let why = why.map(|(&on, why)| why.take().filter(|_| on));
                    let frame = self.frames.get_mut(&instance).expect("it computes");
                    frame.has_no_value(visit.node, why.collect());
                    off(&mut ended, &missing);
                }
                if let Some(value) = self.column((visit.callee, visit.node)) {
                    let value = value.data.clone();
                    self.answer(place, ended, value)?;
                }
                None
            }
        };
        let mut stands = visit.stays.take().expect("it is known by now");
        let mut ended = visit.lanes.clone();
        off(&mut ended, &stands);
        // Before a branch that is missing it comes to the value again, and what that does has happened (STEP-30).
        self.take_back(&visit, &before);
        if ended.contains(&true) {
            let lost = self.take_branches(at, running, visit.node, &ended)?;
            for lane in on(&lost) {
                (before[lane], stands[lane]) = (true, true);
                lacks[lane] = Some(Lack::hole());
            }
            off(&mut ended, &lost);
        }
        self.hangs(at, running, &before, true);
        let left: Vec<bool> = ended.iter().zip(&before).map(|(&a, &b)| a || b).collect();
        self.leave_behind(place, visit.callee, &left, visit.before);
        for lane in on(&before) {
            self.cells.stand(place, (lane, lanes), Standing::Before);
        }
        // A function that stands in a value lies in the instance.
        let is_one = |data: &Data| {
            let holds = |data: &Data, _: &[usize], _: Option<&_>| matches!(data, Data::Function(_));
            let lanes: Vec<usize> = on(&visit.lanes).collect();
            data.any_within(&lanes, None, &self.scoped.types, &holds)
        };
        let holds_one = |of: Option<&Column>| of.is_some_and(|of| is_one(&of.data));
        if !holds_one(value.as_ref()) && !holds_one(self.column(place)) {
            self.leave(place);
        }
        self.advance_steps(
            at,
            running,
            &visit.lanes,
            (value, lacks),
            |lane| match stands[lane] {
                true => Event::Stand,
                false => Event::Past,
            },
        )
    }

    /// Nobody can say when it is the turn of what comes behind the step in which these lanes stand, nor of that itself where
    /// they stand before it: every `send` there lacks its value (FALLBACK-18, FALLBACK-21).
    fn hangs(&mut self, at: Key, running: &mut Running, lanes: &[bool], is_before: bool) {
        if !lanes.contains(&true) || !self.scoped.outside.has_instruments() {
            return;
        }
        let mut to_come = BTreeSet::new();
        for lane in on(lanes) {
            running.hangs[lane] = true;
            let thread = running.threads[lane].as_ref().expect("it stands there");
            for (k, level) in thread.levels.iter().enumerate() {
                let inside = thread.levels.get(k + 1);
                let is_itself = is_before && inside.is_none();
                let behind = |next: usize| next + usize::from(!is_itself);
                match *level {
                    Level::Steps { form, way, next } => {
                        to_come.extend(&self.scoped.steps_on(form, way)[behind(next)..]);
                    }
                    Level::Let { node, next } => {
                        let is_in_its_steps =
                            matches!(inside, Some(Level::Steps { form, .. }) if *form == node);
                        if let Role::Body { bound, .. } = &self.scoped.roles[node]
                            && !is_in_its_steps
                        {
                            to_come.extend(&bound[behind(next)..]);
                            to_come.extend(self.scoped.steps_on(node, 0));
                        }
                    }
                    Level::Choice(node) if inside.is_none() => match &self.scoped.roles[node] {
                        Role::Match { branches, .. } => to_come.extend(branches),
                        Role::If {
                            then, otherwise, ..
                        } => to_come.extend([then, otherwise]),
                        _ => unreachable!("a form that chooses"),
                    },
                    Level::Repeat { node, .. } => {
                        let is_the_last = match self.cells.standing((at.0, node), lane) {
                            Standing::Rounds(rounds) => rounds == 0,
                            _ => self.is_counted(node),
                        };
                        if inside.is_none() || !is_the_last {
                            to_come.insert(node);
                        }
                    }
                    Level::Choice(_) | Level::Together { .. } => {}
                }
            }
        }
        for expression in to_come {
            self.sends_nothing_of(expression);
        }
    }

    /// For a waiting step the lanes that stand in it, once it is known what it waits for: in the others it has
    /// ended (STEP-08 to STEP-14).
    fn waits(
        &mut self,
        place: Key,
        running: &mut Running,
        visit: &Visit,
        waiting: Waiting,
    ) -> Vec<bool> {
        let lanes = visit.lanes.len();
        let mut stands = visit.lanes.clone();
        let lapses = self.lapse(visit.callee, visit.node);
        for lane in on(&visit.lanes) {
            let of = |node: usize| &self.computed((visit.callee, node)).data;
            // One without a value ends nothing (STEP-57).
            let has = |&node: &usize| self.lack((visit.callee, node), lane).is_none();
            let until = waiting.until.filter(has);
            let comes = until.is_some_and(|until| match of(until) {
                Data::Bool(comes) => comes[lane],
                of @ Data::Case(_) => of.payload(SOME).0[lane] == SOME,
                _ => unreachable!("the checker gives it the type Bool or Option"),
            });
            let limit = waiting.limit.filter(has).map(|limit| match of(limit) {
                Data::Float(seconds) => i128::from(time::of_float(seconds[lane])),
                _ => unreachable!("the checker gives a time the type Float"),
            });
            let thread = running.threads[lane].as_mut().expect("it waits");
            let Lapse { whole, beat, .. } = lapses[lane];
            let (ago, owed) = match thread.ago {
                // Where it began in a gap, what is left of that counts in the next tick (LAG-16).
                Some(ago) => (ago, (ago - beat).max(0)),
                None => {
                    let (since, owed) = match self.cells.standing(place, lane) {
                        Standing::Since { ago, owed } => (ago + whole, owed),
                        _ => unreachable!("it stands there"),
                    };
                    // What it waits for counts before the time (STEP-13), and the time once at most half a period is
                    // missing (STEP-09, LAG-17).
                    let ended = match limit {
                        _ if comes => Some(0),
                        Some(length) if 2 * (length - since) <= beat => {
                            Some((whole + owed).min(since - length))
                        }
                        _ => None,
                    };
                    if ended.is_some() {
                        (thread.ago, stands[lane]) = (ended, false);
                        continue;
                    }
                    (since, 0)
                }
            };
            let standing = Standing::Since { ago, owed };
            self.cells.stand(place, (lane, lanes), standing);
        }
        stands
    }

    /// The answer of what has ended in some lanes: the names of a `let` have it from here on, and a form finds it
    /// there that asks for it.
    fn answer(
        &mut self,
        (instance, node): Key,
        ended: Vec<bool>,
        data: Data,
    ) -> Result<(), &'static str> {
        if ended.contains(&true) {
            let column = self.shows((instance, node), Arc::new(Column::new(data, ended)));
            let frame = self.frames.get_mut(&instance).expect("it computes");
            frame.set(node, column);
        }
        Ok(())
    }

    /// The state in what has ended in these lanes ends with it (STEP-18), also what the tick has written there.
    fn leave_behind(
        &mut self,
        (instance, node): Key,
        callee: usize,
        ended: &[bool],
        [written, read_back, late]: [usize; 3],
    ) {
        if !ended.contains(&true) {
            return;
        }
        if self.written.len() > written
            || self.read_back.len() > read_back
            || self.written_late.len() > late
        {
            let gone = self.cells.within(callee, ended);
            let kept = self.written.split_off(written);
            let kept = kept.into_iter().filter_map(|mut of| {
                if let Some(gone) = gone.get(&of.place.0) {
                    off(Arc::make_mut(&mut of.column).lanes_mut(), gone);
                }
                of.column.active.contains(&true).then_some(of)
            });
            self.written.extend(kept);
            let mut kept = self.read_back.split_off(read_back);
            kept.retain_mut(|of| of.without(&gone));
            self.read_back.append(&mut kept);
            let mut kept = self.written_late.split_off(late);
            // Each has one lane.
            kept.retain(|((instance, _), _)| gone.get(instance).is_none_or(|gone| !gone[0]));
            self.written_late.append(&mut kept);
        }
        let range = node..self.scoped.ends[node];
        self.cells.begin_anew(instance, range, ended);
    }

    /// Where a `match` has asked for its value, each lane takes its branch, and the names in the pattern there have
    /// their values. Gives the lanes that find none, as it is still missing (MATCH-07).
    fn take_branches(
        &mut self,
        (instance, _): Key,
        running: &mut Running,
        node: usize,
        ended: &[bool],
    ) -> Result<Vec<bool>, &'static str> {
        let mut lost = vec![false; ended.len()];
        let first = on(ended).next().expect("a lane");
        let level = running.threads[first]
            .as_ref()
            .and_then(|of| of.levels.last());
        let Some(&Level::Choice(form)) = level else {
            return Ok(lost);
        };
        let Role::Match { branches, .. } = &self.scoped.roles[form] else {
            return Ok(lost);
        };
        lost.copy_from_slice(ended);
        let value = self.computed((instance, node)).data.clone();
        for (branch, lanes) in self.branches_of(instance, &value, branches, ended)? {
            let way = branches.iter().position(|&of| of == branch);
            for lane in on(&lanes) {
                let thread = running.threads[lane].as_mut().expect("it has asked");
                thread.taken = way.expect("a branch of it");
                lost[lane] = false;
            }
        }
        Ok(lost)
    }

    /// Each of these lanes goes on until it comes to an expression, stands, or is at its end. The value is what the
    /// lanes are worth that stand in a `stay`; where something lacks one, this says why.
    fn advance_steps(
        &mut self,
        at: Key,
        running: &mut Running,
        lanes: &[bool],
        (value, mut lacks): (Option<Column>, Lacks),
        event: impl Fn(usize) -> Event,
    ) -> Result<(), &'static str> {
        // One of the type `Unit` has a value also where it stands before something (STEP-30).
        let gives_values = self.typed.valued.contains(&at.1);
        let (mut worth_it, mut without) = (vec![false; lanes.len()], vec![false; lanes.len()]);
        let mut steps = 0;
        for lane in on(lanes) {
            let mut thread = running.threads[lane].take().expect("it is not done");
            let mut event = event(lane);
            // In a `together` nobody asks for the value (STEP-38).
            let is_asked = matches!(event, Event::Stand)
                && !(thread.levels.iter()).any(|of| matches!(of, Level::Together { .. }));
            let is_done = loop {
                steps += 1;
                self.is_still_behind(at, &mut thread, running, lane, &event);
                event = match event {
                    Event::Come(node) => {
                        match self.comes_to(at, &mut thread, running, lane, node) {
                            Some(event) => event,
                            None => {
                                let there = running.next.entry(node);
                                there.or_insert_with(|| vec![false; lanes.len()])[lane] = true;
                                break false;
                            }
                        }
                    }
                    Event::Next => self.goes_on(at, &mut thread, running, lane),
                    Event::Past => self.is_past(at, &mut thread, running, lane)?,
                    Event::Over => match thread.levels.last() {
                        Some(_) => self.is_over(at, &mut thread, running, lane)?,
                        None => {
                            self.has_ended(at, &thread, running, lane)?;
                            break true;
                        }
                    },
                    Event::Stand => {
                        let mut around = thread.levels.iter();
                        let is_one = |of: &Level| matches!(of, Level::Together { .. });
                        let around = around.rposition(is_one);
                        thread.levels.truncate(around.map_or(0, |k| k + 1));
                        let Some(Level::Together {
                            next, is_standing, ..
                        }) = thread.levels.last_mut()
                        else {
                            break true;
                        };
                        (*next, *is_standing) = (*next + 1, true);
                        Event::Next
                    }
                };
            };
            match lacks[lane].take() {
                _ if !is_done => running.threads[lane] = Some(thread),
                Some(why) if is_asked && gives_values => running.lacks[lane] = Some(why),
                None if is_asked && value.is_some() => worth_it[lane] = true,
                _ => without[lane] = true,
            }
        }
        self.more_steps(steps * EXPRESSION / 4)?;
        let nothing = without.contains(&true).then(|| {
            let units = Data::Unit(vec![(); lanes.len()]);
            Column::new(units, without)
        });
        let value = value.filter(|_| worth_it.contains(&true)).map(|of| Column {
            active: worth_it.into(),
            ..of
        });
        for column in value.into_iter().chain(nothing) {
            Column::keep(&mut running.value, column);
        }
        Ok(())
    }

    /// Whether the lane stands in this form or step since an earlier tick.
    fn stands_in(&self, thread: &Thread, node: usize) -> bool {
        let from = thread.stands.partition_point(|&of| of < node);
        let first = thread.stands.get(from);
        first.is_some_and(|&of| of < self.scoped.ends[node])
    }

    /// The lane comes to this node or stands there: what comes next, or none where it is computed.
    fn comes_to(
        &mut self,
        (instance, _): Key,
        thread: &mut Thread,
        running: &Running,
        lane: usize,
        node: usize,
    ) -> Option<Event> {
        let place = (instance, node);
        let what = self.scoped.sequences.what(node).expect("a step");
        if thread.ago.is_none() {
            let standing = self.cells.standing(place, lane);
            let is_around = matches!(standing, Standing::Not)
                && what == What::Unknown
                && self.stands_in(thread, node);
            let within = (instance, node)..(instance, self.scoped.ends[node]);
            let within = self.cells.steps.range(within);
            let stood: Vec<(usize, Standing)> = within.map(|(&(_, k), of)| (k, of[lane])).collect();
            let is_before = stood.iter().any(|(_, of)| matches!(of, Standing::Before));
            if is_around && !is_before && self.scoped.ways(self.tree, node).is_some() {
                thread.behind.get_or_insert(Behind {
                    node,
                    depth: thread.levels.len(),
                    visit: running.visits,
                    stood,
                });
                return Some(self.goes_through(instance, thread, lane, node));
            }
            // An action waits as a whole (STEP-31).
            if is_around || matches!(standing, Standing::Before) {
                // It comes to it again, whatever stands there by now (STEP-30, STEP-56).
                self.put_down_within(place, lane);
                thread.ago = Some(0);
            }
        }
        if thread.ago.is_none() && matches!(self.cells.standing(place, lane), Standing::Over(_)) {
            // What comes behind it begins with this tick (STEP-50). The parts in it that a swap says to be over (STEP-55)
            // count no longer either.
            self.put_down_within(place, lane);
            thread.ago = Some(0);
            return Some(Event::Past);
        }
        if what == What::Together {
            thread.levels.push(Level::Together {
                node,
                next: 0,
                ago: thread.ago,
                last: None,
                has_ended: false,
                is_standing: false,
            });
            return Some(Event::Next);
        }
        (what == What::Through).then(|| self.goes_through(instance, thread, lane, node))
    }

    /// The lane comes to this form or stands in it, and goes through it step by step (STEP-05).
    fn goes_through(
        &mut self,
        instance: usize,
        thread: &mut Thread,
        lane: usize,
        node: usize,
    ) -> Event {
        let place = (instance, node);
        let (asked, ways) = match &self.scoped.roles[node] {
            Role::Body { .. } => {
                // Where it comes to them now, the names begin anew: a swap can have brought something there by its content
                // (SWAP-60, STEP-18).
                if thread.ago.is_some() {
                    self.forget_names(instance, node, lane);
                }
                thread.levels.push(Level::Let { node, next: 0 });
                return Event::Next;
            }
            Role::Repeat { times, .. } => {
                // This round may have begun in a tick before.
                let has_waited = true;
                thread.levels.push(Level::Repeat { node, has_waited });
                let is_counted = matches!(self.cells.standing(place, lane), Standing::Rounds(_));
                if let Some(times) = times.filter(|_| thread.ago.is_some() || !is_counted) {
                    return Event::Come(times);
                }
                return self.takes(thread, node, 0);
            }
            Role::If { condition, .. } => (*condition, 2),
            Role::Match { value, branches } => (*value, branches.len()),
            _ => unreachable!("a form through which a sequence goes"),
        };
        thread.levels.push(Level::Choice(node));
        if thread.ago.is_some() || self.stands_in(thread, asked) {
            return Event::Come(asked);
        }
        let steps = |way: usize| self.scoped.steps_on(node, way).iter();
        let way = (0..ways).find(|&way| steps(way).any(|&step| self.stands_in(thread, step)));
        self.takes(thread, node, way.expect("it stands in one"))
    }

    /// Where the lane goes through an action behind the part that it has done ([`Behind`]), it is through, or it stands
    /// before a value that is missing: then it stands where it stood, and nothing has happened.
    fn is_still_behind(
        &mut self,
        (instance, id): Key,
        thread: &mut Thread,
        running: &mut Running,
        lane: usize,
        event: &Event,
    ) {
        let is_through = |of: &mut Behind| thread.levels.len() <= of.depth;
        let has_stopped = matches!(event, Event::Stand);
        if !has_stopped && !matches!(event, Event::Past) {
            return;
        }
        let Some(behind) = thread.behind.take_if(|of| has_stopped || is_through(of)) else {
            return;
        };
        let lanes = running.threads.len();
        self.put_down_within((instance, behind.node), lane);
        if !has_stopped {
            return;
        }
        for (node, standing) in behind.stood {
            self.cells.stand((instance, node), (lane, lanes), standing);
        }
        let inside = behind.node..self.scoped.ends[behind.node];
        for (leaf, (_, held)) in &mut running.names {
            held[lane] &= !inside.contains(leaf);
        }
        if !self.acts.is_empty() {
            let place = &self.places((instance, id), lanes)[lane];
            let around = &place[..place.len() - 1];
            self.acts
                .retain(|act| !act.is_a_step_from(around, id, behind.visit));
        }
    }

    /// The lane goes on with the steps of this way.
    fn takes(&self, thread: &mut Thread, form: usize, way: usize) -> Event {
        thread.levels.push(Level::Steps { form, way, next: 0 });
        Event::Next
    }

    /// The form around goes on: with its next step, or with the next expression that it binds.
    fn goes_on(
        &mut self,
        (instance, _): Key,
        thread: &mut Thread,
        running: &Running,
        lane: usize,
    ) -> Event {
        let mut level = thread.levels.pop().expect("a form is around");
        let event = match &mut level {
            Level::Steps { form, way, next } => {
                let steps = &self.scoped.steps_on(*form, *way)[*next..];
                let mut steps = steps.iter().enumerate();
                let found =
                    steps.find(|&(_, &k)| thread.ago.is_some() || self.stands_in(thread, k));
                let Some((before, &step)) = found else {
                    return Event::Over;
                };
                *next += before;
                Event::Come(step)
            }
            Level::Let { node, next } => {
                let Role::Body { bound, .. } = &self.scoped.roles[*node] else {
                    unreachable!("a let")
                };
                // Where it stands behind one, this one has its value: but not where a swap has brought it (STEP-35).
                let names = self.scoped.sequences.names(*node);
                let is_missing = |k: usize| {
                    let from = names.partition_point(|&(_, of)| of < k);
                    let mut names = names[from..].iter().take_while(|&&(_, of)| of == k);
                    let held = |leaf: usize| self.cells.values.get(&(instance, leaf));
                    names.any(|&(leaf, _)| !held(leaf).is_some_and(|cell| cell.active[lane]))
                };
                let mut asked = bound[*next..].iter().enumerate();
                let found = asked.find(|&(_, &k)| {
                    thread.ago.is_some() || self.stands_in(thread, k) || is_missing(k)
                });
                match found {
                    Some((before, &k)) => {
                        *next += before;
                        Event::Come(k)
                    }
                    None => {
                        let node = *node;
                        thread.levels.push(level);
                        return self.takes(thread, node, 0);
                    }
                }
            }
            Level::Together {
                node,
                next,
                ago,
                last,
                has_ended,
                is_standing,
            } => {
                let node = *node;
                let Role::Together(parts) = &self.scoped.roles[node] else {
                    unreachable!("a together")
                };
                let lanes = running.threads.len();
                let mut found = None;
                while let Some(&part) = parts.get(*next) {
                    let place = (instance, part);
                    let Standing::Over(since) = self.cells.standing(place, lane) else {
                        found = Some(part);
                        break;
                    };
                    let since = since + running.lengths[lane];
                    self.cells
                        .stand(place, (lane, lanes), Standing::Over(since));
                    *last = Some(last.map_or(since, |last| last.min(since)));
                    *next += 1;
                }
                match found {
                    Some(part) => {
                        // A part that a swap has brought begins now (STEP-51).
                        let is_new = ago.is_none() && !self.stands_in(thread, part);
                        thread.ago = if is_new { Some(0) } else { *ago };
                        Event::Come(part)
                    }
                    None if *is_standing => return Event::Stand,
                    None => {
                        parts
                            .iter()
                            .for_each(|&k| self.put_down_within((instance, k), lane));
                        // Where all had ended before, what comes behind them begins now (STEP-50).
                        thread.ago = Some(last.filter(|_| *has_ended).unwrap_or(0));
                        return Event::Past;
                    }
                }
            }
            Level::Choice(_) | Level::Repeat { .. } => {
                unreachable!("it has asked, or its steps are over")
            }
        };
        thread.levels.push(level);
        event
    }

    /// The sequence stands neither in this step any more nor in one that lies in it, whatever a swap has said of these.
    fn put_down_within(&mut self, (instance, node): Key, lane: usize) {
        let within = (instance, node)..(instance, self.scoped.ends[node]);
        for (_, of) in self.cells.steps.range_mut(within) {
            of[lane] = Standing::Not;
        }
    }

    /// What the form around has come to last is over: a step, a part, or what it has asked for.
    fn is_past(
        &mut self,
        (instance, _): Key,
        thread: &mut Thread,
        running: &mut Running,
        lane: usize,
    ) -> Result<Event, &'static str> {
        let lanes = running.threads.len();
        let ago = thread.ago;
        let scoped = self.scoped;
        Ok(match thread.levels.last_mut().expect("a form is around") {
            Level::Steps { next, .. } => {
                *next += 1;
                Event::Next
            }
            Level::Let { node, next } => {
                let Role::Body { bound, .. } = &scoped.roles[*node] else {
                    unreachable!("a let")
                };
                let expression = bound[*next];
                *next += 1;
                let names = scoped.sequences.names(*node).iter();
                let names = names.filter(|&&(_, of)| of == expression);
                self.hold_names(instance, names, running, lane)?;
                Event::Next
            }
            &mut Level::Choice(node) => match &scoped.roles[node] {
                Role::If { condition, .. } => {
                    let Data::Bool(holds) = &self.computed((instance, *condition)).data else {
                        unreachable!("the checker gives a condition the type Bool")
                    };
                    let way = usize::from(!holds[lane]);
                    self.takes(thread, node, way)
                }
                Role::Match { branches, .. } => {
                    let branch = branches[thread.taken];
                    let inside = branch..scoped.ends[branch];
                    let names = scoped.sequences.names(node).iter();
                    let names = names.filter(|(leaf, _)| inside.contains(leaf));
                    self.hold_names(instance, names, running, lane)?;
                    self.takes(thread, node, thread.taken)
                }
                _ => unreachable!("a form that chooses"),
            },
            &mut Level::Repeat { node, .. } => {
                let Role::Repeat {
                    times: Some(times), ..
                } = scoped.roles[node]
                else {
                    unreachable!("it has asked for the number of rounds")
                };
                // A swap has written it around the step in which the lane stands, and the number is missing: this
                // round goes on without one (STEP-58).
                let is_there = |of: &Column| of.active[lane];
                if ago.is_none() && !self.column((instance, times)).is_some_and(is_there) {
                    return Ok(self.takes(thread, node, 0));
                }
                let Data::Int(times) = &self.computed((instance, times)).data else {
                    unreachable!("the checker gives a number of rounds the type Int")
                };
                let times = times[lane];
                if times <= 0 && ago.is_some() {
                    thread.levels.pop();
                    return Ok(Event::Past);
                }
                let standing = Standing::Rounds(times.max(1) - 1);
                self.cells.stand((instance, node), (lane, lanes), standing);
                self.takes(thread, node, 0)
            }
            Level::Together {
                node,
                next,
                last,
                has_ended,
                ..
            } => {
                let Role::Together(parts) = &scoped.roles[*node] else {
                    unreachable!("a together")
                };
                let since = ago.expect("a part begins in a tick");
                let place = (instance, parts[*next]);
                self.cells
                    .stand(place, (lane, lanes), Standing::Over(since));
                *last = Some(last.map_or(since, |last| last.min(since)));
                (*next, *has_ended) = (*next + 1, true);
                Event::Next
            }
        })
    }

    /// These names have their values from here on (STEP-22).
    fn hold_names<'n>(
        &mut self,
        instance: usize,
        names: impl Iterator<Item = &'n (usize, usize)>,
        running: &mut Running,
        lane: usize,
    ) -> Result<(), &'static str> {
        for &(leaf, expression) in names {
            let Some(column) = self
                .column((instance, expression))
                .filter(|of| of.active[lane])
            else {
                continue;
            };
            if matches!(column.data, Data::Events(_)) {
                return Err(SIGNATURES);
            }
            let lanes = running.threads.len();
            let held = running.names.entry(leaf);
            held.or_insert_with(|| (expression, vec![false; lanes])).1[lane] = true;
        }
        Ok(())
    }

    /// Whether this `repeat` has a number of rounds.
    fn is_counted(&self, node: usize) -> bool {
        matches!(self.scoped.roles[node], Role::Repeat { times: Some(_), .. })
    }

    /// All steps on the way through the form around are over, and so is the form; but a `repeat` can have
    /// another round (STEP-24).
    fn is_over(
        &mut self,
        (instance, _): Key,
        thread: &mut Thread,
        running: &mut Running,
        lane: usize,
    ) -> Result<Event, &'static str> {
        let lanes = running.threads.len();
        let node = match *thread.levels.last().expect("a form is around") {
            Level::Repeat { node, has_waited } => {
                let place = (instance, node);
                match self.cells.standing(place, lane) {
                    Standing::Rounds(0) => {
                        self.put_down_within(place, lane);
                        thread.levels.pop();
                        return Ok(Event::Past);
                    }
                    Standing::Rounds(rounds) => {
                        let standing = Standing::Rounds(rounds - 1);
                        self.cells.stand(place, (lane, lanes), standing);
                    }
                    _ if self.is_counted(node) => {
                        thread.levels.pop();
                        return Ok(Event::Past);
                    }
                    // One round like the other, and the tick has no end (STEP-25, #1226).
                    _ if !has_waited => return Err(NEVER_WAITS),
                    _ => {}
                }
                if let Some(Level::Repeat { has_waited, .. }) = thread.levels.last_mut() {
                    *has_waited = false;
                }
                return Ok(self.takes(thread, node, 0));
            }
            Level::Let { node, .. } | Level::Choice(node) => node,
            Level::Steps { .. } | Level::Together { .. } => unreachable!("it has no ways"),
        };
        // The names that it holds end with it.
        for &(leaf, _) in self.scoped.sequences.names(node) {
            if let Some((_, held)) = running.names.get_mut(&leaf) {
                held[lane] = false;
            }
        }
        self.forget_names(instance, node, lane);
        thread.levels.pop();
        Ok(Event::Past)
    }

    /// The cells of the names that a sequence holds in this form hold nothing.
    fn forget_names(&mut self, instance: usize, node: usize, lane: usize) {
        for &(leaf, _) in self.scoped.sequences.names(node) {
            if let Some(cell) = self.cells.values.get_mut(&(instance, leaf)) {
                Arc::make_mut(cell).lanes_mut()[lane] = false;
            }
        }
    }

    /// The sequence is at its end, and stands behind its last step from now on (STEP-19).
    ///
    /// One that gives other values than `()` has no end (STEP-20), and no swap brings it to one (STEP-59). The model finds
    /// nothing where a hole stands on another way of such a one, and then it is worth `()` at its end.
    fn has_ended(
        &mut self,
        (instance, id): Key,
        thread: &Thread,
        running: &mut Running,
        lane: usize,
    ) -> Result<(), &'static str> {
        if self.typed.endless.contains(&id) {
            return Err(FAULT);
        }
        let ago = thread.ago.expect("a step has ended in this tick");
        let last = *(self.scoped.steps_on(id, 0).last()).expect("it has a step");
        let lanes = running.threads.len();
        self.cells
            .stand((instance, last), (lane, lanes), Standing::Over(ago));
        running.ended[lane] = Some(ago);
        Ok(())
    }
}
