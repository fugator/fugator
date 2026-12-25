//! What `85-data` adds to the functions over lists (DATA-20 to DATA-35): `sort-by`, `sort`, `reverse`, `drop`, `at`,
//! `at!`, `set-at`, `contains?` and `distinct`, and `is-none`; and `oks` (FAIL-30).

use super::Walk;
use super::cells::Key;
use super::collections::count;
use super::maps::lanes_of;
use crate::column::{Column, Data, Lists, Piece};
use crate::library::{Generic, NONE, OK};
use crate::reading::Edge;
use std::collections::HashSet;

impl Walk<'_, '_, '_> {
    /// `(is-none o)` (DATA-33).
    pub(super) fn compute_is_none(&self, option: Key, active: Vec<bool>) -> Column {
        let (cases, _) = self.computed(option).data.payload(NONE);
        let is_none = cases.iter().map(|&case| case == NONE).collect();
        Column::new(Data::Bool(is_none), active)
    }

    /// What one of them that calls no function gives, once its arguments are computed; none for another name.
    pub(super) fn compute_of_elements(
        &mut self,
        instance: usize,
        of: Generic,
        args: &[usize],
        active: &[bool],
    ) -> Result<Option<Data>, &'static str> {
        let lists = self.elements_in((instance, args[0]));
        Ok(Some(match (of, &args[1..]) {
            (Generic::Sort, []) => {
                let (lengths, elements) = self.elements_of(&lists, active)?;
                self.sorted(lengths, &lists.of.pick(&elements), &elements, &lists)?
            }
            (Generic::Reverse, []) => {
                let (lengths, mut elements) = self.elements_of(&lists, active)?;
                let mut begin = 0;
                for &length in &lengths {
                    elements[begin..begin + length].reverse();
                    begin += length;
                }
                Data::List(Lists::of_lengths(lengths, lists.of.pick(&elements)))
            }
            (Generic::Distinct, []) => {
                let (mut lengths, elements) = self.elements_of(&lists, active)?;
                let mut equal = self.first_equals(&lists.of.pick(&elements))?.into_iter();
                let (mut elements, mut stay) = (elements.into_iter(), Vec::new());
                for length in &mut lengths {
                    let mut met = HashSet::new();
                    let list = elements.by_ref().zip(equal.by_ref()).take(*length);
                    let first = list.filter(|&(_, equal)| met.insert(equal));
                    stay.extend(first.map(|(element, _)| element));
                    *length = met.len();
                }
                Data::List(Lists::of_lengths(lengths, lists.of.pick(&stay)))
            }
            (Generic::Drop, &[n]) => {
                let mut lists = lists;
                let n = self.ints((instance, n));
                for ((begin, length), &n) in lists.spans.iter_mut().zip(n) {
                    let dropped = count(n).min(*length);
                    (*begin, *length) = (*begin + dropped, *length - dropped);
                }
                Data::List(lists)
            }
            (Generic::At(edge), &[at, ..]) => {
                let places = self.places_in(&lists, (instance, at), edge);
                self.options(&lists.of, places, active.to_vec()).data
            }
            (Generic::AtOrFail, &[at]) => {
                let places = self.places_in(&lists, (instance, at), None);
                self.or_fails("at!", &lists.of, &places, active.to_vec())
                    .data
            }
            (Generic::Oks, []) => {
                let (mut lengths, elements) = self.elements_of(&lists, active)?;
                let mut elements = elements.into_iter();
                let mut stay = Vec::new();
                // Where no list has an element, nothing says of what they are.
                let cases = lists.of.cases().unwrap_or_default();
                for length in &mut lengths {
                    let list = elements.by_ref().take(*length);
                    let before = stay.len();
                    stay.extend(list.filter(|&element| cases[element] == OK));
                    *length = stay.len() - before;
                }
                let held = match stay.is_empty() {
                    true => Data::joined(&[]),
                    false => lists.of.payload(OK).1[0].pick(&stay),
                };
                Data::List(Lists::of_lengths(lengths, held))
            }
            (Generic::SetAt, &[at, new]) => {
                let places = self.places_in(&lists, (instance, at), None);
                let lengths = lanes_of(active).map(|lane| lists.length(lane));
                self.more_elements(lengths.fold(0, usize::saturating_add))?;
                let new = &self.computed((instance, new)).data;
                let (mut lengths, mut pieces) = (vec![0; active.len()], Vec::<Piece<'_>>::new());
                for lane in lanes_of(active) {
                    let (of, begin, length) = lists.piece(lane);
                    lengths[lane] = length;
                    match places[lane] {
                        None => pieces.push((of, begin, length)),
                        Some(at) => pieces.extend([
                            (of, begin, at - begin),
                            (new, lane, 1),
                            (of, at + 1, begin + length - at - 1),
                        ]),
                    }
                }
                Data::List(Lists::of_lengths(lengths, Data::joined(&pieces)))
            }
            (Generic::Contains, &[wanted]) => {
                let wanted = self.computed((instance, wanted)).data.clone();
                let places = self.places_of(&lists, &lists.of, &wanted, active)?;
                Data::Bool(places.iter().map(Option::is_some).collect())
            }
            _ => return Ok(None),
        }))
    }

    /// For each lane which of the elements stands at this place of its list, if the list has it; with a rule for a
    /// place that it does not have, an empty list alone has none (DATA-26 to DATA-28).
    fn places_in(&self, lists: &Lists, at: Key, edge: Option<Edge>) -> Vec<Option<usize>> {
        let place = |(&(begin, length), &at): (&(usize, usize), &i32)| {
            let place = match (edge, u32::try_from(length)) {
                (Some(edge), Ok(length @ 1..)) => edge.texel(at.into(), length),
                _ => usize::try_from(at).ok().filter(|&at| at < length),
            };
            place.map(|place| begin + place)
        };
        lists.spans.iter().zip(self.ints(at)).map(place).collect()
    }

    /// How many elements the list of each lane has, and which they are, list by list; none in a lane that does not
    /// compute. They count, for a new list holds each of them.
    pub(super) fn elements_of(
        &mut self,
        lists: &Lists,
        active: &[bool],
    ) -> Result<(Vec<usize>, Vec<usize>), &'static str> {
        let length = |(lane, &on): (usize, &bool)| if on { lists.length(lane) } else { 0 };
        let lengths: Vec<usize> = active.iter().enumerate().map(length).collect();
        self.more_elements(lengths.iter().copied().fold(0, usize::saturating_add))?;
        let elements = lanes_of(active).flat_map(|lane| {
            let (begin, length) = lists.spans[lane];
            begin..begin + length
        });
        let elements = elements.collect();
        Ok((lengths, elements))
    }

    /// Lists of these lengths of these elements, each in the order of the keys, of which each element has one. Those
    /// of which neither key stands before the other keep their order (DATA-20).
    pub(super) fn sorted(
        &mut self,
        lengths: Vec<usize>,
        keys: &Data,
        elements: &[usize],
        lists: &Lists,
    ) -> Result<Data, &'static str> {
        self.more_steps(keys.text())?;
        self.more_steps(keys.len().saturating_mul(keys.size()))?;
        let mut ranked = keys.ranks().into_iter().zip(elements.iter().copied());
        let mut sorted = Vec::with_capacity(elements.len());
        for &length in &lengths {
            let mut list: Vec<(usize, usize)> = ranked.by_ref().take(length).collect();
            list.sort_by_key(|&(rank, _)| rank);
            sorted.extend(list.into_iter().map(|(_, element)| element));
        }
        Ok(Data::List(Lists::of_lengths(
            lengths,
            lists.of.pick(&sorted),
        )))
    }
}
