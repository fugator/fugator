//! Where a value is events (`61-ports`): the text shows it through names, `let` and `if`, and of any other call its
//! type. Events live one tick: no `prev` carries them (PREV-13), and no body of an `every-when` reads them (EVERY-11).

use std::collections::HashMap;

use super::{Declared, Defop, Role, Scoped, What};
use crate::calls::LARGE;
use crate::effect::SIGNATURES;
use crate::read::Tree;

/// How many nodes the walks visit for one program before the engine stops.
const MOST_VISITED: usize = 1 << 23;

/// The ways from a place into what it calls and names.
pub(super) struct Paths<'s> {
    scoped: &'s Scoped,
    /// For each leaf that is a use of a name, its binding.
    used: Vec<Option<usize>>,
    /// For each binding, the `fn` in its expression of which it is the innermost.
    named: Vec<Vec<usize>>,
    visited: usize,
}

impl<'s> Paths<'s> {
    pub(super) fn new(scoped: &'s Scoped) -> Self {
        let mut used = vec![None; scoped.roles.len()];
        for of in &scoped.uses {
            used[of.node] = Some(of.binding);
        }
        let mut named = vec![Vec::new(); scoped.bindings.len()];
        for &(function, binding) in &scoped.functions {
            named[binding].push(function);
        }
        Paths {
            scoped,
            used,
            named,
            visited: 0,
        }
    }

    /// The nodes in these places and in what they reach: the operators that they call or name, and the `fn`
    /// whose names they read, also through those.
    pub(super) fn reached(&mut self, places: &[usize]) -> Vec<bool> {
        let scoped = self.scoped;
        let mut inside = vec![false; scoped.roles.len()];
        let mut todo = places.to_vec();
        while let Some(root) = todo.pop() {
            let mut node = root;
            while node < scoped.ends[root] && !self.is_large() {
                if inside[node] {
                    node = scoped.ends[node];
                    continue;
                }
                inside[node] = true;
                self.visited += 1;
                if let Role::Call { defop, .. } | Role::Bare { defop, .. } = scoped.roles[node] {
                    todo.push(scoped.defops[defop].node);
                }
                if let Some(binding) = self.used[node] {
                    todo.extend(&self.named[binding]);
                }
                node += 1;
            }
        }
        inside
    }

    /// Whether the walks have visited too many nodes to say more.
    pub(super) fn is_large(&self) -> bool {
        self.visited > MOST_VISITED
    }
}

/// What shows of a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Shown {
    /// It is no events, or like a hole (FIND-03, FIND-12).
    Nothing,
    /// Neither the text nor its type shows whether it is events, or they are a part of it.
    Unsaid,
    Events,
}

/// For each node what shows of its value: that of a name is what is bound to it, that of an `if` or a `match` is what
/// one of its branches gives, and any other call gives none where nothing in it is events, and else its type says it
/// (`by_type`). Of a name in a pattern it shows only where the value that is matched is none. A name that comes back to
/// itself brings nothing but what the rest gives. What only a hole says of a value is no events (TYPE-35): an element of
/// collections that are none, what a function in the hole gives, and what a call gives that has the type of an argument
/// that is none; `on_a_hole` holds the open type of each such expression.
fn shown(
    tree: &Tree<'_>,
    scoped: &Scoped,
    on_a_hole: &HashMap<usize, u32>,
    mut by_type: impl FnMut(usize) -> Shown,
) -> Vec<Shown> {
    let count = scoped.roles.len();
    let mut shown = vec![Shown::Nothing; count];
    // For each node those whose value comes from it, and how.
    let mut leads = vec![Vec::new(); count];
    for (node, role) in scoped.roles.iter().enumerate() {
        let children = tree.children(node);
        match role {
            Role::Read(read) if scoped.outside.reads[*read].seen => shown[node] = Shown::Events,
            Role::Read(_) | Role::Apart(_) => {}
            // A state is the value of an enum (STATES-04), and a time is none either.
            Role::States { .. } | Role::StateTime(_) => {}
            Role::BareBuilder => shown[node] = Shown::Unsaid,
            Role::Bare { defop, .. } => shown[node] = scoped.shown_by_its_name(*defop),
            Role::Name(used) if tree.name(node).is_some() => {
                let binding = scoped.uses[*used].binding;
                let gives_it = &scoped.roles[scoped.bindings[binding].form()];
                match (scoped.bound_to(binding), gives_it) {
                    (Some((value, way)), _) => leads[value].push((node, way)),
                    (None, Role::ForEach { pairs, .. }) if on_a_hole.contains_key(&node) => {
                        for &(_, collection) in pairs {
                            leads[collection].push((node, Way::Part));
                        }
                    }
                    _ => shown[node] = Shown::Unsaid,
                }
            }
            Role::Match { branches, .. } => {
                for &branch in branches {
                    if let Role::Branch { expression, .. } = scoped.roles[branch] {
                        leads[expression].push((node, Way::Itself));
                    }
                }
            }
            _ => match tree.head(node) {
                None => {}
                Some("if") => {
                    for &branch in children.get(2..).unwrap_or(&[]) {
                        leads[branch].push((node, Way::Itself));
                    }
                }
                Some("let") => leads[children[children.len() - 1]].push((node, Way::Itself)),
                Some(_) => {
                    for &arg in &children[1..] {
                        leads[arg].push((node, Way::Call));
                    }
                }
            },
        }
    }
    let mut by_type = |call: usize, shown: &[Shown]| {
        let is_none = on_a_hole.get(&call).is_some_and(|of| {
            let (head, args) = tree
                .children(call)
                .split_first()
                .expect("a call has a head");
            let is_the_same = |arg: &usize| on_a_hole.get(arg) == Some(of);
            let mut args = args.iter();
            scoped.blanks.contains(head)
                || args.any(|arg| is_the_same(arg) && shown[*arg] == Shown::Nothing)
        });
        match is_none {
            true => Shown::Nothing,
            false => by_type(call),
        }
    };
    let is_some = |&node: &usize| shown[node] != Shown::Nothing;
    let first: Vec<usize> = (0..count).filter(is_some).collect();
    let mut all = shown.clone();
    spread(&mut all, first.clone(), &leads, &mut by_type, |_, _| true);
    let round = on_a_circle(&all, &leads);
    if !round.contains(&true) {
        return all;
    }
    // Inside its own value a name is no events, so there a `prev` of it has only its start value to show.
    let roles = scoped.roles.iter().zip(round.iter());
    let of: Vec<Option<usize>> = roles
        .map(|(role, &round)| match role {
            Role::Prev { target, .. } if round => Some(scoped.looked_at(*target)),
            _ => None,
        })
        .collect();
    spread(&mut shown, first, &leads, &mut by_type, |from, to| {
        of[to] != Some(from)
    });
    let mut later = Vec::new();
    for (node, of) in of.iter().enumerate() {
        if of.is_some_and(|of| shown[of] != Shown::Nothing) {
            let value = by_type(node, &shown);
            if value > shown[node] {
                shown[node] = value;
                later.push(node);
            }
        }
    }
    spread(&mut shown, later, &leads, &mut by_type, |_, to| !round[to]);
    shown
}

/// Hands what shows of these nodes on to those whose value comes from them, where the last one says that it goes there.
fn spread(
    shown: &mut [Shown],
    mut todo: Vec<usize>,
    leads: &[Vec<(usize, Way)>],
    mut by_type: impl FnMut(usize, &[Shown]) -> Shown,
    goes: impl Fn(usize, usize) -> bool,
) {
    while let Some(node) = todo.pop() {
        for &(to, way) in leads[node].iter().filter(|&&(to, _)| goes(node, to)) {
            let value = match way {
                Way::Call => by_type(to, shown),
                way => passed_on(shown[node], way),
            };
            if value > shown[to] {
                shown[to] = value;
                todo.push(to);
            }
        }
    }
}

/// For each node whether events may come back to it, or whether it lies between two such: what is left once each node
/// is taken away that no other one leads to, and then each that leads to no other one.
fn on_a_circle(shown: &[Shown], leads: &[Vec<(usize, Way)>]) -> Vec<bool> {
    let mut left: Vec<bool> = shown.iter().map(|&of| of != Shown::Nothing).collect();
    let mut back = vec![Vec::new(); leads.len()];
    for (from, leads) in leads.iter().enumerate() {
        for &(to, _) in leads {
            back[to].push(from);
        }
    }
    let on: Vec<Vec<usize>> = leads
        .iter()
        .map(|leads| leads.iter().map(|&(to, _)| to).collect())
        .collect();
    for (into, out) in [(&back, &on), (&on, &back)] {
        let mut waits: Vec<usize> = into
            .iter()
            .map(|from| from.iter().filter(|&&from| left[from]).count())
            .collect();
        let mut todo: Vec<usize> = (0..left.len())
            .filter(|&node| left[node] && waits[node] == 0)
            .collect();
        while let Some(node) = todo.pop() {
            left[node] = false;
            for &to in &out[node] {
                waits[to] -= 1;
                if left[to] && waits[to] == 0 {
                    todo.push(to);
                }
            }
        }
    }
    left
}

/// How a value comes from another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// It is that value.
    Itself,
    /// It is a part of it, which a pattern catches.
    Part,
    /// It is what a call gives of it.
    Call,
}

/// What shows of a value that comes from this one by no call.
fn passed_on(shown: Shown, way: Way) -> Shown {
    match way {
        Way::Itself => shown,
        _ if shown == Shown::Nothing => shown,
        _ => Shown::Unsaid,
    }
}

impl Scoped {
    /// For each node whether it shows that its value is no events; `by_type` is what the type of a call shows of its
    /// value.
    pub(crate) fn no_events(
        &self,
        tree: &Tree<'_>,
        on_a_hole: &HashMap<usize, u32>,
        by_type: impl FnMut(usize) -> Shown,
    ) -> Vec<bool> {
        let shown = shown(tree, self, on_a_hole, by_type);
        shown.into_iter().map(|of| of == Shown::Nothing).collect()
    }

    /// What the name of an operator shows: what its signature says that it gives; of a method nothing says it.
    fn shown_by_its_name(&self, defop: usize) -> Shown {
        let of = &self.defops[defop];
        match (&of.method, &of.result) {
            (Some(_), _) => Shown::Unsaid,
            (None, Declared::Events(_)) => Shown::Events,
            _ => Shown::Nothing,
        }
    }

    /// The expression whose value a name has, what a `let` binds to it or what an input reads; or, for a name in a
    /// pattern of a `match`, the one that is matched. Of a name in a `states` nothing says it.
    fn bound_to(&self, binding: usize) -> Option<(usize, Way)> {
        let of = &self.bindings[binding];
        match self.roles[of.form()] {
            Role::Body { .. } | Role::Island => Some((of.expression, Way::Itself)),
            Role::Branch {
                value, fade: None, ..
            } => Some((value, Way::Part)),
            _ => None,
        }
    }
}

/// What is wrong with events, and what keeps the engine from saying it.
#[derive(Default)]
pub(crate) struct Elsewhere {
    pub(crate) found: Vec<(&'static str, usize)>,
    /// Why it is open whether the body at this node reads events.
    pub(crate) open: Option<(usize, &'static str)>,
    /// Why more may be wrong.
    pub(crate) unstated: Option<&'static str>,
}

impl Scoped {
    /// The findings where events stand and none may: at a `prev` that would carry them into a later tick
    /// (PREV-13), where a sequence would hold them that long (STEP-46), and at an `every-when` in whose body
    /// the tick reads them (EVERY-11). `by_type` is what the type of a call shows of its value.
    pub(crate) fn events_elsewhere(
        &self,
        tree: &Tree<'_>,
        on_a_hole: &HashMap<usize, u32>,
        by_type: impl FnMut(usize) -> Shown,
    ) -> Elsewhere {
        let scoped = self;
        let mut out = Elsewhere::default();
        let found = &mut out.found;
        let roles = || scoped.roles.iter().enumerate();
        // `(fired? t)` reads the events of a trigger (SRC-20).
        let fired: Vec<usize> = roles()
            .filter(|(_, role)| matches!(role, Role::Fired(_)))
            .map(|(node, _)| node)
            .collect();
        // Without a reader the signature of an operator may still say that it gives events, as at a native one.
        let gives_some = |of: &Defop| matches!(of.result, Declared::Events(_));
        if fired.is_empty()
            && !scoped.outside.reads.iter().any(|read| read.seen)
            && !scoped.defops.iter().any(gives_some)
        {
            return out;
        }
        let shown = shown(tree, scoped, on_a_hole, by_type);
        for (node, role) in roles() {
            if let Role::Prev { target, .. } = role
                && shown[scoped.looked_at(*target)] == Shown::Events
            {
                found.push(("E-ZUSTAND-01", node));
            }
        }
        // A step-wise `let` holds its names over ticks (STEP-46), the answer of a waiting step apart.
        for sequence in &scoped.sequences.all {
            for &(node, what) in &sequence.steps {
                let Role::Body { bound, .. } = &scoped.roles[node] else {
                    continue;
                };
                let held = bound.iter().copied().filter(|&expression| {
                    what == What::Through
                        && shown[expression] == Shown::Events
                        && !matches!(scoped.roles[expression], Role::Waits(_))
                        && scoped.bindings.iter().any(|of| of.expression == expression)
                });
                found.extend(held.map(|expression| ("E-ZUSTAND-01", expression)));
            }
        }
        // STATE-29: these keep a value like a `prev`.
        for (node, role) in roles() {
            let keeps = role
                .stateful()
                .is_some_and(|of| of.keeps_any_value() && !of.is_native());
            let over = tree.children(node).get(1).filter(|_| keeps);
            if over.is_some_and(|&of| shown[of] == Shown::Events) {
                found.push(("E-ZUSTAND-01", node));
            }
        }
        // Each `port` and each name, also at the head of a call.
        let ports = scoped.outside.reads.iter().filter(|read| !read.is_input);
        let ports = ports.map(|read| (read.node, shown[read.node]));
        let names = scoped.uses.iter().filter(|of| tree.name(of.node).is_some());
        let names = names.map(|of| {
            let value = scoped.bound_to(of.binding);
            let shown = match value {
                Some((value, way)) => passed_on(shown[value], way),
                None if on_a_hole.contains_key(&of.node) => shown[of.node],
                None => Shown::Unsaid,
            };
            (of.node, shown)
        });
        // The name of an operator, or of what builds a value.
        let others = roles().filter_map(|(node, role)| match role {
            Role::BareBuilder => Some((node, Shown::Unsaid)),
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                Some((node, scoped.shown_by_its_name(*defop)))
            }
            role => role.is_built().then_some((node, Shown::Unsaid)),
        });
        let read = ports.chain(names).chain(others);
        let read = read.filter(|&(_, shown)| shown != Shown::Nothing);
        let read: Vec<(usize, Shown)> = read
            .chain(fired.iter().map(|&node| (node, Shown::Events)))
            .collect();
        if !read.iter().any(|&(_, shown)| shown == Shown::Events) {
            return out;
        }
        let mut paths = Paths::new(scoped);
        for (node, role) in roles() {
            let Role::EveryWhen { body, .. } = role else {
                continue;
            };
            let inside = paths.reached(body);
            let there = read.iter().filter(|(node, _)| inside[*node]);
            match there.map(|&(_, shown)| shown).max() {
                Some(Shown::Events) => found.push(("E-TAKT-01", node)),
                Some(Shown::Unsaid) => _ = out.open.get_or_insert((node, SIGNATURES)),
                _ => {}
            }
        }
        if paths.is_large() {
            out.unstated = Some(LARGE);
        }
        out
    }
}
