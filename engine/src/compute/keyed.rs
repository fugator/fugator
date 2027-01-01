//! The elements of a `for-each` that hints for a swap name by their keys (SWAP-42). For the swap each has an instance of
//! its own beside that of the others: one like that of a call, in whose lanes it lies then. So something can go from one
//! element to another, or out of all of them, without a change of its lane. Once all has found its place the elements of a
//! `for-each` come together again.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Range;
use std::sync::Arc;

use super::cells::{Automaton, Cells, Computed, Element, ElementKey, Fading, Key, Retained};
use super::instances::TOP;
use super::renew::OUTERMOST;
use crate::column::Column;

/// The elements that are alone in an instance.
#[derive(Clone)]
pub(super) struct Alone {
    /// How many nodes the version has. A way to the instance of the element with the first of the keys leads through the
    /// node of its `for-each` and so many more, to that with the second one through twice as many more.
    nodes: usize,
    /// None for one that no element can have.
    keys: Arc<[Option<ElementKey>]>,
    /// Of each such instance the number of its key, and in which lanes there is such an element.
    of: BTreeMap<usize, (usize, Vec<bool>)>,
}

/// Where the lanes of an instance go in another layout: to which instance there, and each to which of its lanes.
struct Link {
    /// The number of the link of the instance around it.
    around: Option<usize>,
    from: usize,
    to: usize,
    lanes: Vec<Option<usize>>,
}

impl Link {
    /// The one from which all others lead on.
    fn of_the_top() -> Link {
        Link {
            around: None,
            from: TOP,
            to: TOP,
            lanes: vec![Some(0)],
        }
    }

    /// Whether each lane stays where it is.
    fn is_the_same(&self) -> bool {
        (self.lanes.iter().enumerate()).all(|(lane, &to)| to == Some(lane))
    }

    /// Each lane there with the one here that it is, or with this one, behind the last that holds something, where it is none
    /// of them: an element that has come has a lane, too, but nothing lies there yet.
    fn lanes_there(&self, free: usize) -> Vec<usize> {
        let many = self.lanes.iter().flatten().max().map_or(0, |last| last + 1);
        let mut out = vec![free; many];
        for (lane, to) in self.lanes.iter().enumerate() {
            if let &Some(to) = to {
                out[to] = lane.min(free);
            }
        }
        out
    }

    /// Whether any of these lanes goes anywhere.
    fn is_any(&self, lanes: &[bool]) -> bool {
        let mut lanes = lanes.iter().zip(&self.lanes);
        lanes.any(|(&holds, to)| holds && to.is_some())
    }

    /// What lies in the lanes of another column comes to its lanes there.
    fn joins(&self, cell: &mut Option<Column>, of: &Column) {
        if self.is_any(&of.active) {
            let free = of.active.len();
            let mut more = of.clone();
            more.grow(free + 1);
            Column::keep(cell, more.over(&self.lanes_there(free)));
        }
    }

    fn list<T: Clone + Default>(&self, there: &mut Vec<T>, of: &[T]) {
        for (value, to) in of.iter().zip(&self.lanes) {
            if let &Some(to) = to {
                if there.len() <= to {
                    there.resize(to + 1, T::default());
                }
                there[to] = value.clone();
            }
        }
    }
}

impl Alone {
    pub(super) fn with(keys: &Arc<[Option<ElementKey>]>, nodes: usize) -> Alone {
        Alone {
            nodes,
            keys: Arc::clone(keys),
            of: BTreeMap::new(),
        }
    }

    /// Those of this instance that lie in these lanes are gone; gives in which there was one, if they are alone.
    pub(super) fn end_in(&mut self, instance: usize, lanes: &[bool]) -> Option<Vec<bool>> {
        let (_, there) = self.of.get_mut(&instance)?;
        let gone = |(lane, is_there): (usize, &mut bool)| {
            let ends = lanes.get(lane) == Some(&true);
            std::mem::replace(is_there, *is_there && !ends) && ends
        };
        Some(there.iter_mut().enumerate().map(gone).collect())
    }
}

impl Cells {
    /// The same with each element of a `for-each` alone that has one of these keys, in a program of so many nodes.
    pub(super) fn with_these_alone(&self, keys: &Arc<[Option<ElementKey>]>, nodes: usize) -> Cells {
        let mut out = self.empty();
        out.alone = Some(Alone::with(keys, nodes));
        let mut links = vec![Link::of_the_top()];
        let mut next = 0;
        while next < links.len() {
            let link = &links[next];
            let mut inside = Vec::new();
            for (&(_, place), &callee) in self.ways.range((link.from, 0)..=(link.from, usize::MAX))
            {
                let mut leads_on = |to: usize, lanes: Vec<Option<usize>>| {
                    inside.push(Link {
                        around: Some(next),
                        from: callee,
                        to,
                        lanes,
                    });
                };
                let Some(elements) = self.elements.get(&callee) else {
                    leads_on(out.instance((link.to, place)), link.lanes.clone());
                    continue;
                };
                let came = self.came.get(&callee);
                let has_come = |lane: usize| came.is_some_and(|of| of.get(lane) == Some(&true));
                let number = |of: &Element| {
                    let mut keys = keys.iter();
                    (of.rank == 0).then(|| keys.position(|key| key.as_ref() == Some(&of.key)))?
                };
                // Each stays in its lane where it is not alone.
                let mut rest = vec![None; elements.len()];
                let mut there = vec![None; elements.len()];
                let mut alone: BTreeMap<usize, Vec<Option<usize>>> = BTreeMap::new();
                for (lane, element) in elements.iter().enumerate() {
                    let Some(element) = element else {
                        continue;
                    };
                    let Some(&Some(around)) = link.lanes.get(element.around) else {
                        continue;
                    };
                    match number(element) {
                        Some(k) => {
                            let lanes = alone.entry(k);
                            let lanes = lanes.or_insert_with(|| vec![None; elements.len()]);
                            lanes[lane] = Some(around);
                        }
                        None => {
                            rest[lane] = Some(lane);
                            there[lane] = Some(Element {
                                around,
                                ..element.clone()
                            });
                        }
                    }
                }
                let instance = out.instance((link.to, place));
                out.elements.insert(instance, Arc::new(there));
                if came.is_some() {
                    let came =
                        (0..elements.len()).map(|lane| rest[lane].is_some() && has_come(lane));
                    out.came.insert(instance, came.collect());
                }
                leads_on(instance, rest);
                for (k, lanes) in alone {
                    let instance = out.instance_alone((link.to, place), k);
                    for (lane, to) in lanes.iter().enumerate() {
                        if let &Some(to) = to {
                            out.is_there_alone(instance, to, has_come(lane));
                        }
                    }
                    leads_on(instance, lanes);
                }
            }
            links.append(&mut inside);
            next += 1;
        }
        out.takes_along(self, &links);
        out
    }

    /// The same with the elements that were alone among the others of their `for-each`.
    pub(super) fn with_all_together(self) -> Cells {
        let Some(alone) = &self.alone else {
            return self;
        };
        let mut out = self.empty();
        // The lane of each element that is there already.
        let mut known: HashMap<(usize, Element), usize> = HashMap::new();
        let mut links = vec![Link::of_the_top()];
        let mut next = 0;
        while next < links.len() {
            let link = &links[next];
            let mut inside = Vec::new();
            for (&(_, place), &callee) in self.ways.range((link.from, 0)..=(link.from, usize::MAX))
            {
                let to = out.instance((link.to, place % alone.nodes));
                let around = |lane: usize| link.lanes.get(lane).copied().flatten();
                let elements: Vec<Option<Element>> =
                    match (alone.of.get(&callee), self.elements.get(&callee)) {
                        (Some((k, there)), _) => {
                            let there = there.iter().enumerate();
                            let element = |(lane, &is_there): (usize, &bool)| {
                                Some(Element {
                                    around: around(lane).filter(|_| is_there)?,
                                    key: alone.keys[*k].clone()?,
                                    rank: 0,
                                })
                            };
                            there.map(element).collect()
                        }
                        (None, Some(elements)) => {
                            let element = |of: &Option<Element>| {
                                let of = of.as_ref()?;
                                Some(Element {
                                    around: around(of.around)?,
                                    ..of.clone()
                                })
                            };
                            elements.iter().map(element).collect()
                        }
                        (None, None) => {
                            inside.push(Link {
                                around: Some(next),
                                from: callee,
                                to,
                                lanes: link.lanes.clone(),
                            });
                            continue;
                        }
                    };
                let came = self.came.get(&callee);
                let there = Arc::make_mut(out.elements.entry(to).or_default());
                let came_there = out.came.entry(to).or_default();
                let mut lanes = vec![None; elements.len()];
                for (lane, element) in elements.into_iter().enumerate() {
                    let Some(element) = element else {
                        continue;
                    };
                    let has_come = came.is_some_and(|of| of.get(lane) == Some(&true));
                    let is_free = !matches!(there.get(lane), Some(Some(_)));
                    let next = if is_free { lane } else { there.len() };
                    let at = *known.entry((to, element.clone())).or_insert(next);
                    if there.len() <= at {
                        there.resize(at + 1, None);
                        came_there.resize(at + 1, false);
                    }
                    came_there[at] = has_come && (there[at].is_none() || came_there[at]);
                    there[at] = Some(element);
                    lanes[lane] = Some(at);
                }
                inside.push(Link {
                    around: Some(next),
                    from: callee,
                    to,
                    lanes,
                });
            }
            links.append(&mut inside);
            next += 1;
        }
        out.takes_along(&self, &links);
        let loops: Vec<(usize, usize)> = (out.elements.iter())
            .map(|(&instance, of)| (instance, of.len()))
            .collect();
        for (instance, lanes) in loops {
            out.grow(instance, lanes);
        }
        out
    }

    /// The instance of the element with this key that is alone, at the end of this way to its `for-each`.
    pub(super) fn instance_alone(&mut self, (instance, node): Key, k: usize) -> usize {
        let alone = self.alone.as_ref().expect("a hint names an element");
        let there = self.instance((instance, node + (k + 1) * alone.nodes));
        let alone = self.alone.as_mut().expect("a hint names an element");
        alone.of.entry(there).or_insert((k, Vec::new()));
        there
    }

    /// There is such an element in this lane now, one that only `came` with a swap or not.
    pub(super) fn is_there_alone(&mut self, instance: usize, lane: usize, came: bool) {
        let alone = self.alone.as_mut().expect("a hint names an element");
        let (_, there) = alone.of.get_mut(&instance).expect("an element alone");
        if there.len() <= lane {
            there.resize(lane + 1, false);
        }
        let was_there = std::mem::replace(&mut there[lane], true);
        let of = self.came.entry(instance).or_default();
        if of.len() <= lane {
            of.resize(lane + 1, false);
        }
        of[lane] = came && (of[lane] || !was_there);
    }

    /// The number of the key of an instance of an element that is alone, and the lanes in which there is one.
    pub(super) fn is_alone(&self, instance: usize) -> Option<(usize, &[bool])> {
        let (k, there) = self.alone.as_ref()?.of.get(&instance)?;
        Some((*k, there))
    }

    /// The lanes in which there is one, if they are alone in this instance.
    pub(super) fn lanes_alone(&mut self, instance: usize) -> Option<&mut Vec<bool>> {
        let (_, there) = self.alone.as_mut()?.of.get_mut(&instance)?;
        Some(there)
    }

    /// The node through which this way leads.
    pub(super) fn node_of(&self, place: usize) -> usize {
        self.alone.as_ref().map_or(place, |of| place % of.nodes)
    }

    /// The places in an instance at which what lies in this range of its nodes stands, with the ways to the elements there
    /// that are alone.
    pub(super) fn places_in(&self, range: Range<usize>) -> Vec<Range<usize>> {
        let Some(alone) = &self.alone else {
            return vec![range];
        };
        let nodes = alone.nodes;
        let all = (0..=alone.keys.len()).map(|k| k * nodes);
        all.map(|k| k + range.start.min(nodes)..k + range.end.min(nodes))
            .collect()
    }

    /// Another version of nothing yet.
    fn empty(&self) -> Cells {
        let mut out = Cells::new(self.keeps);
        out.ticks = self.ticks;
        out
    }

    /// Takes all along that other cells hold, on these links.
    fn takes_along(&mut self, other: &Cells, links: &[Link]) {
        let mut of: HashMap<usize, Vec<usize>> = HashMap::new();
        for (k, link) in links.iter().enumerate() {
            of.entry(link.from).or_default().push(k);
        }
        // Of each entry of a map with the links on which it goes, and where to.
        fn each<'l, V>(
            (links, of): (&'l [Link], &'l HashMap<usize, Vec<usize>>),
            map: &'l BTreeMap<Key, V>,
        ) -> impl Iterator<Item = (&'l Link, Key, &'l V)> {
            map.iter().flat_map(move |(&(instance, node), value)| {
                let all = of.get(&instance).into_iter().flatten();
                all.map(move |&k| (&links[k], (links[k].to, node), value))
            })
        }
        let all = (links, &of);
        let mut cells: BTreeMap<Key, Option<Column>> = BTreeMap::new();
        for (link, at, column) in each(all, &other.values) {
            // Most stay as they are.
            if link.is_the_same() && !self.values.contains_key(&at) && !cells.contains_key(&at) {
                self.values.insert(at, Arc::clone(column));
                continue;
            }
            let first = self.values.remove(&at).map(|of| Column::clone(&of));
            let cell = cells.entry(at).or_insert(first);
            link.joins(cell, column);
        }
        for (at, cell) in cells {
            self.values.extend(cell.map(|cell| (at, Arc::new(cell))));
        }
        for (link, at, held) in each(all, &other.readbacks) {
            if !link.is_any(&held.lanes()) {
                continue;
            }
            let mut held = held.clone();
            let free = held.lanes().len();
            held.columns().for_each(|column| column.grow(free + 1));
            held.take_lanes(&link.lanes_there(free));
            self.readbacks.entry(at).or_default().join(held);
        }
        for (link, at, of) in each(all, &other.counts) {
            link.list(self.counts.entry(at).or_default(), of);
        }
        for (link, at, of) in each(all, &other.sums) {
            link.list(self.sums.entry(at).or_default(), of);
        }
        for (link, at, of) in each(all, &other.branches) {
            link.list(self.branches.entry(at).or_default(), of);
        }
        for (link, at, of) in each(all, &other.steps) {
            link.list(self.steps.entry(at).or_default(), of);
        }
        for (link, at, of) in each(all, &other.forced) {
            link.list(self.forced.entry(at).or_default(), of);
        }
        for (link, at, of) in each(all, &other.taken) {
            link.list(self.taken.entry(at).or_default(), of);
        }
        for (link, at, of) in each(all, &other.computed) {
            let lanes =
                |cells: &Cells, at: Key| cells.values.get(&at).map_or(0, |of| of.active.len());
            let mut of = of.clone();
            let of = of.each(lanes(other, (link.from, at.1)));
            let many = lanes(self, at);
            let there = self.computed.entry(at);
            let there = there.or_insert_with(|| Computed::Each(Vec::new()));
            link.list(there.each(many), of);
        }
        for (link, at, of) in each(all, &other.fades) {
            let there = self.fades.entry(at).or_default();
            for fading in of.iter().filter(|of| link.is_any(&of.value.active)) {
                let known = there.iter().position(|of| of.case == fading.case);
                let mut mine = known.map(|k| there.remove(k));
                let mut value = mine.as_ref().map(|of| of.value.clone());
                link.joins(&mut value, &fading.value);
                let value = value.expect("a lane goes there");
                let lanes = value.active.len();
                let (mut weight, mut last) = mine
                    .take()
                    .map_or_else(Default::default, |of| (of.weight, of.last));
                link.list(&mut weight, &fading.weight);
                link.list(&mut last, &fading.last);
                weight.resize(lanes, 0.0);
                last.resize(lanes, false);
                there.push(Fading {
                    case: fading.case,
                    value,
                    weight,
                    last,
                });
            }
            there.sort_by_key(|of| of.case);
        }
        for (link, at, of) in each(all, &other.retained) {
            if !link.is_any(&of.values.active) {
                continue;
            }
            let (mut values, mut entries) = match self.retained.remove(&at) {
                Some(there) => (Some(there.values), there.entries),
                None => (None, Vec::new()),
            };
            link.joins(&mut values, &of.values);
            link.list(&mut entries, &of.entries);
            let values = values.expect("a lane goes there");
            entries.resize(values.active.len(), Vec::new());
            self.retained.insert(at, Retained { values, entries });
        }
        for (link, at, of) in each(all, &other.automata) {
            if !link.is_any(&of.state.active) {
                continue;
            }
            let there = self.automata.remove(&at);
            let mut state = there.as_ref().map(|of| of.state.clone());
            link.joins(&mut state, &of.state);
            let state = state.expect("a lane goes there");
            let lanes = state.active.len();
            let (mut time, mut waiting, mut past, mut owed) = match there {
                Some(of) => (of.time, of.waiting, of.past, of.owed),
                None => Default::default(),
            };
            link.list(&mut time, &of.time);
            link.list(&mut waiting, &of.waiting);
            link.list(&mut past, &of.past);
            link.list(&mut owed, &of.owed);
            time.resize(lanes, 0);
            waiting.resize(lanes, Vec::new());
            past.resize(lanes, Vec::new());
            owed.resize(lanes, 0);
            let there = Automaton {
                state,
                time,
                waiting,
                past,
                owed,
            };
            self.automata.insert(at, there);
        }
        for (link, at, of) in each(all, &other.unread) {
            let lane = |of: &super::resized::Unread| link.lanes.get(of.lane).copied().flatten();
            let of = of.iter().filter_map(|of| {
                let mut there = of.clone();
                there.lane = lane(of)?;
                Some(there)
            });
            self.unread.entry(at).or_default().extend(of);
        }
        let there = |sets: &BTreeSet<Key>| -> BTreeSet<Key> {
            let all = sets.iter().flat_map(|&(instance, node)| {
                let all = of.get(&instance).into_iter().flatten();
                all.map(move |&k| (links[k].to, node))
            });
            all.collect()
        };
        (self.partly, self.resized) = (there(&other.partly), there(&other.resized));
        let mut around_all = |every: Key, seen: &Vec<Option<u64>>| {
            for &k in of.get(&every.0).into_iter().flatten() {
                let at = (OUTERMOST, (links[k].to, every.1));
                Link::of_the_top().list(self.seen.entry(at).or_default(), seen);
            }
        };
        for (&(context, every), seen) in &other.seen {
            if context == OUTERMOST {
                around_all(every, seen);
            }
        }
        for (&(context, every), seen) in &other.seen {
            for &k in of.get(&context.0).into_iter().flatten() {
                // It lies in the context, and so in the lanes in which that does.
                let mut inside = of.get(&every.0).into_iter().flatten();
                let is_inside = |&&inner: &&usize| {
                    let mut around = std::iter::successors(Some(inner), |&k| links[k].around);
                    around.any(|around| around == k)
                };
                if let Some(&inner) = inside.find(is_inside) {
                    let at = ((links[k].to, context.1), (links[inner].to, every.1));
                    links[k].list(self.seen.entry(at).or_default(), seen);
                }
            }
        }
    }
}
