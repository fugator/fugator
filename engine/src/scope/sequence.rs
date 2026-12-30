//! `sequence` and its steps (`91-sequences`): how they are written (STEP-01, STEP-02, STEP-24, STEP-26), what
//! each step is for its sequence (STEP-05, STEP-06, STEP-27), and the findings that need no types.
//!
//! What a step is rests on what stands in it and on the operators that it calls, so only the whole program
//! shows it. The walk over a program with a `sequence` therefore goes twice: what each step is, the first way
//! finds, and on the second one each expression that a sequence computes by itself is a context of its own
//! (STEP-37), and no state in it freezes (STEP-18).

use std::collections::{HashMap, HashSet};

use super::{Context, Role, Scoped, Step, Walk};
use crate::leaf::{self, Kind};
use crate::part::NEVER_WAITS;
use crate::read::Tree;

/// A waiting step (STEP-02): `wait`, `wait-for` or `stay`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Waiting {
    /// What the sequence is worth while it stands in it; only a `stay` says that.
    pub(crate) value: Option<usize>,
    /// What it waits for, behind `wait-for` or `:until`.
    pub(crate) until: Option<usize>,
    /// After how long it ends, behind `wait`, `:for` or `:timeout`.
    pub(crate) limit: Option<usize>,
    /// Which of these the limit is, for that says what the step answers.
    pub(crate) limited: Limited,
    /// The leaf of its name, behind `:step`.
    pub(crate) name: Option<usize>,
}

/// How the limit of a waiting step is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Limited {
    /// There is none, or it is that of a `wait`.
    Plainly,
    For,
    Timeout,
}

/// What a step is for its sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum What {
    /// The sequence stands in it.
    Waits,
    /// Its parts run beside each other (STEP-26).
    Together,
    /// A form through which the sequence goes step by step (STEP-05).
    Through,
    /// An expression that ends with a sequence, and lasts as long as this one (STEP-27).
    Lasts(usize),
    /// Nobody can say it, for it is like a hole or ends with one (FIND-03, FIND-12).
    Unknown,
    /// An action, computed once (STEP-06).
    Acts,
    /// No step: what the sequence asks when it comes to a form.
    Asked,
}

/// The steps of a sequence, also those in them, and what it asks on its way, in the order of the text.
#[derive(Clone, Debug)]
pub(crate) struct Sequence {
    pub(crate) node: usize,
    pub(crate) steps: Vec<(usize, What)>,
}

/// The sequences of a program, in the order of the text.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sequences {
    pub(crate) all: Vec<Sequence>,
    /// What each step is, and each expression that is asked.
    what: HashMap<usize, What>,
    /// The number of each sequence.
    numbers: HashMap<usize, usize>,
    /// For each `let` and each `match` through which a sequence goes, the names that it holds (STEP-22): the leaf
    /// and the expression of each, which for a name in a pattern is the leaf.
    names: HashMap<usize, Vec<(usize, usize)>>,
    /// What a sequence asks although nobody knows what it would be as a step.
    unknown: HashSet<usize>,
}

/// What a sequence asks when it comes to a form, and the ways on from there, each as its steps (STEP-05).
pub(crate) struct Ways {
    pub(crate) asked: Vec<usize>,
    pub(crate) on: Vec<Vec<usize>>,
}

/// With what an expression ends (STEP-27).
#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Sequence(usize),
    Hole,
    Other,
}

impl Sequences {
    pub(crate) fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// What the step at this node is, or that it is asked; none where no sequence comes to it.
    pub(crate) fn what(&self, node: usize) -> Option<What> {
        self.what.get(&node).copied()
    }

    /// The number of the sequence at this node.
    pub(crate) fn number(&self, node: usize) -> usize {
        self.numbers[&node]
    }

    /// The names that a sequence holds as long as it stands in this step: the leaf and the expression of each, in the order
    /// of the expressions.
    pub(crate) fn names(&self, step: usize) -> &[(usize, usize)] {
        self.names.get(&step).map_or(&[], Vec::as_slice)
    }

    /// Whether the sequence computes this expression by itself: an action, a step in which it stands, or what it
    /// asks.
    pub(crate) fn is_computed(&self, node: usize) -> bool {
        self.what(node)
            .is_some_and(|what| !matches!(what, What::Together | What::Through))
    }

    /// Behind this node and before that one, each expression that a sequence computes as a whole.
    pub(crate) fn computed_in(&self, node: usize, end: usize) -> impl Iterator<Item = usize> {
        (node + 1..end).filter(|&node| self.is_computed(node))
    }

    /// The context in which this node stands: what a sequence comes to is one of its own (STEP-37).
    pub(super) fn context(&self, node: usize, context: Context) -> Context {
        match self.is_computed(node) {
            true => context.inside(node),
            false => context,
        }
    }

    /// Whether what stands in the branches of the form at this node may rest: in a step state begins anew with
    /// each entry, and so it does not freeze there (STEP-18, DEFOP-04).
    pub(super) fn freezes(&self, form: usize) -> bool {
        self.what(form).is_none()
    }
}

impl Waiting {
    /// Whether nothing comes behind it (STEP-15).
    pub(crate) fn never_ends(&self) -> bool {
        self.until.is_none() && self.limit.is_none()
    }

    /// Its expressions in the order in which their types are found.
    pub(crate) fn expressions(&self) -> impl Iterator<Item = usize> {
        [self.value, self.limit, self.until].into_iter().flatten()
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    /// `(sequence schritt …)` (STEP-01).
    pub(super) fn sequence_form(&mut self, node: usize, children: &[usize], context: Context) {
        let steps = &children[1..];
        if steps.is_empty() {
            return self.broken(node, "E-FORM-03", &[], context);
        }
        self.out.roles[node] = Role::Sequence(steps.to_vec());
        self.site(node, context);
        self.steps.push(Step::Leave(node));
        for &step in steps.iter().rev() {
            self.steps.push(Step::Enter(step, context.in_a_step(step)));
        }
    }

    /// `(wait t)`, `(wait-for c :timeout t)`, `(stay k :for t :until c)` or `(stay k :until c :timeout t)`, each also
    /// with a name behind `:step` (STEP-33, STEP-49).
    pub(super) fn waiting_form(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: Context,
    ) {
        let args = &children[1..];
        let Some(waiting) = self.waiting(head, args) else {
            return self.broken(node, "E-FORM-03", args, context);
        };
        self.out.roles[node] = Role::Waits(waiting);
        let mut expressions: Vec<usize> = waiting.expressions().collect();
        expressions.sort_unstable();
        self.children(node, &expressions, context);
    }

    fn waiting(&self, head: &str, args: &[usize]) -> Option<Waiting> {
        let (&first, options) = args.split_first()?;
        let mut out = Waiting {
            value: None,
            until: None,
            limit: None,
            limited: Limited::Plainly,
            name: None,
        };
        let (mut length, mut timeout) = (None, None);
        for option in options.chunks(2) {
            let &[word, value] = option else {
                return None;
            };
            let place = match (head, self.keyword(word)?) {
                (_, ":step") => &mut out.name,
                ("stay", ":for") => &mut length,
                ("stay", ":until") => &mut out.until,
                ("stay" | "wait-for", ":timeout") => &mut timeout,
                _ => return None,
            };
            if place.replace(value).is_some() {
                return None;
            }
        }
        if out.name.is_some_and(|name| self.name(name).is_none()) {
            return None;
        }
        match head {
            "wait" => out.limit = Some(first),
            "wait-for" => out.until = Some(first),
            _ => out.value = Some(first),
        }
        if head == "stay" && timeout.is_some() && (out.until.is_none() || length.is_some()) {
            return None;
        }
        if length.is_some() {
            (out.limit, out.limited) = (length, Limited::For);
        } else if timeout.is_some() {
            (out.limit, out.limited) = (timeout, Limited::Timeout);
        }
        Some(out)
    }

    /// `(repeat schritt …)`, `(repeat :times n schritt …)` (STEP-24) or `(together teil …)` (STEP-26).
    pub(super) fn group_form(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: Context,
    ) {
        let args = &children[1..];
        let is_a_word = args.first().is_some_and(|&k| self.keyword(k).is_some());
        self.out.roles[node] = match *args {
            [] => return self.broken(node, "E-FORM-03", &[], context),
            [word, times, ref steps @ ..] if head == "repeat" && is_a_word => {
                if self.leaf(word) != Some(":times") || steps.is_empty() {
                    return self.broken(node, "E-FORM-03", args, context);
                }
                Role::Repeat {
                    times: Some(times),
                    steps: steps.to_vec(),
                }
            }
            [_] if head == "repeat" && is_a_word => {
                return self.broken(node, "E-FORM-03", args, context);
            }
            _ if head == "repeat" => Role::Repeat {
                times: None,
                steps: args.to_vec(),
            },
            _ => Role::Together(args.to_vec()),
        };
        self.children(node, args, context);
    }

    /// The findings on sequences that need no types.
    pub(super) fn of_sequences(&mut self) {
        let (tree, out) = (self.tree, &self.out);
        let mut found = Vec::new();
        // STEP-03: a waiting step, a `repeat` or a `together` that is no step.
        for (node, role) in out.roles.iter().enumerate() {
            let is_one = matches!(
                role,
                Role::Waits(_) | Role::Repeat { .. } | Role::Together(_)
            );
            if is_one && matches!(out.sequences.what(node), None | Some(What::Asked)) {
                found.push(("E-ABLAUF-01", node));
            }
        }
        if out.sequences.is_empty() {
            for (code, node) in found {
                self.found(code, self.line(node));
            }
            return;
        }
        let holding = out.holding_sequences(tree);
        let waits = out.waiting(tree, true);
        let may_wait = out.waiting(tree, false);
        let mut endless = Vec::new();
        for sequence in &out.sequences.all {
            let mut names = HashSet::new();
            // Where each expression stands that a step-wise `let` binds, and where such a `let` binds a name last: the
            // `let`, and the how manieth it is there.
            let mut bound: HashMap<usize, (usize, usize)> = HashMap::new();
            let mut last: HashMap<(usize, &str), usize> = HashMap::new();
            for &(node, what) in &sequence.steps {
                match (&out.roles[node], what) {
                    (Role::Waits(Waiting { name, .. }), What::Waits) => {
                        // STEP-33.
                        if let Some(name) = *name
                            && !names.insert(tree.leaf(name))
                        {
                            found.push(("E-NAME-02", name));
                        }
                    }
                    (Role::Repeat { steps, times }, What::Through) => {
                        // STEP-25.
                        if !steps.iter().any(|step| waits[step]) {
                            found.push(("E-ABLAUF-02", node));
                        } else if times.is_none() && !steps.iter().any(|step| may_wait[step]) {
                            // The model does not see it, and such a tick never ends (#1226).
                            endless.push(node);
                        }
                    }
                    (Role::Body { bound: of, .. }, What::Through) if !of.is_empty() => {
                        let pairs = tree.children(tree.children(node)[1]);
                        let names = pairs.iter().step_by(2);
                        for (k, (&name, &expression)) in names.zip(of).enumerate() {
                            bound.insert(expression, (node, k));
                            last.insert((node, tree.leaf(name).unwrap_or_default()), k);
                        }
                    }
                    _ => {}
                }
                let is_held = what == What::Asked && bound.contains_key(&node);
                if !matches!(what, What::Acts | What::Asked) {
                    continue;
                }
                if holding[node] {
                    // STEP-29 and STEP-54.
                    found.push(("E-ABLAUF-01", node));
                } else if what == What::Acts || is_held {
                    // The names that the `let` binds there or later.
                    let is_bound = |(form, name): (usize, &'a str)| {
                        let here = bound.get(&node).filter(|&&(of, _)| of == form);
                        here.is_some_and(|(_, k)| last.get(&(form, name)).is_some_and(|of| of >= k))
                    };
                    // STEP-23.
                    if self.state_in_one_moment(node, is_bound) {
                        found.push(("W-HINWEIS-26", node));
                    }
                }
            }
        }
        for (code, node) in found {
            self.found(code, self.line(node));
        }
        for node in endless {
            self.open_at(node, NEVER_WAITS);
        }
    }

    /// Whether state stands in an expression that a sequence computes only once: a cell of its own, or that of a
    /// name that the `let` binds there or later.
    fn state_in_one_moment(
        &self,
        node: usize,
        is_bound: impl Fn((usize, &'a str)) -> bool,
    ) -> bool {
        self.sites_in(node).iter().any(|site| {
            self.cells_for(site, node) > 0 || self.looked_at(site.node).is_some_and(&is_bound)
        })
    }

    /// The form that binds the name at which the `prev` here looks back, and the name.
    fn looked_at(&self, node: usize) -> Option<(usize, &'a str)> {
        let Role::Prev {
            target: super::Target::Name(used),
            ..
        } = self.out.roles[node]
        else {
            return None;
        };
        let of = &self.out.bindings[self.out.uses[used].binding];
        Some((of.form(), self.leaf(of.name)?))
    }
}

impl Scoped {
    /// The steps on one of the ways on from this form, or of a sequence, in the order of [`Scoped::ways`].
    pub(crate) fn steps_on(&self, form: usize, way: usize) -> &[usize] {
        use std::slice::from_ref;
        match &self.roles[form] {
            Role::Sequence(steps) | Role::Repeat { steps, .. } => steps,
            Role::Body { body, .. } => body,
            Role::If {
                condition,
                then,
                otherwise,
            } => match way {
                0 => from_ref(then),
                // `when` has none there.
                _ if otherwise < condition => &[],
                _ => from_ref(otherwise),
            },
            Role::Match { branches, .. } => match &self.roles[branches[way]] {
                Role::Branch { expression, .. } => from_ref(expression),
                _ => unreachable!("a branch"),
            },
            _ => unreachable!("a form through which a sequence goes"),
        }
    }

    /// What a sequence asks when it comes to this form, and the ways on from there; none where it does not go
    /// through it.
    pub(crate) fn ways(&self, tree: &Tree<'_>, node: usize) -> Option<Ways> {
        let (asked, on) = match &self.roles[node] {
            Role::Body { bound, body } => (bound.clone(), vec![body.clone()]),
            // `when` has one way, and the other one is without steps.
            Role::If {
                condition,
                then,
                otherwise,
            } => {
                let otherwise = match otherwise < condition {
                    true => Vec::new(),
                    false => vec![*otherwise],
                };
                (vec![*condition], vec![vec![*then], otherwise])
            }
            Role::Match { value, branches } => {
                let expression = |&branch: &usize| vec![tree.children(branch)[1]];
                (vec![*value], branches.iter().map(expression).collect())
            }
            Role::Repeat { times, steps } => (times.iter().copied().collect(), vec![steps.clone()]),
            _ => return None,
        };
        Some(Ways { asked, on })
    }

    /// The parts of an `if`, a `cond`, a `when` or a `repeat` that is not written as it must be: which of them is
    /// which, the repair says, but a step among them stands right (STEP-03).
    fn torn<'t>(&'t self, tree: &'t Tree<'_>, node: usize) -> &'t [usize] {
        let is_one = match &self.roles[node] {
            Role::Apart(parts) if tree.head(node) == Some("cond") => return parts,
            Role::Apart(_) => matches!(tree.head(node), Some("if" | "repeat")),
            _ => self.is_a_miscounted_when(tree, node),
        };
        match is_one {
            true => &tree.children(node)[1..],
            false => &[],
        }
    }

    fn is_a_miscounted_when(&self, tree: &Tree<'_>, node: usize) -> bool {
        matches!(self.roles[node], Role::Miscalled { .. }) && tree.head(node) == Some("when")
    }

    /// Whether a form that asks this asks a waiting step, also one that is not written as it must be.
    fn is_waiting_there(&self, tree: &Tree<'_>, node: usize) -> bool {
        match self.roles[node] {
            Role::Waits(_) => true,
            Role::Apart(_) => matches!(tree.head(node), Some("wait" | "wait-for" | "stay")),
            _ => false,
        }
    }

    /// Whether this is a hole, a form that nobody knows, one that is not written as it must be, or a call of a name
    /// that such a definition gives (FIND-03, FIND-12).
    fn is_no_known_step(&self, tree: &Tree<'_>, node: usize) -> bool {
        match tree.leaf(node) {
            Some(text) => leaf::kind(text) == Kind::Blank,
            None => {
                let head = tree.children(node).first();
                self.is_like_a_hole(tree, node)
                    || head.is_some_and(|head| self.holes.contains(head))
            }
        }
    }

    /// With what this expression ends: that of the body of a `let`, a `do` and a `reset-when`, and behind a call that of
    /// the operator. The way ends at a call of an operator whose body it has been in. What the walk finds on a way
    /// without such a call it notes: there it is the same from wherever it comes.
    fn end_of(&self, tree: &Tree<'_>, node: usize, known: &mut HashMap<usize, End>) -> End {
        let (mut way, mut called) = (Vec::new(), HashSet::new());
        let mut at = node;
        let (end, is_known) = loop {
            if let Some(&end) = known.get(&at) {
                break (end, true);
            }
            way.push(at);
            // A name that two definitions give is like a hole for its type alone (TYPE-33): the call goes on to the first.
            let called_here = match self.roles[at] {
                Role::Call { defop, .. } => Some((defop, &self.defops[defop])),
                _ => None,
            };
            let called_here = called_here.filter(|(_, of)| of.method.is_none() && !of.free);
            let is_met_again = called_here.is_some_and(|(defop, _)| !called.insert(defop));
            let body = match (&self.roles[at], called_here) {
                (_, Some((_, of))) if !is_met_again => &of.body,
                _ if self.is_no_known_step(tree, at) => break (End::Hole, !is_met_again),
                (Role::Sequence(_), _) => break (End::Sequence(at), true),
                (Role::Body { body, .. } | Role::ResetWhen { body, .. }, _) => body,
                _ => break (End::Other, !is_met_again),
            };
            match body.last() {
                Some(&last) => at = last,
                None => break (End::Other, true),
            }
        };
        if is_known {
            known.extend(way.into_iter().map(|at| (at, end)));
        }
        end
    }

    /// The sequences of the program with what each of their steps is.
    pub(super) fn sequences(&self, tree: &Tree<'_>) -> Sequences {
        let mut out = Sequences::default();
        let (mut what, mut ends) = (HashMap::new(), HashMap::new());
        let mut known = 0;
        for (node, role) in self.roles.iter().enumerate() {
            let Role::Sequence(items) = role else {
                continue;
            };
            out.numbers.insert(node, out.all.len());
            // What stands in a form comes after it, and what a step is rests on what stands in it.
            if node >= known {
                known = self.ends[node];
                for at in (node + 1..known).rev() {
                    let of = self.what_is(tree, at, &what, &mut ends);
                    what.insert(at, of);
                }
            }
            let steps = self.steps_in(tree, items, &what);
            let asked = steps.iter().filter(|(_, of)| *of == What::Asked);
            let unknown = asked.filter(|(at, _)| what[at] == What::Unknown);
            out.unknown.extend(unknown.map(|&(at, _)| at));
            out.what.extend(steps.iter().copied());
            out.all.push(Sequence { node, steps });
        }
        if out.is_empty() {
            return out;
        }
        for binding in &self.bindings {
            let form = binding.form();
            let holder = match self.roles[form] {
                Role::Branch { .. } => tree.parent(form),
                _ => Some(form),
            };
            if let Some(holder) = holder.filter(|&of| out.what(of) == Some(What::Through)) {
                let names = out.names.entry(holder).or_default();
                names.push((binding.name, binding.expression));
            }
        }
        (out.names.values_mut()).for_each(|of| of.sort_by_key(|&(_, expression)| expression));
        out
    }

    /// What this node would be as a step, where that is known of all that stands in it.
    fn what_is(
        &self,
        tree: &Tree<'_>,
        node: usize,
        what: &HashMap<usize, What>,
        ends: &mut HashMap<usize, End>,
    ) -> What {
        match &self.roles[node] {
            Role::Waits(_) => return What::Waits,
            Role::Together(_) => return What::Together,
            Role::Repeat { .. } => return What::Through,
            _ => {}
        }
        let mut is_unknown = self.is_a_miscounted_when(tree, node);
        if let Some(ways) = self.ways(tree, node) {
            if ways.asked.iter().any(|&k| self.is_waiting_there(tree, k)) {
                return What::Through;
            }
            is_unknown |= ways.asked.iter().any(|&k| tree.leaf(k) == Some("_"));
            for step in ways.on.iter().flatten() {
                match what[step] {
                    What::Unknown => is_unknown = true,
                    What::Acts => {}
                    _ => return What::Through,
                }
            }
        }
        match self.end_of(tree, node, ends) {
            _ if is_unknown => What::Unknown,
            End::Hole => What::Unknown,
            End::Sequence(at) => What::Lasts(at),
            End::Other => What::Acts,
        }
    }

    /// These steps and those in them, with what the sequence asks on its way through them.
    fn steps_in(
        &self,
        tree: &Tree<'_>,
        items: &[usize],
        what: &HashMap<usize, What>,
    ) -> Vec<(usize, What)> {
        let mut out = Vec::new();
        let mut todo: Vec<(usize, bool)> = items.iter().rev().map(|&k| (k, true)).collect();
        while let Some((node, is_a_step)) = todo.pop() {
            let of = what[&node];
            if !is_a_step {
                out.push((node, What::Asked));
                continue;
            }
            out.push((node, of));
            let from = todo.len();
            match (&self.roles[node], of) {
                (Role::Together(parts), _) => todo.extend(parts.iter().map(|&k| (k, true))),
                (_, What::Through | What::Unknown) => {
                    if let Some(ways) = self.ways(tree, node) {
                        let is_a_repeat = matches!(self.roles[node], Role::Repeat { .. });
                        for &k in &ways.asked {
                            todo.push((k, !is_a_repeat && self.is_waiting_there(tree, k)));
                        }
                        todo.extend(ways.on.iter().flatten().map(|&k| (k, true)));
                    }
                }
                _ => {}
            }
            if of != What::Waits {
                let torn = self.torn(tree, node).iter();
                todo.extend(torn.map(|&k| (k, what[&k] != What::Acts)));
            }
            todo[from..].reverse();
        }
        out
    }

    /// For each node whether a sequence stands in it, also through a call or the name of a `fn` (STEP-29).
    fn holding_sequences(&self, tree: &Tree<'_>) -> Vec<bool> {
        let mut named = vec![Vec::new(); self.defops.len()];
        let mut used: HashMap<usize, Vec<usize>> = HashMap::new();
        for (node, role) in self.roles.iter().enumerate() {
            if let Role::Call { defop, .. } | Role::Bare { defop, .. } = role {
                named[*defop].push(node);
            }
        }
        for of in &self.uses {
            used.entry(of.binding).or_default().push(of.node);
        }
        let owners: HashMap<usize, usize> = self.functions.iter().copied().collect();
        let mut holding = vec![false; self.roles.len()];
        let mut todo: Vec<usize> = self.sequences.all.iter().map(|of| of.node).collect();
        while let Some(node) = todo.pop() {
            let mut next = Some(node);
            while let Some(at) = next.filter(|&at| !holding[at]) {
                holding[at] = true;
                match self.roles[at] {
                    Role::Defop(defop) => todo.extend(&named[defop]),
                    Role::Fn { .. } => {
                        let uses = owners.get(&at).and_then(|owner| used.get(owner));
                        todo.extend(uses.into_iter().flatten());
                    }
                    _ => {}
                }
                next = tree.parent(at);
            }
        }
        holding
    }

    /// For each step whether a waiting step stands on every way through it (STEP-25). The model asks no further where one
    /// way has a hole (`as_the_model`); else it holds only where the sequence stays on every way as the program stands, as
    /// it does before a hole, but not at one that a `let` binds in an action.
    fn waiting(&self, tree: &Tree<'_>, as_the_model: bool) -> HashMap<usize, bool> {
        // Where the checker cannot say it, nothing is missing; and a sequence that is met again on the way brings
        // nothing that is missing either.
        let is_bound = |node: usize| {
            let form = tree.parent(node).map(|form| &self.roles[form]);
            matches!(form, Some(Role::Other))
        };
        self.on_every_way(tree, true, |node, what, of_sequence| match what {
            What::Unknown if !as_the_model && self.ways(tree, node).is_some() => None,
            What::Asked if !as_the_model && tree.is_blank(node) && is_bound(node) => Some(false),
            What::Waits | What::Unknown => Some(true),
            What::Lasts(sequence) => Some(of_sequence(sequence)),
            What::Acts => Some(false),
            _ if self.is_asked_like_a_step(tree, node, what) => Some(true),
            What::Asked => Some(false),
            _ => None,
        })
    }

    /// For each step whether every way through it comes to a `(stay k)` or a `repeat` without `:times`, behind
    /// which nothing comes (STEP-20). A step that is like a hole gives `hole`, and one that lasts counts only where
    /// `is_unit` says that it gives `Unit`.
    pub(crate) fn never_ending(
        &self,
        tree: &Tree<'_>,
        hole: bool,
        is_unit: impl Fn(usize) -> bool,
    ) -> HashMap<usize, bool> {
        let waits = |node: usize| match self.roles[node] {
            Role::Waits(waiting) => waiting.never_ends(),
            _ => hole,
        };
        self.on_every_way(tree, false, |node, what, of_sequence| match what {
            What::Unknown if self.ways(tree, node).is_none() => Some(hole),
            What::Waits => Some(waits(node)),
            What::Lasts(sequence) => Some(is_unit(node) && of_sequence(sequence)),
            What::Acts => Some(false),
            What::Asked if self.is_asked_like_a_step(tree, node, what) => Some(waits(node)),
            What::Asked => Some(false),
            What::Through if matches!(self.roles[node], Role::Repeat { times: None, .. }) => {
                Some(true)
            }
            What::Unknown | What::Through | What::Together => None,
        })
    }

    /// What can keep a sequence for ever that comes to it, where `never` says it of each step, what is like a hole among
    /// them (STEP-59): behind a hole it does not go on either (STEP-58).
    pub(crate) fn staying(&self, never: HashMap<usize, bool>) -> HashSet<usize> {
        let never = never.into_iter().filter(|&(_, never)| never);
        let steps = never.map(|(step, _)| step);
        steps
            .chain(self.sequences.unknown.iter().copied())
            .collect()
    }

    /// Whether a sequence can come to the end of these steps, one after the other, from those among them that it stands
    /// in (STEP-59); `stays` are those that can keep it for ever.
    pub(crate) fn may_end(
        &self,
        tree: &Tree<'_>,
        way: &[usize],
        running: &[usize],
        stays: &HashSet<usize>,
    ) -> bool {
        let is_kept = |steps: &[usize]| steps.iter().any(|step| stays.contains(step));
        let is_in = |step: usize| running.iter().any(|k| (step..self.ends[step]).contains(k));
        let mut way = way.to_vec();
        loop {
            let at = way.iter().position(|&step| is_in(step));
            let at = at.expect("it stands in one of them");
            let step = way[at];
            if is_kept(&way[at + 1..]) {
                return false;
            }
            if running.contains(&step) {
                return !stays.contains(&step);
            }
            let ways = self.ways(tree, step).expect("a form with ways on");
            // Also before what lacks its value (STEP-30).
            if let Some(k) = ways.asked.iter().position(|k| running.contains(k)) {
                return !is_kept(&ways.asked[k..]) && !ways.on.iter().all(|way| is_kept(way));
            }
            if matches!(self.roles[step], Role::Repeat { times: None, .. }) {
                return false;
            }
            let mut on = ways.on.into_iter();
            way = on
                .find(|way| way.iter().any(|&step| is_in(step)))
                .expect("it stands on one of the ways");
        }
    }

    /// Whether a form asks here a waiting step, or a hole, which may become one.
    fn is_asked_like_a_step(&self, tree: &Tree<'_>, node: usize, what: What) -> bool {
        what == What::Asked && (tree.leaf(node) == Some("_") || self.is_waiting_there(tree, node))
    }

    /// Whether something holds of each step, where `of` says it of one that is no form with further steps: of such a
    /// form it holds where it holds of what the form asks, or of a step on every way on, and of a `together`
    /// where it holds of a part. Of a sequence it holds where it holds of one of its steps; until that is known,
    /// `first` counts.
    fn on_every_way(
        &self,
        tree: &Tree<'_>,
        first: bool,
        of: impl Fn(usize, What, &dyn Fn(usize) -> bool) -> Option<bool>,
    ) -> HashMap<usize, bool> {
        let all = &self.sequences.all;
        let mut whole = vec![first; all.len()];
        let mut asking: Vec<HashSet<usize>> = vec![HashSet::new(); all.len()];
        for (number, sequence) in all.iter().enumerate() {
            for &(_, what) in &sequence.steps {
                if let What::Lasts(of) = what {
                    asking[self.sequences.number(of)].insert(number);
                }
            }
        }
        let mut out: HashMap<usize, bool> = HashMap::new();
        let mut todo: Vec<usize> = (0..all.len()).collect();
        while let Some(number) = todo.pop() {
            let sequence = &all[number];
            let of_sequence = |node: usize| whole[self.sequences.number(node)];
            // What stands in a form comes behind it.
            for &(node, what) in sequence.steps.iter().rev() {
                let holds = |nodes: &[usize]| nodes.iter().any(|k| out[k]);
                let value = of(node, what, &of_sequence).unwrap_or_else(|| {
                    if let Role::Together(parts) = &self.roles[node] {
                        return holds(parts);
                    }
                    let ways = self.ways(tree, node).expect("a form with ways on");
                    holds(&ways.asked)
                        || self.goes_through(tree, node) && ways.on.iter().all(|way| holds(way))
                });
                out.insert(node, value);
            }
            let Role::Sequence(items) = &self.roles[sequence.node] else {
                unreachable!("a sequence")
            };
            let value = items.iter().any(|k| out[k]);
            if std::mem::replace(&mut whole[number], value) != value {
                todo.extend(&asking[number]);
            }
        }
        out
    }

    /// Whether a sequence goes at least once through the steps of this form: a `repeat` with `:times` does so only
    /// where a number of 1 or more stands there.
    fn goes_through(&self, tree: &Tree<'_>, node: usize) -> bool {
        let Role::Repeat {
            times: Some(times), ..
        } = self.roles[node]
        else {
            return true;
        };
        let number = tree
            .leaf(times)
            .filter(|text| leaf::kind(text) == Kind::Number);
        number.is_some_and(|text| !text.contains(['.', '-']) && text.parse::<i32>() != Ok(0))
    }
}
