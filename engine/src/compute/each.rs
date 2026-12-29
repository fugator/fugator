//! `for-each` (`48-for-each`): its body once for each element, all elements at once.
//!
//! A `for-each` has one instance for each instance it stands in, with a lane for each element of
//! all the lanes there. Without state the lanes are the elements in their order, and the instance
//! is gone with the tick. With state an element keeps its lane as long as it lives, wherever it
//! stands in its collection: the instance knows for each lane which element it is, by the lane
//! around it, its key and its rank among those with the same key (EACH-28). An element ends once
//! the `for-each` runs and has it no more (EACH-16, EACH-18); its lane is free then, and a new
//! element takes it. Most often a tick has the elements of the one before: then nobody looks for
//! their lanes ([`Arranged`]).
//!
//! The key is computed before it is known which lane an element has, so it is computed apart, in
//! an instance for this one time with a lane for each element. It has no state (COLL-58).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::cells::{CaseName, Element, ElementKey, Key, Quick};
use super::collections::Loop;
use super::instances::{Callee, Context, Lanes, Types};
use super::kernel::NO_KERNEL;
use super::lacking::{Lacks, first_of_each};
use super::pooled::{Blocked, OnTheDevice, Otherwise};
use super::stands::unchanged;
use super::{Task, Walk, add, over};
use crate::Step;
use crate::column::{Column, Data, Extent, Lists, Mask, Pools};
use crate::part::FAULT;
use crate::port::Position;
use crate::row::Row;
use crate::scope::Role;

/// The elements that a `for-each` had when it ran last, each in its lane. As long as it has the same ones, the next
/// run takes them over.
#[derive(Clone)]
pub(super) struct Arranged {
    /// The lanes around it in which it ran.
    active: Mask,
    /// For each of them how many elements it had.
    lengths: Arc<[usize]>,
    /// For each element the lane around it, its key and its own lane.
    around: Arc<[usize]>,
    keys: Arc<[ElementKey]>,
    lanes: Arc<[usize]>,
    /// Whether each lane has the element of its place.
    pub(super) in_order: bool,
    /// For each lane the element in it, whether there is one, and the lane around that; without one these say nothing.
    element: Arc<[usize]>,
    on: Mask,
    seen: Lanes,
    /// What it went over, if those are lists, and what each binder had then, by the lanes of the elements.
    from: Vec<Arc<Column>>,
    pub(super) given: Vec<Arc<Column>>,
}

/// A `for-each` that has begun and is not computed yet.
pub(super) struct Each {
    /// For each lane around it how many elements it has.
    pub(super) lengths: Arc<[usize]>,
    /// For each element the lane around it, in the order of the elements.
    around: Arc<[usize]>,
    /// What each binder has, a lane for each element.
    pub(super) given: Vec<Data>,
    /// The pool it goes over, if it is one.
    pools: Option<Pools>,
    /// Over events where each of them stands among the messages, in each lane.
    events: Option<Vec<Vec<Position>>>,
    /// The lane of each element, once its key is known.
    pub(super) lanes: Option<Arc<[usize]>>,
    /// The key of each, from then on; none where it is its place ([`Each::keys`]).
    keys: Option<Arc<[ElementKey]>>,
    /// Where a device computes the body, or the blocks: what has been given.
    pub(super) device: Option<OnTheDevice>,
}

impl Each {
    /// How many elements it has in all lanes around it.
    pub(super) fn elements(&self) -> usize {
        self.around.len()
    }

    pub(super) fn is_over_events(&self) -> bool {
        self.events.is_some()
    }

    /// The key of each element. Without one of the program or of a pool it is its place in the collection (EACH-26).
    fn keys(&self) -> Arc<[ElementKey]> {
        let of_the_place = || {
            let mut keys = Vec::with_capacity(self.around.len());
            for &length in &*self.lengths {
                keys.extend((0..in_an_int(length)).map(ElementKey::Int));
            }
            keys.into()
        };
        self.keys.clone().unwrap_or_else(of_the_place)
    }

    /// For each of so many lanes, which element is in it, in the order of the elements.
    pub(super) fn order(&self, lanes: usize) -> Vec<usize> {
        let mut order = vec![0; lanes];
        let elements = self.lanes.iter().flat_map(|lanes| lanes.iter()).enumerate();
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
        let lanes = self.lanes.iter().flat_map(|lanes| lanes.iter());
        let keys = self.keys();
        for ((&lane, &around), key) in lanes.zip(&*self.around).zip(&*keys) {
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
                let of = Arc::clone(names);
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

/// Whether the keys that these values are ([`keys_of`]) are these.
fn are_the_keys(keys: &[ElementKey], values: &Data) -> bool {
    match values {
        Data::Int(values) => {
            let is_it = |(key, &value): (&ElementKey, &i32)| *key == ElementKey::Int(value);
            keys.len() == values.len() && keys.iter().zip(values).all(is_it)
        }
        _ => *keys == *keys_of(values),
    }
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

fn in_an_int(k: usize) -> i32 {
    i32::try_from(k).expect("far fewer elements")
}

/// The lane around each element, where so many of them are in each lane.
fn lanes_around(lengths: &[usize]) -> Vec<usize> {
    let mut around = Vec::with_capacity(lengths.iter().sum());
    for (lane, &length) in lengths.iter().enumerate() {
        around.resize(around.len() + length, lane);
    }
    around
}

/// The first so many elements of the list in each lane, one after another; behind the last one of a list comes its first
/// one again (EACH-10).
fn first_of(lists: &Lists, lengths: &[usize]) -> Data {
    let spans = || {
        lists
            .spans
            .iter()
            .zip(lengths)
            .filter(|&(_, &many)| many > 0)
    };
    // Mostly they already lie so.
    let mut behind = spans().next().map_or(0, |(&(begin, _), _)| begin);
    let first = behind;
    let lie_so = spans().all(|(&(begin, length), &many)| {
        let is_next = begin == behind && many <= length;
        behind += many;
        is_next
    });
    if lie_so && behind > first {
        return lists.of.part_of(first..behind).into_owned();
    }
    let elements =
        spans().flat_map(|(&(begin, length), &many)| (0..many).map(move |k| begin + k % length));
    lists.of.pick(&elements.collect::<Vec<usize>>())
}

/// Whether each element is in the lane of its place, and no other lane is there.
fn are_in_order(lanes: &[usize], many: usize) -> bool {
    lanes.len() == many && lanes.iter().enumerate().all(|(k, &lane)| k == lane)
}

fn lie_on_the_gpu(pools: &Pools) -> bool {
    pools.kinds.iter().any(|kind| kind.on_the_gpu)
}

impl<'t> Walk<'t, '_, '_> {
    /// Whether nothing asks for the elements of this `for-each` over these pools, if they are any, in a later
    /// tick. A swap does, and what stands in an element.
    fn is_stateless(&self, (instance, id): Key, pools: Option<&Pools>) -> bool {
        let frame = &self.frames[&instance];
        let on_the_gpu = pools.is_some_and(lie_on_the_gpu);
        let lets_stand = self.lets_stand
            && self.typed.stays.in_elements[id]
            && frame.lets_stand()
            && !on_the_gpu;
        self.has_no_state(id) && !lets_stand || frame.is_stateless()
    }

    /// Goes on without a `for-each` that has no value in any lane.
    pub(super) fn leaves_the_elements(&mut self, at: Key) {
        let Some(Loop::Each(each)) = self.loops.remove(&at) else {
            unreachable!("it has begun")
        };
        self.leaves_what_nobody_reads(at, each.pools.as_ref());
    }

    /// Forgets the instance of the elements where nothing asks for it again: without state. What stands in it does not
    /// need it, only its lanes.
    fn leaves_what_nobody_reads(&mut self, at: Key, pools: Option<&Pools>) {
        if self.is_stateless(at, pools) || self.has_no_state(at.1) {
            self.leave(at);
        }
    }

    /// Whether its elements hold nothing that a later tick or a swap asks for, but what stands.
    fn has_no_state(&self, id: usize) -> bool {
        !self.scoped.state_of_elements[id] && !self.cells.keeps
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
        if let Some(then) = self.goes_over_the_same(at, active) {
            self.more_elements(then.lanes.len())?;
            let each = Each {
                lengths: Arc::clone(&then.lengths),
                around: Arc::clone(&then.around),
                given: Vec::new(),
                pools: None,
                events: None,
                lanes: Some(Arc::clone(&then.lanes)),
                keys: Some(Arc::clone(&then.keys)),
                device: None,
            };
            self.begin_the_body(at, each, then, None)?;
            return Ok(true);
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
        let around = lanes_around(&lengths);
        let given = lists.iter().map(|lists| first_of(lists, &lengths));
        let mut given: Vec<Data> = given.collect();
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
        let keys: Option<Arc<[ElementKey]>> = match (&pools, &places) {
            (Some(pools), Some(places)) => Some(of_places(pools, places)),
            _ => None,
        };
        given.push(Data::Int(match places {
            Some(places) => places.into_iter().map(in_an_int).collect(),
            // The place of each element in its collection.
            None => {
                let mut index = Row::any(0, around.len());
                let mut rest = &mut index[..];
                for &length in &lengths {
                    let (here, behind) = rest.split_at_mut(length);
                    here.iter_mut().zip(0..).for_each(|(k, place)| *k = place);
                    rest = behind;
                }
                index
            }
        }));
        let mut each = Each {
            lengths: lengths.into(),
            around: around.into(),
            given,
            pools,
            events,
            lanes: None,
            keys: None,
            device: None,
        };
        match parts.key {
            Some(key) if !each.around.is_empty() => {
                let all = vec![true; each.around.len()];
                let columns = each.given.iter();
                let given = columns.map(|data| Column::new(data.clone(), all.clone()));
                let callee = self.element_of_each(at, Arc::clone(&each.around), true);
                self.enter((instance, key), callee, given.collect(), &all)?;
                self.loops.insert(at, Loop::Each(each));
            }
            // Without a key the index is the key (EACH-26).
            _ => {
                let then = self.lie_the_same(at, &each, active);
                let then = then.filter(|then| match &keys {
                    Some(keys) => then.keys == *keys,
                    None => each.pools.is_none(),
                });
                if let Some(then) = then {
                    self.take_the_lanes(at, each, then)?;
                    return Ok(true);
                }
                each.keys = keys;
                self.give_lanes(at, each, active)?;
            }
        }
        Ok(true)
    }

    /// The elements of the last run, if it had as many in the same lanes.
    fn lie_the_same(&self, at: Key, each: &Each, active: &[bool]) -> Option<Arranged> {
        let then = self.cells.arranged.get(&self.cells.called_at(at)?)?;
        let is_same = then.active[..] == *active && then.lengths == each.lengths;
        is_same.then(|| then.clone())
    }

    /// The elements of the last run, if it went over the same lists and their keys say nothing else.
    fn goes_over_the_same(&self, at: Key, active: &[bool]) -> Option<Arranged> {
        let (instance, id) = at;
        let then = self.cells.arranged.get(&self.cells.called_at(at)?)?;
        if then.from.is_empty() || then.active[..] != *active || !self.typed.stays.keys[id] {
            return None;
        }
        let lanes = (0..active.len()).filter(|&lane| active[lane]);
        let lanes: Vec<[usize; 2]> = lanes.map(|lane| [lane, lane]).collect();
        let mut pairs = then.from.iter().zip(self.each(id).pairs);
        let is_same = pairs.all(|(then, &(_, k))| {
            let now = self.frames[&instance].shared(k).expect("computed before");
            Arc::ptr_eq(then, now) || !unchanged(&then.data, &now.data, &lanes).contains(&false)
        });
        is_same.then(|| then.clone())
    }

    /// What it goes over in this tick, if those are lists.
    fn lists_of(&self, (instance, id): Key) -> Vec<Arc<Column>> {
        let frame = &self.frames[&instance];
        let pairs = self.each(id).pairs.iter();
        let from = pairs.map(|&(_, k)| Arc::clone(frame.shared(k).expect("computed before")));
        let from: Vec<Arc<Column>> = from.collect();
        match from.iter().all(|of| matches!(of.data, Data::List(_))) {
            true => from,
            false => Vec::new(),
        }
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
        let callee = self.inner(place);
        if !self.has((callee, key), &vec![true; self.frames[&callee].lanes()]) {
            return Ok(());
        }
        let keys = self.computed((callee, key));
        let text = keys.data.text();
        let Some(Loop::Each(each)) = self.loops.get(&at) else {
            unreachable!("it is there")
        };
        let then = self.lie_the_same(at, each, active);
        let then = then.filter(|then| are_the_keys(&then.keys, &keys.data));
        let keys = match &then {
            Some(then) => Arc::clone(&then.keys),
            None => keys_of(&keys.data).into(),
        };
        self.more_steps(text)?;
        self.leave(place);
        let Some(Loop::Each(mut each)) = self.loops.remove(&at) else {
            unreachable!("it is there")
        };
        each.keys = Some(keys);
        match then {
            Some(then) => self.take_the_lanes(at, each, then),
            None => self.give_lanes(at, each, active),
        }
    }

    /// What the instance for elements sees around it: for each of its lanes, that of the instance
    /// the `for-each` stands in, and the context there.
    fn element_of_each(&self, (instance, id): Key, around: Lanes, stateless: bool) -> Callee {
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
            name: None,
            owed: Vec::new(),
        }
    }

    /// Gives each element its lane, takes away the state of those that are gone, and begins the
    /// body.
    fn give_lanes(&mut self, at: Key, mut each: Each, active: &[bool]) -> Result<(), &'static str> {
        let (_, id) = at;
        let given = std::mem::take(&mut each.given);
        let stateless = self.is_stateless(at, each.pools.as_ref());
        let ranked = !stateless || self.scoped.makes_ids;
        // Only a key that the program gives can be there twice.
        let has_a_key = self.each(id).key.is_some();
        let keys = ranked.then(|| each.keys());
        let elements_there = match &keys {
            Some(keys) => elements_of(&each.around, keys, has_a_key),
            None => Vec::new(),
        };
        let on_the_gpu = each.pools.as_ref().is_some_and(lie_on_the_gpu);
        if on_the_gpu && self.typed.stays.sends[id] {
            // It is wrong (GPU-36), but the model finds that only where nothing else could be meant (FIND-17, #1016).
            return Err(FAULT);
        }
        let on_the_device = self.turn.by.is_a_device() && on_the_gpu;
        if stateless {
            let elements = each.around.len();
            each.given = given;
            each.lanes = Some((0..elements).collect());
            if on_the_device {
                each.device = Some(OnTheDevice::of(vec![false; elements]));
            }
            if on_the_device || elements == 0 {
                return self.with_the_device(at, each);
            }
            let otherwise = Otherwise::Stateless(elements_there);
            return match self.comes_as_a_kernel(at, &each) {
                true => self.with_the_blocks(at, each, vec![false; elements], otherwise),
                false => self.with_the_walk(at, each, otherwise),
            };
        }
        let inner = self.cells.instance(at);
        if self.cells.are_untold(inner) {
            return Err(NO_KERNEL);
        }
        let (lanes, new) = match self.has_no_state(id) {
            true => self.cells.only_elements_of(inner, elements_there),
            false => self.cells.elements_of(inner, elements_there, active),
        };
        if on_the_device {
            (each.given, each.device) = (given, Some(OnTheDevice::of(new)));
            each.lanes = Some(lanes.into());
            return self.with_the_device(at, each);
        }
        // For each lane the element that is in it; the others get a value of no meaning.
        let many = self.cells.elements[&inner].len();
        let mut element = vec![0; many];
        let mut on = vec![false; many];
        for (k, &lane) in lanes.iter().enumerate() {
            (element[lane], on[lane]) = (k, true);
        }
        let around = self.cells.elements[&inner].iter();
        let around = around.map(|of| of.as_ref().map_or(0, |of| of.around));
        let in_order = are_in_order(&lanes, many);
        let then = Arranged {
            in_order,
            active: active.into(),
            lengths: Arc::clone(&each.lengths),
            around: Arc::clone(&each.around),
            keys: keys.expect("elements with state have ranks"),
            lanes: lanes.into(),
            element: element.into(),
            on: on.into(),
            seen: around.collect(),
            from: Vec::new(),
            given: Vec::new(),
        };
        each.given = given;
        self.begin_with(at, each, then, Some(new))
    }

    /// Its elements are those of the last run, and each keeps its lane; what their binders have can be something else.
    fn take_the_lanes(&mut self, at: Key, each: Each, then: Arranged) -> Result<(), &'static str> {
        self.begin_with(at, each, then, None)
    }

    /// Gives the elements, which have their lanes, the values of their binders, and begins the body.
    fn begin_with(
        &mut self,
        at: Key,
        mut each: Each,
        mut arranged: Arranged,
        new: Option<Vec<bool>>,
    ) -> Result<(), &'static str> {
        let given = std::mem::take(&mut each.given);
        let given = given.iter().filter(|_| !arranged.lanes.is_empty());
        let given = given.map(|data| match arranged.in_order {
            true => data.clone(),
            false => data.pick(&arranged.element),
        });
        let given = given.map(|data| Arc::new(Column::new(data, arranged.on.to_vec())));
        arranged.given = given.collect();
        arranged.from = self.lists_of(at);
        each.lanes = Some(Arc::clone(&arranged.lanes));
        self.begin_the_body(at, each, arranged, new)
    }

    /// Begins the body for the elements in these lanes, of which these are new.
    fn begin_the_body(
        &mut self,
        at: Key,
        each: Each,
        arranged: Arranged,
        new: Option<Vec<bool>>,
    ) -> Result<(), &'static str> {
        if !self.comes_as_a_kernel(at, &each) {
            return self.walk_the_lanes(at, each, arranged, new);
        }
        if self.lets_stand {
            let inner = self.cells.instance(at);
            self.cells.arranged.insert(inner, arranged.clone());
        }
        let of_each = new.clone();
        let of_each = of_each.unwrap_or_else(|| vec![false; arranged.on.len()]);
        let otherwise = Otherwise::Arranged(arranged, new);
        self.with_the_blocks(at, each, of_each, otherwise)
    }

    /// Lets the blocks compute the body for these elements, of which these are new, or else the walk.
    fn with_the_blocks(
        &mut self,
        at: Key,
        mut each: Each,
        new: Vec<bool>,
        otherwise: Otherwise,
    ) -> Result<(), &'static str> {
        let elements = u32::try_from(each.around.len()).unwrap_or(u32::MAX);
        let to_look_at = self.parts_for(Extent::of(&[elements, 1]));
        let is_on_the_gpu =
            self.is_on_the_gpu(at) || each.pools.as_ref().is_some_and(lie_on_the_gpu);
        let blocked = Blocked::of(otherwise, to_look_at, is_on_the_gpu);
        each.device = Some(OnTheDevice::in_blocks(new, blocked));
        self.with_the_device(at, each)
    }

    /// Lets the walk compute the body.
    fn with_the_walk(
        &mut self,
        at: Key,
        mut each: Each,
        otherwise: Otherwise,
    ) -> Result<(), &'static str> {
        each.device = None;
        match otherwise {
            Otherwise::Stateless(elements) => self.walk_without_state(at, each, elements),
            Otherwise::Arranged(of, new) => self.walk_the_lanes(at, each, of, new),
        }
    }

    /// Begins the body for elements without state, each in the lane of its place.
    fn walk_without_state(
        &mut self,
        at: Key,
        mut each: Each,
        elements: Vec<Element>,
    ) -> Result<(), &'static str> {
        let all = vec![true; each.around.len()];
        let given = std::mem::take(&mut each.given).into_iter();
        let given = given.map(|data| Column::new(data, all.clone()));
        let callee = self.element_of_each(at, Arc::clone(&each.around), true);
        self.enter(at, callee, given.collect(), &all)?;
        if each.pools.as_ref().is_some_and(lie_on_the_gpu) {
            self.calls_on_the_gpu(at);
        }
        let inner = self.inner(at);
        let frame = self.frames.get_mut(&inner).expect("just made");
        frame.for_ids = elements;
        self.loops.insert(at, Loop::Each(each));
        Ok(())
    }

    /// Begins the body for the elements in these lanes, of which these are new.
    fn walk_the_lanes(
        &mut self,
        at: Key,
        each: Each,
        arranged: Arranged,
        new: Option<Vec<bool>>,
    ) -> Result<(), &'static str> {
        let (_, id) = at;
        let inner = self.cells.instance(at);
        self.grow(inner, arranged.on.len())?;
        if !arranged.lanes.is_empty() {
            let callee = self.element_of_each(at, Arc::clone(&arranged.seen), false);
            self.enter(at, callee, arranged.given.clone(), &arranged.on)?;
            if each.pools.as_ref().is_some_and(lie_on_the_gpu) {
                self.calls_on_the_gpu(at);
            }
            // The body is a context, which a new element enters (EACH-14).
            let body = (inner, self.each(id).body[0]);
            let new = new.unwrap_or_else(|| vec![false; arranged.on.len()]);
            add(self.entering.entry(body).or_default(), &new);
        }
        if self.lets_stand && each.events.is_none() {
            self.cells.arranged.insert(inner, arranged);
        }
        self.loops.insert(at, Loop::Each(each));
        Ok(())
    }

    /// Goes on with the kernels of the body, if a device computes it, or the blocks.
    fn with_the_device(&mut self, at: Key, mut each: Each) -> Result<(), &'static str> {
        match &each.device {
            None => {}
            Some(device) if device.is_in_blocks() => {
                if let Some(otherwise) = self.go_on_in_blocks(at, &mut each)? {
                    return self.with_the_walk(at, each, otherwise);
                }
            }
            Some(_) => self.go_on_the_device(at, &mut each)?,
        }
        self.loops.insert(at, Loop::Each(each));
        Ok(())
    }

    /// Where something from outside that the blocks need has no value, the walk computes the body in their place, as not each
    /// element may need it (FAIL-02). Whether it does.
    pub(super) fn leaves_the_blocks(&mut self, at: Key) -> Result<bool, &'static str> {
        let has_blocks = |each: &Each| {
            let device = each.device.as_ref().filter(|of| of.is_in_blocks());
            device.is_some_and(|of| !self.are_all_there(&of.outside))
        };
        if !matches!(self.loops.get(&at), Some(Loop::Each(each)) if has_blocks(each)) {
            return Ok(false);
        }
        let Some(Loop::Each(mut each)) = self.loops.remove(&at) else {
            unreachable!("it has begun")
        };
        let device = each.device.take().expect("the blocks compute it");
        self.gives_up_the_blocks(at, each.elements());
        self.with_the_walk(at, each, device.otherwise())?;
        Ok(true)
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
            let why = self.frames[&self.inner(place)].lacks(key);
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
        let body = self.called(at).map(|callee| self.result_of(callee));
        let lacks = body.and_then(|(callee, node)| self.frames[&callee].lacks(node));
        let Some(lacks) = lacks else {
            return Ok(vec![None; lanes]);
        };
        // Those of a lane that has no value already say nothing more.
        let why = of_the_elements.iter().zip(&*each.around);
        let why = why.map(|(&element, &lane)| lacks[element].clone().filter(|_| active[lane]));
        Ok(first_of_each(why.collect(), &each.around, lanes))
    }

    pub(super) fn needs_of_each(&self, at: Key, active: &Mask) -> Vec<Task> {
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
                let callee = self.inner((instance, key));
                let all = vec![true; self.frames[&callee].lanes()].into();
                Task::each(callee, [key], &all)
            }
            Some(Loop::Each(Each {
                lanes: Some(lanes), ..
            })) if !lanes.is_empty() => {
                let callee = self.inner(at);
                let mut on = vec![false; self.frames[&callee].lanes()];
                for &lane in lanes.iter() {
                    on[lane] = true;
                }
                Task::each(callee, parts.body.iter().copied(), &on.into())
            }
            Some(_) => Vec::new(),
        }
    }

    /// What the body gives for each element, in their order (EACH-02, EACH-05): a list, or over a
    /// pool one with the same places filled, and over events events (EACH-03).
    pub(super) fn compute_each(&mut self, at: Key, active: Mask) -> Result<Column, &'static str> {
        let (_, id) = at;
        let Some(Loop::Each(mut each)) = self.loops.remove(&at) else {
            unreachable!("it has begun")
        };
        let mut lanes = each.lanes.take().expect("the elements have their lanes");
        // The elements of a lane that has no value (EACH-37).
        if self.lacks_any {
            let around = lanes.iter().zip(&*each.around);
            let there = around.filter(|&(_, &lane)| active[lane]);
            lanes = there.map(|(&element, _)| element).collect();
            let lengths = each.lengths.iter().zip(&*active);
            each.lengths = lengths.map(|(&n, &on)| if on { n } else { 0 }).collect();
        }
        let of = match each.device {
            Some(device) => device.values(),
            None if lanes.is_empty() => Data::joined(&[]),
            None => {
                let body = self.value_of_body(self.inner(at), self.each(id).body);
                match are_in_order(&lanes, body.data.len()) {
                    true => body.data.clone(),
                    false => body.data.pick(&lanes),
                }
            }
        };
        let events = each.events;
        if events.is_some() {
            of.bring_in(&vec![true; of.len()])?;
        }
        let units = self.typed.units.contains(&id);
        self.leaves_what_nobody_reads(at, each.pools.as_ref());
        if events.is_some() {
            // Each event has a copy of its text.
            self.more_elements(of.text())?;
        }
        let values = Lists::of_lengths(each.lengths.iter().copied(), of);
        let data = match (each.pools, events) {
            // The effects are what the body does (EFFECT-05).
            _ if units => Data::Unit(vec![(); active.len()]),
            (Some(pools), _) => Data::Pool(Pools { values, ..pools }),
            (_, None) => Data::List(values),
            (_, Some(at)) => values.as_events(at),
        };
        Ok(Column::new(data, active))
    }
}
