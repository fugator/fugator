//! `retain` (`63-transitions`): the elements of a list, and those that are missing for some time
//! more (FADE-43).
//!
//! It keeps in each lane what it gave in the tick before. An element is the one with its key and
//! its rank among those with the same key (FADE-47), wherever it stands in its list.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::Walk;
use super::cells::{ElementKey, Entry, Key, Retained};
use super::collections::Loop;
use super::each::keys_of;
use crate::check::NON_FINITE;
use crate::column::{Column, Data, Lists, Names, Piece};
use crate::time;

/// The question of the model at a missing element where its time and its weight do not end in the
/// same tick, or where it has no time at all.
const ENDS_APART: &str = "NR-97";

impl Walk<'_, '_, '_> {
    /// Once the list is computed, the function at `:key` is called with each of its elements.
    pub(super) fn begin_retain(
        &mut self,
        at: Key,
        list: Key,
        key: Key,
        active: &[bool],
    ) -> Result<(), &'static str> {
        let lists = self.elements_in(list);
        let calls = self.call_with_each(at, &lists, key, active)?;
        let active = active.to_vec();
        let begun = Loop::Retain {
            active,
            lists,
            calls,
        };
        self.loops.insert(at, begun);
        Ok(())
    }

    /// The elements of the list in their order, then the missing ones, those first that are missing
    /// for the longest time (FADE-45).
    pub(super) fn compute_retain(&mut self, at: Key, time: Key) -> Result<Column, &'static str> {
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
        let Data::Float(time) = &self.computed(time).data else {
            unreachable!("the checker gives it the type Float")
        };
        let time = time.clone();
        let (instance, id) = at;
        let length = self.length(instance, id);
        let before = self.cells.retained.remove(&at);
        let held = |lane: usize| match &before {
            Some(of) if of.values.active[lane] => {
                let Data::List(lists) = &of.values.data else {
                    unreachable!("they are kept as a list")
                };
                Some((lists.piece(lane), &of.entries[lane]))
            }
            _ => None,
        };
        let mut keys = keys.into_iter();
        let mut pieces: Vec<Piece<'_>> = Vec::new();
        let mut entries: Vec<Vec<Entry>> = Vec::new();
        for lane in 0..active.len() {
            let held = held(lane);
            if !active[lane] {
                pieces.extend(held.map(|(piece, _)| piece));
                entries.push(held.map_or_else(Vec::new, |(_, entries)| entries.clone()));
                continue;
            }
            let own = keys.by_ref().take(lists.length(lane));
            let mut own = there(own);
            pieces.push(lists.piece(lane));
            if let Some(((values, begin, _), held)) = held {
                let step = time::in_seconds(length[lane]) / time[lane];
                let mut missing = missing(held, &own, (length[lane], step), time[lane])?;
                // Those of one tick stay in their order.
                missing.sort_by_key(|(_, entry)| Reverse(entry.missing));
                for (k, entry) in missing {
                    pieces.push((values, begin + k, 1));
                    own.push(entry);
                }
            }
            entries.push(own);
        }
        let of_each = || entries.iter().flatten();
        self.more_elements(of_each().count())?;
        let names = Names {
            name: String::from("Retained"),
            parts: ["value", "alive", "weight"].map(String::from).to_vec(),
            of_a_vector: false,
        };
        let values = Data::joined(&pieces);
        let fields = vec![
            values.clone(),
            Data::Bool(of_each().map(|entry| entry.missing == 0).collect()),
            Data::Float(of_each().map(|entry| entry.weight).collect()),
        ];
        let record = Data::record(&Rc::new(names), fields, of_each().count());
        let mut given = Lists::of_lengths(entries.iter().map(Vec::len), record);
        let kept = Lists {
            spans: given.spans.clone(),
            of: Rc::new(values),
        };
        for (span, _) in given.spans.iter_mut().zip(&active).filter(|(_, on)| !**on) {
            *span = (0, 0);
        }
        let any = entries.iter().map(|entries| !entries.is_empty()).collect();
        let retained = Retained {
            values: Column::new(Data::List(kept), any),
            entries,
        };
        self.cells.retained.insert(at, retained);
        Ok(Column::new(Data::List(given), active))
    }
}

/// The entries of elements with these keys, which are there.
fn there(keys: impl Iterator<Item = ElementKey>) -> Vec<Entry> {
    let mut ranks: HashMap<ElementKey, usize> = HashMap::new();
    keys.map(|key| {
        let next = ranks.entry(key.clone()).or_default();
        let rank = *next;
        *next += 1;
        Entry {
            key,
            rank,
            missing: 0,
            weight: 1.0,
        }
    })
    .collect()
}

/// The held elements that are not there and stay all the same, each with its number: their time is
/// longer by this tick and their weight less by this step.
fn missing(
    held: &[Entry],
    there: &[Entry],
    (length, step): (i128, f32),
    time: f32,
) -> Result<Vec<(usize, Entry)>, &'static str> {
    let there: HashSet<(&ElementKey, usize)> =
        there.iter().map(|entry| (&entry.key, entry.rank)).collect();
    let mut stay = Vec::new();
    for (k, entry) in held.iter().enumerate() {
        if there.contains(&(&entry.key, entry.rank)) {
            continue;
        }
        if time <= 0.0 {
            return Err(ENDS_APART);
        }
        if !step.is_finite() {
            return Err(NON_FINITE);
        }
        let entry = Entry {
            missing: entry.missing + length,
            weight: entry.weight - step,
            ..entry.clone()
        };
        if time::is_shorter(entry.missing, time) != (entry.weight > 0.0) {
            return Err(ENDS_APART);
        }
        if entry.weight > 0.0 {
            stay.push((k, entry));
        }
    }
    Ok(stay)
}
