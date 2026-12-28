//! A pool in the cell of a `prev` stays on the side where the one before it lay, or that of the start value; what holds
//! where one of the other side comes, the text does not say (NR-247).

use std::collections::BTreeMap;

use super::Walk;
use super::cells::Key;
use super::instances::Lanes;
use crate::collection::CHANGES_SIDES;
use crate::column::{Column, Data};
use crate::scope::{Role, Target};

/// A `prev` whose cell held nothing yet, in these lanes: its cell, the use of the name it looks back at, and its start
/// value.
pub(super) struct Begun {
    cell: (Key, Option<Lanes>),
    used: Option<usize>,
    start: Column,
    lanes: Vec<bool>,
}

/// Whether there is a place for a pool in such a value.
fn has_place_for_a_pool(data: &Data) -> bool {
    match data {
        Data::Pool(_) => true,
        Data::List(lists) => has_place_for_a_pool(&lists.of),
        _ => {
            let cases = data.names_of_cases().map_or(0, |names| names.parts.len());
            let mut payloads = (0..cases).flat_map(|case| data.payload(case).1);
            let fields: &[Data] = match data {
                Data::Record(of) => of.fields(),
                _ => &[],
            };
            fields.iter().any(has_place_for_a_pool) || payloads.any(has_place_for_a_pool)
        }
    }
}

/// Where the pools in the value of this lane stand, each with whether it lies on the GPU.
fn sides(data: &Data, lane: usize, at: &mut Vec<usize>, found: &mut BTreeMap<Vec<usize>, bool>) {
    let mut inside = |parts: &[Data], at: &mut Vec<usize>| {
        for (number, part) in parts.iter().enumerate() {
            at.push(number);
            sides(part, lane, at, found);
            at.pop();
        }
    };
    match data {
        Data::Pool(pools) => {
            found.insert(at.clone(), pools.kinds[lane].on_the_gpu);
        }
        Data::Record(of) => inside(of.fields(), at),
        Data::Case(_) => {
            let (cases, _) = data.payload(0);
            let case = cases[lane];
            at.push(case);
            inside(data.payload(case).1, at);
            at.pop();
        }
        Data::List(lists) => {
            let (from, length) = lists.spans[lane];
            for number in 0..length {
                at.push(number);
                sides(&lists.of, from + number, at, found);
                at.pop();
            }
        }
        _ => {}
    }
}

/// Whether a pool in the one value lies on another side than the one at its place in the other.
fn is_on_the_other_side(before: (&Data, usize), after: (&Data, usize)) -> bool {
    let of = |(data, lane): (&Data, usize)| {
        let mut found = BTreeMap::new();
        sides(data, lane, &mut Vec::new(), &mut found);
        found
    };
    let stood = of(before);
    let mut after = of(after).into_iter();
    after.any(|(at, gpu)| stood.get(&at).is_some_and(|&stood| stood != gpu))
}

impl Walk<'_, '_, '_> {
    /// Notes that a `prev` gives its start value in these lanes, where a pool stands in that.
    pub(super) fn begins(
        &mut self,
        at: Key,
        target: Target,
        start: usize,
        lanes: impl Iterator<Item = bool>,
    ) {
        let start = self.column((at.0, start));
        let Some(start) = start.filter(|of| has_place_for_a_pool(&of.data)) else {
            return;
        };
        let start = Column::clone(start);
        let (cell, used) = match target {
            Target::Name(used) => (self.cell_of_name(at.0, used), Some(used)),
            Target::Expression(_) | Target::Unsaid(_) => ((at, None), None),
        };
        self.begun.push(Begun {
            cell,
            used,
            start,
            lanes: lanes.collect(),
        });
    }

    /// At the end of a tick, before the cells take over what it wrote.
    pub(super) fn pools_stay_on_their_side(&self) -> Result<(), &'static str> {
        let has_place = |column: &Column| has_place_for_a_pool(&column.data);
        for written in self.written.iter().filter(|of| has_place(&of.column)) {
            let (place, new) = (written.place, &written.column);
            let Some(before) = self.cells.values.get(&place) else {
                continue;
            };
            let lanes = before.active.iter().zip(&*new.active).enumerate();
            let mut lanes = lanes.filter(|(_, (there, on))| **there && **on);
            let differs = |lane| is_on_the_other_side((&before.data, lane), (&new.data, lane));
            if lanes.any(|(lane, _)| differs(lane)) && self.is_looked_back_at(place) {
                return Err(CHANGES_SIDES);
            }
        }
        for begun in &self.begun {
            let (place, lanes) = &begun.cell;
            for written in self.written.iter().filter(|of| of.place == *place) {
                let new = match lanes {
                    None => Column::clone(&written.column),
                    Some(lanes) => written.column.over(lanes),
                };
                let new = match begun.used {
                    Some(used) => self.behind_a_path(new, used, &begun.lanes)?.0,
                    None => new,
                };
                let is_there = |lane: usize| begun.lanes[lane] && new.active[lane];
                let mut lanes = (0..begun.lanes.len()).filter(|&lane| is_there(lane));
                if lanes
                    .any(|lane| is_on_the_other_side((&begun.start.data, lane), (&new.data, lane)))
                {
                    return Err(CHANGES_SIDES);
                }
            }
        }
        Ok(())
    }

    /// Whether a `prev` reads this cell.
    fn is_looked_back_at(&self, (_, node): Key) -> bool {
        let scoped = self.scoped;
        let is_of_the_name = |role: &Role| match *role {
            Role::Prev {
                target: Target::Name(used),
                delay: None,
                ..
            } => scoped.bindings[scoped.uses[used].binding].name == node,
            _ => false,
        };
        matches!(scoped.roles[node], Role::Prev { delay: None, .. })
            || scoped.roles.iter().any(is_of_the_name)
    }
}
