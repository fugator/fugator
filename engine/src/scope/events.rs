//! Where a value is events (`61-ports`), as far as the text shows it: through names, `let` and `if`. Events
//! live one tick: no `prev` carries them (PREV-13), and no body of an `every-when` reads them (EVERY-11).

use super::{Role, Scoped, Target, Walk, What};
use crate::read::Tree;
use crate::stateful::Stateful;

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

/// What the text shows of a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Shown {
    /// It is no events, or like a hole (FIND-03, FIND-12).
    Nothing,
    /// The text does not show whether it is events.
    Unsaid,
    Events,
}

/// For each node what the text shows of its value: that of a name is what is bound to it, that of an `if` or a
/// `match` is what one of its branches gives, and of any other call the text shows it only where nothing in it
/// is events, as of a name in a pattern only where the value that is matched is none. A name that comes back
/// to itself brings nothing but what the rest gives.
fn shown(tree: &Tree<'_>, scoped: &Scoped) -> Vec<Shown> {
    let count = scoped.roles.len();
    let mut shown = vec![Shown::Nothing; count];
    // For each node those whose value comes from it, and whether it is that value itself.
    let mut leads = vec![Vec::new(); count];
    for (node, role) in scoped.roles.iter().enumerate() {
        let children = tree.children(node);
        match role {
            Role::Read(read) if scoped.outside.reads[*read].seen => shown[node] = Shown::Events,
            Role::Read(_) | Role::Apart(_) => {}
            Role::BareBuilder => shown[node] = Shown::Unsaid,
            Role::Bare { defop, .. } if scoped.defops[*defop].method.is_some() => {
                shown[node] = Shown::Unsaid;
            }
            Role::Name(used) if tree.name(node).is_some() => {
                match scoped.bound_to(scoped.uses[*used].binding) {
                    Some((value, is_itself)) => leads[value].push((node, is_itself)),
                    None => shown[node] = Shown::Unsaid,
                }
            }
            Role::Match { branches, .. } => {
                for &branch in branches {
                    if let Role::Branch { expression, .. } = scoped.roles[branch] {
                        leads[expression].push((node, true));
                    }
                }
            }
            _ => match tree.head(node) {
                Some("count" | "control" | "gather") | None => {}
                Some("if") => {
                    for &branch in children.get(2..).unwrap_or(&[]) {
                        leads[branch].push((node, true));
                    }
                }
                Some("let") => leads[children[children.len() - 1]].push((node, true)),
                Some(_) => {
                    for &arg in &children[1..] {
                        leads[arg].push((node, false));
                    }
                }
            },
        }
    }
    let is_some = |&node: &usize| shown[node] != Shown::Nothing;
    let mut todo: Vec<usize> = (0..count).filter(is_some).collect();
    while let Some(node) = todo.pop() {
        for &(to, is_itself) in &leads[node] {
            let value = passed_on(shown[node], is_itself);
            if value > shown[to] {
                shown[to] = value;
                todo.push(to);
            }
        }
    }
    shown
}

/// What the text shows of a value that is this one, or only comes from it.
fn passed_on(shown: Shown, is_itself: bool) -> Shown {
    if is_itself || shown == Shown::Nothing {
        shown
    } else {
        Shown::Unsaid
    }
}

impl Scoped {
    /// For each node whether the text shows that its value is no events.
    pub(crate) fn no_events(&self, tree: &Tree<'_>) -> Vec<bool> {
        let shown = shown(tree, self);
        shown.into_iter().map(|of| of == Shown::Nothing).collect()
    }

    /// The expression whose value a name has, what a `let` binds to it or what an input reads; or, without being
    /// that value itself, the one that is matched, for a name in a pattern of a `match`.
    fn bound_to(&self, binding: usize) -> Option<(usize, bool)> {
        let of = &self.bindings[binding];
        match self.roles[of.form()] {
            Role::Body { .. } | Role::Island => Some((of.expression, true)),
            Role::Branch {
                value, fade: None, ..
            } => Some((value, false)),
            _ => None,
        }
    }
}

impl Walk<'_, '_> {
    /// The findings where events stand and none may: at a `prev` that would carry them into a later tick
    /// (PREV-13), where a sequence would hold them that long (STEP-46), and at an `every-when` in whose body
    /// the tick reads them (EVERY-11). The first one of which the text leaves open whether its body does, too.
    pub(super) fn events_elsewhere(
        &self,
        paths: &mut Paths<'_>,
        found: &mut Vec<(&'static str, usize)>,
    ) -> Option<usize> {
        let (tree, scoped) = (self.tree, &self.out);
        let roles = || scoped.roles.iter().enumerate();
        // `(fired? t)` reads the events of a trigger (SRC-20).
        let fired: Vec<usize> = roles()
            .filter(|(_, role)| matches!(role, Role::Fired(_)))
            .map(|(node, _)| node)
            .collect();
        if fired.is_empty() && !scoped.outside.reads.iter().any(|read| read.seen) {
            return None;
        }
        let shown = shown(tree, scoped);
        for (node, role) in roles() {
            if let Role::Prev { target, .. } = role {
                let of = match *target {
                    Target::Name(used) => scoped.uses[used].node,
                    Target::Expression(of) | Target::Unsaid(of) => of,
                };
                if shown[of] == Shown::Events {
                    found.push(("E-ZUSTAND-01", node));
                }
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
            let keeps = role.stateful().is_some_and(Stateful::keeps_any_value);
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
            let shown = value.map_or(Shown::Unsaid, |(value, is_itself)| {
                passed_on(shown[value], is_itself)
            });
            (of.node, shown)
        });
        // What builds a value, and a method: the text does not show what they give.
        let others = roles().filter(|(_, role)| match role {
            Role::BareBuilder => true,
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                scoped.defops[*defop].method.is_some()
            }
            role => role.is_built(),
        });
        let others = others.map(|(node, _)| (node, Shown::Unsaid));
        let read = ports.chain(names).chain(others);
        let read = read.filter(|&(_, shown)| shown != Shown::Nothing);
        let read: Vec<(usize, Shown)> = read
            .chain(fired.iter().map(|&node| (node, Shown::Events)))
            .collect();
        if !read.iter().any(|&(_, shown)| shown == Shown::Events) {
            return None;
        }
        let mut unclear = None;
        for (node, role) in roles() {
            let Role::EveryWhen { body, .. } = role else {
                continue;
            };
            let inside = paths.reached(body);
            let there = read.iter().filter(|(node, _)| inside[*node]);
            match there.map(|&(_, shown)| shown).max() {
                Some(Shown::Events) => found.push(("E-TAKT-01", node)),
                Some(Shown::Unsaid) => _ = unclear.get_or_insert(node),
                _ => {}
            }
        }
        unclear
    }
}
