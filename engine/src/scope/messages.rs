//! The hint on state from messages from outside that is computed in a branch or in an island on the display
//! clock (`W-HINWEIS-20`, ISLAND-37 to ISLAND-39). Such a message comes from a device: no island of the program,
//! not `show` and no trigger.

use super::events::Paths;
use super::{Role, Scoped, Target};
use crate::calls::LARGE;
use crate::effect::SIGNATURES;
use crate::part::FAULT;
use crate::port::Owner;
use crate::read::Tree;

/// How deep the engine follows values in one another.
const DEEPEST: usize = 200;

struct Messages<'s, 'a> {
    tree: &'s Tree<'a>,
    scoped: &'s Scoped,
    paths: Paths<'s>,
    /// For each leaf that is a name the binding that it reads.
    used: Vec<Option<usize>>,
    /// Every reader of a port and every name that a form binds.
    places: Vec<usize>,
    /// What is known of a node whatever names lie around it.
    known: Vec<Option<Option<bool>>>,
    /// The names whose values are followed just now, and whether one of them came back to itself.
    open: Vec<usize>,
    is_again: bool,
    is_large: bool,
    has_a_fault: bool,
}

/// Whether one of them is, as far as the text shows it.
fn either(of: impl IntoIterator<Item = Option<bool>>) -> Option<bool> {
    let mut either = Some(false);
    for of in of {
        match of {
            Some(true) => return Some(true),
            Some(false) => {}
            None => either = None,
        }
    }
    either
}

impl<'s, 'a> Messages<'s, 'a> {
    fn new(tree: &'s Tree<'a>, scoped: &'s Scoped) -> Messages<'s, 'a> {
        let mut used = vec![None; scoped.roles.len()];
        for of in &scoped.uses {
            if tree.name(of.node).is_some() {
                used[of.node] = Some(of.binding);
            }
        }
        let is_a_place = |&node: &usize| match scoped.roles[node] {
            Role::Read(read) => !scoped.outside.reads[read].is_input,
            _ => used[node].is_some(),
        };
        Messages {
            tree,
            scoped,
            paths: Paths::new(scoped),
            places: (0..used.len()).filter(is_a_place).collect(),
            known: vec![None; used.len()],
            used,
            open: Vec::new(),
            is_again: false,
            is_large: false,
            has_a_fault: false,
        }
    }

    /// Whether the value of this expression is events from outside; none where the text does not show it.
    fn is_from_outside(&mut self, node: usize) -> Option<bool> {
        if let Some(known) = self.known[node] {
            return known;
        }
        let was_again = std::mem::take(&mut self.is_again);
        let of = self.comes_from_outside(node);
        if !self.is_again {
            self.known[node] = Some(of);
        }
        self.is_again |= was_again;
        of
    }

    fn comes_from_outside(&mut self, node: usize) -> Option<bool> {
        let (tree, scoped) = (self.tree, self.scoped);
        if let Some(binding) = self.used[node] {
            return self.is_bound_outside(binding);
        }
        let children = tree.children(node);
        match &scoped.roles[node] {
            Role::Read(read) => Some(self.is_a_message(*read)),
            Role::Match { branches, .. } => {
                let given = branches
                    .iter()
                    .filter_map(|&branch| match scoped.roles[branch] {
                        Role::Branch { expression, .. } => Some(expression),
                        _ => None,
                    });
                let given: Vec<usize> = given.collect();
                either(given.into_iter().map(|k| self.is_from_outside(k)))
            }
            _ => match tree.head(node) {
                None | Some("count" | "control" | "fn") => Some(false),
                Some("if") => {
                    let given = children.get(2..).unwrap_or_default();
                    either(given.iter().map(|&k| self.is_from_outside(k)))
                }
                Some(_) => {
                    if children[1..]
                        .iter()
                        .any(|&k| self.is_from_outside(k) != Some(false))
                    {
                        return None;
                    }
                    match self.reads_outside(node) {
                        Some(true) => self.gives_events(node),
                        of => of,
                    }
                }
            },
        }
    }

    /// Whether a reader of a port gives events of a device; for an input its head says from where they come.
    fn is_a_message(&mut self, read: usize) -> bool {
        let outside = &self.scoped.outside;
        let read = &outside.reads[read];
        if !read.is_input {
            let output = read.output.map(|output| &outside.outputs[output]);
            return read.events
                && output.is_some_and(|output| matches!(output.owner, Owner::Device(_)));
        }
        let entry = self
            .tree
            .parent(read.node)
            .expect("an input stands in its entry");
        let words = self.tree.children(entry).windows(2);
        let mut from = words.filter(|pair| self.tree.leaf(pair[0]) == Some(":from"));
        let Some(from) = from.next() else {
            return false; // The show sends it (SRC-08).
        };
        let Some(source) = self.tree.leaf(from[1]) else {
            // The model takes a bracket for a device.
            self.has_a_fault |= read.seen;
            return false;
        };
        // The model takes an island whose head has a fault, or is not written as one, for something outside of the
        // program.
        let is_a_head = outside.islands.iter().any(|island| island.name == source);
        self.has_a_fault |= read.seen && !is_a_head && outside.written.contains(source);
        let is_inside = matches!(source, "main" | "show") || outside.written.contains(source);
        read.seen && !is_inside && !outside.sources.triggers.contains_key(source)
    }

    /// Whether the value of a name is events from outside: of an input that reads them, or what a `let` binds.
    fn is_bound_outside(&mut self, binding: usize) -> Option<bool> {
        if self.open.contains(&binding) {
            self.is_again = true;
            return Some(false);
        }
        let of = &self.scoped.bindings[binding];
        match &self.scoped.roles[of.form()] {
            Role::Island => Some(match self.scoped.roles[of.expression] {
                Role::Read(read) => self.is_a_message(read),
                _ => false,
            }),
            role if role.is_let() => {
                self.is_large |= self.open.len() >= DEEPEST;
                if self.is_large {
                    return None;
                }
                self.open.push(binding);
                let value = self.is_from_outside(of.expression);
                self.open.pop();
                value
            }
            _ => Some(false),
        }
    }

    /// Whether this call gives events: the text shows it only of a `defop`, by the word of its result, whatever
    /// stands behind that word.
    fn gives_events(&self, node: usize) -> Option<bool> {
        let defop = &self.scoped.defops[self.scoped.called(node)?];
        let mut words = self.tree.children(defop.node).iter();
        words.find(|&&word| self.tree.leaf(word) == Some("->"))?;
        Some(self.tree.head(*words.next()?) == Some("Events"))
    }

    /// Whether this call reads events from outside: in the body of the `defop` that it calls, or of the `fn` whose
    /// name is its head.
    fn reads_outside(&mut self, node: usize) -> Option<bool> {
        let scoped = self.scoped;
        let called: Vec<usize> = match scoped.roles[node] {
            Role::Apply(used) => {
                let binding = scoped.uses[used].binding;
                let of = scoped.functions.iter().filter(|of| of.1 == binding);
                of.map(|of| of.0).collect()
            }
            _ => scoped
                .called(node)
                .map(|of| scoped.defops[of].node)
                .into_iter()
                .collect(),
        };
        if called.is_empty() {
            return Some(false);
        }
        let inside = self.paths.reached(&called);
        let there: Vec<usize> = self.places.iter().copied().filter(|&k| inside[k]).collect();
        either(there.into_iter().map(|k| self.is_from_outside(k)))
    }
}

impl Scoped {
    /// The operator of the program that a call calls, but no method.
    fn called(&self, node: usize) -> Option<usize> {
        match self.roles[node] {
            Role::Call { defop, .. } if self.defops[defop].method.is_none() => Some(defop),
            _ => None,
        }
    }

    /// Whether each node stands in a branch, in an island on the display clock or in `main` (ISLAND-37).
    fn may_rest(&self, tree: &Tree<'_>) -> Vec<bool> {
        let mut there = vec![false; self.roles.len()];
        for &top in tree.tops() {
            let words = tree.children(top).windows(2);
            let is_shown = |pair: &[usize]| {
                tree.leaf(pair[0]) == Some(":tick") && tree.leaf(pair[1]) == Some(":display")
            };
            there[top] = tree.head(top) == Some("defisland") && words.into_iter().any(is_shown);
        }
        for top in self.main(tree) {
            there[top] = true;
        }
        self.also_inside(tree, &mut there, |node, k, child| {
            k >= 2 && tree.head(node) == Some("if")
                || matches!(self.roles[node], Role::If { then, .. } if then == child)
                || matches!(self.roles[child], Role::Branch { .. })
        });
        there
    }

    /// Whether each node stands in a step of a sequence.
    fn in_a_step(&self, tree: &Tree<'_>) -> Vec<bool> {
        let mut there = vec![false; self.roles.len()];
        self.also_inside(tree, &mut there, |node, _, _| {
            matches!(self.roles[node], Role::Sequence(_))
        });
        there
    }

    /// Whatever stands in a node that is there is there, too, and so is the child of this number of a node where
    /// it is meant.
    fn also_inside(
        &self,
        tree: &Tree<'_>,
        there: &mut [bool],
        is_meant: impl Fn(usize, usize, usize) -> bool,
    ) {
        // A node comes before what stands in it.
        for node in 0..there.len() {
            for (k, &child) in tree.children(node).iter().enumerate() {
                there[child] |= there[node] || is_meant(node, k, child);
            }
        }
    }
}

/// Whether the program's own `port` is called here with the names of an output: the model takes it for a reader
/// (ISLAND-37, PREV-13).
fn is_taken_for_a_reader(tree: &Tree<'_>, scoped: &Scoped, node: usize) -> bool {
    let is_own = matches!(
        scoped.roles[node],
        Role::Apply(_) | Role::Call { .. } | Role::Record { .. } | Role::Case { .. }
    );
    if !is_own || tree.head(node) != Some("port") {
        return false;
    }
    let [_, owner, output, ..] = *tree.children(node) else {
        return false;
    };
    let outside = &scoped.outside;
    outside.outputs.iter().any(|of| {
        let name = match of.owner {
            Owner::Island(number) => &outside.islands[number].name,
            Owner::Device(number) => &outside.sources.devices[number].name,
            _ => return false,
        };
        tree.leaf(owner) == Some(name) && tree.leaf(output) == Some(&of.name)
    })
}

/// Adds the hints to the findings of a program.
pub(super) fn add(tree: &Tree<'_>, scoped: &mut Scoped) {
    if (0..scoped.roles.len()).any(|node| is_taken_for_a_reader(tree, scoped, node)) {
        scoped.unstated.get_or_insert(FAULT);
        return;
    }
    if scoped.outside.sources.devices.is_empty() {
        return;
    }
    // What a `let` binds to each name whose cell a `prev` reads (ISLAND-38).
    let cells = scoped.roles.iter().filter_map(|role| match role {
        Role::Prev {
            target: Target::Name(used),
            ..
        } => {
            let of = &scoped.bindings[scoped.uses[*used].binding];
            scoped.roles[of.form()].is_let().then_some(of.expression)
        }
        _ => None,
    });
    let mut in_a_cell = vec![false; scoped.roles.len()];
    for cell in cells {
        in_a_cell[cell..scoped.ends[cell]].fill(true);
    }
    let mut messages = Messages::new(tree, scoped);
    let (mut found, mut unclear) = (Vec::new(), Vec::new());
    for node in 0..in_a_cell.len() {
        let of = match scoped.roles[node] {
            // The time since the last event (FILE-17).
            Role::Look { on: Some(on), .. } => messages.is_from_outside(on),
            _ if !in_a_cell[node] => continue,
            Role::Apply(_) | Role::Call { .. } => messages.reads_outside(node),
            Role::Read(_) => messages.is_from_outside(node),
            _ if messages.used[node].is_some() => messages.is_from_outside(node),
            _ => continue,
        };
        match of {
            Some(true) => found.push(node),
            Some(false) => {}
            None => unclear.push(node),
        }
    }
    let unstated = match messages.is_large || messages.paths.is_large() {
        true => Some(LARGE),
        false => messages.has_a_fault.then_some(FAULT),
    };
    // A call of an operator computes what its body computes (ISLAND-39).
    let mut is_met = vec![false; scoped.roles.len()];
    for &node in found.iter().chain(&unclear) {
        is_met[node] = true;
    }
    for group in [&mut found, &mut unclear] {
        let mut next = 0;
        let mut are_met = vec![false; scoped.defops.len()];
        while let Some(&node) = group.get(next) {
            next += 1;
            for (defop, of) in scoped.defops.iter().enumerate() {
                let is_inside = of.node <= node && node < scoped.ends[of.node];
                if !is_inside || std::mem::replace(&mut are_met[defop], true) {
                    continue;
                }
                for (call, is_met) in is_met.iter_mut().enumerate() {
                    if scoped.called(call) == Some(defop) && !std::mem::replace(is_met, true) {
                        group.push(call);
                    }
                }
            }
        }
    }
    let there = scoped.may_rest(tree);
    // The model takes a step of a sequence for a branch, too, and ISLAND-37 does not name it.
    let is_in_a_step = scoped.in_a_step(tree);
    let mut met = found.iter().chain(&unclear);
    let is_unnamed = met.any(|&node| is_in_a_step[node] && !there[node]);
    let unstated = unstated.or(is_unnamed.then_some(FAULT));
    let unclear = unclear.into_iter().find(|&node| there[node]);
    scoped.unstated = scoped.unstated.or(unstated);
    if let Some(node) = unclear {
        scoped.stops_at(node, SIGNATURES);
        scoped.open(SIGNATURES);
    }
    for node in found.into_iter().filter(|&node| there[node]) {
        scoped.found("W-HINWEIS-20", tree.nodes()[node].line);
    }
}
