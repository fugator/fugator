//! Rasters that are lifted together and of which only the run says whether they have the same size (RASTER-24).
//! Where they have not, nothing comes out, and a hint says so if something keeps what it had before (FAIL-37). The
//! engine gives no such hint, so it stops where the program has something that could.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::Checker;
use crate::part::FAILURE;
use crate::scope::{Fit, Role};

/// How many expressions the comparison looks at before it takes sizes for different.
const MOST_LOOKED_AT: usize = 1 << 16;

/// The size of a raster, or a size, as the text shows it: equal for two that are equal in every tick.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Shown {
    /// This text, with what the names in it stand for.
    Text(String, Vec<Shown>),
    /// What stands at this node, and nowhere else.
    At(usize),
    /// What this binding has.
    Bound(usize),
    /// What this name stands for that no text shows.
    Named(String),
}

impl Shown {
    /// Whether the text alone says it, so that it is the same in every tick.
    fn is_settled(&self) -> bool {
        matches!(self, Shown::Text(_, names) if names.iter().all(Shown::is_settled))
    }
}

/// What a call gives the parameters of an operator: for the binding of each the argument, and what is given where the
/// call stands.
#[derive(Default)]
struct Given(HashMap<usize, (usize, Rc<Given>)>);

struct Sizes<'c, 't, 'a> {
    checker: &'c Checker<'t, 'a>,
    /// The binding of each leaf that binds a name.
    bindings: HashMap<usize, usize>,
    /// The binding of each leaf that is a use of one.
    used: HashMap<usize, usize>,
    /// For each operator the calls of it.
    calls: Vec<Vec<usize>>,
    looked_at: usize,
}

impl Checker<'_, '_> {
    /// Stops where the hint of FAIL-37 may stand: at rasters whose sizes the text does not show to be equal, beside
    /// something that keeps what it had, or an effect.
    pub(super) fn sizes_that_may_differ(&mut self) {
        if !self.keeps_something() {
            return;
        }
        let mut sites: Vec<usize> = self.lifts.iter().copied().collect();
        sites.sort_unstable();
        sites.retain(|&id| {
            let is_reported = self.there.contains(&(self.line(id), "E-GROESSE-01"));
            !is_reported && self.lifted_there(id).len() > 1
        });
        if sites.is_empty() {
            return;
        }
        let mut sizes = Sizes::new(self);
        let is_loose = |&id: &usize| sizes.is_loose(id);
        if sites.iter().any(is_loose) {
            self.unstated.get_or_insert(FAILURE);
        }
    }

    /// Whether the program has a cell, an effect or a port.
    fn keeps_something(&self) -> bool {
        self.scoped.roles.iter().any(|role| {
            role.cells() > 0
                || matches!(
                    role,
                    Role::Prev { .. }
                        | Role::EveryWhen { .. }
                        | Role::Send { .. }
                        | Role::Save { .. }
                        | Role::Island
                        | Role::Source(_)
                )
        })
    }
}

impl<'c, 't, 'a> Sizes<'c, 't, 'a> {
    fn new(checker: &'c Checker<'t, 'a>) -> Self {
        let scoped = checker.scoped;
        let mut calls = vec![Vec::new(); scoped.defops.len()];
        for (node, role) in scoped.roles.iter().enumerate() {
            if let Role::Call { defop, .. } = role {
                calls[*defop].push(node);
            }
        }
        let bindings = scoped.bindings.iter().enumerate();
        Sizes {
            checker,
            bindings: bindings.map(|(k, binding)| (binding.name, k)).collect(),
            used: scoped.uses.iter().map(|of| (of.node, of.binding)).collect(),
            calls,
            looked_at: 0,
        }
    }

    /// Whether the text shows, on one of the ways of calls to this place, two sizes that are not the same.
    fn is_loose(&mut self, id: usize) -> bool {
        let rasters = self.checker.lifted_there(id);
        let ways = self.ways_to(id, &mut Vec::new());
        ways.iter().any(|given| {
            let sizes: HashSet<Shown> = rasters
                .iter()
                .map(|&raster| self.shown(raster, given, &mut Vec::new()))
                .collect();
            sizes.len() > 1 || self.looked_at > MOST_LOOKED_AT
        })
    }

    /// What is given at this place, once for each way of calls that leads to it.
    fn ways_to(&mut self, id: usize, seen: &mut Vec<usize>) -> Vec<Rc<Given>> {
        self.looked_at += 1;
        let mut ways = Vec::new();
        if let Some(defop) = self.checker.scoped.defop_around(id)
            && !seen.contains(&defop)
            && self.looked_at <= MOST_LOOKED_AT
        {
            seen.push(defop);
            for call in self.calls[defop].clone() {
                let outer = self.ways_to(call, seen);
                ways.extend(outer.iter().map(|outer| self.given_by(call, outer)));
            }
            seen.pop();
        }
        if ways.is_empty() {
            ways.push(Rc::default());
        }
        ways
    }

    /// What this call gives the parameters of its operator.
    fn given_by(&self, call: usize, outer: &Rc<Given>) -> Rc<Given> {
        let Role::Call {
            defop,
            args,
            fit: Fit::Fits,
            ..
        } = &self.checker.scoped.roles[call]
        else {
            return Rc::default();
        };
        let params = self.checker.scoped.defops[*defop].params.iter();
        let is_written = |arg: usize| self.checker.tree.parent(arg) == Some(call);
        let given = params.zip(args).filter(|&(_, &arg)| is_written(arg));
        let given = given.filter_map(|(param, &arg)| {
            Some((*self.bindings.get(param)?, (arg, Rc::clone(outer))))
        });
        Rc::new(Given(given.collect()))
    }

    fn shown(&mut self, node: usize, given: &Rc<Given>, seen: &mut Vec<usize>) -> Shown {
        self.looked_at += 1;
        if seen.contains(&node) || self.looked_at > MOST_LOOKED_AT {
            return Shown::At(node);
        }
        seen.push(node);
        let shown = self.shown_by(node, given, seen);
        seen.pop();
        shown
    }

    fn shown_by(&mut self, node: usize, given: &Rc<Given>, seen: &mut Vec<usize>) -> Shown {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        if self.is_a_path(node) {
            return Shown::Text(tree.text(node), Vec::new());
        }
        if let Some(&binding) = self.used.get(&node) {
            let of = &scoped.bindings[binding];
            return match given.0.get(&binding) {
                Some((arg, outer)) => self.shown(*arg, &Rc::clone(outer), seen),
                None if scoped.roles[of.form()].is_let() => self.shown(of.expression, given, seen),
                None => Shown::Bound(binding),
            };
        }
        if tree.name(node).is_some() {
            return Shown::Named(tree.text(node));
        }
        let args = tree.children(node).get(1..).unwrap_or_default();
        let one_of = |branches: Vec<usize>, sizes: &mut Self, seen: &mut Vec<usize>| {
            let each = branches.iter();
            let shown: HashSet<Shown> = each.map(|&k| sizes.shown(k, given, seen)).collect();
            let mut shown = shown.into_iter();
            match (shown.next(), shown.next()) {
                (Some(only), None) => only,
                _ => Shown::At(node),
            }
        };
        match (&scoped.roles[node], scoped.form_at(tree, node), args) {
            (_, Some("let" | "do"), &[.., last]) => self.shown(last, given, seen),
            (_, Some("if"), &[_, ref branches @ ..]) => one_of(branches.to_vec(), self, seen),
            (Role::Match { branches, .. }, ..) => {
                let expressions = branches.iter().filter_map(|&k| match scoped.roles[k] {
                    Role::Branch { expression, .. } => Some(expression),
                    _ => None,
                });
                one_of(expressions.collect(), self, seen)
            }
            (_, Some("size-of" | "generate" | "fill"), &[of, ..]) => self.shown(of, given, seen),
            (Role::Prev { .. }, _, &[_, start, ..]) => {
                let shown = self.shown(start, given, seen);
                match shown.is_settled() {
                    true => shown,
                    false => Shown::At(node),
                }
            }
            (Role::Call { defop, .. }, ..) => match tree.children(scoped.defops[*defop].node) {
                [.., last] => {
                    let given = self.given_by(node, given);
                    self.shown(*last, &given, seen)
                }
                [] => Shown::At(node),
            },
            _ => match self.checker.lifted_there(node).first() {
                Some(&first) if self.checker.lifts.contains(&node) => {
                    self.shown(first, given, seen)
                }
                _ => {
                    let names = (node..tree.end(node)).filter(|&k| {
                        k != node
                            && !self.is_a_path(k)
                            && (self.used.contains_key(&k) || self.is_the_head_of_a_call(k))
                    });
                    let names: Vec<usize> = names.collect();
                    let names = names.into_iter().map(|k| match self.used.contains_key(&k) {
                        true => self.shown(k, given, seen),
                        false => Shown::Named(tree.text(k)),
                    });
                    Shown::Text(tree.text(node), names.collect())
                }
            },
        }
    }

    /// Whether a field path stands here: what it leads to, no other text says.
    fn is_a_path(&self, leaf: usize) -> bool {
        self.used.contains_key(&leaf) && !self.checker.tree.fields(leaf).is_empty()
    }

    /// Whether the name of an operator stands here at the head of a call: what the call gives, the text does not say.
    fn is_the_head_of_a_call(&self, leaf: usize) -> bool {
        let tree = self.checker.tree;
        tree.parent(leaf).is_some_and(|call| {
            tree.children(call).first() == Some(&leaf)
                && matches!(self.checker.scoped.roles[call], Role::Call { .. })
        })
    }
}
