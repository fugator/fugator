//! Which bindings a tick computes though nobody reads them: those with which state runs
//! (INCR-01, INCR-27).

use super::{Role, Scoped, Target};
use crate::read::{Item, Tree};

/// For each expression of a binding, whether state runs with it (INCR-01, INCR-27): a `prev`
/// looks back at its name, or state arises in it: a cell at a `prev` over an expression or at one
/// over a name bound in it, the run of an `every-when`, the count of a `pulse-every`, or the bit
/// of a branch in which `(entered?)` stands.
///
/// A `reset-when` with `(entered?)` in its body counts too. No rule says that state runs there; the
/// model computes such a binding, and computing it can only stop where the model stops.
pub(super) fn eager(tree: &Tree<'_>, scoped: &Scoped) -> Vec<bool> {
    let nodes = tree.nodes();
    let mut watched = vec![false; nodes.len()];
    for role in &scoped.roles {
        match *role {
            Role::Entered {
                branch: Some(branch),
                ..
            } => watched[branch] = true,
            Role::Call {
                defop,
                branch: Some(branch),
                ..
            }
            | Role::Bare {
                defop,
                branch: Some(branch),
                ..
            } if scoped.defops[defop].reads => watched[branch] = true,
            _ => {}
        }
    }
    // For each node the cells in it: 0 for none, else one more than the innermost `let` a cell
    // belongs to, or the greatest number for state of the node itself. The nodes are numbered in
    // reading order, so a `let` inside a node has a greater number than the node, and one around
    // it a smaller one.
    // Which recursive operators hold `(entered?)`.
    let with_bits: Vec<bool> = scoped
        .defops
        .iter()
        .map(|d| {
            let body = &scoped.roles[d.node..scoped.ends[d.node]];
            d.circle.is_some() && body.iter().any(|r| matches!(r, Role::Entered { .. }))
        })
        .collect();
    let mut cells = vec![0usize; nodes.len()];
    let mut entered = vec![false; nodes.len()];
    for id in (0..nodes.len()).rev() {
        let mut most = match scoped.roles[id] {
            Role::Prev {
                target: Target::Expression(_),
                ..
            }
            | Role::EveryWhen { .. }
            | Role::Pulse(_)
            // An effect is a root of what is computed (EFFECT-08).
            | Role::Send { .. } => usize::MAX,
            Role::Prev {
                target: Target::Name(used),
                ..
            } => scoped.bindings[scoped.uses[used].binding].form + 1,
            Role::If {
                then, otherwise, ..
            } if watched[then] || watched[otherwise] => usize::MAX,
            Role::ForEach { ref body, .. } if watched[body[0]] => usize::MAX,
            _ => 0,
        };
        entered[id] = matches!(scoped.roles[id], Role::Entered { .. });
        if let Role::Bare { defop, .. } = scoped.roles[id] {
            entered[id] = scoped.defops[defop].reads;
        }
        if let Role::Call { defop, .. } = scoped.roles[id] {
            entered[id] = scoped.defops[defop].reads;
            // The state of the operator runs with its call (INCR-27).
            if scoped.defops[defop].stateful {
                most = usize::MAX;
            }
        }
        if let Item::Seq { children, .. } = &nodes[id].item {
            most = children.iter().fold(most, |most, &k| most.max(cells[k]));
            entered[id] |= children.iter().any(|&k| entered[k]);
        }
        // The model computes a binding that writes a bit, needed or not (#377). Where it holds a
        // call of a recursive operator with a bit, the model then stops at its depth (PURE-30),
        // so the engine computes it, too, and stops there.
        if let Role::Call { defop, .. } = scoped.roles[id]
            && with_bits[defop]
        {
            most = usize::MAX;
        }
        // A `fn` reads the bit where it stands, also where it is called elsewhere (FN-04): the
        // bit of its branch is written whenever the `if` is computed. The branch is before the
        // `fn` in reading order, so it is seen later here.
        if let Role::Fn {
            branch: Some(branch),
            ..
        } = scoped.roles[id]
            && entered[id]
        {
            watched[branch] = true;
        }
        if let Role::ResetWhen { body, .. } = &scoped.roles[id]
            && body.iter().any(|&k| entered[k])
        {
            most = usize::MAX;
        }
        cells[id] = most;
    }
    let mut eager = vec![false; nodes.len()];
    for role in &scoped.roles {
        if let Role::Body { bound, .. } = role {
            for &expression in bound {
                eager[expression] = cells[expression] > expression;
            }
        }
    }
    for binding in &scoped.bindings {
        eager[binding.expression] |= binding.looked;
    }
    eager
}
