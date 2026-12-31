//! Where a number goes (`83-state-operators`), and the hints on it. That of `(seconds t)` for a time of the show
//! (STATE-52): a wave of these seconds gets coarse after days (STATE-53), and their product with something that changes in
//! the show leaps, the further the longer the show runs (STATE-54). And the one that a `prev` gives (STATE-57): where it
//! comes back smaller by a fixed part, what fades does so with each picture, and not with the time (STATE-55, STATE-56,
//! STATE-58).
//!
//! What goes into the body of a function by one call comes out of it at this call alone, so each place counts with the
//! calls by which the number has come into the bodies around it.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::Checker;
use super::types::SHOW_TIME;
use crate::calls::LARGE;
use crate::hints::{Program, value_place};
use crate::leaf::{self, Kind};
use crate::meant::Meant;
use crate::read::Tree;
use crate::scope::{Role, Scoped, Target};
use crate::time::Moment;

/// The operators that repeat (STATE-53).
const WAVES: [&str; 5] = ["sin", "cos", "tan", "fract", "mod"];
/// The forms that read what may change while the show runs (STATE-54).
const CHANGING: [&str; 4] = ["control", "port", "fired?", "track"];
/// The operators through which the number goes, beside `/` over a divisor (STATE-52).
const PASSED_ON: [&str; 7] = ["+", "-", "*", "floor-int", "ceil-int", "round-int", "int"];

/// Those through which goes what a `prev` gives, whatever part of them it is (STATE-57).
const FADED_ON: [&str; 4] = ["*", "+", "max", "min"];
/// And those through which it goes where it stands first.
const FADED_ON_FIRST: [&str; 3] = ["-", "/", "clamp"];

/// To how many places the engine follows these numbers and what stands beside them, and how many names and calls it looks
/// at there: a check takes a few seconds for so many. A place in the body of an operator counts once more for each call by
/// which the way has come there, for it is kept with all of them; the first ones do not count.
const MOST_PLACES: usize = 1 << 22;
const FIRST_PLACES: usize = 1 << 16;
const MOST_LOOKS: usize = 1 << 24;

/// The calls by which a value has gone into the bodies around it, from the outside in.
type Calls = Vec<usize>;

/// A node, and the calls in whose bodies it stands.
type At = (usize, Calls);

/// Which number it follows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Number {
    /// The seconds of a time of the show (STATE-52).
    Seconds,
    /// What a `prev` gives (STATE-57).
    Fading,
}

struct Following<'s, 'a> {
    tree: &'s Tree<'a>,
    scoped: &'s Scoped,
    meant: &'s Meant,
    program: Program<'s, 'a>,
    /// The nodes that read something of the show themselves, and those that bring something from elsewhere: a use of a name,
    /// and a call or the bare name of a `defop`; all in reading order.
    changing: Vec<usize>,
    reaching: Vec<(usize, From)>,
    /// The nodes that compute with the time that a tick takes, or may still do so (STATE-58), in
    /// reading order.
    timed: Vec<usize>,
    /// How many places it has gone to, for how many these count, and how many more times it looks at an expression, or where
    /// a name or a call there has its value from.
    places: usize,
    kept: usize,
    looks: usize,
    /// What it has found out about expressions: whether they compute with the time that a tick takes, and whether something
    /// changes in them.
    by_the_time: HashMap<At, bool>,
    is_changing: HashMap<At, bool>,
}

/// Where a node reads something from.
#[derive(Clone, Copy)]
enum From {
    /// What this binding stands for.
    Name(usize),
    /// The body of the `defop` with this form.
    Operator(usize),
}

/// Those of these nodes that lie in the part of the text from one node to another.
fn within<T: Copy>(of: &[T], node: impl Fn(T) -> usize, (from, to): (usize, usize)) -> &[T] {
    let from = of.partition_point(|&of| node(of) < from);
    let to = of.partition_point(|&of| node(of) < to);
    &of[from..to]
}

/// These calls and one more; an operator that calls itself goes in once.
fn entered(calls: &Calls, call: usize) -> Calls {
    let mut calls = calls.clone();
    if !calls.contains(&call) {
        calls.push(call);
    }
    calls
}

impl<'s, 'a> Following<'s, 'a> {
    fn new(tree: &'s Tree<'a>, scoped: &'s Scoped, meant: &'s Meant) -> Following<'s, 'a> {
        let nodes = 0..scoped.roles.len();
        let is_changing = |&node: &usize| {
            let form = scoped.form_at(tree, node);
            form.is_some_and(|form| CHANGING.contains(&form))
        };
        let names = scoped
            .uses
            .iter()
            .map(|of| (of.node, From::Name(of.binding)));
        let operators = nodes.clone().filter_map(|node| match scoped.roles[node] {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                let of = &scoped.defops[defop];
                (of.method.is_none()).then_some((node, From::Operator(of.node)))
            }
            _ => None,
        });
        // A name with two definitions stands for the first one (TYPE-33).
        let loose = scoped.first_operators(tree).into_iter();
        let loose = loose.map(|(node, defop)| (node, &scoped.defops[defop]));
        let loose = loose.filter(|(_, of)| of.method.is_none());
        let loose = loose.map(|(node, of)| (node, From::Operator(of.node)));
        let mut reaching: Vec<(usize, From)> = names.chain(operators).chain(loose).collect();
        reaching.sort_by_key(|&(node, _)| node);
        // What a name stands for whose definition, the first one, is not written as it must be, nobody knows (FIND-12).
        let is_apart = |node: usize| matches!(scoped.roles[node], Role::Apart(_));
        let mut unread: HashMap<&str, bool> = HashMap::new();
        let defines =
            |&node: &usize| matches!(tree.head(node), Some("defop" | "defrecord" | "defenum"));
        for node in nodes.clone().filter(defines) {
            if let Some(name) = tree.children(node).get(1).and_then(|&name| tree.name(name)) {
                // One below the top level is none (DEFOP-01).
                let is_none = is_apart(node) || tree.parent(node).is_some();
                unread.entry(name).or_insert(is_none);
            }
        }
        unread.retain(|_, is_one| *is_one);
        let bound: HashSet<usize> = match unread.is_empty() {
            true => HashSet::new(),
            false => scoped.bindings.iter().map(|of| of.name).collect(),
        };
        let is_timed = |&node: &usize| match scoped.roles[node] {
            Role::Moment(Moment::TickDt | Moment::TickRate) => true,
            Role::Name(_) => false,
            // No leaf but a hole can still become one, and a `_` that binds nothing is none (LET-09).
            _ if tree.is_blank(node) => {
                scoped.blanks.contains(&node) || scoped.blank_fields.contains(&node)
            }
            _ => match tree.leaf(node) {
                None => is_apart(node),
                Some(name) => unread.contains_key(name) && !bound.contains(&node),
            },
        };
        Following {
            tree,
            scoped,
            meant,
            program: Program::new(tree, scoped, meant),
            changing: nodes.clone().filter(is_changing).collect(),
            reaching,
            timed: nodes.filter(is_timed).collect(),
            places: 0,
            kept: 0,
            looks: MOST_LOOKS,
            by_the_time: HashMap::new(),
            is_changing: HashMap::new(),
        }
    }

    /// Counts one more place, to which these calls lead.
    fn goes_on(&mut self, calls: &Calls) -> Result<(), &'static str> {
        self.places += 1;
        self.kept += 1 + calls.len();
        match self.places > FIRST_PLACES && self.kept > MOST_PLACES {
            true => Err(LARGE),
            false => Ok(()),
        }
    }

    /// Whether the body of this form is one of a `defop` or a `fn`, into which its calls take their values and out of which
    /// they bring them (STATE-52). That of a method in an instance is none.
    fn is_a_function(&self, form: usize) -> bool {
        match self.scoped.roles[form] {
            Role::Fn { .. } => true,
            Role::Defop(defop) => !self.scoped.defops[defop].free,
            _ => false,
        }
    }

    /// The last of these calls that runs the body of this function, by its number.
    fn last_into(&self, function: usize, calls: &Calls) -> Option<usize> {
        let into = self.meant.calls_of(function);
        calls.iter().rposition(|call| into.contains(call))
    }

    /// The calculation that makes its number from the one at this place, a part of it, or the form that hands that on; none
    /// where another number comes of it.
    fn goes_through(
        &mut self,
        number: Number,
        place: usize,
        calls: &Calls,
    ) -> Result<Option<usize>, &'static str> {
        let Some(on) = self.may_go_through(number, place) else {
            return Ok(None);
        };
        let is_scaled = matches!(self.scoped.form_at(self.tree, on), Some("*" | "/"));
        if number == Number::Fading && is_scaled {
            let parts = self.tree.children(on);
            for &part in parts[1..].iter().filter(|&&part| part != place) {
                if self.is_by_the_time(part, calls)? {
                    return Ok(None);
                }
            }
        }
        Ok(Some(on))
    }

    /// The same, but for a factor or a divisor with the time that a tick takes, through which what fades does not go
    /// (STATE-58).
    fn may_go_through(&self, number: Number, place: usize) -> Option<usize> {
        let (tree, scoped) = (self.tree, self.scoped);
        let over = tree.parent(place)?;
        let parts = tree.children(over);
        let form = scoped.form_at(tree, over);
        let of = |forms: &[&str]| form.is_some_and(|form| forms.contains(&form));
        let is_first = parts.get(1) == Some(&place);
        if number == Number::Seconds {
            let goes_on = of(&PASSED_ON) || of(&["/"]) && is_first;
            return goes_on.then_some(over);
        }
        let is_a_branch = of(&["if"]) && parts[1..].iter().skip(1).any(|&part| part == place);
        if of(&FADED_ON) || of(&FADED_ON_FIRST) && is_first || is_a_branch {
            return Some(over);
        }
        let Role::Branch { .. } = scoped.roles[over] else {
            return None;
        };
        let around = tree.parent(over);
        around.filter(|&form| matches!(scoped.roles[form], Role::Match { .. }))
    }

    /// The function whose body gives what this place gives.
    fn ended_by(&self, place: usize) -> Option<usize> {
        let over = self.tree.parent(place)?;
        let is_last = self.tree.children(over).last() == Some(&place);
        (is_last && self.is_a_function(over)).then_some(over)
    }

    /// Where what fades at this place can go in one step, whoever calls the body around it; from a binding, which stands
    /// behind the last node, to its uses. [`Following::arriving`] knows no other step.
    fn steps_from(&self, place: usize) -> Vec<usize> {
        let nodes = self.scoped.roles.len();
        if let Some(binding) = place.checked_sub(nodes) {
            return self.program.uses_of(binding).to_vec();
        }
        let mut steps = vec![value_place(self.tree, self.scoped, place)];
        steps.extend(
            self.program
                .names
                .get(&place)
                .map(|&binding| nodes + binding),
        );
        if let Some(to) = self.program.given_to(place) {
            let params = to.parameters.iter();
            let params = params.filter_map(|&(of, number)| self.program.param(of, number));
            steps.extend(params.map(|param| nodes + param));
        }
        steps.extend(self.may_go_through(Number::Fading, place));
        if let Some(function) = self.ended_by(place) {
            steps.extend(self.meant.calls_of(function));
        }
        steps
    }

    /// Of each place, and behind the last one of each binding, the circle on which it lies, as one place on that: all that
    /// lead to one another, where the way goes on from what each of these nodes looks back at to the node. None where no way
    /// from them comes by.
    fn circles(&self, looking: &[(usize, usize)]) -> Vec<Option<usize>> {
        let mut back: HashMap<usize, Vec<usize>> = HashMap::new();
        for &(node, held) in looking {
            back.entry(held).or_default().push(node);
        }
        let steps_from = |place: usize| {
            let mut steps = self.steps_from(place);
            steps.extend(back.get(&place).into_iter().flatten());
            steps
        };
        let places = self.scoped.roles.len() + self.scoped.bindings.len();
        let mut circle = vec![None; places];
        // When the search came to each of them, counted from 1, and the first of those still open to which a way leads back.
        let (mut came, mut first) = (vec![0; places], vec![0; places]);
        let (mut many, mut open) = (0, Vec::new());
        for &(node, _) in looking {
            let mut way: Vec<(usize, Vec<usize>)> = Vec::new();
            let mut next = Some(node).filter(|&node| came[node] == 0);
            loop {
                if let Some(place) = next.take() {
                    many += 1;
                    (came[place], first[place]) = (many, many);
                    open.push(place);
                    way.push((place, steps_from(place)));
                }
                let Some((place, steps)) = way.last_mut() else {
                    break;
                };
                let place = *place;
                match steps.pop() {
                    Some(to) if came[to] == 0 => next = Some(to),
                    Some(to) if circle[to].is_none() => first[place] = came[to].min(first[place]),
                    Some(_) => {}
                    None => {
                        way.pop();
                        if let Some(&(before, _)) = way.last() {
                            first[before] = first[place].min(first[before]);
                        }
                        if first[place] == came[place] {
                            let from = open.iter().rposition(|&of| of == place);
                            for of in open.drain(from.expect("it is open")..) {
                                circle[of] = Some(place);
                            }
                        }
                    }
                }
            }
        }
        circle
    }

    /// Wherever this number of this expression arrives, itself the first (STATE-52, STATE-57): at any place, or at those alone
    /// for which this holds.
    fn arriving(
        &mut self,
        node: usize,
        number: Number,
        is_in: impl Fn(usize) -> bool,
    ) -> Result<Vec<At>, &'static str> {
        let mut places = vec![(node, Calls::new())];
        let mut seen: HashSet<At> = places.iter().cloned().collect();
        let mut next = 0;
        while let Some((place, calls)) = places.get(next).cloned() {
            next += 1;
            let mut more = vec![(value_place(self.tree, self.scoped, place), calls.clone())];
            if let Some(&name) = self.program.names.get(&place) {
                let uses = self.program.uses_of(name).iter();
                let uses = uses.filter(|&&used| is_in(used));
                more.extend(uses.map(|&used| (used, calls.clone())));
            }
            if let Some(to) = self.program.given_to(place) {
                let inside = entered(&calls, to.call);
                let params = to.parameters.iter();
                let params = params.filter_map(|&(of, number)| self.program.param(of, number));
                let uses = params.flat_map(|param| self.program.uses_of(param));
                let uses = uses.filter(|&&used| is_in(used));
                more.extend(uses.map(|&used| (used, inside.clone())));
            }
            if let Some(on) = self.goes_through(number, place, &calls)? {
                more.push((on, calls.clone()));
            }
            if let Some(function) = self.ended_by(place) {
                // What a call puts in comes out there alone.
                match self.last_into(function, &calls) {
                    Some(last) => more.push((calls[last], calls[..last].to_vec())),
                    None => {
                        let all = self.meant.calls_of(function).iter();
                        more.extend(all.map(|&call| (call, calls.clone())));
                    }
                }
            }
            more.retain(|&(place, _)| is_in(place));
            for of in more {
                if seen.insert(of.clone()) {
                    self.goes_on(&of.1)?;
                    places.push(of);
                }
            }
        }
        Ok(places)
    }

    /// Whether this expression, in the body that these calls run, reads something that changes in the show: itself, in what
    /// gives a name in it its value, or in the body of an operator that it calls (STATE-54).
    fn changes(&mut self, node: usize, calls: &Calls) -> Result<bool, &'static str> {
        // Each with the number of the one that has its value from there.
        let mut all = vec![((node, calls.clone()), 0)];
        let mut seen = HashSet::from([(node, calls.clone())]);
        let mut todo = vec![0];
        while let Some(k) = todo.pop() {
            self.looks = self.looks.checked_sub(1).ok_or(LARGE)?;
            let (node, calls) = all[k].0.clone();
            let part = (node, self.tree.end(node));
            let mut is_one = !within(&self.changing, |node| node, part).is_empty();
            match self.is_changing.get(&all[k].0) {
                Some(false) => continue,
                Some(true) => is_one = true,
                None => {}
            }
            let reaching = match is_one {
                true => Vec::new(),
                false => within(&self.reaching, |(node, _)| node, part).to_vec(),
            };
            for (used, from) in reaching {
                let values = match from {
                    From::Name(binding) => {
                        let of = self.scoped.bindings[binding].form();
                        if matches!(self.scoped.roles[of], Role::Island) {
                            is_one = true;
                            break;
                        }
                        self.given_by(used, binding, &calls)
                    }
                    From::Operator(form) => vec![(form, self.inside(used, &calls))],
                };
                self.looks = self.looks.checked_sub(1 + values.len()).ok_or(LARGE)?;
                for of in values {
                    if seen.insert(of.clone()) {
                        self.goes_on(&of.1)?;
                        todo.push(all.len());
                        all.push((of, k));
                    }
                }
            }
            if is_one {
                // So do all on the way there.
                let mut k = k;
                while k > 0 {
                    self.is_changing.insert(all[k].0.clone(), true);
                    k = all[k].1;
                }
                self.is_changing.insert(all[0].0.clone(), true);
                return Ok(true);
            }
        }
        self.is_changing
            .extend(seen.into_iter().map(|of| (of, false)));
        Ok(false)
    }

    /// Whether this expression, in the body that these calls run, computes with the time that a tick takes, or may still do
    /// so once its holes are filled: itself, in what gives a name in it its value, or in the body of an operator that it
    /// calls; where several calls give a name its value, in each of them (STATE-58).
    fn is_by_the_time(&mut self, node: usize, calls: &Calls) -> Result<bool, &'static str> {
        let first = (node, calls.clone());
        if let Some(&is_so) = self.by_the_time.get(&first) {
            return Ok(is_so);
        }
        let mut number = HashMap::from([(first.clone(), 0)]);
        let mut all = vec![first];
        // For each of them whether it is, and what gives each name in it its value, by their numbers.
        let mut is_one: Vec<bool> = Vec::new();
        let mut given: Vec<Vec<Vec<usize>>> = Vec::new();
        while let Some((node, calls)) = all.get(given.len()).cloned() {
            self.looks = self.looks.checked_sub(1).ok_or(LARGE)?;
            let part = (node, self.tree.end(node));
            let known = self.by_the_time.get(&(node, calls.clone())).copied();
            let is_timed = || !within(&self.timed, |node| node, part).is_empty();
            let is_timed = known.unwrap_or_else(is_timed);
            is_one.push(is_timed);
            let mut names = Vec::new();
            let reaching = within(&self.reaching, |(node, _)| node, part).to_vec();
            let is_open = known.is_none() && !is_timed;
            for (used, from) in reaching.into_iter().filter(|_| is_open) {
                let values = match from {
                    From::Name(binding) => self.given_by(used, binding, &calls),
                    From::Operator(form) => vec![(form, self.inside(used, &calls))],
                };
                self.looks = self.looks.checked_sub(1 + values.len()).ok_or(LARGE)?;
                let mut numbers = Vec::new();
                for of in values {
                    let next = all.len();
                    let known = *number.entry(of.clone()).or_insert(next);
                    if known == next {
                        self.goes_on(&of.1)?;
                        all.push(of);
                    }
                    numbers.push(known);
                }
                names.push(numbers);
            }
            given.push(names);
        }
        // What stands behind something else has most often a greater number.
        loop {
            let mut has_more = false;
            for k in (0..all.len()).rev().filter(|&k| !given[k].is_empty()) {
                let is_so = |of: &Vec<usize>| !of.is_empty() && of.iter().all(|&of| is_one[of]);
                if !is_one[k] && given[k].iter().any(is_so) {
                    (is_one[k], has_more) = (true, true);
                }
            }
            if !has_more {
                let is_so = is_one[0];
                self.by_the_time.extend(all.into_iter().zip(is_one));
                return Ok(is_so);
            }
        }
    }

    /// The numbers of the text above 0 and below 1 that this factor may be, each as the form in which it stands, or as the
    /// call that hands it in (STATE-55).
    fn numbers_below_one(
        &mut self,
        (factor, calls): At,
        form: usize,
    ) -> Result<Vec<usize>, &'static str> {
        let mut found = Vec::new();
        let mut seen: HashSet<(At, usize)> = HashSet::new();
        let mut todo = vec![((factor, calls), form)];
        while let Some(((node, calls), form)) = todo.pop() {
            self.looks = self.looks.checked_sub(1).ok_or(LARGE)?;
            if let Some(text) = self.tree.leaf(node)
                && leaf::kind(text) == Kind::Number
            {
                let number: f32 = text.parse().expect("it is a number");
                if text.contains('.') && 0.0 < number && number < 1.0 {
                    found.push(form);
                }
                continue;
            }
            let Role::Name(used) = self.scoped.roles[node] else {
                continue;
            };
            let binding = self.scoped.uses[used].binding;
            for (value, inside) in self.given_by(node, binding, &calls) {
                let over = self.tree.parent(value);
                let is_a_call = |&over: &usize| {
                    matches!(self.scoped.roles[over], Role::Call { .. } | Role::Apply(_))
                };
                let of = ((value, inside), over.filter(is_a_call).unwrap_or(form));
                if seen.insert(of.clone()) {
                    self.goes_on(&of.0.1)?;
                    todo.push(of);
                }
            }
        }
        Ok(found)
    }

    /// The calls in whose bodies the function computes that this node calls or names.
    fn inside(&self, used: usize, calls: &Calls) -> Calls {
        let is_a_call = matches!(self.scoped.roles[used], Role::Call { .. });
        let is_the_head = |up: &usize| self.tree.children(*up).first() == Some(&used);
        let call = match is_a_call {
            true => Some(used),
            false => self.tree.parent(used).filter(is_the_head),
        };
        call.map_or_else(|| calls.clone(), |call| entered(calls, call))
    }

    /// The expressions that give this name its value, each with the calls in whose body it stands: what a `let` binds to it,
    /// the argument of the call that runs this body, or the default, the collections of a `for-each`, what a pattern
    /// compares.
    fn given_by(&self, used: usize, binding: usize, calls: &Calls) -> Vec<At> {
        let of = &self.scoped.bindings[binding];
        let form = of.form();
        let value = match &self.scoped.roles[form] {
            _ if self.is_a_function(form) => {
                let params = self.scoped.params_of(form).iter();
                let Some(number) = params.clone().position(|&param| param == of.name) else {
                    return Vec::new();
                };
                let runs = match self.last_into(form, calls) {
                    Some(last) => vec![(calls[last], calls[..last].to_vec())],
                    None => {
                        let all = self.meant.calls_of(form).iter();
                        all.map(|&call| (call, Calls::new())).collect()
                    }
                };
                let default = self.scoped.default_of(of.name);
                let given = runs.into_iter().filter_map(|(call, before)| {
                    let given = self.program.given_for(call, form, number);
                    Some((given.or(default)?, before))
                });
                return given.collect();
            }
            Role::ForEach { .. } => self.tree.children(form).get(1).copied(),
            role if role.is_let() => Some(of.expression),
            _ => {
                let around = self.tree.parent(form);
                around.and_then(|around| self.tree.children(around).get(1).copied())
            }
        };
        let value = value.map(|value| (value, self.inside(used, calls)));
        value.into_iter().collect()
    }
}

impl Checker<'_, '_> {
    /// The hints on the seconds of the show, `W-HINWEIS-37` and `W-HINWEIS-38`.
    pub(super) fn seconds_of_the_show(&mut self) {
        match self.waves_and_tempos() {
            Ok(found) => {
                for (form, code) in found {
                    self.found_there(code, self.line(form));
                }
            }
            Err(reason) => _ = self.unstated.get_or_insert(reason),
        }
    }

    /// The forms where one belongs, each with its code.
    fn waves_and_tempos(&self) -> Result<BTreeMap<usize, &'static str>, &'static str> {
        let (tree, scoped) = (self.tree, self.scoped);
        let is_of_the_show = |&node: &usize| {
            let is_one = scoped.form_at(tree, node) == Some("seconds");
            is_one
                && matches!(*tree.children(node), [_, time] if self.types.now(self.typ(time)) == SHOW_TIME)
        };
        let seconds = (0..scoped.roles.len()).filter(is_of_the_show);
        let mut found = BTreeMap::new();
        let mut following = None;
        for node in seconds {
            let following =
                following.get_or_insert_with(|| Following::new(tree, scoped, &self.meant));
            for (place, calls) in following.arriving(node, Number::Seconds, |_| true)? {
                let Some(form) = tree.parent(place).filter(|form| !found.contains_key(form)) else {
                    continue;
                };
                let parts = tree.children(form);
                let is_a_product = match scoped.form_at(tree, form) {
                    Some(wave) if WAVES.contains(&wave) => {
                        found.insert(form, "W-HINWEIS-37");
                        continue;
                    }
                    Some("*") => true,
                    Some("/") => parts[1] == place,
                    _ => false,
                };
                let others = parts[1..]
                    .iter()
                    .filter(|&&part| is_a_product && part != place);
                for &part in others {
                    if following.changes(part, &calls)? {
                        found.insert(form, "W-HINWEIS-38");
                    }
                }
            }
        }
        Ok(found)
    }
    /// The hint on what fades with each picture, `W-HINWEIS-39`.
    pub(super) fn fades_with_each_picture(&mut self) {
        match self.fading() {
            Ok(found) => {
                for form in found {
                    self.found_there("W-HINWEIS-39", self.line(form));
                }
            }
            Err(reason) => _ = self.unstated.get_or_insert(reason),
        }
    }

    /// The forms where one belongs.
    fn fading(&self) -> Result<BTreeSet<usize>, &'static str> {
        let (tree, scoped) = (self.tree, self.scoped);
        let looks_back = |&node: &usize| match scoped.roles[node] {
            Role::Prev {
                target: Target::Name(used),
                ..
            } if scoped.form_at(tree, node) == Some("prev") => {
                let of = &scoped.bindings[scoped.uses[used].binding];
                let is_bound = scoped.roles[of.form()].is_let();
                is_bound.then_some((node, of.expression))
            }
            _ => None,
        };
        let nodes: Vec<usize> = (0..scoped.roles.len()).collect();
        let mut looking: Vec<(usize, usize)> = nodes.iter().filter_map(looks_back).collect();
        let mut found = BTreeSet::new();
        if looking.is_empty() {
            return Ok(found);
        }
        let mut pictures = self.pictures();
        if self.has_a_fixed_rate() {
            return Ok(found);
        }
        looking.retain(|&(node, _)| pictures.compute(node));
        let mut following = Following::new(tree, scoped, &self.meant);
        // What does not lie on a circle with them comes back to what they look back at on no way.
        let circles = following.circles(&looking);
        let all: HashSet<usize> = looking.iter().map(|&(_, held)| held).collect();
        // At which of those what a product gives arrives.
        let mut products: HashMap<usize, HashSet<usize>> = HashMap::new();
        for (node, held) in looking {
            let circle = circles[node];
            if circles[held] != circle {
                continue;
            }
            let is_in = |place: usize| circles[place] == circle;
            for (place, calls) in following.arriving(node, Number::Fading, is_in)? {
                let times = tree.parent(place);
                let times = times.filter(|&form| scoped.form_at(tree, form) == Some("*"));
                let Some(times) = times.filter(|&form| is_in(form)) else {
                    continue;
                };
                if following
                    .goes_through(Number::Fading, place, &calls)?
                    .is_none()
                {
                    continue;
                }
                let arrives = match products.entry(times) {
                    Entry::Occupied(known) => known.into_mut(),
                    Entry::Vacant(unknown) => {
                        let places = following.arriving(times, Number::Fading, is_in)?;
                        let places = places.into_iter().map(|(place, _)| place);
                        unknown.insert(places.filter(|place| all.contains(place)).collect())
                    }
                };
                if !arrives.contains(&held) {
                    continue;
                }
                for &factor in tree.children(times)[1..].iter().filter(|&&of| of != place) {
                    let forms = following.numbers_below_one((factor, calls.clone()), times)?;
                    found.extend(forms.into_iter().filter(|&form| pictures.compute(form)));
                }
            }
        }
        Ok(found)
    }
}
