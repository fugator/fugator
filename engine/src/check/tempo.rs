//! Where the number goes that `(seconds t)` gives for a time of the show (`83-state-operators`, STATE-52), and the two hints
//! on it: a wave of these seconds gets coarse after days (STATE-53), and their product with something that changes in the
//! show leaps, the further the longer the show runs (STATE-54).
//!
//! What goes into the body of a function by one call comes out of it at this call alone, so each place counts with the
//! calls by which the number has come into the bodies around it.

use std::collections::{BTreeMap, HashSet};

use super::Checker;
use super::types::SHOW_TIME;
use crate::calls::LARGE;
use crate::hints::{Program, value_place};
use crate::meant::Meant;
use crate::read::Tree;
use crate::scope::{Role, Scoped};

/// The operators that repeat (STATE-53).
const WAVES: [&str; 5] = ["sin", "cos", "tan", "fract", "mod"];
/// The forms that read what may change while the show runs (STATE-54).
const CHANGING: [&str; 4] = ["control", "port", "fired?", "track"];
/// The operators through which the number goes, beside `/` over a divisor (STATE-52).
const PASSED_ON: [&str; 7] = ["+", "-", "*", "floor-int", "ceil-int", "round-int", "int"];

/// To how many places, each with its calls, the engine follows these numbers and what stands beside them, and how many names
/// and calls it looks at there.
const MOST_PLACES: usize = 1 << 16;
const MOST_LOOKS: usize = 1 << 20;

/// The calls by which a value has gone into the bodies around it, from the outside in.
type Calls = Vec<usize>;

struct Following<'s, 'a> {
    tree: &'s Tree<'a>,
    scoped: &'s Scoped,
    meant: &'s Meant,
    program: Program<'s, 'a>,
    /// The nodes that read something of the show themselves, and those that bring something from elsewhere: a use of a name,
    /// and a call or the bare name of a `defop`; all in reading order.
    changing: Vec<usize>,
    reaching: Vec<(usize, From)>,
    /// How many more places it goes to, and how many more times it looks at an expression, or where a name or a call there
    /// has its value from.
    places: usize,
    looks: usize,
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
        let mut reaching: Vec<(usize, From)> = names.chain(operators).collect();
        reaching.sort_by_key(|&(node, _)| node);
        Following {
            tree,
            scoped,
            meant,
            program: Program::new(tree, scoped, meant),
            changing: nodes.filter(is_changing).collect(),
            reaching,
            places: MOST_PLACES,
            looks: MOST_LOOKS,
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

    /// Wherever the number that this expression gives arrives, itself the first (STATE-52).
    fn arriving(&mut self, node: usize) -> Result<Vec<(usize, Calls)>, &'static str> {
        let mut places = vec![(node, Calls::new())];
        let mut seen: HashSet<(usize, Calls)> = places.iter().cloned().collect();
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
            if let Some(over) = self.tree.parent(place) {
                let parts = self.tree.children(over);
                let goes_through = match self.scoped.form_at(self.tree, over) {
                    Some("/") => parts[1] == place,
                    form => form.is_some_and(|form| PASSED_ON.contains(&form)),
                };
                if goes_through {
                    more.push((over, calls.clone()));
                }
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
        let mut seen: HashSet<(usize, Calls)> = todo.iter().cloned().collect();
        while let Some((node, calls)) = todo.pop() {
            self.looks = self.looks.checked_sub(1).ok_or(LARGE)?;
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
        Ok(false)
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
    /// the argument of the call that runs this body, the collections of a `for-each`, what a pattern compares.
    fn given_by(&self, used: usize, binding: usize, calls: &Calls) -> Vec<(usize, Calls)> {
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
                let given = runs.into_iter().filter_map(|(call, before)| {
                    Some((self.program.given_for(call, form, number)?, before))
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
            for (place, calls) in following.arriving(node)? {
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
}
