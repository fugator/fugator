//! The two hints on a cue (RESET-05, EVERY-15). A `reset-when` begins the state in its body anew;
//! `check` points where the condition of an `every-when` in the body reads such state, itself or
//! through a name (`W-HINWEIS-13`), and where the condition of a `reset-when` in the body of an
//! `every-when` reads a name from outside that body, which it sees only when the body runs
//! (`W-HINWEIS-14`).
//!
//! Both follow what a node reads: what stands in it, and the expression of each name bound in the
//! body that it reads. Both are found for all forms at once, going up from what is read, so that no
//! program makes them quadratic.
//!
//! Two points no rule says, and the engine stops there for [`RENEWED`] (#373): whether the
//! condition of a `reset-when` reads the name from outside where it reads it only through a `prev`
//! on a name of the body, and whether a form not written as one, or a call with a wrong number of
//! arguments, is state that the condition of an `every-when` reads.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

use crate::Finding;
use crate::check::RENEWED;
use crate::read::{Item, Tree};
use crate::scope::{NAMES, Role, Scoped, Target};

/// Where a node stands: how many bodies of a `reset-when` and of an `every-when` are around it.
#[derive(Clone, Copy, Default)]
struct Depth {
    reset: usize,
    every: usize,
}

struct Places {
    parent: Vec<Option<usize>>,
    depth: Vec<Depth>,
    /// For each node that is the expression of a binding, that binding.
    bound: Vec<Option<usize>>,
    /// For each binding the leaves of its uses, and whether a `prev` looks back at it there.
    uses: Vec<Vec<(usize, bool)>>,
}

fn places(tree: &Tree<'_>, scoped: &Scoped) -> Places {
    let nodes = tree.nodes();
    let mut out = Places {
        parent: vec![None; nodes.len()],
        depth: vec![Depth::default(); nodes.len()],
        bound: vec![None; nodes.len()],
        uses: vec![Vec::new(); scoped.bindings.len()],
    };
    // A node comes before what stands in it.
    for (id, node) in nodes.iter().enumerate() {
        let Item::Seq { children, .. } = &node.item else {
            continue;
        };
        for &child in children {
            out.parent[child] = Some(id);
            out.depth[child] = out.depth[id];
        }
        match &scoped.roles[id] {
            Role::ResetWhen { body, .. } => {
                for &k in body {
                    out.depth[k].reset += 1;
                }
            }
            Role::EveryWhen { body, .. } => {
                for &k in body {
                    out.depth[k].every += 1;
                }
            }
            _ => {}
        }
    }
    for (binding, of) in scoped.bindings.iter().enumerate() {
        out.bound[of.expression] = Some(binding);
    }
    let through_prev: HashSet<usize> = scoped
        .roles
        .iter()
        .filter_map(|role| match role {
            Role::Prev {
                target: Target::Name(used),
                ..
            } => Some(*used),
            _ => None,
        })
        .collect();
    for (used, of) in scoped.uses.iter().enumerate() {
        out.uses[of.binding].push((of.node, through_prev.contains(&used)));
    }
    out
}

/// For each node the least value of what it reads: a seed gives a value to its node, a node has
/// those of what stands in it, and a use that of the expression it reads, where `follow` says so
/// of the binding and of whether a `prev` looks back at it there.
fn spread(
    places: &Places,
    seeds: Vec<(usize, usize)>,
    follow: impl Fn(usize, bool) -> bool,
) -> Vec<Option<usize>> {
    let mut least = vec![None; places.parent.len()];
    let mut queue: BinaryHeap<Reverse<(usize, usize)>> = seeds
        .into_iter()
        .map(|(node, value)| Reverse((value, node)))
        .collect();
    while let Some(Reverse((value, node))) = queue.pop() {
        if least[node].is_some() {
            continue;
        }
        least[node] = Some(value);
        if let Some(parent) = places.parent[node] {
            queue.push(Reverse((value, parent)));
        }
        if let Some(binding) = places.bound[node] {
            for &(used, through_prev) in &places.uses[binding] {
                if follow(binding, through_prev) {
                    queue.push(Reverse((value, used)));
                }
            }
        }
    }
    least
}

/// Adds the hints to the findings of a program.
pub(crate) fn add(tree: &Tree<'_>, scoped: &mut Scoped) {
    let has = |wanted: fn(&Role) -> bool| scoped.roles.iter().any(wanted);
    if !has(|role| matches!(role, Role::ResetWhen { .. }))
        || !has(|role| matches!(role, Role::EveryWhen { .. }))
    {
        return;
    }
    // Which of two bindings of one name is read, no rule says (LET-02 names only the error).
    if scoped
        .uses
        .iter()
        .any(|used| scoped.bindings[used.binding].twice.is_some())
    {
        scoped.unstated.get_or_insert(NAMES);
    }
    let nodes = tree.nodes();
    let places = places(tree, scoped);
    let depth = |node: usize| places.depth[node];
    let name_depth = |binding: usize| depth(scoped.bindings[binding].name);

    // RESET-05: the state that lies in the body of a `reset-when`.
    let mut state = Vec::new();
    for (id, role) in scoped.roles.iter().enumerate() {
        let home = match *role {
            Role::Prev {
                target: Target::Name(used),
                ..
            } => name_depth(scoped.uses[used].binding),
            Role::Prev { .. } | Role::EveryWhen { .. } | Role::Pulse(_) => depth(id),
            // The bit of the branch that is its context.
            Role::Entered {
                branch: Some(branch),
                ..
            } => depth(branch),
            _ => continue,
        };
        if home.reset > 0 {
            state.push((id, 0));
        }
    }
    let in_body =
        |binding: usize, through_prev: bool| !through_prev && name_depth(binding).reset > 0;
    let state = spread(&places, state, in_body);
    // What may be state, where it is written wrong.
    let odd = scoped.roles.iter().enumerate();
    let odd = odd.filter(|(_, role)| matches!(role, Role::Misused | Role::Broken));
    let odd = spread(&places, odd.map(|(id, _)| (id, 0)).collect(), in_body);

    // EVERY-15: how far out the names lie that a node reads.
    let names: Vec<_> = scoped
        .uses
        .iter()
        .map(|used| (used.node, name_depth(used.binding).every))
        .collect();
    let looked = spread(&places, names.clone(), |_, _| true);
    let names = spread(&places, names, |_, through_prev| !through_prev);

    let mut found = Vec::new();
    let mut unsure = false;
    for (id, role) in scoped.roles.iter().enumerate() {
        match *role {
            Role::EveryWhen { condition, .. } if depth(id).reset > 0 => {
                if state[condition].is_some() {
                    found.push(("W-HINWEIS-13", nodes[id].line));
                } else {
                    unsure |= odd[condition].is_some();
                }
            }
            Role::ResetWhen { condition, .. } => {
                let outside = |least: Option<usize>| least.is_some_and(|k| k < depth(id).every);
                if outside(names[condition]) {
                    found.push(("W-HINWEIS-14", nodes[id].line));
                } else {
                    unsure |= outside(looked[condition]);
                }
            }
            _ => {}
        }
    }
    if unsure {
        scoped.unstated.get_or_insert(RENEWED);
    }
    scoped
        .findings
        .extend(found.into_iter().map(|(code, line)| Finding {
            code: code.to_string(),
            line,
        }));
}
