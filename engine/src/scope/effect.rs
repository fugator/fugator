//! `send`, `emit`, `output`, `(nothing)` and `when` (`62-effects`): how they are written, where they
//! may stand and what a `send` names.
//!
//! `(when c k)` is `(if c k (nothing))` (EFFECT-18) and has the role of that `if`: its head stands
//! for the `(nothing)` that the rewrite puts in the other branch. Its findings are its own.
//!
//! The model is not determined at a `send` that is not written as `(send value -> target)` and at an
//! `output` that is not `(output target value)`, with `:fit` behind it or not ([`SIGNATURES`]), at what
//! `show` and `system` take ([`TARGETS`]), at `emit`, and at an effect where none may stand ([`PURITY`]).
//! The findings of such a program hold: an error in it is still an error.

use std::collections::HashSet;

use super::device::is_an_output;
use super::{Context, Given, Role, Step, Walk};
use crate::collection::Operation;
use crate::effect::{BUILT_IN, Goal, SIGNATURES, TARGETS, fit_of, head_of};
use crate::part::FAULT;
use crate::read::Tree;
use crate::{meant, module};

/// The box of the model at the hint that an `emit` may have.
const EMIT: &str = "emit-hint";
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
    /// Each hole where an expression may stand.
    pub(super) holes: Vec<Place>,
    /// Each call that lacks its operator (HOLE-03).
    pub(super) headless: Vec<Place>,
    /// Each form that is not written as it must be, or that nobody knows (FIND-12).
    pub(super) unread: Vec<Place>,
    /// Each call and each reading of the name of a definition that is like a hole, and that name.
    pub(super) of_holes: Vec<(Place, usize)>,
    /// Each reader of an output of `main` that only a hole may bring: its line, and whether it has nothing before the
    /// first message.
    pub(super) to_come: Vec<(u32, bool)>,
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
                self.branch(node, effect, context);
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
            ("output", _) => self.output_form(place, children, context),
            ("emit", [_, _]) => {
                self.emits(place, children, context);
                self.out.roles[node] = Role::Act;
            }
            _ => {
                self.emits(place, children, context);
                self.out.roles[node] = Role::Miscalled {
                    args: children[1..].to_vec(),
                    gives: Given::Unit,
                    counts: false,
                };
            }
        }
    }

    /// `(emit value)`.
    fn emits(&mut self, place: Place, children: &[usize], context: Context) {
        self.out.effects.acts.push(place);
        self.open_at(place.node, EMIT);
        self.children(place.node, &children[1..], context);
    }

    /// `(output target value)`, with `:fit` and how a picture lies on its output behind it (DEVICE-62): the target is
    /// a name or that of a lamp, and no name that the program binds. What stands in one that is not written so,
    /// the checker does not read.
    fn output_form(&mut self, place: Place, children: &[usize], context: Context) {
        let node = place.node;
        let parts = match *children {
            [_, target, value] => Some((target, value)),
            [_, target, value, ..] if fit_of(self.tree, node).is_some() => Some((target, value)),
            _ => None,
        };
        let parts = parts.filter(|&(_, value)| self.keyword(value).is_none());
        let parts = parts.and_then(|(at, value)| Some((at, self.target_name(at)?, value)));
        let Some((at, target, value)) = parts else {
            self.open_at(node, SIGNATURES);
            self.out.roles[node] = Role::Act;
            self.out.effects.unread.push(place);
            return self.out.order.push(node);
        };
        self.out.effects.acts.push(place);
        let outside = &self.out.outside;
        let sink = outside.sink(target);
        let is_declared = target.contains('.') || outside.declared.contains_key(target);
        let goal = match sink.filter(|&sink| outside.sinks[sink].shows.is_an_output()) {
            Some(sink) => Goal::Shown(sink),
            None if !is_declared && self.lacks_an_output() => Goal::None,
            // What takes messages is no output (PORT-49).
            None => {
                self.is_no_output(node, (at, target));
                Goal::None
            }
        };
        self.out.roles[node] = Role::Send { value, goal };
        self.children(node, &[value], context);
    }

    /// An `output` or a `:to` names something else than an output for a picture or light (PORT-45, PORT-47,
    /// PORT-49), unless a module may bring it (MOD-52).
    pub(super) fn is_no_output(&mut self, node: usize, (at, target): (usize, &str)) {
        let is_wrong = match target.split_once('.') {
            Some((device, _)) => self.has_no_entry(device),
            None => self.is_no_target(node, target),
        };
        if is_wrong && !self.may_be_brought(at) {
            self.found("E-PORT-04", self.line(node));
        }
    }

    /// Whether the program has no device of this name, or one whose entries are known (PORT-47).
    fn has_no_entry(&self, device: &str) -> bool {
        let outside = &self.out.outside;
        let is_unfinished = outside
            .sources
            .device(device)
            .is_some_and(|of| of.entries.is_none());
        !is_unfinished && outside.declared.get(device) != Some(&false)
    }

    /// Whether no declaration has this name, or one of a kind that the language has. The model does not stop at the
    /// name of a `Venue`, though it takes nothing.
    fn is_no_target(&mut self, node: usize, name: &str) -> bool {
        let is_known = self.out.outside.declared.get(name).copied();
        if is_known == Some(false) {
            self.open_at(node, FAULT);
        }
        is_known != Some(false)
    }

    /// Whether a hole stands where a `Venue` names its outputs: it may be the `Output` of any name, or this name
    /// (FIND-17).
    pub(super) fn lacks_an_output(&self) -> bool {
        let tree = self.tree;
        let venues = tree
            .tops()
            .iter()
            .filter(|&&top| tree.head(top) == Some("Venue"));
        let mut named = venues.flat_map(|&top| tree.children(top).iter().skip(2));
        named.any(|&node| match *tree.children(node) {
            [head, name, ..] => tree.leaf(head) == Some("Output") && self.is_a_hole(name),
            _ => self.is_a_hole(node),
        })
    }

    /// `(send value -> target)` (PORT-13): the target is a name or a path that begins with one, and no name that
    /// the program binds (PORT-14).
    fn send_form(&mut self, place: Place, children: &[usize], context: Context) {
        let node = place.node;
        let &[_, value, arrow, target] = children else {
            return self.nobody_knows(node, SIGNATURES);
        };
        if self.leaf(arrow) != Some("->") {
            return self.nobody_knows(node, SIGNATURES);
        }
        let Some(name) = self.target_name(target) else {
            return self.broken(node, "E-FORM-03", &[value], context);
        };
        self.out.effects.acts.push(place);
        let goal = self.goal(node, target, name);
        self.out.roles[node] = Role::Send { value, goal };
        self.children(node, &[value], context);
    }

    /// What a target means where this `send` stands.
    fn goal(&mut self, node: usize, target: usize, name: &str) -> Goal {
        let top = top_of(self.tree, node);
        // Under `:init` in the head of an island it acts where nothing may (PORT-22), and behind `:size` for no island.
        let is_in_a_head = self.out.is_in_a_head(node);
        // A clip sees what its `Timeline` sees, not the island that reads its track (LINE-40).
        let is_of_a_clip = self.tree.is_beside(node);
        let island = self.out.outside.island_at(top);
        let island = island.filter(|_| !is_in_a_head && !is_of_a_clip);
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
        let is_in_an_operator = head_of(self.tree, top) == Some("defop");
        let is_brought = self.may_be_brought(target);
        let outside = &self.out.outside;
        let sink = outside.sink(name);
        let is_an_output = sink.is_some_and(|sink| outside.sinks[sink].shows.is_an_output());
        let takes_messages = sink.is_some() && !is_an_output;
        let device = name.split_once('.').map(|(device, _)| device);
        let is_declared = outside.declared.contains_key(name);
        // Each rule for itself, so that one target can give two findings. A module may bring what the program lacks
        // (MOD-52).
        let is_wrong = [
            // What shows a picture or light, or plays a sound, takes no message (PORT-48).
            is_an_output,
            // An entry that no device has (PORT-47).
            !is_an_output && !is_brought && device.is_some_and(|device| self.has_no_entry(device)),
            // In the body of an operator only a declaration is a target (EFFECT-20), in that of an island also its
            // outputs (PORT-15), and in `main` everything but an island (PORT-33).
            !is_declared
                && match island {
                    _ if is_in_an_operator => !is_brought,
                    Some(_) => !is_brought && !is_an_output && device.is_none(),
                    None => outside.written.contains(name),
                },
            // A declaration that takes none (PORT-15, PORT-33, EFFECT-20).
            is_declared && sink.is_none() && self.is_no_target(node, name),
        ];
        for _ in is_wrong.into_iter().filter(|&is_wrong| is_wrong) {
            self.found("E-PORT-04", self.line(node));
        }
        if let Some(sink) = sink.filter(|_| takes_messages) {
            return Goal::Told(sink);
        }
        match self.out.outside.of_main(name) {
            Some(output) if self.is_of_main(top) => Goal::Main(output),
            _ => Goal::None,
        }
    }

    /// Whether this form on the top level is an expression of `main`: what is written in another one `main` does not send
    /// (PORT-34, LINE-41).
    fn is_of_main(&self, top: usize) -> bool {
        let hides_derive = self.definitions.hides_derive;
        !module::is_a_definition(self.tree, top, hides_derive)
            && !module::is_a_declaration(self.tree, top)
    }

    /// Whether a declaration of a kind that the language has is all that this name means, and that takes no message, such as
    /// a Control (PORT-33). Of two of one name (MOD-15) the first counts.
    fn takes_no_message(&self, name: &str) -> bool {
        let outside = &self.out.outside;
        outside.declared.get(name) == Some(&true) && outside.sink(name).is_none()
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
        let outputs = |node: usize, role: &Role| is_an_output(self.tree, node, role);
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
        for place in &effects.names {
            // A bare name of an operator that acts (FN-15).
            if let Role::Bare { defop, .. } = self.out.roles[place.node] {
                impure |= acting[defop];
            }
        }
        // What may come into a hole of `main` (FIND-17).
        let names = match effects.of_holes.is_empty() {
            true => HashSet::new(),
            false => self.unread_names(),
        };
        let name_of = |used: usize| module::without_fields(self.leaf(used).expect("a name"));
        let of_unread = effects.of_holes.iter();
        let of_unread = of_unread.filter(|&&(_, used)| names.contains(name_of(used)));
        let unread = effects.unread.iter().chain(of_unread.map(|of| &of.0));
        let unread = unread.filter(|of| codes(of).is_empty());
        let unread: Vec<usize> = unread.map(|place| place.node).collect();
        let may_act = effects.holes.iter();
        let may_act =
            may_act.filter(|of| codes(of).is_empty() && !meant::is_written(self.tree, of.node));
        let may_act: Vec<usize> = may_act.map(|place| place.node).collect();
        let holes = may_act.iter();
        let mut holes = holes.map(|&hole| top_of(self.tree, hole)).peekable();
        let main = holes.peek().map(|_| self.out.main(self.tree));
        let main = main.unwrap_or_default();
        let is_sent_there = holes.any(|top| main.contains(&top));
        // An operator that is missing may have an output, but a `send` in it is none of `main` (PORT-32).
        let headless = effects.headless.iter().filter(|of| codes(of).is_empty());
        let mut may_show = may_act;
        may_show.extend(headless.map(|place| place.node));
        for (code, node) in found {
            self.found(code, self.line(node));
        }
        if impure {
            self.open(PURITY);
        }
        for &(line, needs_a_start) in &effects.to_come {
            match is_sent_there {
                true if needs_a_start => self.found("E-PORT-02", line),
                true => {}
                false => self.found("E-PORT-03", line),
            }
        }
        if !is_sent_there {
            for output in &mut self.out.outside.outputs {
                output.may_come = false;
            }
        }
        self.out.unsettled = may_show.iter().copied().chain(unread).collect();
        self.out.may_show = may_show;
        self.out.effects = effects;
    }

    /// For each node whether it lies in a delegate, also in one that is no `fn` (COLL-30, RASTER-14), or in
    /// the `:init` of a pool.
    fn nodes_in_delegates(&self) -> Vec<bool> {
        let mut inside = self.nodes_in(|of| match of {
            Operation::Filter => &[1],
            of => of.delegates(),
        });
        let others = self.delegates.iter().chain(&self.out.inits);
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
pub(crate) fn top_of(tree: &Tree<'_>, node: usize) -> usize {
    let values = tree.values();
    let behind = values.first().is_some_and(|&first| first <= node);
    let tops = if behind { values } else { tree.tops() };
    tops[tops.partition_point(|&top| top <= node) - 1]
}
