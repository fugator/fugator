//! `readback` (`66-gpu`): it gives what the value it reads was so many ticks ago, and its start value
//! until there is one (GPU-53, GPU-55, GPU-57, GPU-59). No tick waits for a device here: the value is
//! there when its time has come, so no deadline is missed (GPU-50). `:scale` stands at a texture alone
//! (RASTER-80), of which the checker does not know yet what it gives (GPU-51).

use std::collections::{BTreeMap, HashSet};

use super::cells::{Key, off};
use super::taken::{lanes_with_never, settled};
use super::{Task, Walk, add, both};
use crate::bytes::in_bytes;
use crate::column::{Column, Data, Mask};
use crate::scope::Target;

/// As how many elements of lists a tick counts each value that a `readback` holds: it is a column of
/// its own.
const VALUE: usize = 16;

/// What a `readback` holds between two ticks beside the cell of what it reads.
#[derive(Clone, Default)]
pub(super) struct Held {
    /// Its start value, computed in the first tick of its context (GPU-59).
    pub(super) start: Option<Column>,
    /// What it read in the ticks before the last one, in a circle: with each tick the newest of them
    /// takes the place of the one that comes back. So a tick writes one of them, however many it holds.
    older: Vec<Option<Column>>,
    /// The place in the circle whose value comes back next, in each lane.
    next: Vec<usize>,
}

in_bytes!(Held { start, older, next });

/// What a tick writes there.
pub(super) struct Written {
    place: Key,
    start: Column,
    /// For each place in the circle that is next in some lanes these, with what they get.
    older: Vec<(usize, Vec<bool>, Option<Column>)>,
    /// How many places the circle has.
    places: usize,
}

impl Written {
    /// Whether it still writes anything once these lanes, by the instance they are in, are gone.
    pub(super) fn without(&mut self, gone: &BTreeMap<usize, Vec<bool>>) -> bool {
        let Some(gone) = gone.get(&self.place.0) else {
            return true;
        };
        off(self.start.lanes_mut(), gone);
        for (_, lanes, goes) in &mut self.older {
            off(lanes, gone);
            goes.iter_mut().for_each(|goes| off(goes.lanes_mut(), gone));
        }
        self.start.active.contains(&true)
    }
}

impl Held {
    pub(super) fn columns(&mut self) -> impl Iterator<Item = &mut Column> {
        self.start.iter_mut().chain(self.older.iter_mut().flatten())
    }

    /// The lanes in which it holds something: a start value at least.
    pub(super) fn lanes(&self) -> Vec<bool> {
        self.start
            .as_ref()
            .map_or(Vec::new(), |of| of.active.to_vec())
    }

    /// The lanes in which it holds what it read before the last tick.
    pub(super) fn lanes_of_older(&self) -> Vec<bool> {
        let mut out = vec![false; self.lanes().len()];
        for column in self.older.iter().flatten() {
            for (out, &is_there) in out.iter_mut().zip(&*column.active) {
                *out |= is_there;
            }
        }
        out
    }

    /// What it holds in these lanes is there no more.
    pub(super) fn leave(&mut self, lanes: &[bool]) {
        for column in self.columns() {
            off(column.lanes_mut(), lanes);
        }
    }

    /// Each lane is now the one that had this number.
    pub(super) fn take_lanes(&mut self, from: &[usize]) {
        for column in self.columns() {
            *column = column.over(from);
        }
        let next = |&lane: &usize| self.next.get(lane).copied().unwrap_or(0);
        self.next = from.iter().map(next).collect();
    }

    /// What the other one holds, which is in other lanes, comes to it.
    pub(super) fn join(&mut self, other: Held) {
        let lanes = other.lanes();
        if let Some(start) = other.start {
            Column::keep(&mut self.start, start);
        }
        let places = self.older.len().max(other.older.len());
        self.older.resize_with(places, || None);
        for (mine, theirs) in self.older.iter_mut().zip(other.older) {
            if let Some(theirs) = theirs {
                Column::keep(mine, theirs);
            }
        }
        self.next.resize(self.next.len().max(other.next.len()), 0);
        for (lane, next) in other.next.into_iter().enumerate() {
            if lanes.get(lane) == Some(&true) {
                self.next[lane] = next;
            }
        }
    }

    /// From now on it looks so many ticks back instead of `before` (GPU-57); whether something falls away with that.
    pub(super) fn looks_back(&mut self, before: usize, now: usize) -> bool {
        if before == now {
            return false;
        }
        let (had, has) = (before - 1, now - 1);
        let (older, next) = (
            std::mem::take(&mut self.older),
            std::mem::take(&mut self.next),
        );
        let mut falls = false;
        self.older.resize_with(has, || None);
        for (place, column) in older.into_iter().enumerate() {
            let Some(column) = column else {
                continue;
            };
            // How many ticks ago it was read, in each lane: the one that comes back next is the oldest.
            let ago = |lane: usize| {
                let next = next.get(lane).copied().unwrap_or(0);
                before - (place + had - next) % had
            };
            let mut at: Vec<usize> = (0..column.active.len()).map(ago).collect();
            for (lane, at) in at.iter_mut().enumerate() {
                *at = match column.active[lane] {
                    true if *at <= now => now - *at,
                    is_there => {
                        falls |= is_there;
                        has
                    }
                };
            }
            for place in at.iter().copied().collect::<HashSet<_>>() {
                if place < has {
                    let mut column = column.clone();
                    column.active = at.iter().map(|&at| at == place).collect();
                    Column::keep(&mut self.older[place], column);
                }
            }
        }
        falls
    }

    /// Takes over what a tick wrote.
    fn keep(
        &mut self,
        start: Column,
        older: Vec<(usize, Vec<bool>, Option<Column>)>,
        places: usize,
    ) {
        Column::keep(&mut self.start, start);
        for (place, lanes, new) in older {
            if self.older.len() <= place {
                self.older.resize_with(place + 1, || None);
            }
            let held = &mut self.older[place];
            let held_lanes = held.iter_mut().flat_map(Column::lanes_mut);
            for (active, &goes) in held_lanes.zip(&lanes) {
                *active &= !goes;
            }
            if let Some(new) = new {
                Column::keep(held, new);
            }
            self.next.resize(self.next.len().max(lanes.len()), 0);
            for (next, _) in self.next.iter_mut().zip(lanes).filter(|(_, goes)| *goes) {
                *next = (place + 1) % places;
            }
        }
    }
}

impl Walk<'_, '_, '_> {
    pub(super) fn needs_of_readback(
        &self,
        at: Key,
        target: Target,
        start: Option<usize>,
        active: &Mask,
    ) -> Vec<Task> {
        let (instance, _) = at;
        let mut needs = match target {
            Target::Name(_) => Vec::new(),
            Target::Expression(k) | Target::Unsaid(k) => Task::each(instance, [k], active),
        };
        if let Some(start) = start {
            let held = self.cells.readbacks.get(&at);
            let active = match held.and_then(|held| held.start.as_ref()) {
                Some(held) => {
                    let mut needs = without(active, &held.active);
                    if self.cells.partly.contains(&at) {
                        let held = lanes_with_never(&held.data, &both(&held.active, active));
                        add(&mut needs, &held);
                    }
                    needs
                }
                None => active.to_vec(),
            };
            needs.push(Task {
                at: (instance, start),
                active: active.into(),
            });
        }
        needs
    }

    pub(super) fn compute_readback(
        &mut self,
        at: Key,
        target: Target,
        start: Option<usize>,
        delay: usize,
        active: &[bool],
    ) -> Result<Column, &'static str> {
        let (instance, _) = at;
        let (cell, read) = match target {
            Target::Name(used) => {
                let held = self.held_by_name(instance, used, active)?;
                let (cell, _) = self.cell_of_name(instance, used);
                (cell, held.map(|(held, _)| held))
            }
            Target::Expression(k) | Target::Unsaid(k) => {
                self.write_the_value(at, (instance, k));
                let held = self.cells.values.get(&at);
                (at, held.map(|cell| Column::clone(cell)))
            }
        };
        if self.cells.partly.contains(&cell) {
            self.cells.partly.insert(at);
        }
        let is_partly = self.cells.partly.contains(&at);
        let start = start.expect("the checker passes no readback without a start value");
        let start = self.column((instance, start));
        let held = self.cells.readbacks.get(&at);
        let start = match held.and_then(|held| held.start.as_ref()) {
            Some(held) => {
                let mut kept = Column::select(&held.active, Some(held), start, active);
                if let Some(start) = start.filter(|_| is_partly) {
                    kept.data = settled(self.filled_in(&kept.data, start)?);
                }
                self.as_the_guard_has_it(&kept)
            }
            None => self.as_the_guard_has_it(start.expect("computed before")),
        };
        // The value of the last tick is in the cell of what it reads, and those before it here.
        let places = delay - 1;
        let mut lanes_of: BTreeMap<usize, Vec<bool>> = BTreeMap::new();
        if places > 0 {
            for lane in (0..active.len()).filter(|&lane| active[lane]) {
                let next = held.and_then(|held| held.next.get(lane));
                let lanes = lanes_of.entry(next.copied().unwrap_or(0));
                lanes.or_insert_with(|| vec![false; active.len()])[lane] = true;
            }
        }
        // `a` in these lanes, where it has a value there, else `b`.
        let first = |a: Option<&Column>, lanes: &[bool], b: &Column| match a {
            Some(a) => {
                let from = only(&a.active, lanes);
                Column::select(&from, Some(&living(a)), Some(b), active)
            }
            None => b.clone(),
        };
        let mut given = start.clone();
        if places == 0 {
            given = first(read.as_ref(), active, &given);
        }
        let mut older = Vec::new();
        for (place, lanes) in lanes_of {
            let comes = held.and_then(|held| held.older.get(place)?.as_ref());
            given = first(comes, &lanes, &given);
            let goes = read.clone().map(|mut read| {
                read.active = only(&read.active, &lanes).into();
                read
            });
            older.push((place, lanes, goes));
        }
        if is_partly {
            given.data = settled(self.filled_in(&given.data, &start)?);
        }
        self.more_steps((1 + older.len()) * active.len())?;
        self.more_elements(places.saturating_mul(VALUE * active.len()))?;
        self.read_back.push(Written {
            place: at,
            start,
            older,
            places,
        });
        Ok(given)
    }

    /// The tick has ended: each `readback` holds what is now a tick older.
    pub(super) fn keep_readbacks(&mut self) {
        for Written {
            place,
            start,
            older,
            places,
        } in std::mem::take(&mut self.read_back)
        {
            let held = self.cells.readbacks.entry(place).or_default();
            held.keep(start, older, places);
        }
    }
}

/// What comes back of this: of a pool the list of its living elements (GPU-71), of anything else itself.
fn living(read: &Column) -> Column {
    match &read.data {
        Data::Pool(pools) => Column::new(Data::List(pools.values.clone()), read.active.clone()),
        _ => read.clone(),
    }
}

/// The lanes of `active` that are some of `lanes`; one that has just come is none of them.
fn only(active: &[bool], lanes: &[bool]) -> Vec<bool> {
    let lanes = lanes.iter().chain(std::iter::repeat(&false));
    active.iter().zip(lanes).map(|(&a, &b)| a && b).collect()
}

/// The lanes of `active` that are none of `held`.
fn without(active: &[bool], held: &[bool]) -> Vec<bool> {
    let lanes = active.iter().zip(held);
    lanes.map(|(&a, &held)| a && !held).collect()
}
