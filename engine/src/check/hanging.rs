//! Whether something that a program gives to the outside hangs on what is unfinished in it (MATCH-08): on a hole, or on a
//! `match` or an `xfade` that lacks a case.
//!
//! The text alone says it, before the first tick: what goes out hangs on all that its value is computed from, whichever
//! branch holds in a tick, and on what decides whether it goes out at all. What stands under a name that nobody reads, and
//! what stands in an operator that nothing calls, is unfinished too, but nothing hangs on it. The value of `main` goes to
//! no output by itself.

use std::collections::HashMap;

use super::Checker;
use crate::scope::{Given, Role, Target, top_of};

/// What goes out, and what it hangs on, as far as the walk has come.
struct Walk<'c, 'a, 's> {
    checker: &'c Checker<'a, 's>,
    /// The nodes from which a value is computed that goes out, and those among them whose parts have not been looked at.
    needed: Vec<bool>,
    values: Vec<usize>,
    /// The nodes that give something to the outside or call what does, and those among them of which nobody has looked yet
    /// what decides on them.
    acting: Vec<bool>,
    acts: Vec<usize>,
    /// For each operator the calls that run and lead to it.
    calls: HashMap<usize, Vec<usize>>,
}

impl Checker<'_, '_> {
    /// The first hole, or form that lacks a case, on which an output, an effect or a port of the program hangs.
    pub(super) fn hanging(&self) -> Option<usize> {
        let (tree, scoped) = (self.tree, self.scoped);
        let holes = scoped.blanks.iter().chain(&scoped.blank_fields);
        let unfinished: Vec<usize> = holes.chain(self.lacking.keys()).copied().collect();
        if unfinished.is_empty() {
            return None;
        }
        // On a declaration and on the head of an island hangs what the program reads there or gives there.
        let is_in_a_body = |top: usize, node: usize| {
            let mut islands = scoped.outside.islands.iter();
            let island = islands.find(|island| island.node == top);
            island.is_some_and(|island| {
                let mut body = island.body.iter();
                body.any(|&of| (of..scoped.ends[of]).contains(&node))
            })
        };
        let is_declared = |&node: &usize| {
            let top = top_of(tree, node);
            match scoped.roles[top] {
                Role::Source(_) | Role::Stored => true,
                Role::Island => !is_in_a_body(top, node),
                _ => false,
            }
        };
        let declared = unfinished.iter().copied().filter(is_declared);
        let bodies = scoped.outside.islands.iter().flat_map(|of| &of.body);
        let run = self.reached(
            scoped
                .main(tree)
                .into_iter()
                .chain(bodies.copied())
                .collect(),
        );
        let mut walk = Walk {
            checker: self,
            needed: vec![false; scoped.roles.len()],
            values: Vec::new(),
            acting: vec![false; scoped.roles.len()],
            acts: Vec::new(),
            calls: HashMap::new(),
        };
        for (node, role) in scoped
            .roles
            .iter()
            .enumerate()
            .filter(|&(node, _)| run[node])
        {
            let goes_out = matches!(
                role,
                Role::Send { .. }
                    | Role::Save { .. }
                    | Role::Act
                    | Role::Miscalled {
                        gives: Given::Unit,
                        ..
                    }
            );
            if goes_out {
                walk.act(node);
            }
            if matches!(role, Role::Call { .. }) {
                for operator in self.ways.leads(scoped, node) {
                    walk.calls.entry(operator).or_default().push(node);
                }
            }
        }
        walk.goes_on();
        let needed = unfinished.iter().copied().filter(|&of| walk.needed[of]);
        needed.chain(declared).min()
    }
}

impl Walk<'_, '_, '_> {
    /// Something that goes out is computed from this node.
    fn need(&mut self, node: usize) {
        if !std::mem::replace(&mut self.needed[node], true) {
            self.values.push(node);
        }
    }

    fn need_all(&mut self, nodes: &[usize]) {
        nodes.iter().for_each(|&node| self.need(node));
    }

    /// This node gives something to the outside.
    fn act(&mut self, node: usize) {
        if !std::mem::replace(&mut self.acting[node], true) {
            self.acts.push(node);
        }
    }

    fn goes_on(&mut self) {
        loop {
            if let Some(node) = self.acts.pop() {
                self.decided(node);
            } else if let Some(node) = self.values.pop() {
                self.computed(node);
            } else {
                return;
            }
        }
    }

    /// The parts from which this node is computed.
    fn computed(&mut self, node: usize) {
        let Checker { tree, scoped, .. } = *self.checker;
        match &scoped.roles[node] {
            // The other bindings and expressions give it nothing: those that it reads it names.
            Role::Body { body, .. } | Role::Fn { body, .. } => self.need_all(last(body)),
            Role::EveryWhen {
                condition, body, ..
            }
            | Role::ResetWhen { condition, body } => {
                self.need(*condition);
                self.need_all(last(body));
            }
            Role::ForEach {
                pairs, key, body, ..
            } => {
                pairs.iter().for_each(|&(_, of)| self.need(of));
                self.need_all(key.as_slice());
                self.need_all(last(body));
            }
            &Role::Defop(defop) => self.need_all(last(&scoped.defops[defop].body)),
            role => {
                match role {
                    Role::Name(used) | Role::Apply(used) => self.name(*used),
                    Role::Prev {
                        target: Target::Name(used),
                        ..
                    } => self.name(*used),
                    // Also what stands for an argument that is missing (DEFOP-30).
                    Role::Call { args, .. } => self.need_all(args),
                    _ => {}
                }
                self.need_all(tree.children(node));
                self.need_all(&self.checker.ways.leads(scoped, node));
            }
        }
    }

    /// What the name of this use stands for.
    fn name(&mut self, used: usize) {
        let scoped = self.checker.scoped;
        let binding = &scoped.bindings[scoped.uses[used].binding];
        self.need(binding.reads);
        if let (Role::Element, Role::ForEach { pairs, .. }) =
            (&scoped.roles[binding.reads], &scoped.roles[binding.form()])
        {
            pairs.iter().for_each(|&(_, of)| self.need(of));
        }
    }

    /// What decides whether something goes out here: the arguments with which it is called, and the forms around it.
    fn decided(&mut self, node: usize) {
        let Checker { tree, scoped, .. } = *self.checker;
        match &scoped.roles[node] {
            Role::Send { .. } | Role::Save { .. } | Role::Act | Role::Miscalled { .. } => {
                self.need_all(tree.children(node));
            }
            Role::Call { args, .. } => {
                self.need_all(args);
                self.need_all(tree.children(node));
            }
            Role::Defop(_) => {
                let calls = self.calls.remove(&node).unwrap_or_default();
                return calls.into_iter().for_each(|call| self.act(call));
            }
            Role::Island => return,
            _ => {}
        }
        let Some(around) = tree.parent(node) else {
            return;
        };
        // Nothing in a call runs that lacks something in its text (HOLE-05, GPU-46).
        if self.checker.unfinished.calls.contains(&around) {
            self.need(around);
        }
        match &scoped.roles[around] {
            Role::If { condition, .. } => self.need(*condition),
            Role::EveryWhen { condition, .. } | Role::ResetWhen { condition, .. } => {
                self.need(*condition);
            }
            Role::Match { value, .. } => self.need_with(around, *value),
            Role::Fade { value, time, .. } => {
                self.need_with(around, *value);
                self.need_all(time.as_slice());
            }
            Role::ForEach { pairs, key, .. } => {
                pairs.iter().for_each(|&(_, of)| self.need(of));
                self.need_all(key.as_slice());
            }
            // A step comes after those before it, and in a `repeat` after all of them.
            Role::Sequence(steps) => {
                let before = steps.iter().rev().skip_while(|&&step| step != node).skip(1);
                for &step in before {
                    if self.needed[step] {
                        break;
                    }
                    self.need(step);
                }
            }
            Role::Repeat { times, steps } => {
                self.need_all(times.as_slice());
                self.need_all(steps);
            }
            _ => {}
        }
        self.act(around);
    }

    /// A branch of this form runs by this value. Where it lacks a case, that decides on what goes out in the others too.
    fn need_with(&mut self, form: usize, value: usize) {
        self.need(value);
        self.needed[form] |= self.checker.lacking.contains_key(&form);
    }
}

/// The last of these expressions, which gives the value.
fn last(body: &[usize]) -> &[usize] {
    &body[body.len().saturating_sub(1)..]
}
