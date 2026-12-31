//! Lists in the kernel of a sample ([`super::samples`]). Where the kernel of a texel goes over a list in a loop
//! ([`super::loops`]), this one is written out for each of its elements: so each voice of a `for-each` has a place
//! of its own for its state in the row of numbers that goes from sample to sample. Only a long `range` is gone over in a
//! loop here, too.
//!
//! How many elements a list has, which of them a `filter` keeps and which keys they have, the kernel takes from
//! what the numbers say as it is made. Where that hangs on a number that a sample computes, the kernel says so
//! beside a mark, and the walk computes the first sample in which it is something else ([`Builder::as_now`]). So
//! the elements of a `for-each` are the same in all samples of a kernel: they come and go only in the walk.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::cells::{Cells, Element, ElementKey};
use super::collections::MOST_ELEMENTS;
use super::each::keys_of;
use super::held::{Agree, Held, What};
use super::kernel::{At, Builder, NO_KERNEL};
use super::loops::function_of;
use super::pooled::State;
use super::samples::{Lies, NOT_NOW};
use crate::collection::Operation;
use crate::column::Data;
use crate::kernel::{Scalar, Step};
use crate::library::Head;
use crate::op::Op;
use crate::reading::Edge;
use crate::scope::Role;

/// How many elements a list has at most that is written out.
pub(super) const MOST_ITEMS: usize = 64;
/// The same in a tick of `main` for one whose elements the program writes down itself: no block computes them.
const MOST_WRITTEN: usize = 1 << 12;

/// A list of which each element is there by itself.
pub(super) struct Items {
    pub(super) elements: Vec<Held>,
}

/// What waits for the bodies of functions, or of a `for-each`, that are written out for elements.
pub(super) struct Unrolled {
    pub(super) waits: Vec<At>,
    then: Then,
}

enum Then {
    /// They are the keys, if the program gives any, and what the bodies give for these elements; beside them the
    /// steps that count as well.
    Each(Vec<usize>),
    /// They are the keys of these elements.
    Keys(Vec<Vec<Held>>, Vec<usize>),
    /// They say which of these elements stay.
    Filter(Arc<Items>),
    /// It is the value so far, and these elements are still to come, the next one last.
    Fold(Vec<Held>, Held),
}

/// The elements of a `for-each` whose state the cells hold, each with its key and its rank among those that have
/// the same.
#[derive(Clone)]
pub(super) struct Keyed {
    /// The `for-each`, and the body in which it stands.
    pub(super) at: At,
    pub(super) keys: Vec<(ElementKey, usize)>,
    /// Whether these are the ones whose state the cells hold. Else no sample can compute them.
    pub(super) are_there: bool,
}

impl Cells {
    /// The lane of the element with this key and rank in the instance of a `for-each`, in this lane around it, and
    /// how many lanes that has.
    pub(super) fn lane_of(
        &self,
        instance: usize,
        around: usize,
        (key, rank): &(ElementKey, usize),
    ) -> Option<(usize, usize)> {
        let elements = self.elements.get(&instance)?;
        let is_it = |of: &Option<Element>| {
            let of = of.as_ref();
            of.is_some_and(|of| of.around == around && of.rank == *rank && of.key == *key)
        };
        let lane = elements.iter().position(is_it)?;
        Some((lane, elements.len()))
    }

    /// Whether the elements that a `for-each` has in this lane around it are these, and none of them is new.
    pub(super) fn has_these(
        &self,
        instance: Option<usize>,
        around: usize,
        keys: &[(ElementKey, usize)],
    ) -> bool {
        let Some(instance) = instance else {
            return keys.is_empty();
        };
        let there = self.elements.get(&instance).into_iter();
        let there = there.flat_map(|of| of.iter()).flatten();
        there.filter(|of| of.around == around).count() == keys.len()
            && !self.came.contains_key(&instance)
            && keys
                .iter()
                .all(|key| self.lane_of(instance, around, key).is_some())
    }
}

/// The list that this is; none where that is not computed yet. No sample of a kernel has an event, so a list of
/// them has none.
fn items_of(held: &Held) -> Result<Option<Arc<Items>>, &'static str> {
    match &held.what {
        What::Items(items) => Ok(Some(Arc::clone(items))),
        What::Unknown => Ok(None),
        What::Same(data) => match &**data.read() {
            Data::Events(of) if of.iter().all(|of| of.values.is_empty()) => {
                let elements = Vec::new();
                Ok(Some(Arc::new(Items { elements })))
            }
            Data::Events(_) => Err(NOT_NOW),
            _ => Err(NO_KERNEL),
        },
        _ => Err(NO_KERNEL),
    }
}

/// The same of a list over whose elements something goes that is written out for each of them.
fn short_items_of(held: &Held) -> Result<Option<Arc<Items>>, &'static str> {
    match items_of(held)? {
        Some(items) if items.elements.len() > MOST_ITEMS => Err(NO_KERNEL),
        items => Ok(items),
    }
}

impl<'t> Builder<'_, 't, '_, '_> {
    /// A list of these elements. Whoever goes over it needs all that they compute, as on the CPU.
    pub(super) fn items(&mut self, elements: Vec<Held>) -> Result<Held, &'static str> {
        if elements.len() > MOST_ITEMS {
            return Err(NO_KERNEL);
        }
        self.list_of(elements)
    }

    /// The same where the program writes each of them down.
    pub(super) fn written_items(&mut self, elements: Vec<Held>) -> Result<Held, &'static str> {
        if elements.len() > MOST_WRITTEN || !self.is_of_a_tick() {
            return self.items(elements);
        }
        self.list_of(elements)
    }

    fn list_of(&mut self, elements: Vec<Held>) -> Result<Held, &'static str> {
        self.more_parts(1 + elements.len())?;
        let steps: Vec<usize> = elements.iter().filter_map(|of| of.step).collect();
        self.with(What::Items(Arc::new(Items { elements })).into(), steps)
    }

    /// The mark of a sample that can be computed only as long as these steps say what they do now; none where they
    /// say the same in every sample.
    fn as_now(&mut self, steps: &[usize]) -> Result<Option<usize>, &'static str> {
        let changes = |step: &usize| {
            let of = &self.steps[*step];
            !matches!(of, Step::Literal(_) | Step::Outside(_) | Step::Mark)
        };
        let steps: Vec<usize> = steps.iter().copied().filter(changes).collect();
        if steps.is_empty() {
            return Ok(None);
        }
        let now = steps.iter().map(|&step| self.now(step));
        let now = now.collect::<Result<_, _>>()?;
        let mark = self.mark()?;
        self.expects(mark, steps.clone(), now)?;
        // What a note gives is not needed by that alone.
        self.push(Step::With(mark, steps)).map(Some)
    }

    /// The mark of what no sample can compute.
    fn never(&mut self) -> Result<usize, &'static str> {
        let step = self.push(Step::Literal(Scalar::Bool(false)))?;
        let mark = self.mark()?;
        self.expects(mark, vec![step], vec![Scalar::Bool(true)])?;
        Ok(mark)
    }

    fn holds_now(&mut self, step: usize) -> Result<bool, &'static str> {
        match self.now(step)? {
            Scalar::Bool(holds) => Ok(holds),
            _ => unreachable!("the checker gives a Bool"),
        }
    }

    fn int_now(&mut self, step: usize) -> Result<i32, &'static str> {
        match self.now(step)? {
            Scalar::Int(n) => Ok(n),
            _ => unreachable!("the checker gives an Int"),
        }
    }

    pub(super) fn int(&mut self, n: usize) -> Result<usize, &'static str> {
        let n = i32::try_from(n).expect("far fewer elements");
        self.push(Step::Literal(Scalar::Int(n)))
    }

    /// The one of two lists of different lengths that the condition takes now.
    pub(super) fn the_one_taken(
        &mut self,
        condition: usize,
        a: &Held,
        b: &Held,
    ) -> Result<Held, &'static str> {
        let one = match self.holds_now(condition)? {
            true => a,
            false => b,
        };
        let mark = self.as_now(&[condition])?;
        self.with(one.clone(), mark)
    }

    /// `(for-each [x xs …] …)`; none while it waits for its keys and its bodies.
    pub(super) fn each_in_a_sample(
        &mut self,
        at: At,
        lists: &[Held],
        in_a_circle: bool,
    ) -> Result<Option<Held>, &'static str> {
        if lists.iter().any(|of| matches!(of.what, What::List(_))) {
            // Each round of a loop goes over another element, and no state is there for each of them.
            if self.has_state_in_elements(at) || self.has_cells(at.1) {
                return Err(NO_KERNEL);
            }
            let held = self.each_of(at, lists, in_a_circle)?;
            let also: Vec<usize> = lists.iter().filter_map(|list| list.step).collect();
            return self.with(held, also).map(Some);
        }
        let mut all = Vec::new();
        for list in lists {
            match short_items_of(list)? {
                Some(list) => all.push(list),
                None => return Ok(Some(What::Unknown.into())),
            }
        }
        // Up to the end of the shortest, or of the first, the others read in a circle (EACH-10).
        let shortest = all.iter().map(|of| of.elements.len()).min();
        let shortest = shortest.expect("it goes over something");
        let many = match in_a_circle && shortest > 0 {
            true => all[0].elements.len(),
            false => shortest,
        };
        let (index, key) = self.index_and_key(at);
        let mut given = Vec::new();
        for k in 0..many {
            self.more_parts(all.len())?;
            let of = all
                .iter()
                .map(|of| of.elements[k % of.elements.len()].clone());
            let mut of: Vec<Held> = of.collect();
            if index {
                let k = self.int(k)?;
                of.push(Held::of_step(k));
            }
            given.push(of);
        }
        let also = lists.iter().filter_map(|list| list.step).collect();
        // Without state only one that has no value says something: then the `for-each` has none either (FAIL-02).
        let counts = |&key: &usize| self.has_state_in_elements(at) || !self.surely_has_a_value(key);
        let Some(key) = key.filter(counts) else {
            return self.begin_the_elements(at, given, Vec::new(), also);
        };
        // A key holds no state.
        let mut waits = Vec::new();
        self.writes_out(at, at.1, given.len())?;
        for given in &given {
            let body = self.body_of_each(at, given.clone())?;
            waits.push((body, key));
        }
        let then = Then::Keys(given, also);
        self.unrolled.insert(at, Unrolled { waits, then });
        Ok(None)
    }

    /// Whether the cells know the elements of this `for-each`.
    fn has_state_in_elements(&self, (body, node): At) -> bool {
        self.bodies[body].state.is_some()
            && (self.walk.scoped.state_of_elements[node] || self.walk.now().cells.keeps)
    }

    /// Whether nothing in this expression can fail or lack something, as far as that is easy to see.
    fn surely_has_a_value(&self, node: usize) -> bool {
        let scoped = self.walk.scoped;
        let (mut todo, mut met) = (vec![node], BTreeSet::new());
        while let Some(node) = todo.pop() {
            if !met.insert(node) {
                continue;
            }
            match &scoped.roles[node] {
                Role::Literal | Role::Constant(_) | Role::Element => {}
                Role::Param if scoped.default_of(node).is_none() => {}
                Role::Name(used) => todo.push(self.walk.expression(*used)),
                Role::Operator(_) | Role::Text(_) => todo.extend(self.walk.arguments(node)),
                Role::Named { args, .. } => todo.extend(args),
                Role::If {
                    condition,
                    then,
                    otherwise,
                } => todo.extend([condition, then, otherwise]),
                _ => return false,
            }
        }
        true
    }

    /// The key that this value is, and the step that gives it, if one does.
    fn key_of(&mut self, held: &Held) -> Result<(ElementKey, Option<usize>), &'static str> {
        match &held.what {
            What::Value => {
                let step = self.number(held)?;
                Ok((ElementKey::Int(self.int_now(step)?), Some(step)))
            }
            What::Same(data) if matches!(**data.read(), Data::String(_) | Data::Id(_)) => {
                Ok((keys_of(data.read()).remove(0), None))
            }
            _ => Err(NO_KERNEL),
        }
    }

    /// Writes the body out for elements whose binders have these values, and with these keys; without any the place
    /// is the key (EACH-26).
    fn begin_the_elements(
        &mut self,
        at: At,
        given: Vec<Vec<Held>>,
        keys: Vec<Held>,
        mut also: Vec<usize>,
    ) -> Result<Option<Held>, &'static str> {
        let (body, node) = at;
        let around = self.bodies[body].state;
        let mut lies = vec![Lies::Stateless; given.len()];
        let mut inner = None;
        if self.has_state_in_elements(at) {
            let mut steps = Vec::new();
            let mut all: Vec<(ElementKey, usize)> = Vec::new();
            for k in 0..given.len() {
                let key = match keys.get(k) {
                    Some(key) => {
                        let (key, step) = self.key_of(key)?;
                        steps.extend(step);
                        key
                    }
                    None => ElementKey::Int(i32::try_from(k).expect("far fewer elements")),
                };
                // EACH-28.
                let rank = all.iter().filter(|(of, _)| *of == key).count();
                all.push((key, rank));
            }
            also.extend(self.as_now(&steps)?);
            let state = around.expect("its elements have state");
            let cells = &self.walk.now().cells;
            inner = state.instance.and_then(|of| cells.called_at((of, node)));
            let are_there = state.is_there && cells.has_these(inner, state.lane, &all);
            if !are_there {
                also.push(self.never()?);
                inner = None;
            } else if !all.is_empty()
                && let Some(resets) = self.resets(at)?
            {
                // The elements after it are others (EACH-14, EACH-15).
                let mark = self.mark()?;
                self.expects(mark, vec![resets], vec![Scalar::Bool(false)])?;
                also.extend([resets, mark]);
            }
            let of = all.iter().cloned();
            lies = of
                .map(|(key, rank)| match are_there {
                    true => Lies::Element(key, rank),
                    false => Lies::Nowhere,
                })
                .collect();
            let keys = all;
            self.are_keyed(Keyed {
                at,
                keys,
                are_there,
            });
        }
        // The binders run with the body.
        if self.has_cells(node) {
            also.push(self.mark()?);
        }
        let mark = also.last().copied();
        let mut waits = Vec::new();
        self.writes_out(at, node, given.len())?;
        for (number, (given, lies)) in given.into_iter().zip(lies).enumerate() {
            let of = self.body_of_each(at, given)?;
            self.bodies[of].state = around.map(|around| {
                let lane = match (&lies, inner) {
                    (Lies::Element(key, rank), Some(inner)) => {
                        let key = (key.clone(), *rank);
                        self.walk.now().cells.lane_of(inner, around.lane, &key)
                    }
                    _ => None,
                };
                State {
                    instance: inner,
                    call: Some(at),
                    lane: lane.map_or(0, |(lane, _)| lane),
                    number,
                    is_there: lane.is_some(),
                }
            });
            if around.is_some() && self.has_cells(node) {
                let elements = self.elements.as_mut().expect("it has some");
                elements.marks.insert((of, node), mark.expect("just made"));
            }
            self.lies(of, lies);
            waits.push(self.result_of(of));
        }
        let then = Then::Each(also);
        self.unrolled.insert(at, Unrolled { waits, then });
        Ok(None)
    }

    /// Goes on once what it waited for is there.
    pub(super) fn go_on_unrolled(
        &mut self,
        at: At,
        of: Unrolled,
    ) -> Result<Option<Held>, &'static str> {
        let given: Vec<Held> = of.waits.iter().map(|&at| self.given(at)).collect();
        if given.iter().any(|of| matches!(of.what, What::Unknown)) {
            return Ok(Some(What::Unknown.into()));
        }
        match of.then {
            Then::Keys(elements, also) if self.has_state_in_elements(at) => {
                self.begin_the_elements(at, elements, given, also)
            }
            Then::Keys(elements, mut also) => {
                for key in &given {
                    also.extend(match key.what {
                        What::Value => Some(self.number(key)?),
                        _ => key.step,
                    });
                }
                self.begin_the_elements(at, elements, Vec::new(), also)
            }
            Then::Each(also) => {
                let items = self.items(given)?;
                self.with(items, also).map(Some)
            }
            Then::Filter(list) => {
                let (mut stay, mut steps) = (Vec::new(), Vec::new());
                for (element, keep) in list.elements.iter().zip(&given) {
                    let keep = self.number(keep)?;
                    steps.push(keep);
                    if self.holds_now(keep)? {
                        stay.push(element.clone());
                    }
                }
                let mark = self.as_now(&steps)?;
                let items = self.items(stay)?;
                self.with(items, mark).map(Some)
            }
            Then::Fold(rest, step) => {
                let so_far = given
                    .into_iter()
                    .next()
                    .expect("the function gives something");
                self.fold_over(at, so_far, rest, &step)
            }
        }
    }

    /// The next step of a `fold` over these elements, the next one last.
    fn fold_over(
        &mut self,
        at: At,
        so_far: Held,
        mut rest: Vec<Held>,
        step: &Held,
    ) -> Result<Option<Held>, &'static str> {
        let Some(element) = rest.pop() else {
            return Ok(Some(so_far));
        };
        let Some(function) = function_of(step)? else {
            return Ok(Some(What::Unknown.into()));
        };
        self.writes_out(at, function.base, rest.len() + 1)?;
        let body = self.body(function, vec![so_far, element])?;
        let waits = vec![self.result_of(body)];
        let then = Then::Fold(rest, step.clone());
        self.unrolled.insert(at, Unrolled { waits, then });
        Ok(None)
    }

    /// An operation over these arguments and the value of its option, as [`Builder::operation`].
    pub(super) fn operation_in_a_sample(
        &mut self,
        at: At,
        of: Operation,
        args: &[Held],
        option: Option<Held>,
    ) -> Result<Option<Held>, &'static str> {
        let all = args.iter().chain(&option);
        if all.into_iter().any(|of| matches!(of.what, What::Unknown)) {
            return Ok(Some(What::Unknown.into()));
        }
        // What goes over a long `range` is a loop here, too.
        let is_long = |of: &Held| matches!(of.what, What::List(_));
        if args.iter().any(is_long) {
            self.is_no_longer_than_the_walk_takes(of, args)?;
            return self.operation(at, of, args, option);
        }
        match (of, args) {
            (Operation::Iterate | Operation::IterateUntil, _) => {
                self.operation(at, of, args, option)
            }
            (Operation::Range, [n]) => {
                let given = n;
                let mut n = self.number(n)?;
                if let Some(most) = &option {
                    let most = self.number(most)?;
                    n = self.at_most(n, Some(most))?;
                }
                let many = usize::try_from(self.int_now(n)?).unwrap_or(0);
                if many > MOST_ITEMS {
                    return self.operation(at, of, std::slice::from_ref(given), option);
                }
                let mark = self.as_now(&[n])?;
                let places = (0..many).map(|k| self.int(k).map(Held::of_step));
                let places = places.collect::<Result<_, _>>()?;
                let items = self.items(places)?;
                self.with(items, mark).map(Some)
            }
            (Operation::Bounded, [list, most]) => {
                let Some(list) = items_of(list)? else {
                    return Err(NO_KERNEL);
                };
                let most = self.number(most)?;
                let many = usize::try_from(self.int_now(most)?).unwrap_or(0);
                let mark = self.as_now(&[most])?;
                let first = list.elements.iter().take(many).cloned().collect();
                let items = self.items(first)?;
                self.with(items, mark).map(Some)
            }
            (Operation::Append, [_, _]) => {
                let mut all = Vec::new();
                for list in args {
                    let list = items_of(list)?.ok_or(NO_KERNEL)?;
                    all.extend(list.elements.iter().cloned());
                }
                self.items(all).map(Some)
            }
            (Operation::Filter, [list, keep]) => {
                let list = short_items_of(list)?.ok_or(NO_KERNEL)?;
                let keep = function_of(keep)?.ok_or(NO_KERNEL)?;
                let mut waits = Vec::new();
                self.writes_out(at, keep.base, list.elements.len())?;
                for element in &list.elements {
                    let body = self.body(keep.clone(), vec![element.clone()])?;
                    waits.push(self.result_of(body));
                }
                let then = Then::Filter(list);
                self.unrolled.insert(at, Unrolled { waits, then });
                Ok(None)
            }
            (Operation::Fold, [first, list, step]) => {
                let list = short_items_of(list)?.ok_or(NO_KERNEL)?;
                let rest = list.elements.iter().rev().cloned().collect();
                self.fold_over(at, first.clone(), rest, step)
            }
            (of, [list]) if of.is_aggregate() => {
                if self.walk.typed.open_aggregates.contains(&at.1) {
                    return Err(NO_KERNEL);
                }
                let list = items_of(list)?.ok_or(NO_KERNEL)?;
                self.aggregate_in_a_sample(at, of, &list, option).map(Some)
            }
            _ => Err(NO_KERNEL),
        }
    }

    /// The walk stops at a list with too many elements. A loop over all of them comes to its own end before that; what
    /// does not look at each has to know that there are fewer.
    fn is_no_longer_than_the_walk_takes(
        &self,
        of: Operation,
        args: &[Held],
    ) -> Result<(), &'static str> {
        let goes_over_all = matches!(
            of,
            Operation::Fold
                | Operation::Sum
                | Operation::Mean
                | Operation::MinOf
                | Operation::MaxOf
        );
        let lists = args.iter().filter_map(|of| match &of.what {
            What::List(list) => Some(list.lengths()),
            _ => None,
        });
        let is_short = |&length: &usize| match self.steps[length] {
            Step::Literal(Scalar::Int(n)) => n <= MOST_ELEMENTS as i32,
            _ => goes_over_all,
        };
        match lists.flatten().all(is_short) {
            true => Ok(()),
            false => Err(NO_KERNEL),
        }
    }

    /// An aggregate over these elements (COLL-46), or the value of its `:else` where there is none (COLL-49).
    fn aggregate_in_a_sample(
        &mut self,
        (_, node): At,
        of: Operation,
        list: &Items,
        otherwise: Option<Held>,
    ) -> Result<Held, &'static str> {
        let elements = &list.elements;
        if of == Operation::Count {
            return self.int(elements.len()).map(Held::of_step);
        }
        if elements.is_empty() {
            return match otherwise {
                Some(otherwise) => Ok(otherwise),
                None => self.over_nothing(node, of),
            };
        }
        if let (Operation::Sum | Operation::Mean, What::Record(first)) = (of, &elements[0].what) {
            // Each component by itself (COLL-71).
            let names = std::sync::Arc::clone(&first.names);
            let mut components = Vec::new();
            for k in 0..first.fields.len() {
                let of_each = elements.iter().map(|element| match &element.what {
                    What::Record(of) => self.number(&of.fields[k]),
                    _ => Err(NO_KERNEL),
                });
                let of_each = of_each.collect::<Result<_, _>>()?;
                components.push(self.tree_of(of, of_each).map(Held::of_step)?);
            }
            return self.record(names, components);
        }
        let numbers = elements.iter().map(|element| self.number(element));
        let numbers = numbers.collect::<Result<_, _>>()?;
        self.tree_of(of, numbers).map(Held::of_step)
    }

    /// What an aggregate gives over a list without an element (COLL-50, COLL-72).
    fn over_nothing(&mut self, node: usize, of: Operation) -> Result<Held, &'static str> {
        let typed = self.walk.typed;
        let is_a_sum = matches!(of, Operation::Sum | Operation::Mean);
        if typed.sums_of_anything.contains(&node) {
            return Err(NO_KERNEL);
        }
        let zero = |float: bool| match float {
            true => Scalar::Float(0.0),
            false => Scalar::Int(0),
        };
        if let Some(vector) = typed.vectors.get(&node).filter(|_| is_a_sum) {
            let zeros = (0..vector.count).map(|_| {
                let zero = zero(!vector.of_int);
                self.push(Step::Literal(zero)).map(Held::of_step)
            });
            let zeros = zeros.collect::<Result<_, _>>()?;
            return self.record(vector.names(), zeros);
        }
        let zero = match of {
            Operation::Any => Scalar::Bool(false),
            Operation::All => Scalar::Bool(true),
            _ => zero(typed.floats[node]),
        };
        self.value(Step::Literal(zero))
    }

    /// The aggregate over these numbers, of which there are some: neighbours in pairs, level by level, a last one
    /// left over goes up a level unchanged (COLL-52).
    fn tree_of(&mut self, of: Operation, numbers: Vec<usize>) -> Result<usize, &'static str> {
        let many = numbers.len();
        let is_float = matches!(self.zero(numbers[0]), Scalar::Float(_));
        let mut level = numbers;
        while level.len() > 1 {
            let mut next = Vec::new();
            for pair in level.chunks(2) {
                next.push(match *pair {
                    [a, b] => self.two_of(of, a, b, is_float)?,
                    _ => pair[0],
                });
            }
            level = next;
        }
        let all = level[0];
        if of != Operation::Mean {
            return Ok(all);
        }
        let many = i32::try_from(many).expect("far fewer elements");
        let many = self.push(Step::Literal(match is_float {
            true => Scalar::Float(many as f32),
            false => Scalar::Int(many),
        }))?;
        self.push(Step::Call(Op::Divide, vec![all, many]))
    }

    /// Two of them together.
    fn two_of(
        &mut self,
        of: Operation,
        a: usize,
        b: usize,
        is_float: bool,
    ) -> Result<usize, &'static str> {
        let head = match of {
            Operation::Sum | Operation::Mean => {
                return self.push(Step::Call(Op::Add, vec![a, b]));
            }
            Operation::Any => Head::Or,
            Operation::All => Head::And,
            _ if !is_float && of == Operation::MinOf => Head::Min,
            _ if !is_float && of == Operation::MaxOf => Head::Max,
            Operation::MinOf | Operation::MaxOf => {
                // The first of those that are equal, and not NaN beside a number (COLL-77).
                let less = match of {
                    Operation::MinOf => vec![b, a],
                    _ => vec![a, b],
                };
                let better = self.push(Step::Call(Op::Less, less))?;
                let is_one = self.push(Step::Call(Op::Equal, vec![a, a]))?;
                let is_none = self.push(Step::Call(Op::Not, vec![is_one]))?;
                let or = Op::Library(Head::Or);
                let takes = self.push(Step::Call(or, vec![better, is_none]))?;
                return self.push(Step::If(takes, b, a));
            }
            _ => return Err(NO_KERNEL),
        };
        self.push(Step::Call(Op::Library(head), vec![a, b]))
    }

    /// The element of a list at this place, and whether it has one (DATA-26 to DATA-28); none where it has no
    /// element at all.
    pub(super) fn item_at(
        &mut self,
        list: &Held,
        at: &Held,
        edge: Option<Edge>,
    ) -> Result<Option<(Held, usize)>, &'static str> {
        let list = short_items_of(list)?.ok_or(NO_KERNEL)?;
        let Some((last, others)) = list.elements.split_last() else {
            return Ok(None);
        };
        let at = self.number(at)?;
        let [zero, many] = [0, list.elements.len()].map(|n| self.int(n));
        let (zero, many) = (zero?, many?);
        let mut call = |op: Op, a: usize, b: usize| self.push(Step::Call(op, vec![a, b]));
        let (place, is_there) = match edge {
            None => {
                let [before, inside] = [call(Op::Less, at, zero)?, call(Op::Less, at, many)?];
                let not = self.push(Step::Call(Op::Not, vec![before]))?;
                (at, self.both(Some(not), inside)?)
            }
            Some(Edge::Clamp) => {
                let least = call(Op::Library(Head::Max), at, zero)?;
                let last = self.int(list.elements.len() - 1)?;
                let place = Step::Call(Op::Library(Head::Min), vec![least, last]);
                let holds = self.push(Step::Literal(Scalar::Bool(true)))?;
                (self.push(place)?, holds)
            }
            Some(Edge::Wrap) => {
                let rest = call(Op::Modulo, at, many)?;
                let above = call(Op::Add, rest, many)?;
                let place = call(Op::Modulo, above, many)?;
                (place, self.push(Step::Literal(Scalar::Bool(true)))?)
            }
            Some(Edge::Zero | Edge::Mirror) => unreachable!("`at` has two rules (DATA-29)"),
        };
        let mut held = last.clone();
        for (k, element) in others.iter().enumerate().rev() {
            let k = self.int(k)?;
            let is_it = self.push(Step::Call(Op::Equal, vec![place, k]))?;
            held = self.either(is_it, element, &held)?;
        }
        Ok(Some((held, is_there)))
    }

    /// The first element of a list or its last one (LIB-46).
    pub(super) fn item_at_an_end(&mut self, list: &Held, last: bool) -> Result<Held, &'static str> {
        let items = items_of(list)?.ok_or(NO_KERNEL)?;
        let item = match last {
            true => items.elements.last(),
            false => items.elements.first(),
        };
        let holds = self.push(Step::Literal(Scalar::Bool(true)))?;
        self.item_or_none(item.map(|item| (item.clone(), holds)))
    }

    /// Whether an element of the list equals this value (DATA-34).
    pub(super) fn is_an_item(&mut self, list: &Held, wanted: &Held) -> Result<Held, &'static str> {
        let list = short_items_of(list)?.ok_or(NO_KERNEL)?;
        let mut any = self.push(Step::Literal(Scalar::Bool(false)))?;
        for element in &list.elements {
            let is_it = self.agree(element, wanted, Agree::Equal)?;
            let or = Op::Library(Head::Or);
            any = self.push(Step::Call(or, vec![any, is_it]))?;
        }
        Ok(Held::of_step(any))
    }
}
