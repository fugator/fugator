//! Lists and the operations over them (`64-collections`).
//!
//! What an operation calls for each element, it calls for all of them at once: a `filter` makes one
//! instance with a lane for each element of all its lists. A `fold` and the forms of `iterate` go
//! step by step, as each step needs the one before it; each step is an instance over all lanes that
//! make it, which is forgotten once its value is there. Only a `fold` that puts a list or a text together makes all
//! its steps at once too ([`Scoped::gathering`]). The functions have no state (FN-02).
//!
//! [`Scoped::gathering`]: crate::scope::Scoped::gathering

use std::collections::VecDeque;
use std::ops::Range;
use std::sync::Arc;
use std::{array, iter};

use super::cells::Key;
use super::each::Each;
use super::lacking::Lacks;
use super::lists::Asking;
use super::long::Long;
use super::mixing::Mixing;
use super::score::Playing;
use super::sequence::Running;
use super::states::Turning;
use super::ways::{ANOTHER_WAY, Way};
use super::{Task, Walk, port};
use crate::arithmetic;
use crate::collection::{Operation, PoolKind};
use crate::column::{
    Column, Data, Function, Lists, Mask, Of, Past, Piece, Place, Pools, one_after_the_other,
};
use crate::effect::SIGNATURES;
use crate::kernel::Kind;
use crate::library::Vector;
use crate::part::HOLES;
use crate::port::Position;
use crate::row::Row;

/// How many steps one tick makes before the engine stops, and how many elements its lists have
/// together. A short program can ask for more than any computer does. To look at an element is a
/// step, and an expression takes one for each lane and [`EXPRESSION`] more, an instance four times
/// that and some for each expression in it: so the most steps take some seconds, whatever they are.
pub(super) const MOST_STEPS: u64 = 1 << 32;
pub(super) const EXPRESSION: usize = 256;
pub(super) const MOST_ELEMENTS: usize = 1 << 24;

/// The reasons to stop at more.
pub(super) const STEPS: &str = "more steps than the engine counts";
pub(super) const ELEMENTS: &str = "more elements than the engine counts";

/// Whether a tick may have this data in so many lanes: a short program can name a value of many parts in
/// very many.
pub(super) fn has_room(data: &Data, lanes: usize) -> Result<(), &'static str> {
    let size = data.size();
    match size > 1 && size.saturating_mul(lanes) > MOST_ELEMENTS {
        true => Err(ELEMENTS),
        false => Ok(()),
    }
}

/// An operation that calls a function, or a `for-each`, begun and not computed yet.
pub(super) enum Loop {
    /// A `filter`: whether each element of its lists stays is one lane of the call.
    Filter {
        active: Mask,
        lists: Lists,
        /// The pools whose elements these are, if it goes over one.
        pools: Option<Pools>,
        /// How many elements there are, each a lane of the call.
        calls: usize,
    },
    /// A `retain`, an `added` or a `removed`: the key of each element is one lane of the call.
    Retain {
        active: Mask,
        lists: Lists,
        calls: usize,
    },
    /// A `pool`: how many places it has in each lane, and for how many of them a function gives
    /// what is in them, each a lane of the call: for all or for none.
    Pool {
        lengths: Vec<usize>,
        calls: usize,
    },
    Steps(Steps),
    /// A `fold` whose steps only put something behind what there is so far: what each of them puts there is one lane
    /// of the call.
    Gathering {
        active: Mask,
        lists: Lists,
        /// Whether the first step of each lane was given what the lane begins with, and so gives it, too.
        begins: bool,
    },
    /// A function of the library that asks another about each element of its lists.
    Asking(Asking),
    /// A loop that makes no steps here, as a kernel makes them, and one whose value is there.
    Long(Long),
    Given(Column),
    /// A `for-each`.
    Each(Each),
    /// A `sequence`.
    Sequence(Running),
    /// A `states`.
    States(Box<Turning>),
    /// A `lerp`, a `mix`, an `xfade` or a `smooth` in which methods of the program have a part.
    Mixing(Box<Mixing>),
    /// A `play` (`95-timeline`).
    Playing(Playing),
}

impl Loop {
    /// Where all lanes call at once and without state: for each call the lane that it is of. None for any other
    /// loop.
    pub(super) fn lanes_of_the_calls(&self) -> Option<Vec<usize>> {
        let of_lists = |active: &[bool], lists: &Lists| {
            let on = (0..active.len()).filter(|&lane| active[lane]);
            on.flat_map(|lane| vec![lane; lists.length(lane)]).collect()
        };
        match self {
            Loop::Filter { calls: 0, .. }
            | Loop::Retain { calls: 0, .. }
            | Loop::Pool { calls: 0, .. } => None,
            Loop::Filter { active, lists, .. }
            | Loop::Retain { active, lists, .. }
            | Loop::Gathering { active, lists, .. } => Some(of_lists(active, lists)),
            Loop::Pool { lengths, .. } => {
                let lanes = lengths.iter().enumerate();
                Some(lanes.flat_map(|(lane, &n)| vec![lane; n]).collect())
            }
            Loop::Asking(asking) => asking.lanes_of_the_calls(),
            Loop::Playing(playing) => playing.lanes_of_the_calls(),
            _ => None,
        }
    }

    /// The same: whether each call belongs to one of these lanes.
    pub(super) fn calls_in(&self, lanes: &[bool]) -> Mask {
        let around = self.lanes_of_the_calls().expect("all lanes call at once");
        around.into_iter().map(|lane| lanes[lane]).collect()
    }
}

/// A `fold` or a form of `iterate`.
pub(super) struct Steps {
    active: Mask,
    /// What it has so far.
    value: Column,
    step: Vec<Function>,
    /// For an `iterate-until`, whether it is done (COLL-40).
    done: Option<Vec<Function>>,
    /// Of a `fold`, the lists whose elements it takes.
    lists: Option<Lists>,
    /// How many steps each lane makes at most, and how many are made.
    most: Vec<usize>,
    made: usize,
    /// The lanes that are not at their end.
    running: Vec<bool>,
    /// The call that is computed now; none before the first and after the last.
    call: Option<Call>,
    /// Of an `iterate-all`, each value so far with the lanes that have it (COLL-45).
    stages: Option<Vec<Column>>,
}

/// Which of its functions a loop calls.
#[derive(Clone, Copy, PartialEq)]
enum Call {
    Done,
    Step,
}

/// The empty list in each lane.
pub(super) fn empty_lists(active: Mask) -> Column {
    let lists = Lists::of_lengths(vec![0; active.len()], Data::joined(&[]));
    Column::new(Data::List(lists), active)
}

/// Pools of so many places, which lie one after the other.
fn pools_of(
    lengths: Vec<usize>,
    places: Vec<Place>,
    values: Lists,
    kinds: Vec<PoolKind>,
    pasts: Vec<Past>,
) -> Pools {
    Pools {
        values,
        spans: one_after_the_other(lengths),
        places: Arc::new(places),
        kinds,
        pasts,
    }
}

/// A number below zero counts like zero (COLL-63).
pub(super) fn count(n: i32) -> usize {
    usize::try_from(n).unwrap_or(0)
}

/// Neighbours in pairs, level by level; a last one left over goes up a level unchanged
/// (COLL-52). So what comes of the first ones, as many of them as the largest power of two below all, meets
/// what comes of the others only at the end, and each of the two can be computed by itself.
fn tree<T: Copy>(values: &[T], combine: impl Fn(T, T) -> T + Copy) -> Option<T> {
    match *values {
        [] => None,
        [one] => Some(one),
        _ if values.len() == TOGETHER => {
            let level = halves::<_, 32>(values, combine);
            let level = halves::<_, 16>(&level, combine);
            let level = halves::<_, 8>(&level, combine);
            let level = halves::<_, 4>(&level, combine);
            let [a, b] = halves(&level, combine);
            Some(combine(a, b))
        }
        _ => {
            let (first, others) = values.split_at(values.len().next_power_of_two() / 2);
            Some(combine(tree(first, combine)?, tree(others, combine)?))
        }
    }
}

/// So many values are combined level by level, so that the compiler makes several at once.
const TOGETHER: usize = 64;

/// The level above one of twice as many values.
fn halves<T: Copy, const N: usize>(level: &[T], combine: impl Fn(T, T) -> T) -> [T; N] {
    let level = &level[..2 * N];
    array::from_fn(|k| combine(level[2 * k], level[2 * k + 1]))
}

impl Walk<'_, '_, '_> {
    /// The elements of a collection: of a pool what is in its filled places (COLL-17).
    pub(super) fn elements_in(&self, at: Key) -> Lists {
        match &self.computed(at).data {
            Data::List(lists) => lists.clone(),
            Data::Pool(pools) => pools.values.clone(),
            Data::Events(events) => {
                let lengths = events.iter().map(|events| events.values.len());
                let values = events.iter().flat_map(|events| &events.values);
                let values = values.map(|value| Data::of(value, 1, &self.scoped.types));
                let values: Vec<Data> = values.collect();
                let pieces: Vec<Piece<'_>> = values.iter().map(|of| (of, 0, 1)).collect();
                Lists::of_lengths(lengths, Data::joined(&pieces))
            }
            _ => unreachable!("the checker gives a collection"),
        }
    }

    /// Whether these are events: where a list or a pool must stand, the model does not say what they are.
    pub(super) fn no_events(&self, at: Key) -> Result<(), &'static str> {
        match &self.computed(at).data {
            Data::Events(_) => Err(SIGNATURES),
            _ => Ok(()),
        }
    }

    pub(super) fn ints(&self, at: Key) -> &[i32] {
        match &self.computed(at).data {
            Data::Int(values) => values,
            _ => unreachable!("the checker gives an Int"),
        }
    }

    pub(super) fn functions(&self, at: Key) -> Vec<Function> {
        match &self.computed(at).data {
            Data::Function(values) => values.clone(),
            _ => unreachable!("the checker gives a function"),
        }
    }

    pub(super) fn more_elements(&mut self, more: usize) -> Result<(), &'static str> {
        self.elements = self.elements.saturating_add(more);
        match self.elements > self.most.elements {
            true => Err(ELEMENTS),
            false => Ok(()),
        }
    }

    /// How many elements this tick may still have.
    pub(super) fn elements_left(&self) -> usize {
        self.most.elements.saturating_sub(self.elements)
    }

    /// Compares values ([`Data::same`]) with as many steps as this tick may still make.
    pub(super) fn compare<T>(
        &mut self,
        compare: impl FnOnce(&mut usize) -> T,
    ) -> Result<T, &'static str> {
        // With one step more than there is, it stops.
        let most = self.steps_left().saturating_add(1);
        let mut left = most;
        let compared = compare(&mut left);
        self.more_steps(most - left)?;
        Ok(compared)
    }

    /// How many steps this tick may still make.
    pub(super) fn steps_left(&self) -> usize {
        let left = self.most.steps.saturating_sub(self.steps);
        usize::try_from(left).unwrap_or(usize::MAX)
    }

    pub(super) fn more_steps(&mut self, more: usize) -> Result<(), &'static str> {
        self.steps = self.steps.saturating_add(more as u64);
        match self.steps {
            steps if steps > self.most.steps => Err(STEPS),
            steps if steps > self.a_way_ends => Err(ANOTHER_WAY),
            _ => Ok(()),
        }
    }

    /// A list that is written out: in each lane its elements in their order.
    pub(super) fn compute_list(
        &mut self,
        instance: usize,
        items: &[usize],
        active: Mask,
    ) -> Result<Column, &'static str> {
        let on = active.iter().filter(|&&a| a).count();
        self.more_elements(on * items.len())?;
        for &item in items {
            self.no_events((instance, item))?;
        }
        let items: Vec<&Column> = items
            .iter()
            .map(|&k| self.computed((instance, k)))
            .collect();
        let lanes = active.iter().enumerate().filter(|&(_, &a)| a);
        let pieces: Vec<Piece<'_>> = lanes
            .flat_map(|(lane, _)| items.iter().map(move |item| (&item.data, lane, 1)))
            .collect();
        let length = |&a: &bool| if a { items.len() } else { 0 };
        let lists = Lists::of_lengths(active.iter().map(length), Data::joined(&pieces));
        Ok(Column::new(Data::List(lists), active))
    }

    /// The arguments and the options, and then what a loop calls.
    pub(super) fn needs_of_operation(
        &self,
        at: Key,
        nodes: impl Iterator<Item = usize>,
        active: &Mask,
    ) -> Vec<Task> {
        let (instance, _) = at;
        match self.loops.get(&at) {
            None => Task::each(instance, nodes, active),
            Some(
                Loop::Filter { calls: 0, .. }
                | Loop::Retain { calls: 0, .. }
                | Loop::Pool { calls: 0, .. }
                | Loop::Asking(Asking { calls: 0, .. }),
            ) => Vec::new(),
            Some(Loop::Steps(Steps { call: None, .. }) | Loop::Given(_)) => Vec::new(),
            Some(Loop::Long(long)) => long.needs.clone(),
            Some(Loop::Each(_) | Loop::Sequence(_) | Loop::States(_)) => {
                unreachable!("an operation is none of them")
            }
            Some(Loop::Mixing(_)) => unreachable!("an operation mixes nothing"),
            Some(Loop::Playing(_)) => unreachable!("an operation plays no score"),
            Some(Loop::Steps(steps)) => self.needs_of_the_applied(at, &steps.running),
            Some(
                Loop::Filter { calls, .. }
                | Loop::Retain { calls, .. }
                | Loop::Pool { calls, .. }
                | Loop::Asking(Asking { calls, .. }),
            ) => self.needs_of_the_applied(at, &vec![true; *calls]),
            Some(of @ Loop::Gathering { .. }) => {
                self.needs_of_the_applied(at, &of.calls_in(active))
            }
        }
    }

    /// An operation that calls a function begins once its arguments are computed.
    pub(super) fn begin_loop(
        &mut self,
        at: Key,
        of: Operation,
        args: &[usize],
        options: &[(usize, usize)],
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        let mut given = options.iter().map(|(_, value)| value).chain(args);
        if given.any(|&k| !self.has((instance, k), active)) {
            return Ok(false);
        }
        let arg = |k: usize| (instance, args[k]);
        if of == Operation::Filter {
            self.begin_filter(at, arg(0), arg(1), active)?;
            return Ok(true);
        }
        if of == Operation::Retain {
            let key = self.option(options, ":key");
            self.begin_retain(at, arg(0), (instance, key), active)?;
            return Ok(true);
        }
        let limit = options.first().map(|&(_, k)| self.ints((instance, k)));
        let limited = |lane: usize, n: usize| limit.map_or(n, |limit| n.min(count(limit[lane])));
        let lanes = 0..active.len();
        let (lists, most): (Option<Lists>, Vec<usize>) = match of {
            Operation::Fold => {
                let lists = self.elements_in(arg(1));
                let most = lanes.map(|lane| lists.length(lane)).collect();
                (Some(lists), most)
            }
            Operation::IterateUntil => {
                (None, lanes.map(|lane| limited(lane, usize::MAX)).collect())
            }
            _ => {
                let n = self.ints(arg(1));
                (
                    None,
                    lanes.map(|lane| limited(lane, count(n[lane]))).collect(),
                )
            }
        };
        let way = match (of, &lists) {
            (Operation::Fold, Some(lists)) => self.way_of_a_fold(at, args, lists, active),
            _ => None,
        };
        if let (Some(way @ Way { at_once: true, .. }), Some(lists)) = (way, &lists) {
            self.goes_this_way(at, way);
            self.begin_gathering(at, args, lists.clone(), active)?;
            return Ok(true);
        }
        if of != Operation::IterateAll {
            let nodes: Vec<usize> = options
                .iter()
                .map(|&(_, k)| k)
                .chain(args.iter().copied())
                .collect();
            let can_end_before = of == Operation::IterateUntil;
            if let Some(begun) = self.begin_long(at, &nodes, active, &most, can_end_before) {
                let is_there = matches!(begun, Loop::Given(_));
                self.loops.insert(at, begun);
                return Ok(is_there);
            }
        }
        let (step, done) = match of {
            Operation::IterateUntil => (arg(1), Some(arg(2))),
            _ => (arg(2), None),
        };
        let value = Column {
            active: active.into(),
            ..self.computed(arg(0)).clone()
        };
        let steps = Steps {
            active: active.into(),
            step: self.functions(step),
            done: done.map(|done| self.functions(done)),
            stages: (of == Operation::IterateAll).then(|| vec![value.clone()]),
            value,
            lists,
            most,
            made: 0,
            running: active.to_vec(),
            call: None,
        };
        if let Some(way) = way {
            self.goes_this_way(at, way);
        }
        let steps = self.next_step(at, steps)?;
        self.loops.insert(at, Loop::Steps(steps));
        Ok(true)
    }

    /// The way that a `fold` goes whose steps only put something behind the list or the text so far; none where another one
    /// is among them, or there is none.
    fn way_of_a_fold(
        &self,
        at: Key,
        args: &[usize],
        lists: &Lists,
        active: &[bool],
    ) -> Option<Way> {
        let (instance, node) = at;
        let on = || (0..active.len()).filter(|&lane| active[lane] && lists.length(lane) > 0);
        let steps = self.functions((instance, args[2]));
        let gathers = |lane: usize| self.scoped.gathering.contains(&steps[lane].origin.node);
        let first = &self.computed((instance, args[0])).data;
        // A pool has places, and what stands in it goes where one is free (COLL-24).
        let is_one = matches!(first, Data::List(_) | Data::String(_)) && on().all(gathers);
        let calls = on().map(|lane| lists.length(lane)).sum();
        (is_one && calls > 0).then(|| self.next_way(node, calls))
    }

    /// Such a `fold` calls all its steps at once, each with none. But whoever looks into the program sees what the first one
    /// is given, so that is what the lane begins with.
    fn begin_gathering(
        &mut self,
        at: Key,
        args: &[usize],
        lists: Lists,
        active: &[bool],
    ) -> Result<(), &'static str> {
        let (instance, _) = at;
        let on = || (0..active.len()).filter(|&lane| active[lane] && lists.length(lane) > 0);
        let calls = on().map(|lane| lists.length(lane)).sum();
        self.more_elements(calls)?;
        let all: Mask = vec![true; calls].into();
        let begins = self.turn.glances.is_some();
        let is_first = |k: usize| begins && k == 0;
        let before = match &self.computed((instance, args[0])).data {
            Data::List(first) if begins => {
                let steps = on().flat_map(|lane| (0..lists.length(lane)).map(move |k| (lane, k)));
                let length = |(lane, k)| if is_first(k) { first.length(lane) } else { 0 };
                let lengths: Vec<usize> = steps.map(length).collect();
                let pieces: Vec<Piece<'_>> = on().map(|lane| first.piece(lane)).collect();
                let lists = Lists::of_lengths(lengths, Data::joined(&pieces));
                Column::new(Data::List(lists), all.clone())
            }
            Data::List(_) => empty_lists(all.clone()),
            Data::String(first) => {
                let none: Arc<str> = Arc::from("");
                let steps = on().flat_map(|lane| (0..lists.length(lane)).map(move |k| (lane, k)));
                let text = |(lane, k): (usize, usize)| match is_first(k) {
                    true => Arc::clone(&first[lane]),
                    false => Arc::clone(&none),
                };
                Column::new(Data::String(steps.map(text).collect()), all.clone())
            }
            _ => unreachable!("it goes no such way"),
        };
        if begins {
            self.more_elements(before.data.entries(false))?;
        }
        let steps = self.functions((instance, args[2]));
        let functions = on().flat_map(|lane| vec![steps[lane]; lists.length(lane)]);
        let functions: Vec<Function> = functions.collect();
        let pieces: Vec<Piece<'_>> = on().map(|lane| lists.piece(lane)).collect();
        let elements = Column::new(Data::joined(&pieces), all.clone());
        self.apply(at, &functions, vec![before, elements], &all)?;
        let active = active.into();
        let gathering = Loop::Gathering {
            active,
            lists,
            begins,
        };
        self.loops.insert(at, gathering);
        Ok(())
    }

    /// What each of these lanes begins with, and behind it what its steps put there, in their order.
    fn compute_gathering(
        &mut self,
        at: Key,
        first: Key,
        gathering: &Loop,
        active: &Mask,
    ) -> Result<Column, &'static str> {
        let Loop::Gathering {
            active: begun,
            lists,
            begins,
        } = gathering
        else {
            unreachable!("it is one")
        };
        let calls = gathering.calls_in(active);
        if !calls.contains(&true) {
            // The lanes with steps have no value.
            self.leave(at);
            let active = active.clone();
            let first = self.computed(first).clone();
            return Ok(Column { active, ..first });
        }
        let given = self.applied(at, &calls).data;
        self.leave(at);
        let mut before = 0;
        let calls_of = |lane: usize| {
            let from = before;
            before += if begun[lane] { lists.length(lane) } else { 0 };
            if active[lane] { from..before } else { 0..0 }
        };
        let calls: Vec<Range<usize>> = (0..active.len()).map(calls_of).collect();
        // Where a step has given it already, it is there.
        let is_first_there = |lane: usize| *begins && begun[lane] && lists.length(lane) > 0;
        let adds_first = |lane: usize| active[lane] && !is_first_there(lane);
        let first = self.computed(first).data.clone();
        let data = match (&first, &given) {
            (Data::List(first), Data::List(given)) => {
                let all = calls.iter().enumerate().map(|(lane, calls)| {
                    let first = if adds_first(lane) {
                        first.length(lane)
                    } else {
                        0
                    };
                    first
                        + given.spans[calls.clone()]
                            .iter()
                            .map(|of| of.1)
                            .sum::<usize>()
                });
                let lengths: Vec<usize> = all.collect();
                self.more_elements(lengths.iter().sum())?;
                let mut pieces: Vec<Piece<'_>> = Vec::new();
                for (lane, calls) in calls.into_iter().enumerate() {
                    if adds_first(lane) {
                        pieces.push(first.piece(lane));
                    }
                    let from = pieces.len();
                    for &(begin, length) in given.spans[calls].iter().filter(|of| of.1 > 0) {
                        // Most often the pieces lie behind each other.
                        match pieces[from..].last_mut() {
                            Some(last) if last.1 + last.2 == begin => last.2 += length,
                            _ => pieces.push((&*given.of, begin, length)),
                        }
                    }
                }
                Data::List(Lists::of_lengths(lengths, Data::joined(&pieces)))
            }
            (Data::String(first), Data::String(given)) => {
                let size = |of: &[Arc<str>]| of.iter().map(|text| text.len()).sum::<usize>();
                self.more_elements(size(first) + size(given))?;
                let text = |(lane, calls): (usize, Range<usize>)| -> Arc<str> {
                    let first = if adds_first(lane) { &*first[lane] } else { "" };
                    let behind = given[calls].iter().map(|text| &**text);
                    let whole: String = iter::once(first).chain(behind).collect();
                    whole.into()
                };
                Data::String(calls.into_iter().enumerate().map(text).collect())
            }
            _ => unreachable!("a step gives what it was given"),
        };
        Ok(Column::new(data, active.clone()))
    }

    fn begin_filter(
        &mut self,
        at: Key,
        lists: Key,
        keep: Key,
        active: &[bool],
    ) -> Result<(), &'static str> {
        let pools = match &self.computed(lists).data {
            Data::Pool(pools) => Some(pools.clone()),
            _ => None,
        };
        let lists = self.elements_in(lists);
        let on = || (0..active.len()).filter(|&lane| active[lane]);
        let places = |lane| pools.as_ref().map_or(0, |pools| pools.places(lane).len());
        self.more_elements(on().map(places).sum())?;
        let calls = self.call_with_each(at, &lists, keep, active)?;
        let active = active.into();
        self.loops.insert(
            at,
            Loop::Filter {
                active,
                lists,
                pools,
                calls,
            },
        );
        Ok(())
    }

    /// Calls the functions at this place with each element of the lists, all at once: a lane of the
    /// call for each element of the active lanes, in their order. Gives how many there are.
    pub(super) fn call_with_each(
        &mut self,
        at: Key,
        lists: &Lists,
        functions: Key,
        active: &[bool],
    ) -> Result<usize, &'static str> {
        let on = || (0..active.len()).filter(|&lane| active[lane]);
        let calls = on().map(|lane| lists.length(lane)).sum();
        self.more_elements(calls)?;
        if calls > 0 {
            let functions = self.functions(functions);
            let of_each = on().flat_map(|lane| vec![functions[lane]; lists.length(lane)]);
            let functions: Vec<Function> = of_each.collect();
            let pieces: Vec<Piece<'_>> = on().map(|lane| lists.piece(lane)).collect();
            let all = vec![true; calls];
            let given = vec![Column::new(Data::joined(&pieces), all.clone())];
            self.apply(at, &functions, given, &all)?;
        }
        Ok(calls)
    }

    /// A `pool` begins once its `:capacity` and its `:init` are computed.
    pub(super) fn begin_pool(
        &mut self,
        at: Key,
        capacity: usize,
        init: Option<usize>,
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        let missing = |&k: &usize| !self.has((instance, k), active);
        if [capacity].iter().chain(&init).any(missing) {
            return Ok(false);
        }
        let capacity = self.ints((instance, capacity)).iter().zip(active);
        let lengths: Vec<usize> = capacity
            .map(|(&n, &a)| if a { count(n) } else { 0 })
            .collect();
        self.more_elements(lengths.iter().fold(0, |all, &n| all.saturating_add(n)))?;
        let lanes = lengths.iter().enumerate();
        let lanes: Vec<usize> = lanes.flat_map(|(lane, &n)| vec![lane; n]).collect();
        let calls = init.map_or(0, |_| lanes.len());
        if let Some(init) = init
            && calls > 0
        {
            let functions = self.functions((instance, init));
            let functions: Vec<Function> = lanes.iter().map(|&lane| functions[lane]).collect();
            let all = vec![true; lanes.len()];
            let places = lengths.iter().flat_map(|&n| 0..n);
            let places = places.map(|k| i32::try_from(k).expect("no Int is larger"));
            let given = vec![Column::new(Data::Int(places.collect()), all.clone())];
            self.apply(at, &functions, given, &all)?;
        }
        self.loops.insert(at, Loop::Pool { lengths, calls });
        Ok(true)
    }

    /// An empty pool, or one with a value in each place, filled in their order (COLL-14).
    pub(super) fn compute_pool(&mut self, at: Key, kind: PoolKind, active: Mask) -> Column {
        let Some(Loop::Pool { lengths, calls }) = self.loops.remove(&at) else {
            unreachable!("it has begun")
        };
        let values = match calls {
            0 => Lists::of_lengths(vec![0; active.len()], Data::joined(&[])),
            _ => {
                let values = self.applied(at, &vec![true; calls]);
                Lists::of_lengths(lengths.iter().copied(), values.data)
            }
        };
        self.leave(at);
        let places = |&length: &usize| {
            let (mut places, mut past) = (vec![Place::default(); length], Past::default());
            if calls > 0 {
                let each = places.iter_mut().enumerate();
                each.for_each(|(k, place)| past.fill(place, k));
            }
            (places, past)
        };
        let (places, pasts): (Vec<_>, Vec<_>) = lengths.iter().map(places).unzip();
        let places = places.into_iter().flatten().collect();
        let kinds = vec![kind; active.len()];
        Column::new(
            Data::Pool(pools_of(lengths, places, values, kinds, pasts)),
            active,
        )
    }

    /// The value of an option that the operation needs.
    fn option(&self, options: &[(usize, usize)], word: &str) -> usize {
        let mut of = options
            .iter()
            .filter(|&&(k, _)| self.tree.leaf(k) == Some(word));
        of.next().expect("the checker saw it").1
    }

    /// Goes on with a loop whose call is computed.
    pub(super) fn advance(&mut self, at: Key) -> Result<(), &'static str> {
        let Some(Loop::Steps(steps)) = self.loops.get(&at) else {
            return Ok(());
        };
        let Some(call) = steps.call else {
            return Ok(());
        };
        let needed = self.needs_of_the_applied(at, &steps.running);
        if !self.are_there(&needed) {
            return Ok(());
        }
        let Some(Loop::Steps(mut steps)) = self.loops.remove(&at) else {
            unreachable!("it is there")
        };
        let result = self.applied(at, &steps.running);
        match call {
            Call::Done => {
                let Data::Bool(done) = &result.data else {
                    unreachable!("the checker gives a Bool")
                };
                for (running, done) in steps.running.iter_mut().zip(done) {
                    *running &= !done;
                }
            }
            Call::Step => {
                let value = Column::select(
                    &steps.running,
                    Some(&result),
                    Some(&steps.value),
                    &steps.active,
                );
                let entries = value.data.entries(false);
                self.more_elements(entries)?;
                if self.holds_only(at, entries) {
                    self.more_steps(entries)?;
                }
                steps.value = value;
                if let Some(stages) = &mut steps.stages {
                    stages.push(Column {
                        active: steps.running.as_slice().into(),
                        ..steps.value.clone()
                    });
                }
                steps.made += 1;
            }
        }
        // A function that the step gives stands in its instance.
        if matches!(result.data, Data::Function(_)) {
            let parts = self.applied.remove(&at).into_iter().flatten();
            let callees = parts.map(|part| part.callee);
            self.outlived.entry(at).or_default().extend(callees);
        } else {
            self.leave(at);
        }
        let steps = self.next_step(at, steps)?;
        self.loops.insert(at, Loop::Steps(steps));
        Ok(())
    }

    /// Why the call that a loop computes gives no value in each lane, where it gives none. Those lanes make no
    /// more steps.
    pub(super) fn lacks_in_the_steps(&mut self, at: Key) -> Lacks {
        let Some(Loop::Steps(steps)) = self.loops.get(&at) else {
            unreachable!("it makes steps")
        };
        if steps.call.is_none() {
            return vec![None; steps.running.len()];
        }
        let why = self.lacks_of_the_applied(at, &steps.running);
        let Some(Loop::Steps(steps)) = self.loops.get_mut(&at) else {
            unreachable!("it is there")
        };
        for (running, why) in steps.running.iter_mut().zip(&why) {
            *running &= why.is_none();
        }
        if !steps.running.contains(&true) {
            steps.call = None;
            self.leave(at);
        }
        why
    }

    /// Makes the next call of a loop, if a lane still makes one.
    fn next_step(&mut self, at: Key, mut steps: Steps) -> Result<Steps, &'static str> {
        let first = match (&steps.done, steps.call) {
            // Whether it is done is asked before each step (COLL-40).
            (Some(_), None | Some(Call::Step)) => Call::Done,
            _ => Call::Step,
        };
        for (running, &most) in steps.running.iter_mut().zip(&steps.most) {
            *running &= steps.made < most;
        }
        let lanes = steps.running.iter().filter(|&&on| on).count();
        if lanes == 0 {
            steps.call = None;
            return Ok(steps);
        }
        self.more_elements(lanes)?;
        let running = &steps.running;
        let so_far = Column {
            active: running.as_slice().into(),
            ..steps.value.clone()
        };
        let (functions, given) = match (first, &steps.lists) {
            (Call::Done, _) => (
                steps.done.as_ref().expect("it asks whether it is done"),
                vec![so_far],
            ),
            (Call::Step, Some(lists)) => {
                // A lane that is at its end gets a value of no meaning.
                let any = running.iter().position(|&on| on).expect("a lane goes on");
                let pick = |lane: usize| {
                    let lane = if running[lane] { lane } else { any };
                    lists.spans[lane].0 + steps.made
                };
                let elements: Vec<usize> = (0..running.len()).map(pick).collect();
                let element = Column::new(lists.of.pick(&elements), running.clone());
                (&steps.step, vec![so_far, element])
            }
            (Call::Step, None) => {
                let index = i32::try_from(steps.made).expect("far fewer steps");
                let index = Data::Int(Row::all(index, running.len()));
                (
                    &steps.step,
                    vec![so_far, Column::new(index, running.clone())],
                )
            }
        };
        self.apply(at, functions, given, running)?;
        steps.call = Some(first);
        Ok(steps)
    }

    /// The value of an operation, once its arguments and what it calls are computed.
    pub(super) fn compute_operation(
        &mut self,
        at: Key,
        of: Operation,
        args: &[usize],
        options: &[(usize, usize)],
        active: Mask,
    ) -> Result<Column, &'static str> {
        let (instance, id) = at;
        let option = options.first().map(|&(_, value)| (instance, value));
        let first = (instance, args[0]);
        if of.is_aggregate()
            && let Data::Raster(rasters) = &self.computed(first).data
        {
            let rasters = rasters.clone();
            return self.aggregate_of_rasters(id, of, &rasters, active);
        }
        if of == Operation::Count
            && let Data::Events(events) = &self.computed(first).data
        {
            return Ok(Column::new(port::count(events)?, active));
        }
        Ok(match of {
            Operation::Range => {
                let limit = option.map(|k| self.ints(k));
                let lengths: Vec<usize> = self
                    .ints(first)
                    .iter()
                    .enumerate()
                    .map(|(lane, &n)| match (active[lane], limit) {
                        (false, _) => 0,
                        (true, None) => count(n),
                        (true, Some(limit)) => count(n).min(count(limit[lane])),
                    })
                    .collect();
                self.more_elements(lengths.iter().fold(0, |all, &n| all.saturating_add(n)))?;
                // Each begins at zero, so all of them are in the longest.
                let most = lengths.iter().max().copied().unwrap_or(0);
                let most = i32::try_from(most).expect("no Int is larger");
                let lists = Lists {
                    spans: lengths.into_iter().map(|n| (0, n)).collect(),
                    of: Arc::new(Data::Int((0..most).collect())),
                };
                Column::new(Data::List(lists), active)
            }
            // Of events these two give a list (COLL-74).
            Operation::Bounded => {
                let mut lists = self.elements_in(first);
                let most = self.ints((instance, args[1]));
                for ((_, length), &n) in lists.spans.iter_mut().zip(most) {
                    *length = (*length).min(count(n));
                }
                Column::new(Data::List(lists), active)
            }
            Operation::Append => {
                if let Data::Pool(pools) = &self.computed(first).data {
                    let pools = pools.clone();
                    let new = self.elements_in((instance, args[1]));
                    let pools = self.append_to_pools(&pools, &new, &active)?;
                    return Ok(Column::new(Data::Pool(pools), active));
                }
                let both = [first, (instance, args[1])].map(|k| self.elements_in(k));
                // Where nothing is put behind the lists, or they are empty, nothing is copied.
                for (none, other) in [(0, 1), (1, 0)] {
                    let mut on = (0..active.len()).filter(|&lane| active[lane]);
                    if on.all(|lane| both[none].length(lane) == 0) {
                        let lists = both[other].clone();
                        return Ok(Column::new(Data::List(lists), active));
                    }
                }
                let length = |lane: usize| both[0].length(lane) + both[1].length(lane);
                let lanes =
                    (0..active.len()).map(|lane| if active[lane] { length(lane) } else { 0 });
                let lengths: Vec<usize> = lanes.collect();
                self.more_elements(lengths.iter().sum())?;
                let on = (0..active.len()).filter(|&lane| active[lane]);
                let pieces: Vec<Piece<'_>> = on
                    .flat_map(|lane| [&both[0], &both[1]].map(|lists| lists.piece(lane)))
                    .collect();
                let lists = Lists::of_lengths(lengths, Data::joined(&pieces));
                Column::new(Data::List(lists), active)
            }
            Operation::Filter => {
                let mut events = None;
                if let Data::Events(of) = &self.computed(first).data {
                    let text = self.computed(first).data.text();
                    events = Some(of.iter().map(|of| of.at.clone()).collect());
                    // Each event has a copy of its text.
                    self.more_elements(text)?;
                }
                self.compute_filter(at, events)
            }
            Operation::Retain => {
                let time = self.option(options, ":for");
                self.compute_retain(at, (instance, time))?
            }
            Operation::Fold
            | Operation::Iterate
            | Operation::IterateUntil
            | Operation::IterateAll => {
                let (value, begun, stages) = match self.loops.remove(&at).expect("it has begun") {
                    Loop::Steps(steps) => (steps.value, steps.active, steps.stages),
                    Loop::Given(value) => {
                        self.is_computed_in_one_go(at);
                        return Ok(value);
                    }
                    gathering => {
                        let Loop::Gathering { active: begun, .. } = &gathering else {
                            unreachable!("it makes steps")
                        };
                        let value = self.compute_gathering(at, first, &gathering, &active)?;
                        (value, begun.clone(), None)
                    }
                };
                self.is_at_the_end(at, value.data.entries(false), begun == active);
                match stages {
                    None => value,
                    Some(stages) => {
                        let mut pieces: Vec<Piece<'_>> = Vec::new();
                        let mut lengths = vec![0; active.len()];
                        for (lane, length) in lengths.iter_mut().enumerate() {
                            // A lane makes its steps one after the other from the first on.
                            let own = stages.iter().take_while(|stage| stage.active[lane]);
                            pieces.extend(own.map(|stage| (&stage.data, lane, 1)));
                            *length = pieces.len();
                        }
                        let mut before = 0;
                        for length in &mut lengths {
                            (*length, before) = (*length - before, *length);
                        }
                        let lists = Lists::of_lengths(lengths, Data::joined(&pieces));
                        Column::new(Data::List(lists), active)
                    }
                }
            }
            _ => {
                let lists = self.elements_in(first);
                let is_over_nothing = |lane: usize| active[lane] && lists.length(lane) == 0;
                if self.typed.sums_of_anything.contains(&id)
                    && (0..active.len()).any(is_over_nothing)
                {
                    return Err(SIGNATURES);
                }
                if of != Operation::Count {
                    let on = (0..active.len()).filter(|&lane| active[lane]);
                    self.more_steps(on.map(|lane| lists.length(lane)).sum())?;
                }
                let data = self.aggregate(id, of, (&lists.spans, &lists.of), &active)?;
                match option {
                    None => Column::new(data, active),
                    // The value of `:else` where the collection is empty (COLL-49).
                    Some(otherwise) => {
                        let some: Vec<bool> = (0..active.len())
                            .map(|lane| lists.length(lane) > 0)
                            .collect();
                        let value = Column::new(data, active.clone());
                        Column::select(&some, Some(&value), Some(self.computed(otherwise)), &active)
                    }
                }
            }
        })
    }

    /// The elements that stay, in their order; of events where each of them stood among the messages.
    fn compute_filter(&mut self, at: Key, events: Option<Vec<Vec<Position>>>) -> Column {
        let Some(Loop::Filter {
            active,
            lists,
            pools,
            calls,
        }) = self.loops.remove(&at)
        else {
            unreachable!("it has begun")
        };
        let kept = match calls {
            0 => Row::default(),
            _ => match self.applied(at, &vec![true; calls]).data {
                Data::Bool(kept) => kept,
                _ => unreachable!("the checker gives a Bool"),
            },
        };
        self.leave(at);
        let (mut element, mut stay) = (0, Vec::new());
        let mut lengths = vec![0; active.len()];
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            let (begin, length) = lists.spans[lane];
            for k in begin..begin + length {
                if kept[element] {
                    stay.push(k);
                    lengths[lane] += 1;
                }
                element += 1;
            }
        }
        let lists = Lists::of_lengths(lengths, lists.of.pick(&stay));
        let data = match (pools, events) {
            // Events stay events (COLL-75).
            (_, Some(at)) => {
                let mut kept = kept.iter();
                let mut stays = |lane: usize, at: Vec<Position>| match active[lane] {
                    true => at
                        .into_iter()
                        .filter(|_| *kept.next().expect("one for each element"))
                        .collect(),
                    false => Vec::new(),
                };
                let at = at.into_iter().enumerate();
                lists.as_events(at.map(|(lane, at)| stays(lane, at)).collect())
            }
            (None, None) => Data::List(lists),
            // Places become empty, and none moves (COLL-36).
            (Some(pools), None) => {
                let on = |lane: usize| {
                    if active[lane] {
                        pools.places(lane)
                    } else {
                        &[]
                    }
                };
                let lengths = (0..active.len()).map(|lane| on(lane).len()).collect();
                let mut kept = kept.iter();
                let mut stays = |place: &Place| Place {
                    filled: place.filled && *kept.next().expect("one for each element"),
                    ..*place
                };
                let places = (0..active.len()).flat_map(on).map(&mut stays).collect();
                let (kinds, pasts) = (pools.kinds.clone(), pools.pasts.clone());
                Data::Pool(pools_of(lengths, places, lists, kinds, pasts))
            }
        };
        Column::new(data, active)
    }

    /// Each new element into the lowest empty place, in their order (COLL-24). In a full pool with
    /// `:overflow :ring` it replaces the one that is there longest (COLL-26); in any other it is
    /// dropped (COLL-25).
    fn append_to_pools(
        &mut self,
        pools: &Pools,
        new: &Lists,
        active: &[bool],
    ) -> Result<Pools, &'static str> {
        let on = || (0..active.len()).filter(|&lane| active[lane]);
        self.more_elements(on().map(|lane| pools.places(lane).len()).sum())?;
        self.more_steps(on().map(|lane| new.length(lane)).sum())?;
        let mut lengths = vec![0; active.len()];
        let mut filled = vec![0; active.len()];
        let mut places = Vec::new();
        let mut pieces: Vec<Piece<'_>> = Vec::new();
        let mut pasts = pools.pasts.clone();
        for lane in on() {
            let mut own = pools.places(lane).to_vec();
            let (old, begin, _) = pools.values.piece(lane);
            // What is in each place.
            let mut held: Vec<Option<Piece<'_>>> = vec![None; own.len()];
            for (k, place) in pools.filled(lane).enumerate() {
                held[place] = Some((old, begin + k, 1));
            }
            let empty = (0..own.len()).filter(|&place| !own[place].filled);
            let mut empty: VecDeque<usize> = empty.collect();
            let mut oldest: Vec<usize> = pools.filled(lane).collect();
            oldest.sort_unstable_by_key(|&place| own[place].since);
            let mut oldest = VecDeque::from(oldest);
            let (from, begin, length) = new.piece(lane);
            for k in begin..begin + length {
                let next = match empty.pop_front() {
                    None if pools.kinds[lane].ring => oldest.pop_front(),
                    next => next,
                };
                let Some(place) = next else {
                    break;
                };
                held[place] = Some((from, k, 1));
                oldest.push_back(place);
                pasts[lane].fill(&mut own[place], place);
            }
            lengths[lane] = own.len();
            filled[lane] = held.iter().flatten().count();
            pieces.extend(held.into_iter().flatten());
            places.append(&mut own);
        }
        let values = Lists::of_lengths(filled, Data::joined(&pieces));
        Ok(pools_of(
            lengths,
            places,
            values,
            pools.kinds.clone(),
            pasts,
        ))
    }
}

/// What a `prev` reads of these pools: a place that a swap has brought holds what the start value has there, and is
/// filled after the others (SWAP-32); where that has nothing there, the place is empty (SWAP-55).
pub(super) fn begun(pools: &Pools, start: &Pools, active: &[bool]) -> Pools {
    let (mut lengths, mut filled) = (vec![0; active.len()], vec![0; active.len()]);
    let (mut places, mut pieces) = (Vec::new(), Vec::new());
    let mut pasts = pools.pasts.clone();
    for lane in (0..active.len()).filter(|&lane| active[lane]) {
        let from = places.len();
        places.extend_from_slice(pools.places(lane));
        let own = &mut places[from..];
        let ((old, old_from, _), (new, new_from, _)) =
            (pools.values.piece(lane), start.values.piece(lane));
        let (mut olds, mut news) = (old_from.., new_from..);
        for (k, (place, first)) in own.iter_mut().zip(start.places(lane)).enumerate() {
            let (kept, begun) = (
                place.filled.then(|| olds.next()).flatten(),
                first.filled.then(|| news.next()).flatten(),
            );
            if let Some(k) = kept {
                pieces.push((old, k, 1));
            }
            if !place.awaits {
                continue;
            }
            place.awaits = false;
            if let Some(value) = begun {
                pieces.push((new, value, 1));
                pasts[lane].fill(place, k);
            }
        }
        lengths[lane] = own.len();
        filled[lane] = own.iter().filter(|place| place.filled).count();
    }
    let values = Lists::of_lengths(filled, Data::joined(&pieces));
    pools_of(lengths, places, values, pools.kinds.clone(), pasts)
}

impl Walk<'_, '_, '_> {
    /// An aggregate over the list of each lane, as [`aggregate`] and [`aggregate_of_vectors`] give it.
    pub(super) fn aggregate(
        &self,
        id: usize,
        of: Operation,
        over: (&[(usize, usize)], &Data),
        active: &[bool],
    ) -> Result<Data, &'static str> {
        let kinds = self.kinds_of(id, of, over.1)?;
        Ok(over_lists(of, over, active, kinds))
    }

    /// Whether it is one over `Float`s, and over which vectors, where it is over these elements.
    pub(super) fn kinds_of(
        &self,
        id: usize,
        of: Operation,
        elements: &Data,
    ) -> Result<(bool, Option<Vector>), &'static str> {
        let mut float = self.typed.floats[id];
        let mut vector = self.typed.vectors.get(&id).copied();
        // How many elements there are does not hang on what they are.
        if of != Operation::Count && self.typed.open_aggregates.contains(&id) {
            match (elements, elements.kind()) {
                (_, Some(Kind::Float)) => float = true,
                (_, Some(Kind::Int)) => {}
                (Data::Record(of), _) if of.names().of == Of::Vector => {
                    vector = Vector::named(&of.names().name);
                }
                _ => return Err(HOLES),
            }
        }
        Ok((float, vector))
    }
}

/// An aggregate over the list of each lane, as [`aggregate`] and [`aggregate_of_vectors`] give it: of `Float`s or not, or of
/// these vectors.
pub(super) fn over_lists(
    of: Operation,
    over: (&[(usize, usize)], &Data),
    active: &[bool],
    (float, vector): (bool, Option<Vector>),
) -> Data {
    match vector {
        Some(vector) => aggregate_of_vectors(of, over, active, vector),
        None => aggregate(of, over, active, float),
    }
}

/// `sum` or `mean` over vectors: for each component by itself (COLL-71), over an empty list 0 in each
/// (COLL-72).
fn aggregate_of_vectors(
    of: Operation,
    (spans, elements): (&[(usize, usize)], &Data),
    active: &[bool],
    vector: Vector,
) -> Data {
    let components = (0..vector.count).map(|k| {
        let elements = match elements {
            Data::Record(_) => &elements.fields()[k],
            nothing => nothing,
        };
        aggregate(of, (spans, elements), active, !vector.of_int)
    });
    Data::record(&vector.names(), components.collect(), active.len())
}

/// An aggregate over the list of each lane, which lies there among these elements (COLL-46). Over an
/// empty list `sum` and `count` give 0, `any` false and `all` true (COLL-50); what the others give there
/// has no meaning.
fn aggregate(
    of: Operation,
    (spans, elements): (&[(usize, usize)], &Data),
    active: &[bool],
    float: bool,
) -> Data {
    // They may be the texels of a raster, of which nobody needs to know more than how many there are.
    let elements = match of {
        Operation::Count => elements,
        _ => elements.here(),
    };
    let lanes = 0..active.len();
    let on = |lane: usize| match active[lane] {
        true => spans[lane],
        false => (0, 0),
    };
    let bools = |lane: usize| match (elements, on(lane)) {
        (_, (_, 0)) => &[][..],
        (Data::Bool(values), (begin, length)) => &values[begin..begin + length],
        _ => unreachable!("the checker gives the elements the type Bool"),
    };
    let ints = |lane: usize| match (elements, on(lane)) {
        (_, (_, 0)) => &[][..],
        (Data::Int(values), (begin, length)) => &values[begin..begin + length],
        _ => unreachable!("the checker gives the elements the type Int"),
    };
    let floats = |lane: usize| match (elements, on(lane)) {
        (_, (_, 0)) => &[][..],
        (Data::Float(values), (begin, length)) => &values[begin..begin + length],
        _ => unreachable!("the checker gives the elements the type Float"),
    };
    match of {
        Operation::Count => Data::Int(
            lanes
                .map(|lane| i32::try_from(on(lane).1).expect("far fewer elements"))
                .collect(),
        ),
        Operation::Any => Data::Bool(lanes.map(|lane| bools(lane).contains(&true)).collect()),
        Operation::All => Data::Bool(lanes.map(|lane| !bools(lane).contains(&false)).collect()),
        // The first of those that are equal, and not NaN beside a number (COLL-77).
        Operation::MinOf if float => {
            let less = |a: f32, b: f32| if b < a || a.is_nan() { b } else { a };
            let least = |lane| tree(floats(lane), less);
            Data::Float(lanes.map(|lane| least(lane).unwrap_or(0.0)).collect())
        }
        Operation::MaxOf if float => {
            let more = |a: f32, b: f32| if b > a || a.is_nan() { b } else { a };
            let most = |lane| tree(floats(lane), more);
            Data::Float(lanes.map(|lane| most(lane).unwrap_or(0.0)).collect())
        }
        Operation::MinOf => {
            let least = |lane| ints(lane).iter().copied().min().unwrap_or(0);
            Data::Int(lanes.map(least).collect())
        }
        Operation::MaxOf => {
            let most = |lane| ints(lane).iter().copied().max().unwrap_or(0);
            Data::Int(lanes.map(most).collect())
        }
        Operation::Mean => {
            let sums = aggregate(Operation::Sum, (spans, elements), active, float);
            mean_of(sums, |lane| on(lane).1)
        }
        _ if float => {
            let sum = |lane| tree(floats(lane), |a, b| a + b).unwrap_or(0.0);
            Data::Float(lanes.map(sum).collect())
        }
        _ => {
            let sum = |lane| tree(ints(lane), arithmetic::add).unwrap_or(0);
            Data::Int(lanes.map(sum).collect())
        }
    }
}

/// The mean of so many elements in each lane, of numbers or of vectors component by component, from their sum (COLL-53).
pub(super) fn mean_of(sums: Data, many: impl Fn(usize) -> usize + Copy) -> Data {
    match sums {
        Data::Float(sums) => {
            let mean = |(lane, sum): (usize, &f32)| match many(lane) {
                0 => *sum,
                many => sum / many as f32,
            };
            Data::Float(sums.iter().enumerate().map(mean).collect())
        }
        Data::Int(sums) => {
            let mean = |(lane, sum): (usize, &i32)| match many(lane) {
                0 => *sum,
                many => {
                    let many = i32::try_from(many).expect("far fewer elements");
                    arithmetic::quotient(*sum, many)
                }
            };
            Data::Int(sums.iter().enumerate().map(mean).collect())
        }
        Data::Record(sums) => {
            let means = sums.fields().iter().map(|sums| mean_of(sums.clone(), many));
            let lanes = sums.fields()[0].len();
            Data::record(sums.names(), means.collect(), lanes)
        }
        _ => unreachable!("only numbers have a mean"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tree as COLL-52 says it: each level from the one below.
    fn level_by_level(mut level: Vec<u64>, combine: impl Fn(u64, u64) -> u64) -> Option<u64> {
        while level.len() > 1 {
            let pairs = level.chunks(2).map(|pair| match *pair {
                [a, b] => combine(a, b),
                _ => pair[0],
            });
            level = pairs.collect();
        }
        level.pop()
    }

    #[test]
    fn a_tree_is_the_one_of_its_levels() {
        // What comes of it says which values met, and in which order.
        let combine = |a: u64, b: u64| (a.rotate_left(7) ^ b).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let lengths = (0..1100).chain([4095, 4096, 4097, 65_535, 65_537, 100_000]);
        for length in lengths {
            let values: Vec<u64> = (1..=length).collect();
            assert_eq!(
                tree(&values, combine),
                level_by_level(values, combine),
                "{length}"
            );
        }
    }
}
