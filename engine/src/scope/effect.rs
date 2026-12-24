//! `send`, `emit`, `output`, `(nothing)` and `when` (`62-effects`): how they are written, where they
//! may stand and what a `send` names.
//!
//! `(when c k)` is `(if c k (nothing))` (EFFECT-18) and has the role of that `if`: its head stands
//! for the `(nothing)` that the rewrite puts in the other branch. Its findings are its own.
//!
//! The model is not determined at a `send` that is not written as `(send value -> target)`
//! ([`SIGNATURES`]), at what `show` and `system` take ([`TARGETS`]), at `emit`, and at an effect where none may
//! stand ([`PURITY`]). The findings of such a program hold: an error in it is still an error. The engine lacks a
//! declaration as a target and what an `output` shows, whose type its target says ([`OUTPUTS`]).

use super::{Context, Given, Role, Step, Walk, declared_name};
use crate::collection::Operation;
use crate::effect::{BUILT_IN, Goal, SIGNATURES, head_of};
use crate::leaf::{self, Kind};
use crate::part::{self, FAULT};
use crate::read::Tree;

/// The box of the model at what `show` and `system` take as a message.
const TARGETS: &str = "builtin-targets";
/// The box of the model at the hint that an `emit` may have.
const EMIT: &str = "emit-hint";
/// The reason to stop at an `output`.
const OUTPUTS: &str = "outputs";
/// The box of the model at an effect where none may stand.
const PURITY: &str = "effect-purity";

/// A place where an effect or a `when` stands: `place`, and whether it lies in a `fn` or behind `:key`,
/// and in a start value.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub(super) node: usize,
    pub(super) in_fn: bool,
    pub(super) in_start: bool,
}

/// What the walk notes of the effects of a program.
#[derive(Debug, Default)]
pub(super) struct Effects {
    /// Each `send`, `emit`, `output` and `Save`.
    pub(super) acts: Vec<Place>,
    /// Each `when` that is written as one.
    whens: Vec<Place>,
    /// Each name of a `defop`, at the head of a call or alone.
    pub(super) names: Vec<Place>,
}

impl Walk<'_, '_> {
    /// A call of `send`, `emit`, `nothing`, `when` or `output` that no binding hides.
    pub(super) fn effect(&mut self, node: usize, head: &str, children: &[usize], context: Context) {
        let place = self.place(node);
        match (head, children) {
            ("send", _) => self.send_form(place, children, context),
            ("nothing", [_]) => {
                self.out.roles[node] = Role::Nothing;
                self.out.order.push(node);
            }
            ("when", &[head, condition, effect]) => {
                self.out.effects.whens.push(place);
                self.out.roles[head] = Role::Nothing;
                self.out.order.push(head);
                self.out.roles[node] = Role::If {
                    condition,
                    then: effect,
                    otherwise: head,
                };
                self.steps.push(Step::Leave(node));
                self.branch(effect, context);
                self.steps.push(Step::Enter(condition, context));
            }
            ("nothing" | "when", _) => {
                let args = children[1..].to_vec();
                self.children(node, &args, context);
                self.out.roles[node] = Role::Miscalled {
                    args,
                    gives: Given::Unit,
                    counts: false,
                };
            }
            ("emit", [_, _]) | ("output", _) => {
                self.acts(place, head, children, context);
                self.out.roles[node] = Role::Act;
            }
            _ => {
                self.acts(place, head, children, context);
                self.out.roles[node] = Role::Miscalled {
                    args: children[1..].to_vec(),
                    gives: Given::Unit,
                    counts: false,
                };
            }
        }
    }

    /// `(emit value)` or `(output name …)`: the name of an output is no expression.
    fn acts(&mut self, place: Place, head: &str, children: &[usize], context: Context) {
        self.out.effects.acts.push(place);
        let read = match head {
            "output" => {
                self.unstated_at(place.node, OUTPUTS);
                2
            }
            _ => {
                self.open_at(place.node, EMIT);
                1
            }
        };
        self.children(
            place.node,
            children.get(read..).unwrap_or_default(),
            context,
        );
    }

    /// `(send value -> target)` (PORT-13): the target is a name, and no name that the program
    /// binds (PORT-14), or an entry of a device by its name behind a point (PORT-47).
    fn send_form(&mut self, place: Place, children: &[usize], context: Context) {
        let node = place.node;
        let &[_, value, arrow, target] = children else {
            return self.nobody_knows(node, SIGNATURES);
        };
        if self.leaf(arrow) != Some("->") {
            return self.nobody_knows(node, SIGNATURES);
        }
        let name = self.name(target);
        let entry = || {
            let path = self.leaf(target)?;
            let is_one = leaf::kind(path) == Kind::FieldPath && super::name_before(path).is_some();
            is_one.then_some(path)
        };
        let Some(name) = name.or_else(entry) else {
            return self.broken(node, "E-FORM-03", &[value], context);
        };
        self.out.effects.acts.push(place);
        let goal = match name.split_once('.') {
            Some((device, _)) => self.entry_of_a_device(node, target, device),
            None => self.goal(node, target, name),
        };
        self.out.roles[node] = Role::Send { value, goal };
        self.children(node, &[value], context);
    }

    /// An entry of a device as a target: without the device there is none (PORT-47), unless a module may bring it
    /// (MOD-52).
    fn entry_of_a_device(&mut self, node: usize, target: usize, device: &str) -> Goal {
        if self.out.outside.declared.contains(device) {
            self.unstated_at(node, part::DEVICES);
        } else if !self.may_be_brought(target) {
            self.found("E-PORT-04", self.line(node));
            self.unknown_to_an_operator(node, target);
        }
        Goal::None
    }

    /// In the body of an operator nobody but a module brings such a target (EFFECT-20, MOD-52), whatever else is
    /// wrong with it.
    fn unknown_to_an_operator(&mut self, node: usize, target: usize) {
        let is_there = head_of(self.tree, top_of(self.tree, node)) == Some("defop");
        if is_there && !self.may_be_brought(target) {
            self.found("E-PORT-04", self.line(node));
        }
    }

    /// What a target means where this `send` stands.
    fn goal(&mut self, node: usize, target: usize, name: &str) -> Goal {
        let top = top_of(self.tree, node);
        // Under `:init` in the head of an island it acts where nothing may (PORT-22), for no island.
        let is_in_a_head = self.out.is_in_a_head(node);
        let island = self.out.outside.island_at(top).filter(|_| !is_in_a_head);
        let takes_none = self.takes_no_message(name);
        if BUILT_IN.contains(&name) && !takes_none {
            self.open_at(node, TARGETS);
            return Goal::None;
        }
        // The own output, also where a declaration has its name (PORT-36).
        if let Some(output) = island.and_then(|island| self.out.outside.own(island, name)) {
            if BUILT_IN.contains(&name) {
                // Under the name of an island that is built in the model takes the declaration first.
                self.unstated_at(node, FAULT);
            }
            return Goal::Own(output);
        }
        if takes_none {
            self.found("E-PORT-04", self.line(node));
            return Goal::None;
        }
        if self.out.outside.declared.contains(name) {
            self.unstated_at(node, part::DEVICES);
            return Goal::None;
        }
        // What shows a picture takes no message (PORT-48).
        if name == "main" {
            self.found("E-PORT-04", self.line(node));
            self.unknown_to_an_operator(node, target);
            return Goal::None;
        }
        let is_in_a_body = island.is_some() || head_of(self.tree, top) == Some("defop");
        // In the body of an operator (EFFECT-20) and of an island (PORT-15) such a target does not exist, unless a
        // module may bring it (MOD-52); and an island takes no message (PORT-33).
        let is_wrong = match is_in_a_body {
            true => !self.may_be_brought(target),
            false => self.out.outside.written.contains(name),
        };
        if is_wrong {
            self.found("E-PORT-04", self.line(node));
        }
        match self.out.outside.of_main(name) {
            Some(output) if !is_in_a_body => Goal::Main(output),
            _ => Goal::None,
        }
    }

    /// Whether each declaration of this name is a Control or a Trigger, which take no message (PORT-33). What the
    /// engine does not know of one, nobody knows.
    fn takes_no_message(&self, name: &str) -> bool {
        let controls = &self.out.outside.sources.controls;
        let is_one = |top: usize, head: &str| match head {
            "Control" => controls.iter().any(|of| of.node == top && of.known),
            "Trigger" => self.tree.children(top).len() == 2,
            _ => false,
        };
        let of_the_name = self.tree.tops().iter().filter_map(|&top| {
            let (head, of) = declared_name(self.tree, top)?;
            (of == name).then(|| is_one(top, head))
        });
        let mut of_the_name = of_the_name.peekable();
        of_the_name.peek().is_some() && of_the_name.all(|is_one| is_one)
    }

    /// What only the whole program shows: an effect or a `when` where no effect may stand (EFFECT-21),
    /// and an `output` in the body of an `every-when`, also through calls (EFFECT-11, EFFECT-22).
    pub(super) fn effects(&mut self) {
        let effects = std::mem::take(&mut self.out.effects);
        let delegates = self.nodes_in_delegates();
        let codes = |place: &Place| {
            let defop = self.lies_in(place.node).map(|k| &self.out.defops[k]);
            let codes = [
                ("E-REIN-02", place.in_fn || delegates[place.node]),
                ("E-REIN-05", place.in_start),
                ("E-REIN-06", defop.is_some_and(|d| d.pure)),
                ("E-REKURSION-01", defop.is_some_and(|d| d.circle.is_some())),
                // In a method of an instance.
                ("E-FREI-01", defop.is_some_and(|d| d.free)),
            ];
            let there = codes.into_iter().filter(|&(_, there)| there);
            there.map(|(code, _)| code).collect::<Vec<_>>()
        };
        let mut found = Vec::new();
        for place in &effects.whens {
            let codes = codes(place).into_iter();
            found.extend(codes.map(|code| (code, place.node)));
        }
        let mut impure = effects.acts.iter().any(|place| !codes(place).is_empty());
        let outputs = |node: usize, role: &Role| {
            matches!(role, Role::Act) && head_of(self.tree, node) == Some("output")
        };
        let reaching = self.out.reaching_by_calls(outputs);
        // Where the outermost body of an `every-when` around a node ends, as the nodes are in reading order.
        let (mut ends, mut end) = (vec![0; self.out.roles.len()], 0);
        for (node, role) in self.out.roles.iter().enumerate() {
            if let Role::EveryWhen { body, .. } = role {
                ends[body[0]] = self.out.ends[body[body.len() - 1]];
            }
            end = end.max(ends[node]);
            let puts_out = match role {
                Role::Call { defop, .. } => reaching[*defop],
                role => outputs(node, role),
            };
            if puts_out && node < end {
                found.push(("W-HINWEIS-10", node));
            }
        }
        let acts: Vec<usize> = effects.acts.iter().map(|place| place.node).collect();
        let acting = self
            .out
            .reaching(|node, _| acts.binary_search(&node).is_ok());
        let mut is_unsaid = false;
        for place in &effects.names {
            match self.out.roles[place.node] {
                // A bare name of an operator that acts (FN-15).
                Role::Bare { defop, .. } => impure |= acting[defop],
                // The call of an operator with an effect is one (EFFECT-01), but the model computes it
                // where none may stand.
                Role::Call { defop, .. } => {
                    is_unsaid |= acting[defop] && !codes(place).is_empty();
                }
                _ => {}
            }
        }
        for (code, node) in found {
            self.found(code, self.line(node));
        }
        if impure {
            self.open(PURITY);
        }
        if is_unsaid {
            self.unstated(FAULT);
        }
        self.out.effects = effects;
    }

    /// For each node whether it lies in a delegate, also in one that is no `fn` (COLL-30, RASTER-14), or in
    /// the `:init` of a pool.
    fn nodes_in_delegates(&self) -> Vec<bool> {
        let mut inside = self.nodes_in(|of| match of {
            Operation::Filter => &[1],
            of => of.delegates(),
        });
        let others = self.delegates.iter().chain(&self.inits);
        self.fill(&mut inside, others.copied());
        inside
    }

    /// For each node whether it lies in one of these arguments of an operation over collections.
    fn nodes_in(&self, delegates: fn(Operation) -> &'static [usize]) -> Vec<bool> {
        let mut inside = vec![false; self.out.roles.len()];
        for role in &self.out.roles {
            let (of, args) = match role {
                Role::Operation { of, args, .. } => (*of, args),
                Role::Miscalled {
                    gives: Given::Of(of),
                    args,
                    ..
                } => (*of, args),
                _ => continue,
            };
            let numbers = delegates(of).iter();
            self.fill(&mut inside, numbers.filter_map(|&k| args.get(k).copied()));
        }
        inside
    }

    fn fill(&self, inside: &mut [bool], nodes: impl Iterator<Item = usize>) {
        for node in nodes {
            // One in another is in it already.
            if !inside[node] {
                inside[node..self.out.ends[node]].fill(true);
            }
        }
    }
}

/// The form on the top level in which the node stands, or the value of a script.
pub(super) fn top_of(tree: &Tree<'_>, node: usize) -> usize {
    let values = tree.values();
    let behind = values.first().is_some_and(|&first| first <= node);
    let tops = if behind { values } else { tree.tops() };
    tops[tops.partition_point(|&top| top <= node) - 1]
}
