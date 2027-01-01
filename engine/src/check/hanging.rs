//! Whether something that a program gives to the outside hangs on what is unfinished in it (MATCH-08): on a hole, or on a
//! `match` or an `xfade` that lacks a case.
//!
//! The text alone says it, before the first tick: what goes out hangs on all that its value is computed from, whichever
//! branch holds in a tick, and on what decides whether it goes out at all. What stands under a name that nobody reads, and
//! what stands in an operator that nothing calls, is unfinished too, but nothing hangs on it. The value of `main` is only a
//! look at the program (FAIL-37), also where a program without an output shows it.

use std::collections::HashMap;

use super::Checker;
use super::types::UNIT;
use crate::scope::{Given, Role, Target, What, top_of};

/// What the walk asks of a node: on what this hangs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ask {
    /// Its value.
    Value,
    /// That what is computed in it, and whose value nobody takes, does not lack because of a hole (STEP-31).
    Inside,
    /// That a sequence gets past it: past a step, past what it asks, or past the end of a sequence (STEP-28).
    Past,
    /// That it is computed: it gives something to the outside, or something in it or behind its call does.
    Runs,
    /// The same of a sequence that gives it once, however long it runs behind that.
    Comes,
}

/// What goes out, and what it hangs on, as far as the walk has come.
struct Walk<'c, 'a, 's> {
    checker: &'c Checker<'a, 's>,
    /// What has been asked of each node, by the places of [`Ask`], and what of it has not been looked at.
    asked: Vec<[bool; 5]>,
    open: Vec<(usize, Ask)>,
    /// Whether the cases that lack in a form decide on what goes out in the others.
    decides: Vec<bool>,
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
            asked: vec![[false; 5]; scoped.roles.len()],
            open: Vec::new(),
            decides: vec![false; scoped.roles.len()],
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
                walk.ask(node, Ask::Runs);
            }
            if matches!(role, Role::Call { .. }) {
                for operator in self.ways.leads(scoped, node) {
                    walk.calls.entry(operator).or_default().push(node);
                }
            }
        }
        walk.goes_on();
        let needed = unfinished.iter().copied();
        let needed = needed.filter(|&of| walk.has(of, Ask::Value) || walk.decides[of]);
        needed.chain(declared).min()
    }
}

impl Walk<'_, '_, '_> {
    /// What goes out hangs on this.
    fn ask(&mut self, node: usize, ask: Ask) {
        if !std::mem::replace(&mut self.asked[node][ask as usize], true) {
            self.open.push((node, ask));
        }
    }

    fn ask_all(&mut self, nodes: impl IntoIterator<Item = usize>, ask: Ask) {
        nodes.into_iter().for_each(|node| self.ask(node, ask));
    }

    fn has(&self, node: usize, ask: Ask) -> bool {
        self.asked[node][ask as usize]
    }

    fn need(&mut self, nodes: &[usize]) {
        self.ask_all(nodes.iter().copied(), Ask::Value);
    }

    fn goes_on(&mut self) {
        while let Some((node, ask)) = self.open.pop() {
            match ask {
                Ask::Value => self.computed(node),
                Ask::Inside => self.computed_inside(node),
                Ask::Past => self.passed(node),
                Ask::Runs | Ask::Comes => self.decided(node, ask),
            }
        }
    }

    /// The parts from which the value of this node is computed.
    fn computed(&mut self, node: usize) {
        let Checker { tree, scoped, .. } = *self.checker;
        match &scoped.roles[node] {
            // The other bindings and expressions give it nothing: those that it reads it names.
            Role::Body { body, .. } | Role::Fn { body, .. } => self.need(last(body)),
            Role::EveryWhen {
                condition, body, ..
            }
            | Role::ResetWhen { condition, body } => {
                self.need(&[*condition]);
                self.need(last(body));
            }
            Role::ForEach {
                pairs, key, body, ..
            } => {
                self.ask_all(pairs.iter().map(|&(_, of)| of), Ask::Value);
                self.need(key.as_slice());
                self.need(last(body));
            }
            &Role::Defop(defop) => self.need(last(&scoped.defops[defop].body)),
            // One that gives `Unit` has its value in every tick (STEP-30), any other that of the step in which it stands.
            Role::Sequence(steps) => {
                let checker = self.checker;
                if checker.types.now(checker.typ(node)) == UNIT {
                    return;
                }
                self.ask_all(steps.iter().copied(), Ask::Past);
                let of = &scoped.sequences.all[scoped.sequences.number(node)];
                for &(step, _) in &of.steps {
                    if let Role::Waits(waiting) = scoped.roles[step] {
                        self.need(waiting.value.as_slice());
                    }
                }
            }
            role => {
                match role {
                    Role::Name(used) | Role::Apply(used) => self.name(*used),
                    Role::Prev {
                        target: Target::Name(used),
                        ..
                    } => self.name(*used),
                    // Also what stands for an argument that is missing (DEFOP-30).
                    Role::Call { args, .. } => self.need(args),
                    _ => {}
                }
                self.need(&tree.inside(node).collect::<Vec<_>>());
                self.need(&self.checker.ways.leads(scoped, node));
            }
        }
    }

    /// What the name of this use stands for.
    fn name(&mut self, used: usize) {
        let scoped = self.checker.scoped;
        let binding = &scoped.bindings[scoped.uses[used].binding];
        self.need(&[binding.reads]);
        if let (Role::Element, Role::ForEach { pairs, .. }) =
            (&scoped.roles[binding.reads], &scoped.roles[binding.form()])
        {
            self.ask_all(pairs.iter().map(|&(_, of)| of), Ask::Value);
        }
    }

    /// The expressions computed in this one whose value nobody takes. In a `fn` stands none (FN-02, EFFECT-18).
    fn computed_inside(&mut self, node: usize) {
        let Checker { tree, scoped, .. } = *self.checker;
        let body = match &scoped.roles[node] {
            Role::Fn { .. } => return,
            Role::Body { body, .. }
            | Role::EveryWhen { body, .. }
            | Role::ResetWhen { body, .. }
            | Role::ForEach { body, .. } => body,
            &Role::Defop(defop) => &scoped.defops[defop].body,
            _ => &Vec::new(),
        };
        self.need(&body[..body.len().saturating_sub(1)]);
        let inside = match scoped.roles[node] {
            Role::Defop(_) => body,
            _ => tree.children(node),
        };
        self.ask_all(inside.iter().copied(), Ask::Inside);
        self.ask_all(self.checker.ways.leads(scoped, node), Ask::Inside);
    }

    /// What a sequence must have to go on behind this step, or behind what it asks.
    fn passed(&mut self, node: usize) {
        let Checker { tree, scoped, .. } = *self.checker;
        let what = scoped.sequences.what(node);
        match &scoped.roles[node] {
            // It ends by its time or by what it waits for, whatever its value is (STEP-15, STEP-57).
            Role::Waits(waiting) => {
                self.need(waiting.limit.as_slice());
                self.need(waiting.until.as_slice());
            }
            Role::Together(parts) => self.ask_all(parts.iter().copied(), Ask::Past),
            _ if what == Some(What::Through) => {
                let ways = scoped.ways(tree, node).into_iter();
                for part in ways.flat_map(|of| of.asked.into_iter().chain(of.on.concat())) {
                    self.ask(part, Ask::Past);
                }
                self.decides[node] = true;
            }
            // Where it stays before what it computes as a whole (STEP-30, STEP-31).
            _ if matches!(what, Some(What::Acts | What::Asked | What::Unknown)) => {
                self.ask(node, Ask::Value);
                self.ask(node, Ask::Inside);
            }
            // What lasts ends with the sequence with which it ends (STEP-27, STEP-28).
            Role::Sequence(steps) => self.ask_all(steps.iter().copied(), Ask::Past),
            Role::Body { body, .. } => self.ask_all(last(body).iter().copied(), Ask::Past),
            Role::ResetWhen { condition, body } => {
                self.need(&[*condition]);
                self.ask_all(last(body).iter().copied(), Ask::Past);
            }
            Role::Call { args, .. } => {
                self.need(args);
                self.need(&tree.inside(node).collect::<Vec<_>>());
                for operator in self.checker.ways.leads(scoped, node) {
                    if let Role::Defop(defop) = scoped.roles[operator] {
                        let body = last(&scoped.defops[defop].body);
                        self.ask_all(body.iter().copied(), Ask::Past);
                    }
                }
            }
            _ => {}
        }
    }

    /// What decides whether something goes out here: the arguments with which it is called, and the forms around it. What
    /// stands in the question of a form goes out whatever the answer is.
    fn decided(&mut self, node: usize, runs: Ask) {
        let Checker { tree, scoped, .. } = *self.checker;
        match &scoped.roles[node] {
            Role::Send { .. } | Role::Save { .. } | Role::Act | Role::Miscalled { .. } => {
                self.need(&tree.inside(node).collect::<Vec<_>>());
            }
            Role::Call { args, .. } => {
                self.need(args);
                self.need(&tree.inside(node).collect::<Vec<_>>());
            }
            Role::Defop(_) => {
                let calls = self.calls.get(&node).cloned().unwrap_or_default();
                return self.ask_all(calls, runs);
            }
            Role::Island => return,
            _ => {}
        }
        // Nothing of what a sequence computes as a whole goes out where that lacks something (STEP-31), and what stands in
        // a step that waits or lasts goes out until it ends (STEP-16, STEP-28).
        let ends = match scoped.sequences.what(node) {
            Some(What::Acts | What::Asked | What::Unknown | What::Waits) => true,
            Some(What::Lasts(_)) => runs == Ask::Runs,
            _ => false,
        };
        if ends {
            self.ask(node, Ask::Past);
        }
        // Brackets decide nothing.
        let mut forms = std::iter::successors(tree.parent(node), |&form| tree.parent(form));
        let Some(around) = forms.find(|&form| !matches!(scoped.roles[form], Role::Other)) else {
            return;
        };
        // Nothing in a call runs that lacks something in its text (HOLE-05, GPU-46).
        if self.checker.unfinished.calls.contains(&around) {
            self.need(&[around]);
        }
        // Where a sequence goes through a form step by step, it comes to its parts one after another (STEP-05).
        let is_a_way = scoped.sequences.what(around) == Some(What::Through);
        let ask = match is_a_way {
            true => Ask::Past,
            false => Ask::Value,
        };
        match &scoped.roles[around] {
            &Role::If { condition, .. } if condition != node => self.ask(condition, ask),
            // It runs again until it has something to hold (FAIL-13).
            Role::EveryWhen {
                condition, body, ..
            } if *condition != node => {
                self.need(&[*condition]);
                self.need(last(body));
            }
            Role::ResetWhen { condition, .. } if *condition != node => self.need(&[*condition]),
            // A branch of it runs by its value. Where it lacks a case, that decides on the others too, and in a sequence on
            // how often it comes to the value (STEP-30).
            &Role::Match { value, .. } if value != node || is_a_way => {
                if value != node {
                    self.ask(value, ask);
                }
                self.decides[around] = true;
            }
            &Role::Fade { value, time, .. } if value != node && time != Some(node) => {
                self.need(&[value]);
                self.need(time.as_slice());
                self.decides[around] = true;
            }
            Role::ForEach { pairs, key, .. } if pairs.iter().all(|&(_, of)| of != node) => {
                self.ask_all(pairs.iter().map(|&(_, of)| of), Ask::Value);
                self.need(key.as_slice());
            }
            // The state says which of its lines are asked (STATES-17), and all of them lead to it.
            Role::States { groups, .. } if groups.contains(&node) => self.need(&[around]),
            // A step comes after those before it, and in a `repeat` after all of them.
            Role::Body { bound, body } if is_a_way => {
                self.before(node, body);
                self.before(node, bound);
            }
            Role::Sequence(steps) => self.before(node, steps),
            Role::Repeat { times, steps } if *times != Some(node) => {
                self.ask_all(times.iter().chain(steps).copied(), Ask::Past);
            }
            _ => {}
        }
        // The sequence with which a step ends decides on how long that lasts only behind what it gives before, as long as
        // nothing begins it anew.
        let around_runs = match &scoped.roles[around] {
            Role::Sequence(_) => Ask::Comes,
            Role::Body { body, .. } if last(body) == [node] => runs,
            &Role::Defop(defop) if last(&scoped.defops[defop].body) == [node] => runs,
            _ => Ask::Runs,
        };
        self.ask(around, around_runs);
    }

    /// A sequence has gone past those of these parts that stand before this one.
    fn before(&mut self, node: usize, parts: &[usize]) {
        for &part in parts.iter().rev().filter(|&&part| part < node) {
            // Then it has been asked of those before it, too.
            if self.has(part, Ask::Past) {
                return;
            }
            self.ask(part, Ask::Past);
        }
    }
}

/// The last of these expressions, which gives the value.
fn last(body: &[usize]) -> &[usize] {
    &body[body.len().saturating_sub(1)..]
}
