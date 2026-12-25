//! The functions over lists that the library gives (`73-library`, LIB-46 to LIB-55), and `sort-by` (`85-data`).
//!
//! Those that take a function call it for all elements of all their lists at once, as a `filter` does; an
//! `update-where` then calls its other one for those where the first holds.

use super::Walk;
use super::cells::Key;
use super::collections::{Loop, count, empty_lists};
use crate::column::{Column, Data, Function, Lists, Piece};
use crate::library::{Generic, NONE, SOME};

/// One of them that calls a function, begun and not computed yet.
pub(super) struct Asking {
    pub(super) active: Vec<bool>,
    pub(super) lists: Lists,
    /// The functions of an `update-where` that give the new elements, until they are called.
    change: Option<Vec<Function>>,
    /// For each element whether the first function holds, once an `update-where` knows it.
    holds: Vec<bool>,
    /// How many lanes the call has that is computed now.
    pub(super) calls: usize,
}

impl Walk<'_, '_, '_> {
    /// Once the arguments are computed, the first function is called with each element.
    pub(super) fn begin_asking(
        &mut self,
        (instance, id): Key,
        of: Generic,
        args: &[usize],
        active: &[bool],
    ) -> Result<bool, &'static str> {
        if args.iter().any(|&arg| !self.has((instance, arg), active)) {
            return Ok(false);
        }
        if of.takes_no_events() {
            self.no_events((instance, args[0]))?;
        }
        let lists = self.elements_in((instance, args[0]));
        let calls = self.call_with_each((instance, id), &lists, (instance, args[1]), active)?;
        let change = args
            .get(2)
            .map(|&change| self.functions((instance, change)));
        let asking = Asking {
            active: active.to_vec(),
            lists,
            change,
            holds: Vec::new(),
            calls,
        };
        self.loops.insert((instance, id), Loop::Asking(asking));
        Ok(true)
    }

    /// Goes on with an `update-where` that knows which elements it changes.
    pub(super) fn advance_asking(&mut self, at: Key) -> Result<(), &'static str> {
        let Some(Loop::Asking(asking)) = self.loops.get(&at) else {
            return Ok(());
        };
        if asking.change.is_none() || asking.calls == 0 {
            return Ok(());
        }
        let needed = self.needs_of_the_applied(at, &vec![true; asking.calls]);
        if !self.are_there(&needed) {
            return Ok(());
        }
        let Some(Loop::Asking(mut asking)) = self.loops.remove(&at) else {
            unreachable!("it is there")
        };
        asking.holds = self.answers(at, asking.calls);
        let functions = asking.change.take().expect("it has not called them");
        let changed: Vec<(usize, usize)> = asking.chosen(true).collect();
        asking.calls = changed.len();
        if !changed.is_empty() {
            self.more_elements(changed.len())?;
            let functions: Vec<Function> =
                changed.iter().map(|&(lane, _)| functions[lane]).collect();
            let elements: Vec<usize> = changed.iter().map(|&(_, element)| element).collect();
            let all = vec![true; changed.len()];
            let given = Column::new(asking.lists.of.pick(&elements), all.clone());
            self.apply(at, &functions, vec![given], &all)?;
        }
        self.loops.insert(at, Loop::Asking(asking));
        Ok(())
    }

    /// What a call of so many lanes gives that asks for a `Bool`.
    fn answers(&mut self, at: Key, calls: usize) -> Vec<bool> {
        let answers = match calls {
            0 => Vec::new(),
            _ => match self.applied(at, &vec![true; calls]).data {
                Data::Bool(answers) => answers,
                _ => unreachable!("the checker gives a Bool"),
            },
        };
        self.leave(at);
        answers
    }

    /// The value of a call, once its arguments and what it calls are computed.
    pub(super) fn compute_over_lists(
        &mut self,
        at: Key,
        of: Generic,
        args: &[usize],
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let (instance, _) = at;
        if of.has_delegate() {
            let Some(Loop::Asking(asking)) = self.loops.remove(&at) else {
                unreachable!("it has begun")
            };
            return self.asked(at, of, asking);
        }
        if of == Generic::Flatten {
            return self.compute_flatten(instance, args[0], active);
        }
        if let Some(data) = self.compute_of_elements(instance, of, args, &active)? {
            return Ok(Column::new(data, active));
        }
        let mut lists = self.elements_in((instance, args[0]));
        let named = of.that_never_fails();
        if matches!(named, Generic::First | Generic::Last) {
            let one = lists.spans.iter().map(|&(begin, length)| {
                let last = length.checked_sub(1)?;
                Some(begin + if named == Generic::First { 0 } else { last })
            });
            let one: Vec<Option<usize>> = one.collect();
            return Ok(match of.that_fails() {
                Some(name) => self.or_fails(name, &lists.of, &one, active),
                None => self.options(&lists.of, one, active),
            });
        }
        let most = args.get(1).map(|&n| self.ints((instance, n)));
        for (lane, (begin, length)) in lists.spans.iter_mut().enumerate() {
            let stay = match most {
                Some(most) => count(most[lane]).min(*length),
                None => length.saturating_sub(1),
            };
            if of == Generic::TakeLast {
                *begin += *length - stay;
            }
            *length = stay;
        }
        Ok(Column::new(Data::List(lists), active))
    }

    fn asked(&mut self, at: Key, of: Generic, mut asking: Asking) -> Result<Column, &'static str> {
        if of == Generic::UpdateWhere {
            return Ok(self.updated(at, asking));
        }
        if of == Generic::SortBy {
            return self.sorted_by(at, asking);
        }
        asking.holds = self.answers(at, asking.calls);
        let chosen = asking.chosen(of != Generic::RemoveWhere);
        let Asking { active, lists, .. } = &asking;
        if of == Generic::RemoveWhere {
            let (mut lengths, mut stay) = (vec![0; active.len()], Vec::new());
            for (lane, element) in chosen {
                lengths[lane] += 1;
                stay.push(element);
            }
            let lists = Lists::of_lengths(lengths, lists.of.pick(&stay));
            return Ok(Column::new(Data::List(lists), active.clone()));
        }
        let mut found = vec![None; active.len()];
        for (lane, element) in chosen {
            if of == Generic::FindLast || found[lane].is_none() {
                found[lane] = Some(element);
            }
        }
        Ok(self.options(&lists.of, found, active.clone()))
    }

    /// The lists in the order of the keys that the function has given (DATA-20).
    fn sorted_by(&mut self, at: Key, asking: Asking) -> Result<Column, &'static str> {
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
        let (lengths, elements) = self.elements_of(&lists, &active)?;
        let sorted = self.sorted(lengths, &keys, &elements, &lists)?;
        Ok(Column::new(sorted, active))
    }

    /// The lists with the new elements in the places of those that the first function holds for (LIB-48).
    fn updated(&mut self, at: Key, asking: Asking) -> Column {
        let new = match asking.calls {
            0 => Data::joined(&[]),
            calls => self.applied(at, &vec![true; calls]).data,
        };
        self.leave(at);
        let Asking {
            active,
            lists,
            holds,
            ..
        } = &asking;
        let (mut holds, mut changed) = (holds.iter(), 0);
        let (mut lengths, mut pieces) = (vec![0; active.len()], Vec::<Piece<'_>>::new());
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            let (of, begin, length) = lists.piece(lane);
            lengths[lane] = length;
            for (element, &is_changed) in (begin..begin + length).zip(holds.by_ref()) {
                pieces.push(match is_changed {
                    true => (&new, changed, 1),
                    false => (of, element, 1),
                });
                changed += usize::from(is_changed);
            }
        }
        let lists = Lists::of_lengths(lengths, Data::joined(&pieces));
        Column::new(Data::List(lists), active.clone())
    }

    /// In each lane a `Some` with this one of the elements, or a `None`.
    pub(super) fn options(
        &self,
        elements: &Data,
        mut one: Vec<Option<usize>>,
        active: Vec<bool>,
    ) -> Column {
        // What a lane has that gets nothing, or does not compute, has no meaning.
        let on = || (0..active.len()).filter(|&lane| active[lane]);
        let any = on().find_map(|lane| one[lane]);
        let has_none = on().any(|lane| one[lane].is_none());
        for (one, _) in one.iter_mut().zip(&active).filter(|(_, on)| !**on) {
            *one = any;
        }
        let case = one
            .iter()
            .map(|one| if one.is_some() { SOME } else { NONE });
        let case = case.collect();
        let mut payloads = Vec::new();
        if let Some(any) = any {
            let elements_of_each: Vec<usize> = one.iter().map(|one| one.unwrap_or(any)).collect();
            payloads.push((SOME, vec![elements.pick(&elements_of_each)]));
        }
        if has_none {
            payloads.push((NONE, Vec::new()));
        }
        let names = &self.scoped.types[self.scoped.option].names;
        Column::new(Data::of_cases(names, case, payloads), active)
    }

    /// The elements of each list in the list of a lane, one list after the other (LIB-49).
    fn compute_flatten(
        &mut self,
        instance: usize,
        lists: usize,
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let outer = self.elements_in((instance, lists));
        // Where no lane has a list in its own, nothing says of what they are.
        let Data::List(inner) = &*outer.of else {
            return Ok(empty_lists(active));
        };
        let (mut lengths, mut pieces) = (vec![0; active.len()], Vec::<Piece<'_>>::new());
        for (lane, length) in lengths
            .iter_mut()
            .enumerate()
            .filter(|&(lane, _)| active[lane])
        {
            let (_, begin, count) = outer.piece(lane);
            self.more_steps(count)?;
            for list in begin..begin + count {
                *length += inner.length(list);
                pieces.extend((inner.length(list) > 0).then(|| inner.piece(list)));
            }
        }
        self.more_elements(lengths.iter().fold(0, |all, &n| all.saturating_add(n)))?;
        let lists = Lists::of_lengths(lengths, Data::joined(&pieces));
        Ok(Column::new(Data::List(lists), active))
    }
}

impl Asking {
    /// For each lane of the call the lane of the list that its element is in; none where it calls nothing.
    pub(super) fn lanes_of_the_calls(&self) -> Option<Vec<usize>> {
        let lanes = || (0..self.active.len()).filter(|&lane| self.active[lane]);
        let of_all = || lanes().flat_map(|lane| vec![lane; self.lists.length(lane)]);
        // Once it knows which elements it changes, only those.
        let is_changing = self.change.is_none() && !self.holds.is_empty();
        (self.calls > 0).then(|| match is_changing {
            true => self.chosen(true).map(|(lane, _)| lane).collect(),
            false => of_all().collect(),
        })
    }

    /// The elements for which the first function gives this, each with its lane, in their order.
    fn chosen(&self, wanted: bool) -> impl Iterator<Item = (usize, usize)> {
        let lanes = (0..self.active.len()).filter(|&lane| self.active[lane]);
        let elements = lanes.flat_map(|lane| {
            let (_, begin, length) = self.lists.piece(lane);
            (begin..begin + length).map(move |element| (lane, element))
        });
        let holds = elements.zip(&self.holds);
        holds.filter_map(move |(element, &holds)| (holds == wanted).then_some(element))
    }
}
