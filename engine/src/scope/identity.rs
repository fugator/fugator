//! `random`, `new-id`, `id-of`, `event-id`, `hash` and `hash-float` (`75-identity`): the call sites
//! (RAND-02), the hint on a function that makes something of its place and is called elsewhere
//! (FN-20), and the one on a `new-id` without a salt in a function that an operator gets (ID-06).

use std::collections::{HashMap, HashSet};

use super::{CORE_FORMS, FN_FINDINGS, Role, Scoped, Walk, finding};
use crate::identity::Maker;
use crate::read::{Item, Tree};

impl Walk<'_, '_> {
    /// Whether a call with this head at `node` is one of those functions, whose arguments the walk
    /// reads like those of an operator.
    pub(super) fn is_made(&mut self, node: usize, head: &str) -> bool {
        let maker = Maker::of(head);
        if let Some(maker) = maker {
            self.out.roles[node] = Role::Make(maker);
        }
        maker.is_some()
    }
}

/// Whether a call is written with the name of one of the functions whose value is another in every
/// tick (RAND-07), whatever that name means.
pub(super) fn changes(tree: &Tree<'_>) -> bool {
    let nodes = tree.nodes();
    nodes.iter().any(|node| {
        let Item::Seq { children, .. } = &node.item else {
            return false;
        };
        let head = children.first().map(|&k| &nodes[k].item);
        matches!(
            head,
            Some(Item::Leaf("random" | "random2" | "random3" | "new-id"))
        )
    })
}

/// What only the whole program shows: the call sites and the two hints. The calls `hinted` have one
/// of FN-17 or FN-19.
pub(super) fn add(tree: &Tree<'_>, scoped: &mut Scoped, hinted: &HashSet<usize>) {
    let placed = |role: &Role| matches!(role, Role::Make(maker) if maker.reads_its_place());
    if !scoped.roles.iter().any(placed) {
        return;
    }
    scoped.sites = sites(tree, scoped);
    called_elsewhere(tree, scoped, hinted);
    without_a_salt(tree, scoped);
}

/// The call site of each call of `random`, `new-id` and an operator of the program, as a text
/// (RAND-02): the island or definition it stands in, the names of the `let` and the branches around
/// it from outside in, and the number of the call among those of its kind under the innermost of
/// them.
fn sites(tree: &Tree<'_>, scoped: &Scoped) -> HashMap<usize, String> {
    /// What counts together under one name.
    #[derive(PartialEq, Eq, Hash)]
    enum Kind {
        Maker(Maker),
        Defop(usize),
    }
    let nodes = tree.nodes();
    let leaf = |node: usize| match nodes[node].item {
        Item::Leaf(text) => text,
        Item::Seq { .. } => unreachable!("a name is a leaf"),
    };
    // Each way of names is a number: that of the way without its last name, and that name.
    let mut ways: Vec<(Option<usize>, &str)> = Vec::new();
    let mut numbers: HashMap<(Option<usize>, &str), usize> = HashMap::new();
    let mut way = |last: (Option<usize>, _)| {
        *numbers.entry(last).or_insert_with(|| {
            ways.push(last);
            ways.len() - 1
        })
    };
    let mut at: Vec<Option<usize>> = vec![None; nodes.len()];
    for &top in tree.tops() {
        at[top] = match (&scoped.roles[top], &nodes[top].item) {
            (Role::Defop(_) | Role::Island(_), Item::Seq { children, .. }) => {
                Some(way((None, leaf(children[1]))))
            }
            // A declaration holds no call that computes.
            _ if scoped.unread.contains(&top) => None,
            _ => Some(way((None, "main"))),
        };
    }
    // For the expression of a binding of a `let` its name; `_` is none.
    let mut names = vec![None; nodes.len()];
    for binding in &scoped.bindings {
        if scoped.roles[binding.form()].is_let() {
            names[binding.expression] = Some(binding.name);
        }
    }
    let mut counts: HashMap<(usize, Kind), usize> = HashMap::new();
    let mut numbered = Vec::new();
    // A node comes before what stands in it.
    for (id, node) in nodes.iter().enumerate() {
        if let (Some(here), Some(name)) = (at[id], names[id]) {
            at[id] = Some(way((Some(here), leaf(name))));
        }
        let Some(here) = at[id] else {
            continue;
        };
        if let Item::Seq { children, .. } = &node.item {
            for &child in children {
                at[child] = Some(here);
            }
        }
        if let Role::If {
            then, otherwise, ..
        } = scoped.roles[id]
        {
            at[then] = Some(way((Some(here), "then")));
            at[otherwise] = Some(way((Some(here), "else")));
        }
        let kind = match scoped.roles[id] {
            Role::Make(maker) if maker.reads_its_place() => Kind::Maker(maker),
            Role::Call { defop, .. } => Kind::Defop(defop),
            _ => continue,
        };
        let count = counts.entry((here, kind)).or_insert(0);
        numbered.push((id, here, *count));
        *count += 1;
    }
    let text = |(id, way, number): (usize, usize, usize)| {
        let mut names = Vec::new();
        let mut next = Some(way);
        while let Some(way) = next {
            names.push(ways[way].1);
            next = ways[way].0;
        }
        names.push("");
        names.reverse();
        (id, format!("{}#{number}", names.join("/")))
    };
    numbered.into_iter().map(text).collect()
}

/// FN-20: a function that calls `random` or `new-id`, itself or through an operator without state,
/// makes the same at each of its calls; each has the hint, except where FN-17 or FN-19 gives one.
fn called_elsewhere(tree: &Tree<'_>, scoped: &mut Scoped, hinted: &HashSet<usize>) {
    let nodes = tree.nodes();
    let count = scoped.defops.len();
    // The operators that make something of their place, also through one another.
    let mut makes = vec![false; count];
    let mut callers = vec![Vec::new(); count];
    let mut grown = Vec::new();
    for (defop, of) in scoped.defops.iter().enumerate() {
        for role in &scoped.roles[of.node..scoped.ends[of.node]] {
            match role {
                Role::Make(maker) => makes[defop] |= maker.reads_its_place(),
                Role::Call { defop: called, .. } if !scoped.defops[*called].stateful => {
                    callers[*called].push(defop);
                }
                _ => {}
            }
        }
        if makes[defop] {
            grown.push(defop);
        }
    }
    while let Some(defop) = grown.pop() {
        for &caller in &callers[defop] {
            if !std::mem::replace(&mut makes[caller], true) {
                grown.push(caller);
            }
        }
    }
    // For each node, and for the end, how many such calls come before it.
    let mut before = vec![0usize];
    for role in &scoped.roles {
        let here = match role {
            Role::Make(maker) => maker.reads_its_place(),
            Role::Call { defop, .. } => makes[*defop] && !scoped.defops[*defop].stateful,
            _ => false,
        };
        before.push(before[before.len() - 1] + usize::from(here));
    }
    let mut calls = Vec::new();
    let mut lines = HashSet::new();
    for (call, role) in scoped.roles.iter().enumerate() {
        let Role::Apply(used) = *role else {
            continue;
        };
        let binding = &scoped.bindings[scoped.uses[used].binding];
        let f = binding.expression;
        if matches!(scoped.roles[f], Role::Fn { .. })
            && scoped.roles[binding.form()].is_let()
            && before[scoped.ends[f]] > before[f]
        {
            if hinted.contains(&call) {
                lines.insert((f, nodes[call].line));
            } else {
                calls.push((f, nodes[call].line));
            }
        }
    }
    // Whether another call of the same function in the line of such a hint has its own, no rule says.
    if calls.iter().any(|call| lines.contains(call)) {
        scoped.unstated.get_or_insert(FN_FINDINGS);
    }
    let found = calls.iter().map(|&(_, line)| finding("W-HINWEIS-03", line));
    scoped.repeated.extend(found);
}

/// ID-06: a `new-id` without a salt in a `fn` that an operator, built in or of the program, gets as
/// an argument, there or by the name a `let` binds to it.
fn without_a_salt(tree: &Tree<'_>, scoped: &mut Scoped) {
    let nodes = tree.nodes();
    // The arguments of such calls.
    let mut given = vec![false; nodes.len()];
    for (id, node) in nodes.iter().enumerate() {
        let Item::Seq { children, .. } = &node.item else {
            continue;
        };
        let Some(&Item::Leaf(head)) = children.first().map(|&k| &nodes[k].item) else {
            continue;
        };
        let operator = match scoped.roles[id] {
            Role::Call { .. } => true,
            Role::Apply(_) | Role::Other => false,
            _ => !CORE_FORMS.contains(&head),
        };
        if operator {
            for &child in &children[1..] {
                given[child] = true;
            }
        }
    }
    for used in &scoped.uses {
        let binding = &scoped.bindings[used.binding];
        if given[used.node] && scoped.roles[binding.form()].is_let() {
            given[binding.expression] = true;
        }
    }
    let mut found = Vec::new();
    let mut end = 0;
    for (id, role) in scoped.roles.iter().enumerate() {
        match role {
            Role::Fn { .. } if given[id] => end = end.max(scoped.ends[id]),
            Role::Make(Maker::NewId) if id < end => {
                let alone =
                    matches!(&nodes[id].item, Item::Seq { children, .. } if children.len() == 1);
                found.extend(alone.then(|| finding("W-HINWEIS-16", nodes[id].line)));
            }
            _ => {}
        }
    }
    scoped.repeated.append(&mut found);
}
