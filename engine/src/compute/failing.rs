//! What fails with a text and what catches it (`88-failure`): `raise`, `catch`, `and-then` and the names of the
//! library that end with `!`.

use std::sync::Arc;

use super::cells::Key;
use super::lacking::Lacks;
use super::maps::lanes_of;
use super::{Task, Walk};
use crate::Lack;
use crate::column::{Column, Data, Mask};
use crate::library::{BuiltIn, ERR, NONE, OK, SOME};

impl Walk<'_, '_, '_> {
    /// `(raise e)`: it fails with a text, or hands on an `Error` as it is (FAIL-14).
    pub(super) fn compute_raise(&mut self, error: Key, active: &[bool]) -> Column {
        let why = |lane: usize| match &self.computed(error).data {
            Data::String(texts) => Lack::of(&texts[lane]),
            error => match error.fields() {
                [Data::String(texts), Data::Bool(unfinished)] => Lack {
                    unfinished: unfinished[lane],
                    ..Lack::of(&texts[lane])
                },
                _ => unreachable!("an Error has these fields"),
            },
        };
        let why = (0..active.len()).map(|lane| active[lane].then(|| why(lane)));
        self.fails_so(why.collect())
    }

    /// `(catch e)`: in each lane `Ok` with the value of the expression, or `Err` with why it has none (FAIL-21).
    pub(super) fn compute_catch(&mut self, caught: Key, mut active: Mask) -> Column {
        let mut why: Lacks = (0..active.len())
            .map(|lane| active[lane].then(|| self.lack(caught, lane)).flatten())
            .collect();
        if self.catches_no_hole {
            let is_open = |why: &mut Lack| why.unfinished;
            let open: Lacks = why.iter_mut().map(|why| why.take_if(is_open)).collect();
            active = active
                .iter()
                .zip(&open)
                .map(|(&on, open)| on && open.is_none())
                .collect();
            let none = self.fails_so(open);
            if !active.contains(&true) {
                return none;
            }
        }
        let mut payloads = Vec::new();
        // No lane has a payload that is not there.
        if let Some(column) = self.column(caught) {
            payloads.push((OK, vec![column.data.clone()]));
        }
        if why.iter().any(Option::is_some) {
            let nothing: Arc<str> = Arc::from("");
            let texts = why.iter().map(|why| match why {
                Some(why) => Arc::clone(&why.text),
                None => Arc::clone(&nothing),
            });
            let is_unfinished = |why: &Option<Lack>| why.as_ref().is_some_and(|why| why.unfinished);
            let unfinished = why.iter().map(is_unfinished);
            let fields = vec![
                Data::String(texts.collect()),
                Data::Bool(unfinished.collect()),
            ];
            let names = &self.scoped.types[self.scoped.error].names;
            payloads.push((ERR, vec![Data::record(names, fields, active.len())]));
        }
        let otherwise = payloads[0].0;
        let case = why
            .iter()
            .map(|why| if why.is_some() { ERR } else { otherwise });
        let names = &self.scoped.types[self.scoped.built_in(BuiltIn::Result)].names;
        Column::new(Data::of_cases(names, case.collect(), payloads), active)
    }

    /// In each lane the one of these elements that it has. Where it has none, the operator of this name fails
    /// (FAIL-18, FAIL-33, DATA-30).
    pub(super) fn or_fails(
        &mut self,
        name: &str,
        elements: &Data,
        one: &[Option<usize>],
        active: Mask,
    ) -> Column {
        let lost = one.iter().zip(&*active);
        let lost: Vec<bool> = lost.map(|(one, &on)| on && one.is_none()).collect();
        let none = self.fails(&lost, &Lack::of(name));
        let Some(any) = lanes_of(&active).find_map(|lane| one[lane]) else {
            return none;
        };
        // What a lane has that does not compute has no meaning.
        let of_each = one.iter().zip(&*active);
        let of_each = of_each.map(|(one, &on)| one.filter(|_| on).unwrap_or(any));
        Column::new(elements.pick(&of_each.collect::<Vec<_>>()), active)
    }

    /// Once the arguments are computed, `and-then` calls its function with what is in the `Ok` or the `Some`
    /// (FAIL-32).
    pub(super) fn begin_and_then(
        &mut self,
        at: Key,
        [first, function]: [usize; 2],
        active: &Mask,
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        let (first, function) = ((instance, first), (instance, function));
        if !self.has(first, active) || !self.has(function, active) {
            return Ok(false);
        }
        let (there, held) = self.held_in(first, active);
        if let Some(held) = held {
            let functions = self.functions(function);
            let given = Column::new(held, there.clone());
            self.apply(at, &functions, vec![given], &there)?;
        }
        Ok(true)
    }

    /// What it needs: its arguments, and then the results of what it has called.
    pub(super) fn needs_of_and_then(&self, at: Key, args: [usize; 2], active: &Mask) -> Vec<Task> {
        match (self.has_begun(at, active), self.applied.contains_key(&at)) {
            (true, true) => self.needs_of_the_applied(at, active),
            (true, false) => Vec::new(),
            _ => Task::each(at.0, args, active),
        }
    }

    pub(super) fn compute_and_then(&self, at: Key, first: usize, active: Mask) -> Column {
        let first = (at.0, first);
        let (there, _) = self.held_in(first, &active);
        let given = there.contains(&true).then(|| self.applied(at, &there));
        // The other case goes on as it is; what the function takes can have another type than what it gives.
        let is_other: Vec<bool> = active
            .iter()
            .zip(&there)
            .map(|(&on, &is)| on && !is)
            .collect();
        let other = is_other.contains(&true).then(|| {
            let data = &self.computed(first).data;
            let case = match self.holds_with_an_error(first) {
                true => ERR,
                false => NONE,
            };
            let (names, payload) = match data.names_of_cases() {
                Some(names) => (names, data.payload(case).1.to_vec()),
                None => (&self.scoped.types[self.scoped.option].names, Vec::new()),
            };
            Column::new(
                Data::case(names, case, payload, active.len()),
                is_other.clone(),
            )
        });
        Column::select(&is_other, other.as_ref(), given.as_ref(), &active)
    }

    /// In which of these lanes an `Option` or a `Result` holds a value, and those, where a lane has one. It is neither
    /// where a `wait-for` waited for a hole until its time was up, and nothing says which of the two it gives: then its
    /// answer holds nothing (STEP-57).
    pub(super) fn held_in(&self, of: Key, active: &[bool]) -> (Vec<bool>, Option<Data>) {
        let data = &self.computed(of).data;
        if data.names_of_cases().is_none() {
            return (vec![false; active.len()], None);
        }
        let holds = match self.holds_with_an_error(of) {
            true => OK,
            false => SOME,
        };
        let (cases, payload) = data.payload(holds);
        let there = cases.iter().zip(active);
        let there: Vec<bool> = there.map(|(&case, &on)| on && case == holds).collect();
        let held = payload.first().filter(|_| there.contains(&true));
        (there, held.cloned())
    }

    /// Whether the values are those of a `Result` and not of an `Option`.
    fn holds_with_an_error(&self, of: Key) -> bool {
        let names = &self.scoped.types[self.scoped.built_in(BuiltIn::Result)].names;
        let of = self.computed(of).data.names_of_cases();
        of.is_some_and(|of| **of == **names)
    }
}
