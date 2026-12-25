//! `for-each` (`48-for-each`): its body once for each element, all elements at once.
//!
//! A `for-each` has one instance for each instance it stands in, with a lane for each element of
//! all the lanes there. Without state the lanes are the elements in their order, and the instance
//! is gone with the tick. With state an element keeps its lane as long as it lives, wherever it
//! stands in its collection: the instance knows for each lane which element it is, by the lane
//! around it, its key and its rank among those with the same key (EACH-28). An element ends once
//! the `for-each` runs and has it no more (EACH-16, EACH-18); its lane is free then, and a new
//! element takes it.
//!
//! The key is computed before it is known which lane an element has, so it is computed apart, in
//! an instance for this one time with a lane for each element. It has no state (COLL-58).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::cells::{CaseName, Element, ElementKey, Key, Quick};
use super::collections::Loop;
use super::instances::{Callee, Context, Lanes, Types};
use super::kernel::NO_KERNEL;
use super::lacking::{Lacks, first_of_each};
use super::pooled::OnTheDevice;
use super::{Task, Walk, add, over};
use crate::column::{Column, Data, Lists, Pools};
use crate::port::Position;
use crate::scope::Role;
use crate::{Events, Step};

/// A `for-each` that has begun and is not computed yet.
pub(super) struct Each {
    /// For each lane around it how many elements it has.
    pub(super) lengths: Vec<usize>,
    /// For each element the lane around it, in the order of the elements.
    around: Vec<usize>,
    /// What each binder has, a lane for each element.
    pub(super) given: Vec<Data>,
    /// The pool it goes over, if it is one.
    pools: Option<Pools>,
    /// Over events where each of them stands among the messages, in each lane.
    events: Option<Vec<Vec<Position>>>,
    /// The lane of each element, once its key is known.
    pub(super) lanes: Option<Vec<usize>>,
    /// The key of each, from then on.
    keys: Vec<ElementKey>,
    /// Where a device computes the body: what it has given.
    pub(super) device: Option<OnTheDevice>,
}

impl Each {
    /// For each of so many lanes, which element is in it, in the order of the elements.
    pub(super) fn order(&self, lanes: usize) -> Vec<usize> {
        let mut order = vec![0; lanes];
        let elements = self.lanes.iter().flatten().enumerate();
        for (element, &lane) in elements {
            order[lane] = element;
        }
        order
    }

    /// The step to the element in each of so many lanes: its key and its rank among those with this key, as its
    /// state goes by them (EACH-12).
    pub(super) fn steps(&self, lanes: usize) -> Vec<Step> {
        let mut steps = vec![Step::At(0); lanes];
        let mut ranks: HashMap<(usize, &ElementKey), usize> = HashMap::new();
        let lanes = self.lanes.iter().flatten();
        for ((&lane, &around), key) in lanes.zip(&self.around).zip(&self.keys) {
            let next = ranks.entry((around, key)).or_default();
            steps[lane] = Step::Element(key.value(), *next);
            *next += 1;
        }
        steps
    }
}

/// The parts of a `for-each` that a tick computes.
struct Parts<'t> {
    pairs: &'t [(usize, usize)],
    key: Option<usize>,
    wrap: bool,
    body: &'t [usize],
}

/// The keys that these values are (EACH-21, EACH-24). The walk is as deep as enums lie in one
/// another.
pub(super) fn keys_of(values: &Data) -> Vec<ElementKey> {
    match values {
        Data::Int(keys) => keys.iter().map(|&k| ElementKey::Int(k)).collect(),
        Data::String(keys) => keys.iter().cloned().map(ElementKey::String).collect(),
        Data::Id(keys) => keys.iter().cloned().map(ElementKey::Id).collect(),
        Data::Case(_) => {
            let cases = values.cases().expect("the values of an enum");
            let names = values.names_of_cases();
            let names = names.expect("the values of an enum");
            let there: HashSet<usize> = cases.iter().copied().collect();
            let of = |case: usize| values.payload(case).1.iter().map(keys_of).collect();
            let payloads: HashMap<usize, Vec<Vec<ElementKey>>> =
                there.into_iter().map(|case| (case, of(case))).collect();
            let key = |(lane, &case): (usize, &usize)| {
                let parts = payloads[&case].iter().map(|part| part[lane].clone());
                let of = Rc::clone(names);
                ElementKey::Case(CaseName { of, case }, parts.collect())
            };
            cases.iter().enumerate().map(key).collect()
        }
        _ => unreachable!("the checker gives a key"),
    }
}

/// Whether the keys rise in each lane, so that no two of them are the same.
fn are_apart(around: &[usize], keys: &[ElementKey]) -> bool {
    let number = |key: &ElementKey| match key {
        ElementKey::Int(x) => Some(i64::from(*x)),
        ElementKey::Place(place, _) => Some(*place as i64),
        _ => None,
    };
    let mut before = None;
    around.iter().zip(keys).all(|(&around, key)| {
        let here = number(key).map(|key| (around, key));
        let rises = here.is_some() && before < here;
        before = here;
        rises
    })
}

/// The elements in these lanes with these keys, each with its rank among those with the same key (EACH-28),
/// where two can have one.
fn elements_of(around: &[usize], keys: &[ElementKey], can_be_twice: bool) -> Vec<Element> {
    let mut ranks: HashMap<(usize, &ElementKey), usize, Quick> = HashMap::default();
    let apart = !can_be_twice || are_apart(around, keys);
    let elements = around.iter().zip(keys).map(|(&around, key)| {
        let rank = match apart {
            true => 0,
            false => {
                let next = ranks.entry((around, key)).or_default();
                *next += 1;
                *next - 1
            }
        };
        Element {
            around,
            key: key.clone(),
            rank,
        }
    });
    elements.collect()
}

impl<'t> Walk<'t, '_, '_> {
    /// Whether nothing asks for the elements of this `for-each` in a later tick; a swap does.
    pub(super) fn is_stateless(&self, (instance, id): Key) -> bool {
        !self.scoped.state_of_elements[id] && !self.cells.keeps
            || self.frames[&instance].is_stateless()
    }

    fn each(&self, id: usize) -> Parts<'t> {
        match &self.scoped.roles[id] {
            Role::ForEach {
                pairs,
                key,
                wrap,
                body,
                ..
            } => Parts {
                pairs,
                key: *key,
                wrap: *wrap,
                body,
            },
            _ => unreachable!("the node is a for-each"),
        }
    }

    /// Once the collections are computed, the elements: up to the shortest, or as many as the first
    /// has, the others read in a circle (EACH-10).
    pub(super) fn begin_each(&mut self, at: Key, active: &[bool]) -> Result<bool, &'static str> {
        let (instance, id) = at;
        let parts = self.each(id);
        let missing = |&(_, k): &(usize, usize)| !self.has((instance, k), active);
        if parts.pairs.iter().any(missing) {
            return Ok(false);
        }
        let lists: Vec<Lists> = parts
            .pairs
            .iter()
            .map(|&(_, k)| self.elements_in((instance, k)))
            .collect();
        let (pools, events) = match &self.computed((instance, parts.pairs[0].1)).data {
            Data::Pool(pools) => (Some(pools.clone()), None),
            Data::Events(events) => (None, Some(events.iter().map(|of| of.at.clone()).collect())),
            _ => (None, None),
        };
        let length = |lane: usize| {
            let mut all = lists.iter().map(|lists| lists.length(lane));
            let first = lists[0].length(lane);
            match parts.wrap {
                true if all.any(|n| n == 0) => 0,
                true => first,
                false => all.min().unwrap_or(first),
            }
        };
        let lanes = active.iter().enumerate();
        let lengths: Vec<usize> = lanes.map(|(k, &a)| if a { length(k) } else { 0 }).collect();
        self.more_elements(lengths.iter().fold(0, |all, &n| all.saturating_add(n)))?;
        let lanes = lengths.iter().enumerate();
        let around: Vec<usize> = lanes.flat_map(|(lane, &n)| vec![lane; n]).collect();
        // The place of each element in its collection.
        let index: Vec<usize> = lengths.iter().flat_map(|&n| 0..n).collect();
        let mut given: Vec<Data> = lists
            .iter()
            .map(|lists| {
                let element = |(&lane, &k): (&usize, &usize)| {
                    let (begin, length) = lists.spans[lane];
                    begin + k % length
                };
                let elements: Vec<usize> = around.iter().zip(&index).map(element).collect();
                lists.of.pick(&elements)
            })
            .collect();
        // Over a pool the index is the number of the place (COLL-17), and the key is that place in
        // its generation (EACH-14).
        let places: Option<Vec<usize>> = pools.as_ref().map(|pools| {
            let on = (0..active.len()).filter(|&lane| active[lane]);
            on.flat_map(|lane| pools.filled(lane)).collect()
        });
        let of_places = |pools: &Pools, places: &[usize]| {
            let place = |(&lane, &place): (&usize, &usize)| {
                ElementKey::Place(place, pools.places(lane)[place].generation)
            };
            around.iter().zip(places).map(place).collect()
        };
        let keys: Option<Vec<ElementKey>> = match (&pools, &places) {
            (Some(pools), Some(places)) => Some(of_places(pools, places)),
            _ => None,
        };
        let index = places.unwrap_or(index).into_iter();
        let index = index.map(|k| i32::try_from(k).expect("far fewer elements"));
        given.push(Data::Int(index.collect()));
        let each = Each {
            lengths,
            around,
            given,
            pools,
            events,
            lanes: None,
            keys: Vec::new(),
            device: None,
        };
        match parts.key {
            Some(key) if !each.around.is_empty() => {
                let all = vec![true; each.around.len()];
                let columns = each.given.iter();
                let given = columns.map(|data| Column::new(data.clone(), all.clone()));
                let callee = self.element_of_each(at, each.around.iter().copied(), true);
                self.enter((instance, key), callee, given.collect(), &all)?;
                self.loops.insert(at, Loop::Each(each));
            }
            // Without a key the index is the key (EACH-26).
            _ => {
                let Some(Data::Int(index)) = each.given.last() else {
                    unreachable!("the index is an Int")
                };
                let of_the_index = || index.iter().map(|&k| ElementKey::Int(k)).collect();
                let keys = keys.unwrap_or_else(of_the_index);
                self.give_lanes(at, each, keys, active)?;
            }
        }
        Ok(true)
    }

    /// Goes on once the keys are computed.
    pub(super) fn advance_each(&mut self, at: Key, active: &[bool]) -> Result<(), &'static str> {
        if let Some(Loop::Each(Each {
            device: Some(_), ..
        })) = self.loops.get(&at)
        {
            let Some(Loop::Each(each)) = self.loops.remove(&at) else {
                unreachable!("it is there")
            };
            return self.with_the_device(at, each);
        }
        let (instance, id) = at;
        let (Some(key), Some(Loop::Each(Each { lanes: None, .. }))) =
            (self.each(id).key, self.loops.get(&at))
        else {
            return Ok(());
        };
        let place = (instance, key);
        let callee = self.called[&place];
        if !self.has((callee, key), &vec![true; self.frames[&callee].lanes()]) {
            return Ok(());
        }
        let keys = self.computed((callee, key));
        let text = keys.data.text();
        let keys = keys_of(&keys.data);
        self.more_steps(text)?;
        self.leave(place);
        let Some(Loop::Each(each)) = self.loops.remove(&at) else {
            unreachable!("it is there")
        };
        self.give_lanes(at, each, keys, active)
    }

    /// What the instance for elements sees around it: for each of its lanes, that of the instance
    /// the `for-each` stands in, and the context there.
    fn element_of_each(
        &self,
        (instance, id): Key,
        around: impl Iterator<Item = usize>,
        stateless: bool,
    ) -> Callee {
        let around: Lanes = around.collect();
        let frame = &self.frames[&instance];
        let there = |context: Option<&Context>| {
            context.map(|(key, lanes)| (*key, over(lanes, &around).into()))
        };
        Callee {
            base: id,
            types: Types::default(),
            stateless,
            branch: there(frame.branch()),
            reader: there(frame.reader()),
            slower: there(frame.slower()),
            around: Some((instance, around)),
        }
    }

    /// Gives each element its lane, takes away the state of those that are gone, and begins the
    /// body.
    fn give_lanes(
        &mut self,
        at: Key,
        mut each: Each,
        keys: Vec<ElementKey>,
        active: &[bool],
    ) -> Result<(), &'static str> {
        let (_, id) = at;
        let given = std::mem::take(&mut each.given);
        let stateless = self.is_stateless(at);
        let ranked = !stateless || self.scoped.makes_ids;
        // Only a key that the program gives can be there twice.
        let has_a_key = self.each(id).key.is_some();
        let elements_there = match ranked {
            true => elements_of(&each.around, &keys, has_a_key),
            false => Vec::new(),
        };
        let lie_there = |pools: &Pools| pools.kinds.iter().any(|kind| kind.on_the_gpu);
        let on_the_gpu = each.pools.as_ref().is_some_and(lie_there);
        let on_the_device = self.turn.by.is_a_device() && on_the_gpu;
        if stateless {
            let elements = each.around.len();
            if on_the_device {
                (each.given, each.device) = (given, Some(OnTheDevice::of(vec![false; elements])));
            } else if elements > 0 {
                let all = vec![true; elements];
                let given = given.into_iter().map(|data| Column::new(data, all.clone()));
                let callee = self.element_of_each(at, each.around.iter().copied(), true);
                self.enter(at, callee, given.collect(), &all)?;
                if on_the_gpu {
                    self.calls_on_the_gpu(at)?;
                }
                let inner = self.called[&at];
                let frame = self.frames.get_mut(&inner).expect("just made");
                frame.for_ids = elements_there;
            }
            each.lanes = Some((0..elements).collect());
            each.keys = keys;
            return self.with_the_device(at, each);
        }
        let inner = self.cells.instance(at);
        if self.cells.are_untold(inner) {
            return Err(NO_KERNEL);
        }
        let (lanes, new) = self.cells.elements_of(inner, elements_there, active);
        if on_the_device {
            (each.given, each.device) = (given, Some(OnTheDevice::of(new)));
            each.lanes = Some(lanes);
            each.keys = keys;
            return self.with_the_device(at, each);
        }
        let many = self.cells.elements[&inner].len();
        self.grow(inner, many)?;
        if !lanes.is_empty() {
            // For each lane the element that is in it; the others get a value of no meaning.
            let mut element = vec![0; many];
            let mut on = vec![false; many];
            for (k, &lane) in lanes.iter().enumerate() {
                (element[lane], on[lane]) = (k, true);
            }
            let given = given.iter();
            let given = given.map(|data| Column::new(data.pick(&element), on.clone()));
            let around = self.cells.elements[&inner].iter();
            let around: Vec<usize> = around
                .map(|of| of.as_ref().map_or(0, |of| of.around))
                .collect();
            let callee = self.element_of_each(at, around.into_iter(), false);
            self.enter(at, callee, given.collect(), &on)?;
            if on_the_gpu {
                self.calls_on_the_gpu(at)?;
            }
            // The body is a context, which a new element enters (EACH-14).
            let body = (inner, self.each(id).body[0]);
            add(self.entering.entry(body).or_default(), &new);
        }
        each.lanes = Some(lanes);
        each.keys = keys;
        self.loops.insert(at, Loop::Each(each));
        Ok(())
    }

    /// Goes on with the kernels of the body, if a device computes it.
    fn with_the_device(&mut self, at: Key, mut each: Each) -> Result<(), &'static str> {
        if each.device.is_some() {
            self.go_on_the_device(at, &mut each)?;
        }
        self.loops.insert(at, Loop::Each(each));
        Ok(())
    }

    /// Why this `for-each` has no value in each lane in which it has begun, where a key or what the body gives for an
    /// element lacks one: by the first of its elements that does (FAIL-20, EACH-37). Where a key does, no body runs.
    pub(super) fn lacks_in_each(
        &mut self,
        at: Key,
        active: &[bool],
    ) -> Result<Lacks, &'static str> {
        let (instance, id) = at;
        let Some(Loop::Each(each)) = self.loops.get(&at) else {
            unreachable!("it has begun")
        };
        let lanes = active.len();
        if let Some(device) = &each.device {
            return match self.are_all_there(&device.outside) {
                true => Ok(vec![None; lanes]),
                false => Err(NO_KERNEL),
            };
        }
        let Some(of_the_elements) = &each.lanes else {
            let key = self.each(id).key.expect("only a key is still to compute");
            let place = (instance, key);
            let why = self.frames[&self.called[&place]].lacks(key);
            let why = why.map_or_else(
                || vec![None; lanes],
                |why| first_of_each(why.clone(), &each.around, lanes),
            );
            if why.iter().any(Option::is_some) {
                self.leave(place);
                self.begins_anew(at);
            }
            return Ok(why);
        };
        let body = self.called.get(&at).map(|&callee| self.result_of(callee));
        let lacks = body.and_then(|(callee, node)| self.frames[&callee].lacks(node));
        let Some(lacks) = lacks else {
            return Ok(vec![None; lanes]);
        };
        // Those of a lane that has no value already say nothing more.
        let why = of_the_elements.iter().zip(&each.around);
        let why = why.map(|(&element, &lane)| lacks[element].clone().filter(|_| active[lane]));
        Ok(first_of_each(why.collect(), &each.around, lanes))
    }

    pub(super) fn needs_of_each(&self, at: Key, active: &[bool]) -> Vec<Task> {
        let (instance, id) = at;
        let parts = self.each(id);
        match self.loops.get(&at) {
            None => {
                let collections = parts.pairs.iter().map(|&(_, k)| k);
                Task::each(instance, collections, active)
            }
            Some(Loop::Each(Each {
                device: Some(device),
                ..
            })) => device.outside.clone(),
            Some(Loop::Each(Each { lanes: None, .. })) => {
                let key = parts.key.expect("only a key is still to compute");
                let callee = self.called[&(instance, key)];
                let all = vec![true; self.frames[&callee].lanes()];
                Task::each(callee, [key], &all)
            }
            Some(Loop::Each(Each {
                lanes: Some(lanes), ..
            })) if !lanes.is_empty() => {
                let callee = self.called[&at];
                let mut on = vec![false; self.frames[&callee].lanes()];
                for &lane in lanes {
                    on[lane] = true;
                }
                Task::each(callee, parts.body.iter().copied(), &on)
            }
            Some(_) => Vec::new(),
        }
    }

    /// What the body gives for each element, in their order (EACH-02, EACH-05): a list, or over a
    /// pool one with the same places filled, and over events events (EACH-03).
    pub(super) fn compute_each(
        &mut self,
        at: Key,
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let (_, id) = at;
        let Some(Loop::Each(mut each)) = self.loops.remove(&at) else {
            unreachable!("it has begun")
        };
        let mut lanes = each.lanes.take().expect("the elements have their lanes");
        // The elements of a lane that has no value (EACH-37).
        if self.lacks_any {
            let mut around = each.around.iter();
            lanes.retain(|_| around.next().is_some_and(|&lane| active[lane]));
            for (length, _) in each.lengths.iter_mut().zip(&active).filter(|(_, on)| !**on) {
                *length = 0;
            }
        }
        let of = match &each.device {
            Some(device) => device.values(),
            None if lanes.is_empty() => Data::joined(&[]),
            None => {
                let body = self.value_of_body(self.called[&at], self.each(id).body);
                body.data.pick(&lanes)
            }
        };
        let events = each.events;
        if events.is_some() {
            of.bring_in(&vec![true; of.len()])?;
        }
        let units = self.typed.units.contains(&id);
        // Without state nothing asks for this instance again.
        if self.is_stateless(at) {
            self.leave(at);
        }
        if events.is_some() {
            // Each event has a copy of its text.
            self.more_elements(of.text())?;
        }
        let values = Lists::of_lengths(each.lengths, of);
        let data = match (each.pools, events) {
            // The effects are what the body does (EFFECT-05).
            _ if units => Data::Unit(vec![(); active.len()]),
            (Some(pools), _) => Data::Pool(Pools { values, ..pools }),
            (_, None) => Data::List(values),
            (_, Some(at)) => {
                let of_a_lane = |(lane, mut at): (usize, Vec<Position>)| {
                    let (of, begin, length) = values.piece(lane);
                    at.truncate(length);
                    let values = (begin..begin + length).map(|k| of.value(k)).collect();
                    Events { values, at }
                };
                Data::Events(at.into_iter().enumerate().map(of_a_lane).collect())
            }
        };
        Ok(Column::new(data, active))
    }
}
