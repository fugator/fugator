//! Where a number goes (`83-state-operators`), and the hints on it. That of `(seconds t)` for a time of the show
//! (STATE-52): a wave of these seconds gets coarse after days (STATE-53), and their product with something that changes in
//! the show leaps, the further the longer the show runs (STATE-54). And the one that a `prev` gives (STATE-57): where it
//! comes back smaller by a fixed part, what fades does so with each picture, and not with the time (STATE-55, STATE-56,
//! STATE-58).
//!
//! What goes into the body of a function by one call comes out of it at this call alone, so each place counts with the
//! calls by which the number has come into the bodies around it.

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

/// To how many places, each with its calls, the engine follows these numbers and what stands beside them, and how many names
/// and calls it looks at there; and so many more of each for a node of the program.
const MOST_PLACES: usize = 1 << 16;
const MOST_LOOKS: usize = 1 << 20;
const FOR_A_NODE: usize = 1 << 4;
/// How many expressions it looks at behind all that a `prev` looks back at.
const MOST_BEHIND: usize = 1 << 25;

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
    /// How many more places it goes to, and how many more times it looks at an expression, or where a name or a call there
    /// has its value from.
    places: usize,
    looks: usize,
    behind: usize,
    /// What it has found out about expressions: whether they compute with the time that a tick takes, and that nothing
    /// changes in them.
    by_the_time: HashMap<At, bool>,
    standing: HashSet<At>,
}

/// Some nodes and all that stands in them: the first of each and the one behind its last, none in another.
struct Within(Vec<(usize, usize)>);

impl Within {
    fn new(mut parts: Vec<(usize, usize)>) -> Within {
        parts.sort_unstable_by_key(|&(first, end)| (first, std::cmp::Reverse(end)));
        let mut last = 0;
        parts.retain(|&(_, end)| {
            let is_another = end > last;
            last = last.max(end);
            is_another
        });
        Within(parts)
    }

    fn holds(&self, node: usize) -> bool {
        let next = self.0.partition_point(|&(first, _)| first <= node);
        next.checked_sub(1).is_some_and(|k| node < self.0[k].1)
    }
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
        let nodes_in_all = scoped.roles.len();
        let nodes = 0..nodes_in_all;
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
            |&&top: &&usize| matches!(tree.head(top), Some("defop" | "defrecord" | "defenum"));
        for &top in tree.tops().iter().filter(defines) {
            if let Some(name) = tree.children(top).get(1).and_then(|&name| tree.name(name)) {
                unread.entry(name).or_insert(is_apart(top));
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
            places: MOST_PLACES + FOR_A_NODE * nodes_in_all,
            looks: MOST_LOOKS + FOR_A_NODE * nodes_in_all,
            behind: MOST_BEHIND,
            by_the_time: HashMap::new(),
            standing: HashSet::new(),
        }
    }

    /// Counts one more place.
    fn goes_on(&mut self) -> Result<(), &'static str> {
        self.places = self.places.checked_sub(1).ok_or(LARGE)?;
        Ok(())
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
        let (tree, scoped) = (self.tree, self.scoped);
        let Some(over) = tree.parent(place) else {
            return Ok(None);
        };
        let parts = tree.children(over);
        let form = scoped.form_at(tree, over);
        let of = |forms: &[&str]| form.is_some_and(|form| forms.contains(&form));
        let is_first = parts.get(1) == Some(&place);
        if number == Number::Seconds {
            let goes_on = of(&PASSED_ON) || of(&["/"]) && is_first;
            return Ok(goes_on.then_some(over));
        }
        if of(&["*", "/"]) {
            for &part in parts[1..].iter().filter(|&&part| part != place) {
                if self.is_by_the_time(part, calls)? {
                    return Ok(None);
                }
            }
        }
        let is_a_branch = of(&["if"]) && parts[1..].iter().skip(1).any(|&part| part == place);
        if of(&FADED_ON) || of(&FADED_ON_FIRST) && is_first || is_a_branch {
            return Ok(Some(over));
        }
        let Role::Branch { .. } = scoped.roles[over] else {
            return Ok(None);
        };
        let around = tree.parent(over);
        Ok(around.filter(|&form| matches!(scoped.roles[form], Role::Match { .. })))
    }

    /// Whatever the value of this expression can come from: that itself, what gives the names in it their values, and the
    /// operators that it calls or names, whoever calls the body around it.
    fn behind(&mut self, node: usize) -> Result<Within, &'static str> {
        let mut todo = vec![node];
        let mut seen: HashSet<usize> = HashSet::from([node]);
        let mut parts = Vec::new();
        while let Some(node) = todo.pop() {
            let part = (node, self.tree.end(node));
            parts.push(part);
            for &(used, from) in within(&self.reaching, |(node, _)| node, part) {
                let values = match from {
                    From::Name(binding) => self.given_by(used, binding, &Calls::new()),
                    From::Operator(form) => vec![(form, Calls::new())],
                };
                self.behind = self.behind.checked_sub(1 + values.len()).ok_or(LARGE)?;
                let values = values.into_iter().map(|(value, _)| value);
                todo.extend(values.filter(|&value| seen.insert(value)));
            }
        }
        Ok(Within::new(parts))
    }

    /// Wherever this number of this expression arrives, itself the first (STATE-52, STATE-57): of all places, or of those
    /// alone.
    fn arriving(
        &mut self,
        node: usize,
        number: Number,
        only: Option<&Within>,
    ) -> Result<Vec<At>, &'static str> {
        let mut places = vec![(node, Calls::new())];
        let mut seen: HashSet<At> = places.iter().cloned().collect();
        let mut next = 0;
        while let Some((place, calls)) = places.get(next).cloned() {
            next += 1;
            let mut more = vec![(value_place(self.tree, self.scoped, place), calls.clone())];
            if let Some(&name) = self.program.names.get(&place) {
                let uses = self.program.uses_of(name).iter();
                more.extend(uses.map(|&used| (used, calls.clone())));
            }
            if let Some(to) = self.program.given_to(place) {
                let inside = entered(&calls, to.call);
                let params = to.parameters.iter();
                let params = params.filter_map(|&(of, number)| self.program.param(of, number));
                let uses = params.flat_map(|param| self.program.uses_of(param));
                more.extend(uses.map(|&used| (used, inside.clone())));
            }
            if let Some(on) = self.goes_through(number, place, &calls)? {
                more.push((on, calls.clone()));
            }
            if let Some(over) = self.tree.parent(place) {
                let parts = self.tree.children(over);
                if self.is_a_function(over) && parts.last() == Some(&place) {
                    // What a call puts in comes out there alone.
                    match self.last_into(over, &calls) {
                        Some(last) => more.push((calls[last], calls[..last].to_vec())),
                        None => {
                            let all = self.meant.calls_of(over).iter();
                            more.extend(all.map(|&call| (call, calls.clone())));
                        }
                    }
                }
            }
            more.retain(|&(place, _)| only.is_none_or(|only| only.holds(place)));
            for of in more {
                if seen.insert(of.clone()) {
                    self.goes_on()?;
                    places.push(of);
                }
            }
        }
        Ok(places)
    }

    /// Whether this expression, in the body that these calls run, reads something that changes in the show: itself, in what
    /// gives a name in it its value, or in the body of an operator that it calls (STATE-54).
    fn changes(&mut self, node: usize, calls: &Calls) -> Result<bool, &'static str> {
        let mut todo = vec![(node, calls.clone())];
        let mut seen: HashSet<At> = todo.iter().cloned().collect();
        while let Some((node, calls)) = todo.pop() {
            self.looks = self.looks.checked_sub(1).ok_or(LARGE)?;
            if self.standing.contains(&(node, calls.clone())) {
                continue;
            }
            let part = (node, self.tree.end(node));
            if !within(&self.changing, |node| node, part).is_empty() {
                return Ok(true);
            }
            let reaching = within(&self.reaching, |(node, _)| node, part).to_vec();
            for (used, from) in reaching {
                let values = match from {
                    From::Name(binding) => {
                        let of = self.scoped.bindings[binding].form();
                        if matches!(self.scoped.roles[of], Role::Island) {
                            return Ok(true);
                        }
                        self.given_by(used, binding, &calls)
                    }
                    From::Operator(form) => vec![(form, self.inside(used, &calls))],
                };
                self.looks = self.looks.checked_sub(1 + values.len()).ok_or(LARGE)?;
                for of in values {
                    if seen.insert(of.clone()) {
                        self.goes_on()?;
                        todo.push(of);
                    }
                }
            }
        }
        self.standing.extend(seen);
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
                        self.goes_on()?;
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
                    self.goes_on()?;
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
            for (place, calls) in following.arriving(node, Number::Seconds, None)? {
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
        let mut looking = nodes.iter().filter_map(looks_back).peekable();
        let mut found = BTreeSet::new();
        if looking.peek().is_none() {
            return Ok(found);
        }
        let mut pictures = self.pictures();
        if self.has_a_fixed_rate() {
            return Ok(found);
        }
        let mut following = Following::new(tree, scoped, &self.meant);
        // Whether what a product gives arrives there.
        let mut products: HashMap<(usize, usize), bool> = HashMap::new();
        for (node, held) in looking {
            if !pictures.compute(node) {
                continue;
            }
            // What does not stand behind that comes back to it on no way.
            let behind = following.behind(held)?;
            for (place, calls) in following.arriving(node, Number::Fading, Some(&behind))? {
                let times = tree.parent(place);
                let times = times.filter(|&form| scoped.form_at(tree, form) == Some("*"));
                let Some(times) = times else {
                    continue;
                };
                if !behind.holds(times) {
                    continue;
                }
                if following
                    .goes_through(Number::Fading, place, &calls)?
                    .is_none()
                {
                    continue;
                }
                let arrives = match products.get(&(times, held)) {
                    Some(&arrives) => arrives,
                    None => {
                        let places = following.arriving(times, Number::Fading, Some(&behind))?;
                        let arrives = places.iter().any(|&(place, _)| place == held);
                        products.insert((times, held), arrives);
                        arrives
                    }
                };
                if !arrives {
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
