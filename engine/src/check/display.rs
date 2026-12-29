//! The clock of the display as the text gives it (`68-lag`): `main` computes a tick for each picture that the screen of the
//! first output shows to which it writes (LAG-21), or as many in a second as stand behind `:rate` there (LAG-22). And what
//! computes in the ticks of this clock (STATE-55).

use std::collections::{HashMap, HashSet};

use super::Checker;
use crate::device::Shows;
use crate::effect::head_of;
use crate::leaf::{self, Kind};
use crate::module::Prefix;
use crate::scope::{Role, top_of};

/// The reason to stop at a clock of the display with another rate than the one without a screen.
const RATE: &str = "a rate of the display";

/// What computes once a picture.
pub(super) struct Pictures<'c, 'a, 's> {
    checker: &'c Checker<'a, 's>,
    /// For each node whether it lies in the body of an `every-when` (STATE-56).
    now_and_then: Vec<bool>,
    main: HashSet<usize>,
    known: HashMap<usize, bool>,
}

impl Pictures<'_, '_, '_> {
    /// Whether what stands at this node computes in the ticks of an island on the clock of the display, `main` among them,
    /// itself or through calls, and in no body of an `every-when`.
    pub(super) fn compute(&mut self, node: usize) -> bool {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        if self.now_and_then[node] {
            return false;
        }
        let first = top_of(tree, node);
        if let Some(&is_one) = self.known.get(&first) {
            return is_one;
        }
        let mut seen = HashSet::from([first]);
        let mut todo = vec![first];
        let mut is_one = false;
        while let Some(top) = todo.pop() {
            if head_of(tree, top) == Some("defop") {
                let calls = self.checker.meant.calls_of(top).iter();
                let calls = calls.filter(|&&call| !self.now_and_then[call]);
                let tops = calls.map(|&call| top_of(tree, call));
                todo.extend(tops.filter(|&top| seen.insert(top)));
                continue;
            }
            let island = scoped.outside.island_at(top);
            let shows = island.is_some_and(|island| scoped.outside.islands[island].display);
            is_one |= shows || self.main.contains(&top);
        }
        self.known.insert(first, is_one);
        is_one
    }
}

/// The first output for pictures that `main` writes to in the text (LAG-21).
struct First {
    /// Its name; none where `main` writes to none.
    name: Option<String>,
    /// The names of the outputs before it, and whether `main` may still write to another one before it (FIND-17).
    before: Vec<String>,
    may_be_another: bool,
}

impl<'a, 's> Checker<'a, 's> {
    pub(super) fn pictures(&self) -> Pictures<'_, 'a, 's> {
        let scoped = self.scoped;
        let mut now_and_then = vec![false; scoped.roles.len()];
        for role in &scoped.roles {
            if let Role::EveryWhen { body, .. } = role {
                for &node in body {
                    now_and_then[node..scoped.ends[node]].fill(true);
                }
            }
        }
        Pictures {
            checker: self,
            now_and_then,
            main: scoped.main(self.tree).into_iter().collect(),
            known: HashMap::new(),
        }
    }

    fn first_output(&self) -> First {
        let (tree, scoped) = (self.tree, self.scoped);
        let of_main = self.reached(scoped.main(tree));
        // What the program names so itself is no operator of the language (LET-08, DEFOP-08), also where that is not written as
        // it must be.
        let is_defined = tree.tops().iter().any(|&top| {
            let name = tree.children(top).get(1);
            tree.head(top) == Some("defop")
                && name.is_some_and(|&name| tree.leaf(name) == Some("output"))
        });
        let is_its_own = |node: usize| match scoped.roles[node] {
            Role::Apply(_) | Role::Call { .. } => true,
            _ => {
                let head = tree.nodes()[tree.children(node)[0]].prefix();
                is_defined && head != Some(Prefix::OfTheLibrary)
            }
        };
        let is_an_output = |&node: &usize| tree.head(node) == Some("output") && !is_its_own(node);
        let outputs = (0..scoped.roles.len()).filter(is_an_output);
        let name = |node: usize| tree.children(node).get(1).map(|&name| tree.text(name));
        // One that is not written as it must be names its output, too (FIND-12).
        let is_for_pictures = |node: usize| {
            let sink = scoped
                .outside
                .sink(name(node).as_deref().unwrap_or_default());
            sink.is_some_and(|sink| scoped.outside.sinks[sink].shows == Shows::Picture)
        };
        let is_written = |node: usize| matches!(scoped.roles[node], Role::Send { .. });
        let mut of_pictures = outputs.clone().filter(|&node| of_main[node]);
        let first = of_pictures.find(|&node| is_for_pictures(node));
        let first = first.and_then(name);
        // Where it stands in what is not written as it must be, anything can still come before it.
        let mut written = outputs
            .clone()
            .filter(|&node| of_main[node] && is_written(node));
        let begins = written.find(|&node| first.is_some() && name(node) == first);
        let is_before = |&node: &usize| begins.is_none_or(|begins| node < begins);
        // What may come into a hole there, or is one: an output, or a call of an operator that has one.
        let mut holes = scoped
            .may_act
            .iter()
            .filter(|&&hole| of_main[hole])
            .peekable();
        let is_open = holes.peek().is_some();
        let mut blank = outputs.clone().filter(|&node| {
            let mut parts = tree.children(node).iter();
            of_main[node] && parts.any(|&part| tree.is_blank(part))
        });
        let mut others = outputs
            .clone()
            .filter(|&node| is_open && is_written(node) && !of_main[node]);
        let may_be_another = holes.any(is_before)
            || blank.any(|node| is_before(&node))
            || others.any(|node| is_before(&node));
        let before = outputs.filter(|&node| of_main[node] && is_written(node) && is_before(&node));
        First {
            name: first,
            before: before.filter_map(name).collect(),
            may_be_another,
        }
    }

    /// Whether the clock of the display has a rate that the text says, whatever screen shows its pictures (LAG-22), or
    /// may still get one with what comes into a hole (FIND-17).
    pub(super) fn has_a_fixed_rate(&self) -> bool {
        let (tree, outside) = (self.tree, &self.scoped.outside);
        let first = self.first_output();
        let sink = first.name.as_ref().and_then(|name| outside.sink(name));
        if sink.is_some_and(|sink| outside.sinks[sink].rate.is_some()) {
            return true;
        }
        let is_missing = first.before.iter().any(|name| outside.sink(name).is_none());
        let venues = tree
            .tops()
            .iter()
            .filter(|&&top| tree.head(top) == Some("Venue"));
        let mut named = venues.flat_map(|&top| tree.children(top).iter().skip(2));
        named.any(|&node| {
            let parts = tree.children(node);
            let has_a_rate = parts.iter().any(|&part| tree.leaf(part) == Some(":rate"));
            let has_no_name = parts.get(1).is_some_and(|&name| tree.is_blank(name));
            match tree.is_blank(node) {
                true => first.may_be_another || is_missing,
                false => has_a_rate && (first.may_be_another || is_missing && has_no_name),
            }
        })
    }

    /// `:rate` at an output: a number above 0, and only at the first one that `main` writes to (LAG-22).
    pub(super) fn rates_of_the_display(&mut self) {
        let (tree, outside) = (self.tree, &self.scoped.outside);
        let rate_of = |name: &str| outside.sinks[outside.sink(name)?].rate;
        let of_pictures = outside.of_pictures.iter();
        let rates = of_pictures.filter_map(|(node, name)| Some((*node, name, rate_of(name)?)));
        let rates: Vec<_> = rates.filter(|&(.., rate)| !tree.is_blank(rate)).collect();
        if rates.is_empty() {
            return;
        }
        let first = self.first_output();
        let is_first = |name: &str| first.name.as_deref() == Some(name);
        for (node, name, rate) in rates {
            let number = tree
                .leaf(rate)
                .filter(|&text| leaf::kind(text) == Kind::Number);
            let number = number.map(|text| text.parse().expect("it is a number"));
            let is_a_rate = number.is_some_and(|number: f32| number > 0.0);
            let is_elsewhere = first.name.is_some() && !is_first(name) && !first.may_be_another;
            if !is_a_rate || is_elsewhere {
                self.found_there("E-GERAET-02", self.line(node));
            } else if is_first(name) && number != Some(60.0) {
                self.leave_open(RATE);
            }
        }
    }
}
