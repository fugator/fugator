//! What a hole leaves open of a call (FIND-17): which instance the name of a method takes, what it does with what it gets,
//! and what a form gives on that ends in a hole.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::Checker;
use super::types::Type;
use super::types::Types;
use crate::scope::Role;

impl<'t, 'a> Checker<'t, 'a> {
    /// Whether this form may call what it gets, or leave it be: its operator is not chosen yet, or a hole leaves open which
    /// method it calls.
    pub(super) fn is_not_known(&self, form: usize) -> bool {
        self.meant.is_not_chosen(form)
            || self
                .named_by(form)
                .is_some_and(|name| self.ways.is_left_open(name))
    }

    /// The places at which a call gets something that it may compute in a GPU body: one whose operator is not chosen yet, and
    /// one that a hole may make a call of a method which does, or which gives it on. In these places it is `written`.
    pub(super) fn places_that_may_compute_there(&self, written: &[bool]) -> HashSet<usize> {
        let (tree, scoped) = (self.tree, self.scoped);
        let mut uses: HashMap<usize, Vec<usize>> = HashMap::new();
        for used in &scoped.uses {
            let binding = scoped.bindings[used.binding].name;
            uses.entry(binding).or_default().push(used.node);
        }
        let is_the_head = |node: usize| {
            let up = tree.parent(node);
            up.is_some_and(|up| tree.children(up)[0] == node)
        };
        let may_be_one = |param: usize| {
            let mut uses = uses.get(&param).into_iter().flatten();
            uses.any(|&node| !is_the_head(node) || written[node])
        };
        let mut found = HashSet::new();
        for form in 0..scoped.roles.len() {
            if self.meant.is_not_chosen(form) {
                found.extend(tree.children(form));
            } else if let Some(name) = self.named_by(form).filter(|_| tree.leaf(form).is_none())
                && self.ways.is_left_open(name)
            {
                let methods = self.ways.each_it_may_be(name);
                for (number, &arg) in tree.children(form)[1..].iter().enumerate() {
                    let mut params = methods.iter().filter_map(|&of| {
                        let number = scoped.number_in_method(tree, of, number)?;
                        scoped.params_of(of).get(number)
                    });
                    if params.any(|&param| may_be_one(param)) {
                        found.insert(arg);
                    }
                }
            }
        }
        found
    }

    /// Whether only what stands in a hole says what this gives: a hole, a name for one, a call whose operator is open, or a
    /// form or a function that gives on nothing but such.
    pub(super) fn is_only_a_hole(&self, node: usize) -> bool {
        let (tree, scoped) = (self.tree, self.scoped);
        let (mut todo, mut seen) = (vec![node], HashSet::new());
        while let Some(node) = todo.pop() {
            let node = scoped.behind_names(node);
            if self.is_not_known(node) {
                continue;
            }
            // What gives on only itself gives nothing.
            if !seen.insert(node) {
                return false;
            }
            let parts = tree.children(node);
            let last = |node: &usize| tree.children(*node).last().copied();
            let given: Vec<usize> = match scoped.form_at(tree, node) {
                Some("match") => parts.iter().skip(2).filter_map(last).collect(),
                Some("if") => parts.iter().skip(2).copied().collect(),
                Some("let" | "do") => parts.last().copied().into_iter().collect(),
                _ => self.meant.by(node).iter().filter_map(last).collect(),
            };
            if given.is_empty() {
                return false;
            }
            todo.extend(given);
        }
        true
    }

    /// Whether only another expression is at fault that this has such a type in a GPU body, such as another branch: what stands
    /// in the hole could be something else if a hole stood there, too, and the other one has its finding.
    pub(super) fn is_typed_from_beside(
        &mut self,
        node: usize,
        is_wanted: &dyn Fn(&Types, Type) -> bool,
    ) -> bool {
        let is_there = |checker: &mut Self, node: usize| {
            let holds = |checker: &mut Checker<'t, 'a>, of| is_wanted(&checker.types, of);
            !checker
                .lines_where(checker.typ(node), node, &holds)
                .is_empty()
        };
        if !self.is_only_a_hole(node) || !is_there(self, node) {
            return false;
        }
        let beside = 0..self.of.len();
        let beside = beside.filter(|&other| {
            self.of[other].is_some() && !self.lies_in(node, other) && is_there(self, other)
        });
        let beside: HashSet<usize> = beside.collect();
        let mut other = Checker {
            open_outputs: self.open_outputs.clone(),
            emptied: Rc::new(beside),
            ..Checker::new(
                self.tree,
                self.scoped,
                self.known.clone(),
                Types::new(),
                HashMap::new(),
            )
        };
        other = other.rounds();
        if let Some(reason) = other.unstated {
            self.unstated.get_or_insert(reason);
        }
        !is_there(&mut other, node)
    }

    /// Whether this is what a loop over a pool on the GPU computes: there it computes, whatever it gives (GPU-05).
    pub(super) fn is_the_body_of_a_loop(&self, node: usize) -> bool {
        let form = self.tree.parent(node).map(|form| &self.scoped.roles[form]);
        matches!(form, Some(Role::ForEach { .. }))
    }
}
