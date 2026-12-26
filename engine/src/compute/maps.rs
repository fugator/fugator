//! Pairs and maps (`85-data`). A map holds the list of its entries, in which no key stands twice (DATA-11, DATA-14),
//! and an entry is a pair: `entries`, `keys` and `values` show that list, and the others build one.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use super::Walk;
use super::cells::Key;
use super::collections::Loop;
use super::lists::Asking;
use crate::column::{Column, Data, Lists, Piece};
use crate::library::Generic;

impl Walk<'_, '_, '_> {
    /// `{k v …}` (DATA-09).
    pub(super) fn compute_map(
        &mut self,
        instance: usize,
        items: &[usize],
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        self.more_elements(lanes_of(&active).count() * items.len())?;
        for &item in items {
            self.no_events((instance, item))?;
        }
        let of_a_side = |side: usize| {
            let items = items.iter().skip(side).step_by(2);
            let items: Vec<&Data> = items
                .map(|&item| &self.computed((instance, item)).data)
                .collect();
            let pieces: Vec<Piece<'_>> = lanes_of(&active)
                .flat_map(|lane| items.iter().map(move |&item| (item, lane, 1)))
                .collect();
            Data::joined(&pieces)
        };
        let sides = [of_a_side(0), of_a_side(1)];
        let length = |&on: &bool| if on { items.len() / 2 } else { 0 };
        let lengths = active.iter().map(length).collect();
        self.maps_of(lengths, sides, active)
    }

    /// What a call gives that has its arguments, of which only one that is taken for a list may be events.
    pub(super) fn compute_of_pairs(
        &mut self,
        at: Key,
        of: Generic,
        args: &[usize],
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let (instance, _) = at;
        let data = |arg: usize| self.computed((instance, arg)).data.clone();
        match (of, args) {
            (Generic::Pair, &[a, b]) => {
                let pair = Data::pair([data(a), data(b)], active.len());
                Ok(Column::new(pair, active))
            }
            (Generic::GroupBy, _) => {
                let Some(Loop::Asking(asking)) = self.loops.remove(&at) else {
                    unreachable!("it has begun")
                };
                self.compute_groups(at, asking)
            }
            (Generic::FromEntries, &[pairs]) => {
                let pairs = self.elements_in((instance, pairs));
                self.map_from(&pairs, active)
            }
            (_, &[map, ref rest @ ..]) => {
                let entries = self
                    .computed((instance, map))
                    .data
                    .entries_of_maps()
                    .clone();
                let rest: Vec<Data> = rest.iter().map(|&arg| data(arg)).collect();
                self.of_a_map(of, entries, &rest, active)
            }
            _ => unreachable!("the checker gives each its arguments"),
        }
    }

    /// The functions whose first argument is a map with these entries, and with these other arguments.
    fn of_a_map(
        &mut self,
        of: Generic,
        entries: Lists,
        rest: &[Data],
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let one_side = |side: usize| match sides_of(&entries) {
            Some(sides) => Lists {
                spans: entries.spans.clone(),
                of: sides[side].clone().into(),
            },
            None => entries.clone(),
        };
        let lists = match (of, rest) {
            (Generic::Entries, _) => entries,
            (Generic::Keys, _) => one_side(0),
            (Generic::Values, _) => one_side(1),
            (_, [key, values @ ..]) => {
                let there = match sides_of(&entries) {
                    Some([keys, _]) => self.places_of(&entries, keys, key, &active)?,
                    None => vec![None; active.len()],
                };
                if of.that_never_fails() == Generic::Get {
                    let nothing = Data::joined(&[]);
                    let values = sides_of(&entries).map_or(&nothing, |[_, values]| values);
                    return Ok(match of.that_fails() {
                        Some(name) => self.or_fails(name, values, &there, active),
                        None => self.options(values, there, active),
                    });
                }
                let lengths = lanes_of(&active).map(|lane| entries.length(lane));
                self.more_elements(lengths.fold(1, usize::saturating_add))?;
                let changed = match values {
                    [value] => with_entry(&entries, [key, value], &there, &active),
                    _ => without_entry(&entries, &there, &active),
                };
                return Ok(Column::new(as_maps(changed), active));
            }
            _ => unreachable!("the checker gives each its arguments"),
        };
        self.more_elements(lists.of.len())?;
        Ok(Column::new(Data::List(lists), active))
    }

    /// For each lane where the first value that equals this one stands among those of all lists, if its list has one:
    /// for a map the lists are its entries, and the values their keys (DATA-12, DATA-34).
    pub(super) fn places_of(
        &mut self,
        lists: &Lists,
        held: &Data,
        wanted: &Data,
        active: &[bool],
    ) -> Result<Vec<Option<usize>>, &'static str> {
        let mut places = vec![None; active.len()];
        // Many lanes can have the same list: its values are looked at once.
        let mut numbers = HashMap::new();
        let mut spans = Vec::new();
        for lane in lanes_of(active) {
            let span = lists.spans[lane];
            numbers.entry(span).or_insert_with(|| {
                spans.push(span);
                spans.len() - 1
            });
        }
        let on = lanes_of(active).count();
        let count = spans
            .iter()
            .fold(on, |all, &(_, length)| all.saturating_add(length));
        self.more_elements(count)?;
        let pieces = spans.iter().map(|&(begin, length)| (held, begin, length));
        let pieces = pieces.chain(lanes_of(active).map(|lane| (wanted, lane, 1)));
        let equal = self.first_equals(&Data::joined(&pieces.collect::<Vec<_>>()))?;
        let mut equal = equal.into_iter();
        let mut met = HashMap::new();
        for (number, &(begin, length)) in spans.iter().enumerate() {
            for (place, value) in (begin..begin + length).zip(equal.by_ref()) {
                met.entry((number, value)).or_insert(place);
            }
        }
        for (lane, value) in lanes_of(active).zip(equal) {
            places[lane] = met.get(&(numbers[&lists.spans[lane]], value)).copied();
        }
        Ok(places)
    }

    /// `(from-entries ps)` (DATA-43).
    fn map_from(&mut self, pairs: &Lists, active: Vec<bool>) -> Result<Column, &'static str> {
        let length = |(lane, &on): (usize, &bool)| if on { pairs.length(lane) } else { 0 };
        let lengths: Vec<usize> = active.iter().enumerate().map(length).collect();
        let count = lengths.iter().fold(0usize, |all, &n| all.saturating_add(n));
        self.more_elements(count.saturating_mul(2))?;
        let of_a_side = |side: usize| {
            let held = sides_of(pairs).map(|sides| sides[side]);
            let pieces = held.into_iter().flat_map(|held| {
                lanes_of(&active).map(move |lane| {
                    let (begin, length) = pairs.spans[lane];
                    (held, begin, length)
                })
            });
            Data::joined(&pieces.collect::<Vec<Piece<'_>>>())
        };
        let sides = [of_a_side(0), of_a_side(1)];
        self.maps_of(lengths, sides, active)
    }

    /// `(group-by xs f)`, once `f` has given each element its key (DATA-15): the groups stand in the order in which
    /// their keys come first (DATA-14).
    fn compute_groups(&mut self, at: Key, asking: Asking) -> Result<Column, &'static str> {
        let Asking {
            active,
            lists,
            calls,
            ..
        } = asking;
        let keys = match calls {
            0 => Data::joined(&[]),
            _ => self.applied(at, &vec![true; calls]).data,
        };
        self.leave(at);
        if calls == 0 {
            let none = Lists::of_lengths(vec![0; active.len()], keys);
            return Ok(Column::new(as_maps(none), active));
        }
        self.more_elements(calls)?;
        let mut equal = self.first_equals(&keys)?.into_iter().enumerate();
        let (mut firsts, mut groups) = (Vec::new(), Vec::<Vec<usize>>::new());
        let mut lengths = vec![0; active.len()];
        for lane in lanes_of(&active) {
            let (begin, length) = lists.spans[lane];
            let mut met = HashMap::new();
            for (element, (call, key)) in (begin..begin + length).zip(equal.by_ref()) {
                let group = *met.entry(key).or_insert_with(|| {
                    firsts.push(call);
                    groups.push(Vec::new());
                    groups.len() - 1
                });
                groups[group].push(element);
            }
            lengths[lane] = met.len();
        }
        let elements = lists.of.pick(&groups.concat());
        let groups = Lists::of_lengths(groups.iter().map(Vec::len), elements);
        let sides = [keys.pick(&firsts), Data::List(groups)];
        let entries = Lists::of_lengths(lengths, Data::pair(sides, firsts.len()));
        Ok(Column::new(as_maps(entries), active))
    }

    /// The maps with so many of these keys and values in each lane: the last value of a key stands where the key comes
    /// first (DATA-11, DATA-44).
    fn maps_of(
        &mut self,
        mut lengths: Vec<usize>,
        [keys, values]: [Data; 2],
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let count: usize = lengths.iter().sum();
        if count == 0 {
            let none = Lists::of_lengths(lengths, Data::joined(&[]));
            return Ok(Column::new(as_maps(none), active));
        }
        let mut equal = self.first_equals(&keys)?.into_iter().enumerate();
        let (mut firsts, mut lasts) = (Vec::new(), Vec::new());
        for length in &mut lengths {
            let mut met = HashMap::new();
            for (entry, key) in equal.by_ref().take(*length) {
                match met.entry(key) {
                    Entry::Vacant(new) => {
                        new.insert(lasts.len());
                        firsts.push(entry);
                        lasts.push(entry);
                    }
                    Entry::Occupied(place) => lasts[*place.get()] = entry,
                }
            }
            *length = met.len();
        }
        let sides = match firsts.len() == count {
            true => [keys, values],
            false => [keys.pick(&firsts), values.pick(&lasts)],
        };
        let entries = Lists::of_lengths(lengths, Data::pair(sides, firsts.len()));
        Ok(Column::new(as_maps(entries), active))
    }

    /// For each of these keys the first one that equals it.
    pub(super) fn first_equals(&mut self, keys: &Data) -> Result<Vec<usize>, &'static str> {
        self.more_steps(keys.text())?;
        Ok(keys.first_equals())
    }
}

/// The lanes that compute.
pub(super) fn lanes_of(active: &[bool]) -> impl Iterator<Item = usize> + Clone {
    (0..active.len()).filter(|&lane| active[lane])
}

/// The first parts of the pairs in these lists, and the second ones; none where no list has a pair.
fn sides_of(pairs: &Lists) -> Option<[&Data; 2]> {
    let has_one = pairs.spans.iter().any(|&(_, length)| length > 0);
    let sides = has_one.then(|| pairs.of.fields())?;
    Some([&sides[0], &sides[1]])
}

fn as_maps(entries: Lists) -> Data {
    let lanes = entries.spans.len();
    Data::map(Data::List(entries), lanes)
}

/// The entries with this one in each lane, at the place where its key stands, else at the end (DATA-41).
fn with_entry(entries: &Lists, new: [&Data; 2], there: &[Option<usize>], active: &[bool]) -> Lists {
    let mut lengths = vec![0; active.len()];
    let mut pieces: [Vec<Piece<'_>>; 2] = [Vec::new(), Vec::new()];
    let sides = sides_of(entries);
    for lane in lanes_of(active) {
        let (begin, length) = entries.spans[lane];
        let end = begin + length;
        for (side, pieces) in pieces.iter_mut().enumerate() {
            let new = (new[side], lane, 1);
            let old = |from: usize, to: usize| sides.map(|sides| (sides[side], from, to - from));
            match there[lane] {
                Some(at) => {
                    pieces.extend(old(begin, at));
                    pieces.push(new);
                    pieces.extend(old(at + 1, end));
                }
                None => {
                    pieces.extend(old(begin, end));
                    pieces.push(new);
                }
            }
        }
        lengths[lane] = length + usize::from(there[lane].is_none());
    }
    let sides = pieces.map(|pieces| Data::joined(&pieces));
    let count = lengths.iter().sum();
    Lists::of_lengths(lengths, Data::pair(sides, count))
}

/// The entries without the one that stands there (DATA-42).
fn without_entry(entries: &Lists, there: &[Option<usize>], active: &[bool]) -> Lists {
    let (mut lengths, mut pieces) = (vec![0; active.len()], Vec::<Piece<'_>>::new());
    for lane in lanes_of(active) {
        let (begin, length) = entries.spans[lane];
        let end = begin + length;
        let at = there[lane].unwrap_or(end);
        pieces.push((&entries.of, begin, at - begin));
        if at < end {
            pieces.push((&entries.of, at + 1, end - at - 1));
        }
        lengths[lane] = length - usize::from(at < end);
    }
    Lists::of_lengths(lengths, Data::joined(&pieces))
}
