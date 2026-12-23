//! `send`, `emit`, `output`, `(nothing)` and `when` (`62-effects`): how they are written, where they
//! may stand and what a `send` names.
//!
//! `(when c k)` is `(if c k (nothing))` (EFFECT-18) and has the role of that `if`: its head stands
//! for the `(nothing)` that the rewrite puts in the other branch. Its findings are its own.
//!
//! The model is not determined at a `send` that is not written as `(send value -> target)`
//! ([`SIGNATURES`]), at what `show` and `system` take ([`TARGETS`]), at a declaration as a target, at
//! `emit` and at `output`, and at an effect where none may stand ([`PURITY`]). The findings of such a
//! program hold: an error in it is still an error.

use super::{Context, Role, Scoped, Step, Walk, finding};
use crate::check::LINE_OF_A_FINDING;
use crate::collection::Operation;
use crate::effect::{Goal, SIGNATURES, head_of};
use crate::leaf::{self, Initial, Kind};
use crate::part::{self, FAULT};
use crate::read::{Item, Tree};

/// The box of the model at what `show` and `system` take as a message.
const TARGETS: &str = "builtin-targets";
/// The box of the model at the hint that an `emit` may have.
const EMIT: &str = "emit-hint";
/// The box of the model at what `output` puts out.
const OUTPUTS: &str = "outputs";
/// The box of the model at an effect where none may stand.
const PURITY: &str = "effect-purity";

/// The targets that the show brings (EFFECT-07, PORT-13).
const BUILT_IN: [&str; 2] = ["show", "system"];

/// A place where an effect or a `when` stands: `place`, and whether it lies in a `fn` and in a
/// start value.
#[derive(Debug)]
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
    pub(super) fn effect(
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
        let in_a_head = self.out.is_in_a_head(node);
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
            if self.may_be_brought(node) {
                // An island of the program is no name that a `use` could bring. In a body the model
                // does not look whether the target is one.
                match (self.out.outside.is_written(name), head_of(self.tree, top)) {
                    (false, _) => return Goal::None,
                    (true, Some("defop" | "defisland")) => self.unstated(part::FAULT),
                    (true, _) => {}
                }
            }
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

/// The form on the top level in which the node stands, or the value of a script.
pub(super) fn top_of(tree: &Tree<'_>, node: usize) -> usize {
    let values = tree.values();
    let behind = values.first().is_some_and(|&first| first <= node);
    let tops = if behind { values } else { tree.tops() };
    tops[tops.partition_point(|&top| top <= node) - 1]
}

/// Whether a declaration on the top level has this name (TICK-05).
fn declared(tree: &Tree<'_>, name: &str) -> bool {
    tree.tops()
        .iter()
        .any(|&top| is_declaration(tree, top) && second(tree, top) == Some(name))
}

/// Whether the form is a declaration: its head begins with a capital letter (kern 1.4, TICK-05).
pub(super) fn is_declaration(tree: &Tree<'_>, top: usize) -> bool {
    head_of(tree, top).is_some_and(|head| {
        leaf::kind(head) == Kind::Name && leaf::initial(head) == Initial::Capital
    })
}

/// Whether a target that `main` names is an output of `main` (PORT-32).
pub(super) fn is_output(tree: &Tree<'_>, name: &str) -> bool {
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
pub(super) fn add(tree: &Tree<'_>, scoped: &mut Scoped) {
    let line = |node: usize| tree.nodes()[node].line;
    let defop_of = |node: usize| {
        let after = scoped.defops.partition_point(|d| d.node < node);
        let defop = &scoped.defops[after.checked_sub(1)?];
        (node < scoped.ends[defop.node]).then_some(defop)
    };
    let delegates = scoped.nodes_in_delegates(Operation::delegates);
    let codes = |place: &Place| {
        let defop = defop_of(place.node);
        [
            ("E-REIN-02", place.in_fn || delegates[place.node]),
            ("E-REIN-05", place.in_start),
            ("E-REIN-06", defop.is_some_and(|d| d.pure)),
            ("E-REKURSION-01", defop.is_some_and(|d| d.circle.is_some())),
            // In a method of an instance.
            ("E-FREI-01", defop.is_some_and(|d| d.free)),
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
    let acts: Vec<usize> = scoped.effects.acts.iter().map(|place| place.node).collect();
    let acting = reaching(scoped, &acts);
    for place in &scoped.effects.names {
        match scoped.roles[place.node] {
            // FN-15 wants a finding, too, which the model does not give.
            Role::Bare { defop, .. } if acting[defop] => {
                scoped.open.get_or_insert(PURITY);
            }
            // The call of an operator with an effect is one (EFFECT-01), but the model computes it
            // where none may stand.
            Role::Call { defop, .. } if acting[defop] && !codes(place).is_empty() => {
                scoped.unstated.get_or_insert(FAULT);
            }
            _ => {}
        }
    }
    // COLL-30 names the delegate of `filter`, too. The model takes there only a `fn` for one.
    let filters = scoped.nodes_in_delegates(|of| match of {
        Operation::Filter => &[1],
        _ => &[],
    });
    let mut places = scoped.effects.whens.iter().chain(&scoped.effects.acts);
    if places.any(|place| filters[place.node] && !place.in_fn && !delegates[place.node]) {
        scoped.unstated.get_or_insert(FAULT);
    }
    // PURE-12 gives what is not pure in the `:init` of a pool the code of a start value, too. The
    // model gives a `when` there that of the `fn` alone.
    let inits = scoped.nodes_in_delegates(|_| &[]);
    if scoped.effects.whens.iter().any(|place| inits[place.node]) {
        scoped.unstated.get_or_insert(FAULT);
    }
    // Each place has its own finding.
    scoped.repeated.append(&mut found);
}

impl Scoped {
    /// For each node whether it lies in a delegate, also in one that is no `fn` (COLL-30): in the
    /// arguments of an operation that this says, and at the `:init` of a pool.
    fn nodes_in_delegates(&self, delegates: fn(Operation) -> &'static [usize]) -> Vec<bool> {
        let mut inside = vec![false; self.roles.len()];
        for role in &self.roles {
            let delegates = match role {
                Role::Operation { of, args, .. } => {
                    let numbers = delegates(*of).iter();
                    numbers.filter_map(|&k| args.get(k).copied()).collect()
                }
                Role::Pool {
                    init: Some(init), ..
                } => vec![*init],
                _ => Vec::new(),
            };
            for delegate in delegates {
                // One in another is in it already.
                if !inside[delegate] {
                    inside[delegate..self.ends[delegate]].fill(true);
                }
            }
        }
        inside
    }
}

/// For each `defop`, whether its body holds one of these nodes, also through what it calls.
pub(super) fn reaching(scoped: &Scoped, nodes: &[usize]) -> Vec<bool> {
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
