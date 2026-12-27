//! Which bindings a tick computes though nobody reads them: those with which state runs
//! (INCR-01, INCR-27).

use super::names::circles;
use super::{Defop, Role, Scoped, Target};
use crate::read::{Item, Tree};

/// How many steps the search for circles of calls around the bindings may take.
const MOST_STEPS: usize = 1 << 24;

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
    // An effect is a root of what is computed (EFFECT-08), also that of an operator, which is one of
    // its call (EFFECT-15).
    let acting =
        scoped.reaching_by_calls(|_, role| matches!(role, Role::Send { .. } | Role::Save { .. }));
    // For each node the cells in it: 0 for none, else one more than the innermost `let` a cell
    // belongs to, or the greatest number for state of the node itself. The nodes are numbered in
    // reading order, so a `let` inside a node has a greater number than the node, and one around
    // it a smaller one.
    let mut cells = vec![0usize; nodes.len()];
    let mut entered = vec![false; nodes.len()];
    for id in (0..nodes.len()).rev() {
        let mut most = match scoped.roles[id] {
            Role::Prev {
                target: Target::Expression(_),
                ..
            }
            | Role::Prev { delay: Some(_), .. }
            | Role::EveryWhen { .. }
            | Role::Send { .. }
            | Role::Save { .. } => usize::MAX,
            ref role if role.cells() > 0 => usize::MAX,
            Role::Fade { ref branches, .. } | Role::Match { ref branches, .. }
                if branches.iter().any(|&k| watched[k]) =>
            {
                usize::MAX
            }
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
            if scoped.defops[defop].stateful || acting[defop] {
                most = usize::MAX;
            }
        }
        if let Item::Seq { children, .. } = &nodes[id].item {
            most = children.iter().fold(most, |most, &k| most.max(cells[k]));
            entered[id] |= children.iter().any(|&k| entered[k]);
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
    for expression in that_wait(scoped) {
        eager[expression] = cells[expression] > expression;
    }
    for binding in &scoped.bindings {
        eager[binding.expression] |= binding.looked;
    }
    through_calls(tree, scoped, &mut eager);
    eager
}

/// The expressions that a tick computes only where something needs them, unless state runs with them: those of the
/// bindings, and what stands behind the `:resize` of a `prev` (SWAP-64).
fn that_wait(scoped: &Scoped) -> impl Iterator<Item = usize> {
    let bound = scoped.roles.iter().filter_map(|role| match role {
        Role::Body { bound, .. } => Some(bound),
        _ => None,
    });
    bound.flatten().chain(scoped.resizes.values()).copied()
}

/// The model computes a binding that writes a bit, needed or not (#377). It counts as such one that
/// calls an operator in which an `(entered?)` reads the bit of a branch, an element or a body there,
/// and one that calls a circle of operators with an `(entered?)` in it or in what it calls. No value
/// hangs on that, but where computing the binding stops, as at the depth of the calls (PURE-30), the
/// model stops, so the engine computes it, too. A place in the binding itself does not count here: the
/// function above looks at those.
fn through_calls(tree: &Tree<'_>, scoped: &Scoped, eager: &mut [bool]) {
    let defops = &scoped.defops;
    let reads = |d: &Defop| {
        let mut body = scoped.roles[d.node..scoped.ends[d.node]].iter();
        body.any(|role| matches!(role, Role::Entered { .. }))
    };
    if !defops.iter().any(reads) {
        return;
    }
    // Each place that names an operator, with the one it names, and each `(entered?)`, in the order
    // of their nodes, and whether each lies where a bit of its own holds: in the branch of an `if`, a `match` or
    // an `xfade` or the body of a `for-each`, an `every-when` or a `reset-when`.
    let (mut names, mut bits) = (Vec::new(), Vec::new());
    let mut ends = vec![0; scoped.roles.len()];
    let mut end = 0;
    for (node, role) in scoped.roles.iter().enumerate() {
        match role {
            // A later case of a `cond` is no branch, but holds one (COND-03).
            Role::If {
                then, otherwise, ..
            } if tree.goes_on(*otherwise) => ends[*then] = scoped.ends[*then],
            Role::If {
                then, otherwise, ..
            } => ends[*then] = scoped.ends[*otherwise],
            Role::Fade { branches, .. } | Role::Match { branches, .. } => {
                for &branch in branches {
                    ends[branch] = scoped.ends[branch];
                }
            }
            Role::ForEach { body, .. }
            | Role::EveryWhen { body, .. }
            | Role::ResetWhen { body, .. } => {
                if let (Some(&first), Some(&last)) = (body.first(), body.last()) {
                    ends[first] = scoped.ends[last];
                }
            }
            _ => {}
        }
        end = end.max(ends[node]);
        match *role {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                names.push((node, defop, node < end));
            }
            Role::Entered { .. } => bits.push((node, node < end)),
            _ => {}
        }
    }
    let of = |from: usize| {
        let ends = scoped.ends[from];
        let first = names.partition_point(|&(node, ..)| node < from);
        let last = names.partition_point(|&(node, ..)| node < ends);
        &names[first..last]
    };
    let mut steps = 0;
    for expression in that_wait(scoped) {
        if eager[expression] || of(expression).is_empty() {
            continue;
        }
        let itself = expression..scoped.ends[expression];
        // The operators whose bodies are computed with it, and for each those that name it there.
        let mut todo: Vec<usize> = of(expression).iter().map(|&(_, d, _)| d).collect();
        let mut reached = vec![false; defops.len()];
        let mut in_branch = vec![false; defops.len()];
        let mut named_in = vec![Vec::new(); defops.len()];
        while let Some(d) = todo.pop() {
            if std::mem::replace(&mut reached[d], true) {
                continue;
            }
            for &(node, named, inner) in of(defops[d].node) {
                todo.push(named);
                if !itself.contains(&node) {
                    named_in[named].push(d);
                    in_branch[named] |= inner;
                }
            }
            steps += 1 + of(defops[d].node).len();
        }
        steps += defops.len();
        if steps > MOST_STEPS {
            // The engine may then stop where the model does not come so far.
            eager[expression] = true;
            continue;
        }
        let circles = circles(&named_in);
        let mut seen = vec![false; defops.len()];
        for d in (0..defops.len()).filter(|&d| reached[d]) {
            let node = defops[d].node;
            let first = bits.partition_point(|&(bit, _)| bit < node);
            let last = bits.partition_point(|&(bit, _)| bit < scoped.ends[node]);
            steps += last - first;
            let inside = bits[first..last].iter();
            for &(_, inner) in inside.filter(|(bit, _)| !itself.contains(bit)) {
                eager[expression] |= inner;
                todo.push(d);
            }
        }
        while let Some(d) = todo.pop() {
            if !std::mem::replace(&mut seen[d], true) {
                eager[expression] |= circles[d].is_some() || in_branch[d];
                todo.extend(&named_in[d]);
            }
        }
    }
}
