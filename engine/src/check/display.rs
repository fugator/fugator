//! The clock of the display as the text gives it (`68-lag`): `main` computes a tick for each picture that the screen of the
//! first output shows to which it writes (LAG-21), or as many in a second as stand behind `:rate` there (LAG-22). And what
//! computes in the ticks of this clock (STATE-55).

use std::collections::{HashMap, HashSet};

use super::Checker;
use crate::device::Shows;
use crate::effect::head_of;
use crate::leaf::{self, Kind};
use crate::module;
use crate::pace::{self, Rate};
use crate::scope::{Hole, Role, is_an_output, top_of};

/// The output for pictures that `main` writes to first, whose screen says how often it computes (LAG-21).
#[derive(Clone, Debug)]
pub(crate) struct Display {
    pub(crate) output: String,
    /// What stands behind its `:rate` (LAG-22).
    pub(crate) rate: Option<Rate>,
}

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

/// What the text says of the first output for pictures that `main` writes to (LAG-21).
struct Found {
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

    fn first_output(&self) -> Found {
        let (tree, scoped) = (self.tree, self.scoped);
        let of_main = self.reached(scoped.main(tree));
        let is_written = |&node: &usize| is_an_output(tree, node, &scoped.roles[node]);
        let outputs = (0..scoped.roles.len()).filter(is_written);
        let name = |node: usize| tree.text(tree.children(node)[1]);
        let is_for_pictures = |node: usize| {
            let sink = scoped.outside.sink(&name(node));
            sink.is_some_and(|sink| scoped.outside.sinks[sink].shows == Shows::Picture)
        };
        let mut of_pictures = outputs.clone().filter(|&node| of_main[node]);
        let first = of_pictures.find(|&node| is_for_pictures(node));
        let is_before = |&node: &usize| first.is_none_or(|first| node < first);
        // What may still come there: an output, or a call of an operator that has one. One with an option that the model
        // does not know (box `options`) is like a hole, too, where `main` leads to it.
        let loose = scoped.first_operators(tree);
        let named = |name: &str| {
            let is_it =
                |of: &usize| tree.name(tree.children(scoped.defops[*of].node)[1]) == Some(name);
            (0..scoped.defops.len()).find(|of| !scoped.defops[*of].free && is_it(of))
        };
        let unread = (0..scoped.roles.len()).filter(|&node| of_main[node]);
        let unread = unread.filter_map(|node| {
            let word = tree.leaf(node).or_else(|| tree.head(node));
            let of = match &scoped.roles[node] {
                Role::Hole { of, .. } if *of == Hole::Defop => named(module::without_fields(word?)),
                _ => loose.get(&node).copied(),
            };
            let of = &scoped.defops[of?];
            (!of.is_typed).then_some([node, of.node])
        });
        let unread: Vec<usize> = unread.flatten().collect();
        let of_holes = scoped.unsettled.iter().filter(|&&node| of_main[node]);
        let mut unsettled = of_holes.chain(&unread);
        let is_open = unsettled.clone().next().is_some();
        let mut others = outputs.clone().filter(|&node| is_open && !of_main[node]);
        let may_be_another = unsettled.any(is_before) || others.any(|node| is_before(&node));
        let before = outputs.filter(|&node| of_main[node] && is_before(&node));
        Found {
            name: first.map(name),
            before: before.map(name).collect(),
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

    /// The first output that `main` writes to, and `:rate` at an output: a number above 0, and only at that one (LAG-22).
    pub(super) fn rates_of_the_display(&mut self) {
        let (tree, outside) = (self.tree, &self.scoped.outside);
        // Without a `Venue` it is the output `main` (LAG-21).
        if !outside
            .sinks
            .iter()
            .any(|sink| sink.shows == Shows::Picture)
        {
            return;
        }
        let rate_of = |name: &str| outside.sinks[outside.sink(name)?].rate;
        let rate_of = |name: &str| rate_of(name).filter(|&rate| !tree.is_blank(rate));
        let number = |rate: usize| {
            let text = tree.leaf(rate);
            text.filter(|&text| leaf::kind(text) == Kind::Number)
        };
        let is_a_rate = |rate: usize| {
            let number = number(rate).map(|text| text.parse().expect("it is a number"));
            number.is_some_and(|number: f32| number > 0.0)
        };
        let first = self.first_output();
        let is_elsewhere = |name: &str| {
            first.name.as_ref().is_some_and(|first| first != name) && !first.may_be_another
        };
        let of_pictures = outside.of_pictures.iter();
        let rates = of_pictures.filter_map(|(node, name)| Some((*node, name, rate_of(name)?)));
        let faults = rates.filter(|(_, name, rate)| !is_a_rate(*rate) || is_elsewhere(name));
        let faults: Vec<usize> = faults.map(|(node, ..)| node).collect();
        let written = first.name.as_deref().and_then(rate_of);
        let written = written.filter(|&rate| is_a_rate(rate)).and_then(number);
        let rate = written.map(|number| pace::rate_of_a_number(number).ok_or(pace::beyond(number)));
        if let Some(Err(reason)) = rate {
            self.leave_open(reason);
        }
        self.display = first.name.map(|output| Display {
            output,
            rate: rate.and_then(Result::ok),
        });
        for node in faults {
            self.found_there("E-GERAET-02", self.line(node));
        }
    }
}
