//! `retain` (`63-transitions`): the elements of a list, and those that are missing for some time
//! more (FADE-43).
//!
//! It keeps in each lane what it gave in the tick before. An element is the one with its key and
//! its rank among those with the same key (FADE-47), wherever it stands in its list.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::sync::Arc as Rc;
use std::sync::Arc;

use super::Walk;
use super::cells::{ElementKey, Entry, Key, Retained};
use super::collections::Loop;
use super::each::keys_of;
use super::taken::{as_the_first, is_finite, lies_never, settled, taken_beside};
use crate::column::{Column, Data, Lists, Names, Of, Piece};
use crate::island::Lapse;
use crate::time;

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
        let active = active.into();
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
        let lapses = self.lapse(instance, id);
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
        // Which of the values that were held each one comes beside: the one with its key (STATE-45).
        let mut places: Vec<Option<usize>> = Vec::new();
        for lane in 0..active.len() {
            let held = held(lane);
            if !active[lane] {
                if let Some((piece @ (_, begin, length), _)) = held {
                    pieces.push(piece);
                    places.extend((begin..begin + length).map(Some));
                }
                entries.push(held.map_or_else(Vec::new, |(_, entries)| entries.clone()));
                continue;
            }
            let own = keys.by_ref().take(lists.length(lane));
            let mut own = there(own);
            pieces.push(lists.piece(lane));
            places.extend(match held {
                Some(((_, begin, _), held)) => held_ones(&own, held, begin),
                None => vec![None; own.len()],
            });
            if let Some(((values, begin, _), held)) = held {
                let mut missing = missing(held, &own, lapses[lane], time[lane]);
                // Those of one tick stay in their order.
                missing.sort_by_key(|(_, entry)| Reverse(entry.missing));
                for (k, entry) in missing {
                    pieces.push((values, begin + k, 1));
                    places.push(Some(begin + k));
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
            of: Of::Named,
        };
        let mut values = Data::joined(&pieces);
        let mut taken = None;
        if self.is_guarded && !is_finite(&values, &vec![true; values.len()]) {
            let held = before.as_ref().map(|before| match &before.values.data {
                Data::List(lists) => &lists.of,
                _ => unreachable!("they are kept as a list"),
            });
            let kept = match held {
                Some(held) => taken_beside(&values, held, &places)?,
                None => as_the_first(values.clone()),
            };
            if lies_never(&kept) {
                self.cells.partly.insert(at);
            }
            taken = Some(kept);
        }
        if self.cells.partly.contains(&at) {
            values = settled(values);
        }
        let taken = taken.unwrap_or_else(|| values.clone());
        let kept = taken.laid(self.cells.ticks);
        let fields = vec![
            values,
            Data::Bool(of_each().map(|entry| entry.missing == 0).collect()),
            Data::Float(of_each().map(|entry| entry.weight).collect()),
        ];
        let record = Data::record(&Arc::new(names), fields, of_each().count());
        let mut given = Lists::of_lengths(entries.iter().map(Vec::len), record);
        let kept = Lists {
            spans: given.spans.clone(),
            of: Rc::new(kept.unwrap_or(taken)),
        };
        for (span, _) in given.spans.iter_mut().zip(&*active).filter(|(_, on)| !**on) {
            *span = (0, 0);
        }
        let any: Vec<bool> = entries.iter().map(|entries| !entries.is_empty()).collect();
        let retained = Retained {
            values: Column::new(Data::List(kept), any),
            entries,
        };
        self.cells.retained.insert(at, retained);
        Ok(Column::new(Data::List(given), active))
    }
}

/// The entries of elements with these keys, which are there.
pub(super) fn there(keys: impl Iterator<Item = ElementKey>) -> Vec<Entry> {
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

/// For each of these elements the number of the held one with its key and its rank, if there is one; the first of the
/// held ones has this number.
pub(super) fn held_ones(own: &[Entry], held: &[Entry], first: usize) -> Vec<Option<usize>> {
    let held = held.iter().enumerate();
    let held = held.map(|(k, entry)| ((&entry.key, entry.rank), first + k));
    let held: HashMap<(&ElementKey, usize), usize> = held.collect();
    let own = own.iter().map(|entry| held.get(&(&entry.key, entry.rank)));
    own.map(Option::<&usize>::copied).collect()
}

/// The held elements that are not there and stay all the same, each with its number: their time is
/// longer by this tick and still shorter than this one, which alone says that they stay (FADE-43, FADE-50); one that is
/// missing only now was there in the gap before it (LAG-15). Their weight is less by its share, and never below 0 (FADE-44,
/// FADE-51).
fn missing(held: &[Entry], there: &[Entry], lapse: Lapse, time: f32) -> Vec<(usize, Entry)> {
    let there: HashSet<(&ElementKey, usize)> =
        there.iter().map(|entry| (&entry.key, entry.rank)).collect();
    let mut stay = Vec::new();
    for (k, entry) in held.iter().enumerate() {
        if there.contains(&(&entry.key, entry.rank)) {
            continue;
        }
        let more = match entry.missing {
            0 => lapse.beat,
            _ => lapse.whole,
        };
        let missing = entry.missing + more;
        if !time::is_shorter(missing, time) {
            continue;
        }
        let entry = Entry {
            missing,
            weight: (entry.weight - time::in_seconds(more) / time).max(0.0),
            ..entry.clone()
        };
        stay.push((k, entry));
    }
    stay
}
