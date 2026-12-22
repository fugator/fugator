//! Effects (`62-effects`): `send`, `emit`, `output`, `(nothing)` and `when`; what the checker finds
//! on them, and the effects of a tick in their order (EFFECT-14, EFFECT-15).
//!
//! `(when c k)` is `(if c k (nothing))` (EFFECT-18) and has the role of that `if`: its head stands
//! for the `(nothing)` that the rewrite puts in the other branch. Its findings are its own.
//!
//! The engine stops where the model is not determined: at a `send` that is not written as
//! `(send value -> target)` ([`SIGNATURES`]), at what `show` and `system` take ([`TARGETS`]), at a
//! declaration as a target, at `emit` and at `output`, and at an effect where none may stand
//! ([`PURITY`]). The findings of such a program hold: an error in it is still an error.

use std::collections::{HashMap, HashSet};

use crate::Effect;
use crate::check::{
    Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node, Type, span, within,
};
use crate::column::Column;
use crate::leaf::{self, Kind};
use crate::part;
use crate::port;
use crate::read::{Item, Tree};
use crate::scope::{Context, Declared, Role, Scoped, Step, Walk, finding};

/// The box of the model at a form of which no rule names the arguments (`20-expressions`).
pub(crate) const SIGNATURES: &str = "signatures";
/// The box of the model at what `show` and `system` take as a message.
const TARGETS: &str = "builtin-targets";
/// The box of the model at the hint that an `emit` may have.
const EMIT: &str = "emit-hint";
/// The box of the model at what `output` puts out.
const OUTPUTS: &str = "outputs";
/// The box of the model at an effect where none may stand.
const PURITY: &str = "effect-purity";
/// The reason to stop where a program sends a function: no rule says what shows of it.
const FUNCTION_SENT: &str = "function as a message";

/// The targets that the show brings (EFFECT-07, PORT-13).
const BUILT_IN: [&str; 2] = ["show", "system"];

/// What the target of a `send` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Goal {
    /// An output of `main` (PORT-32): this one of [`Outside::outputs`](crate::port::Outside).
    Main(usize),
    /// An output of the island in whose body the `send` stands (PORT-13).
    Own(usize),
    /// None that the program has, or one that the engine does not know.
    None,
}

/// A place where an effect or a `when` stands: `place`, and whether it lies in a `fn` and in a
/// start value.
#[derive(Debug)]
pub(crate) struct Place {
    node: usize,
    in_fn: bool,
    in_start: bool,
}

/// What the walk notes of the effects of a program.
#[derive(Debug, Default)]
pub(crate) struct Effects {
    /// Each `send`, `emit` and `output`.
    acts: Vec<Place>,
    /// Each `when` that is written as one.
    whens: Vec<Place>,
}

impl Walk<'_, '_> {
    /// A call of `send`, `emit`, `nothing`, `when` or `output` that no binding hides.
    pub(crate) fn effect(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let place = Place {
            node,
            in_fn: !self.fns.is_empty(),
            in_start: !self.starts.is_empty(),
        };
        match head {
            "nothing" => {
                self.out.roles[node] = Role::Nothing;
                self.children(node, &children[1..], context);
            }
            "when" => match *children {
                [head, condition, effect] => {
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
                _ => {
                    self.out.roles[node] = Role::Act;
                    self.children(node, &children[1..], context);
                }
            },
            "send" => return self.send_form(place, children, context),
            _ => {
                self.out.effects.acts.push(place);
                self.out.roles[node] = Role::Act;
                // The name of an output is no expression.
                let read = if head == "output" { 2 } else { 1 };
                self.open(if head == "output" { OUTPUTS } else { EMIT });
                self.children(node, children.get(read..).unwrap_or_default(), context);
            }
        }
        Ok(())
    }

    /// `(send value -> target)` (PORT-13): the target is a name, and no name that the program
    /// binds (PORT-14).
    fn send_form(
        &mut self,
        place: Place,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let node = place.node;
        self.out.roles[node] = Role::Act;
        let &[_, value, arrow, target] = children else {
            self.open(SIGNATURES);
            self.out.order.push(node);
            return Ok(());
        };
        if self.leaf(arrow) != Some("->") {
            self.open(SIGNATURES);
            self.out.order.push(node);
            return Ok(());
        }
        let name = self
            .leaf(target)
            .filter(|text| leaf::kind(text) == Kind::Name);
        let Some(name) = name else {
            // The line of a field path or a number in another line, no rule says.
            if self.line(target) != self.line(node) {
                self.unstated(LINE_OF_A_FINDING);
            }
            self.out.order.push(node);
            self.out
                .findings
                .push(finding("E-FORM-03", self.line(node)));
            return Ok(());
        };
        self.out.effects.acts.push(place);
        let goal = self.goal(node, target, name);
        self.out.roles[node] = Role::Send { value, goal };
        self.children(node, &[value], context);
        Ok(())
    }

    /// What a target means where this `send` stands.
    fn goal(&mut self, node: usize, target: usize, name: &str) -> Goal {
        if BUILT_IN.contains(&name) {
            self.open(TARGETS);
            return Goal::None;
        }
        let top = top_of(self.tree, node);
        // Under `:init` in the head of an island it is wrong because it acts (PORT-22); beside that
        // only an island is no target (PORT-33).
        let in_a_head = port::is_in_a_head(&self.out, node);
        if in_a_head && !self.out.outside.is_written(name) {
            return Goal::None;
        }
        let island = self.out.outside.island_at(top).filter(|_| !in_a_head);
        // The own output, also where a declaration has its name (PORT-36).
        if let Some(output) = island.and_then(|island| self.out.outside.own(island, name)) {
            return Goal::Own(output);
        }
        if declared(self.tree, name) {
            self.open(part::SOURCES);
            return Goal::None;
        }
        // In the body of an operator (EFFECT-20) and of an island (PORT-15) such a target does not
        // exist, and an island takes no message (PORT-33).
        let output = match head_of(self.tree, top) {
            Some("defop" | "defisland") => None,
            _ => self.out.outside.of_main(name),
        };
        let Some(output) = output else {
            if self.line(target) != self.line(node) {
                self.unstated(LINE_OF_A_FINDING);
            }
            // Each `send` has its own.
            self.out
                .repeated
                .push(finding("E-PORT-04", self.line(node)));
            return Goal::None;
        };
        Goal::Main(output)
    }
}

/// The name at the head of a round bracket.
pub(crate) fn head_of<'a>(tree: &Tree<'a>, node: usize) -> Option<&'a str> {
    match &tree.nodes()[node].item {
        Item::Seq {
            bracket: crate::read::Bracket::Round,
            children,
        } => match tree.nodes()[*children.first()?].item {
            Item::Leaf(text) => Some(text),
            Item::Seq { .. } => None,
        },
        _ => None,
    }
}

/// The leaf after the head of a round bracket.
fn second<'a>(tree: &Tree<'a>, node: usize) -> Option<&'a str> {
    let Item::Seq { children, .. } = &tree.nodes()[node].item else {
        return None;
    };
    match tree.nodes()[*children.get(1)?].item {
        Item::Leaf(text) => Some(text),
        Item::Seq { .. } => None,
    }
}

/// The form on the top level in which the node stands.
fn top_of(tree: &Tree<'_>, node: usize) -> usize {
    let tops = tree.tops();
    tops[tops.partition_point(|&top| top <= node) - 1]
}

/// Whether a declaration on the top level has this name (TICK-05).
fn declared(tree: &Tree<'_>, name: &str) -> bool {
    tree.tops()
        .iter()
        .any(|&top| is_declaration(tree, top) && second(tree, top) == Some(name))
}

/// Whether the form is a declaration: its head begins with a capital letter (kern 1.4, TICK-05).
pub(crate) fn is_declaration(tree: &Tree<'_>, top: usize) -> bool {
    head_of(tree, top).is_some_and(|head| {
        leaf::kind(head) == Kind::Name && head.starts_with(|c: char| c.is_ascii_uppercase())
    })
}

/// Whether a target that `main` names is an output of `main` (PORT-32).
pub(crate) fn is_output(tree: &Tree<'_>, name: &str) -> bool {
    !BUILT_IN.contains(&name) && !declared(tree, name) && !is_island(tree, name)
}

/// Whether the program writes an island with this name.
fn is_island(tree: &Tree<'_>, name: &str) -> bool {
    tree.tops()
        .iter()
        .any(|&top| head_of(tree, top) == Some("defisland") && second(tree, top) == Some(name))
}

/// What only the whole program shows: an effect or a `when` where no effect may stand (EFFECT-21),
/// and an `output` in the body of an `every-when`, also through calls (EFFECT-11, EFFECT-22).
pub(crate) fn add(tree: &Tree<'_>, scoped: &mut Scoped) {
    let line = |node: usize| tree.nodes()[node].line;
    let defop_of = |node: usize| {
        let after = scoped.defops.partition_point(|d| d.node < node);
        let defop = &scoped.defops[after.checked_sub(1)?];
        (node < scoped.ends[defop.node]).then_some(defop)
    };
    let codes = |place: &Place| {
        let defop = defop_of(place.node);
        [
            ("E-REIN-02", place.in_fn),
            ("E-REIN-05", place.in_start),
            ("E-REIN-06", defop.is_some_and(|d| d.pure)),
            ("E-REKURSION-01", defop.is_some_and(|d| d.circle.is_some())),
        ]
        .into_iter()
        .filter_map(|(code, there)| there.then_some(code))
        .collect::<Vec<_>>()
    };
    let mut found = Vec::new();
    for place in &scoped.effects.whens {
        found.extend(
            codes(place)
                .into_iter()
                .map(|c| finding(c, line(place.node))),
        );
    }
    let impure = scoped
        .effects
        .acts
        .iter()
        .any(|place| !codes(place).is_empty());
    // The nodes in the body of an `every-when`.
    let mut slower = vec![false; tree.nodes().len()];
    for (id, role) in scoped.roles.iter().enumerate() {
        if let Role::EveryWhen { body, .. } = role {
            slower[body[0]..scoped.ends[id]].fill(true);
        }
    }
    let outputs: Vec<usize> = (0..tree.nodes().len())
        .filter(|&id| matches!(scoped.roles[id], Role::Act) && head_of(tree, id) == Some("output"))
        .collect();
    if !outputs.is_empty() {
        for &output in outputs.iter().filter(|&&id| slower[id]) {
            found.push(finding("W-HINWEIS-10", line(output)));
        }
        let reaching = reaching(scoped, &outputs);
        for (id, role) in scoped.roles.iter().enumerate() {
            if let Role::Call { defop, .. } = role
                && slower[id]
                && reaching[*defop]
            {
                found.push(finding("W-HINWEIS-10", line(id)));
            }
        }
    }
    if impure {
        scoped.open.get_or_insert(PURITY);
    }
    // Each place has its own finding.
    scoped.repeated.append(&mut found);
}

/// For each `defop`, whether its body holds one of these nodes, also through what it calls.
fn reaching(scoped: &Scoped, nodes: &[usize]) -> Vec<bool> {
    let holds = |d: usize, node: usize| {
        let of = scoped.defops[d].node;
        (of..scoped.ends[of]).contains(&node)
    };
    let count = scoped.defops.len();
    let mut out: Vec<bool> = (0..count)
        .map(|d| nodes.iter().any(|&node| holds(d, node)))
        .collect();
    let mut callers = vec![Vec::new(); count];
    for (id, role) in scoped.roles.iter().enumerate() {
        if let Role::Call { defop, .. } = role
            && let Some(caller) = (0..count).find(|&d| holds(d, id))
        {
            callers[*defop].push(caller);
        }
    }
    let mut todo: Vec<usize> = (0..count).filter(|&d| out[d]).collect();
    while let Some(d) = todo.pop() {
        for &caller in &callers[d] {
            if !std::mem::replace(&mut out[caller], true) {
                todo.push(caller);
            }
        }
    }
    out
}

/// What the checker keeps of the messages of a program.
#[derive(Default)]
pub(crate) struct Sent<'a> {
    /// What the messages to each output of `main` have in common (PORT-34).
    outputs: HashMap<&'a str, Node>,
    /// The outputs with a finding after which no rule says what the others give.
    unclear: HashSet<&'a str>,
    /// The type of each message.
    messages: Vec<Given>,
}

/// An expression of the type `Unit` over these parts.
fn unit_over(known: &[Node], parts: &[usize]) -> Node {
    let mut node = Node::typed(Type::Unit);
    for part in parts.iter().map(|&k| known[k]) {
        node.names = span(node.names, part.names);
        node.outer = node.outer.min(part.outer);
        node.flawed |= part.flawed;
        node.deep |= part.deep;
        node.chained |= part.chained;
    }
    node
}

impl Checker {
    /// `(nothing)` or an effect: its type is `Unit` (EFFECT-03, EFFECT-19), whatever stands in it.
    pub(crate) fn act<'a>(
        &mut self,
        tree: &Tree<'a>,
        role: &Role,
        id: usize,
        known: &[Node],
        sent: &mut Sent<'a>,
    ) -> Node {
        let Item::Seq { children, .. } = &tree.nodes()[id].item else {
            // The `(nothing)` of a `when` (EFFECT-18).
            return unit_over(known, &[]);
        };
        let line = tree.nodes()[id].line;
        if let Role::Send { value, goal } = *role {
            self.sent(tree, id, value, goal, known, sent);
            return unit_over(known, &[value]);
        }
        let args = &children[1..];
        let takes = match head_of(tree, id) {
            Some("nothing") => 0,
            Some("emit") => 1,
            Some("when") => 2,
            _ => args.len(),
        };
        if args.len() != takes {
            self.fault("E-AUFRUF-01", line);
            if args.iter().any(|&k| tree.nodes()[k].line != line) {
                self.unstated(LINE_OF_A_FINDING);
            }
            // Whether what stands where a condition should is a finding here, too, no rule says.
            let types = args.iter().take(2).zip([Type::Bool, Type::Unit]);
            if takes == 2
                && types
                    .filter_map(|(&k, wanted)| Some((self.now(known[k].given).shape()?, wanted)))
                    .any(|(of, wanted)| of != wanted)
            {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
        unit_over(known, args)
    }

    /// `(when c k)`: `c` is a `Bool` and `k` an effect (EFFECT-18); each finding stands in the
    /// line of what it is about.
    pub(crate) fn when(
        &mut self,
        tree: &Tree<'_>,
        known: &[Node],
        condition: usize,
        effect: usize,
    ) -> Node {
        for (part, declared) in [(condition, Declared::Bool), (effect, Declared::Unit)] {
            let line = tree.nodes()[part].line;
            if known[part].tainted {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            self.expected(
                line,
                known[part],
                &declared,
                within(known[part].names, line),
            );
        }
        unit_over(known, &[condition, effect])
    }

    /// An output of `main` has the type of the first message to it; the others are compared with
    /// it (PORT-34).
    fn sent<'a>(
        &mut self,
        tree: &Tree<'a>,
        id: usize,
        value: usize,
        goal: Goal,
        known: &[Node],
        sent: &mut Sent<'a>,
    ) {
        let of = known[value];
        if of.tainted {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        // An island sends what its port takes; a tick sees that.
        if matches!(goal, Goal::Own(_)) {
            return;
        }
        sent.messages.push(of.given);
        let main = matches!(goal, Goal::Main(_));
        let Some(target) = target_of(tree, id).filter(|_| main) else {
            return;
        };
        let Some(&before) = sent.outputs.get(target) else {
            sent.outputs.insert(target, of);
            return;
        };
        // What follows from the first finding, no rule says.
        if sent.unclear.contains(target) {
            self.unstated(NUMBER_OF_FINDINGS);
            return;
        }
        let line = tree.nodes()[id].line;
        let findings = self.count();
        let given = self.condition(line, Node::typed(Type::Bool), before, of, true);
        let names = span(before.names, of.names);
        if self.count() != findings {
            // Where a name is sent, the model gives the finding in the line of a use of it.
            if tree.nodes()[value].line != line || !within(names, line) {
                self.unstated(LINE_OF_A_FINDING);
            }
            let number =
                |of: Node| matches!(of.given.shape(), Some(Type::Number(_) | Type::Var(_)));
            if names.is_some() || number(before) || number(of) {
                sent.unclear.insert(target);
            }
            return;
        }
        let mut both = before;
        both.given = given;
        both.anchor = before.anchor.or(of.anchor);
        both.names = names;
        both.outer = before.outer.min(of.outer);
        both.pointed |= of.pointed;
        sent.outputs.insert(target, both);
    }

    /// The reason to stop where a message is a function.
    pub(crate) fn functions_sent(&mut self, sent: &Sent<'_>) -> Option<&'static str> {
        sent.messages
            .iter()
            .any(|&of| matches!(self.now(of), Given::Typed(Type::Function(_))))
            .then_some(FUNCTION_SENT)
    }
}

/// The name of the target of a `send`.
fn target_of<'a>(tree: &Tree<'a>, send: usize) -> Option<&'a str> {
    let Item::Seq { children, .. } = &tree.nodes()[send].item else {
        return None;
    };
    match tree.nodes()[*children.get(3)?].item {
        Item::Leaf(text) => Some(text),
        Item::Seq { .. } => None,
    }
}

/// The effect of a `send` that a tick computes: what it sends in the one lane of `main`.
pub(crate) fn of_send(tree: &Tree<'_>, send: usize, value: &Column) -> Effect {
    Effect {
        target: target_of(tree, send).unwrap_or_default().to_string(),
        value: value.value(0),
    }
}
