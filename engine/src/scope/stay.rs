//! What can stand from tick to tick (`71-incremental`), as far as the text says so: for each node what kind of
//! computation it is. What it hangs on the tick finds out ([`crate::compute`]).

use std::collections::{HashMap, HashSet};

use super::{Role, Scoped};
use crate::collection::Operation;
use crate::identity::Maker;
use crate::library::Generic;

/// What a node is for the expressions that stand around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stay {
    /// It is small and gives what its parts say, so it is a part of the expression around it.
    Part,
    /// It gives what its parts say, too, but it is not a part of another expression: that looks at its value.
    /// It is a name, whose expression stands elsewhere; a call, whose body may hold what stands by itself or
    /// nothing that is not small; or a `match`, which gives names their values.
    Apart,
    /// It is not small and gives what its parts say: it stands as long as nothing has changed that it reads
    /// (INCR-06, INCR-07).
    Stands,
    /// It hangs on more than its parts, such as on the time or on state, or does more than give a value. It is
    /// computed whenever the tick needs it (INCR-13, INCR-23), and what a function gives in whose body it stands
    /// does not stand.
    Moves,
}

/// What the text says of what stands, for each node.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Stays {
    /// What it is.
    pub(crate) of: Vec<Stay>,
    /// For each `for-each` whether something may stand by itself in one of its elements, also in what the body calls
    /// (INCR-19).
    pub(crate) in_elements: Vec<bool>,
    /// For each `for-each` whether the keys are the same as long as its collections are.
    pub(crate) keys: Vec<bool>,
    /// For each `for-each` whether one of its elements computes an expression whose value nobody reads, also in what
    /// the body calls: those before the last one of a body are there for their effects (LET-05).
    pub(crate) acts: Vec<bool>,
    /// For each `for-each` whether one of its elements sends or saves something, also in what the body calls.
    pub(crate) sends: Vec<bool>,
}

/// What stands. `over_texels` are the calls that give a raster because an argument is one, and `in_a_zone` what reads
/// the time zone.
pub(crate) fn stays(
    scoped: &Scoped,
    over_texels: &HashSet<usize>,
    in_a_zone: &HashSet<usize>,
) -> Stays {
    // How many nodes before this one have state.
    let mut before = vec![0; scoped.roles.len() + 1];
    for node in 0..scoped.roles.len() {
        let state = scoped.state_at(node);
        before[node + 1] = before[node] + usize::from(state.cell.is_some() || state.other);
    }
    let zone: HashSet<usize> = scoped.zone_reads.iter().map(|&(node, _)| node).collect();
    let of = |(node, role): (usize, &Role)| {
        if in_a_zone.contains(&node) || zone.contains(&node) {
            return Stay::Moves;
        }
        // The state of its collections is not its own.
        if let Role::ForEach { .. } = role {
            return match scoped.state_of_elements[node] {
                true => Stay::Moves,
                false => Stay::Stands,
            };
        }
        match of_a_role(scoped, role) {
            Stay::Part | Stay::Apart if over_texels.contains(&node) => Stay::Stands,
            // What lies in it may ask whether it was entered (ENTER-02).
            Stay::Part | Stay::Apart if before[scoped.ends[node]] > before[node] => Stay::Moves,
            of => of,
        }
    };
    let mut stays: Vec<Stay> = scoped.roles.iter().enumerate().map(of).collect();
    let stand = |stays: &[Stay]| {
        let holds = stays.iter().map(|&of| of == Stay::Stands).collect();
        with_the_calls(scoped, holds)
    };
    let mut holds = stand(&stays);
    // Only where a function computes something that is not small its call does.
    let is_in_a_function = |(node, role): (usize, &Role)| {
        matches!(role, Role::Fn { .. } | Role::Bare { .. }) && is_in(scoped, &holds, node)
    };
    if scoped.roles.iter().enumerate().any(is_in_a_function) {
        for (stay, role) in stays.iter_mut().zip(&scoped.roles) {
            if let (Stay::Apart, Role::Apply(_)) = (*stay, role) {
                *stay = Stay::Stands;
            }
        }
        holds = stand(&stays);
    }
    let nodes = scoped.roles.iter().enumerate();
    let keys = nodes.map(|(node, role)| match role {
        Role::ForEach { key: Some(key), .. } => reads_only_this(scoped, &stays, node, *key),
        Role::ForEach { key: None, .. } => true,
        _ => false,
    });
    let acts = with_the_calls(
        scoped,
        scoped
            .roles
            .iter()
            .map(|role| has_more_than_a_value(scoped, role))
            .collect(),
    );
    let nodes = scoped.roles.iter().enumerate();
    let acts = nodes
        .map(|(node, role)| matches!(role, Role::ForEach { .. }) && is_in(scoped, &acts, node));
    let is_an_effect =
        |role: &Role| matches!(role, Role::Send { .. } | Role::Save { .. } | Role::Act);
    let effects = with_the_calls(scoped, scoped.roles.iter().map(is_an_effect).collect());
    Stays {
        acts: acts.collect(),
        sends: in_an_element(scoped, &effects),
        in_elements: in_an_element(scoped, &holds),
        keys: keys.collect(),
        of: stays,
    }
}

/// Whether what this node gives hangs only on names that this form binds.
fn reads_only_this(scoped: &Scoped, stays: &[Stay], form: usize, node: usize) -> bool {
    let inside = node..scoped.ends[node];
    inside.clone().all(|node| match scoped.roles[node] {
        Role::Name(used) | Role::Apply(used) => {
            let binds = scoped.bindings[scoped.uses[used].binding].form();
            binds == form || inside.contains(&binds)
        }
        _ => stays[node] != Stay::Moves,
    })
}

/// Which nodes these are, and with them every call of an operator in whose body one of them is.
fn with_the_calls(scoped: &Scoped, mut holds: Vec<bool>) -> Vec<bool> {
    let mut calls: HashMap<usize, Vec<usize>> = HashMap::new();
    for (node, role) in scoped.roles.iter().enumerate() {
        if let Role::Call { defop, .. } | Role::Bare { defop, .. } = role {
            calls.entry(*defop).or_default().push(node);
        }
    }
    let mut left: Vec<usize> = (0..scoped.defops.len()).collect();
    while let Some(defop) = left.pop() {
        let of = &scoped.defops[defop];
        if !of.body.iter().any(|&node| is_in(scoped, &holds, node)) {
            continue;
        }
        for node in calls.remove(&defop).into_iter().flatten() {
            holds[node] = true;
            // The operator in whose body it stands.
            let next = scoped.defops.partition_point(|of| of.node < node);
            left.extend(next.checked_sub(1));
        }
    }
    holds
}

/// Whether it has a body with expressions before the last one.
fn has_more_than_a_value(scoped: &Scoped, role: &Role) -> bool {
    let body = match role {
        Role::Body { body, .. }
        | Role::ResetWhen { body, .. }
        | Role::EveryWhen { body, .. }
        | Role::Fn { body, .. }
        | Role::ForEach { body, .. } => body,
        Role::Call { defop, .. } | Role::Bare { defop, .. } => &scoped.defops[*defop].body,
        _ => return false,
    };
    body.len() > 1
}

/// Whether this node is one of them, or one that lies in it.
fn is_in(scoped: &Scoped, holds: &[bool], node: usize) -> bool {
    holds[node..scoped.ends[node]].contains(&true)
}

/// For each `for-each` whether its body has one of them.
fn in_an_element(scoped: &Scoped, holds: &[bool]) -> Vec<bool> {
    let of = |role: &Role| match role {
        Role::ForEach { body, .. } => body.iter().any(|&node| is_in(scoped, holds, node)),
        _ => false,
    };
    scoped.roles.iter().map(of).collect()
}

fn of_a_role(scoped: &Scoped, role: &Role) -> Stay {
    match role {
        Role::Name(_) | Role::Match { .. } | Role::Apply(_) => Stay::Apart,
        Role::Literal
        | Role::Constant(_)
        | Role::Fn { .. }
        | Role::Bare { .. }
        | Role::Operator(_)
        | Role::Named { .. }
        | Role::If { .. }
        | Role::Nothing
        | Role::Timed(_)
        | Role::Make(Maker::Hash | Maker::HashFloat | Maker::IdOf)
        | Role::Record { .. }
        | Role::Case { .. }
        | Role::With { .. }
        | Role::Is { .. }
        | Role::Vector { .. }
        | Role::Empty(_)
        | Role::Rel(_)
        | Role::Sides(_)
        | Role::SizeOf(_)
        | Role::Select(_)
        | Role::Texel { .. }
        | Role::AnimAt { .. }
        | Role::Camera(_) => Stay::Part,
        Role::Body { bound, .. } => {
            let runs = |&of: &usize| scoped.eager[of] || scoped.cell_of(of).is_some();
            match bound.iter().any(runs) {
                true => Stay::Moves,
                false => Stay::Part,
            }
        }
        Role::Generic { of, .. } => match of {
            Generic::Some
            | Generic::None
            | Generic::OrElse
            | Generic::First
            | Generic::Last
            | Generic::Pair
            | Generic::LengthOf => Stay::Part,
            _ => Stay::Stands,
        },
        Role::Operation { of, .. } if *of != Operation::Retain => Stay::Stands,
        Role::List(_)
        | Role::OverScores(_)
        | Role::NoClips(_)
        | Role::Map(_)
        | Role::Generate { .. }
        | Role::Fill { .. }
        | Role::Draw(_)
        // The engine computes with one font alone, so that a text does not hang on the file behind its `:font`.
        | Role::Layout(_)
        | Role::Hud { .. }
        | Role::Geometry { .. }
        | Role::Fit { .. }
        | Role::Grain { .. }
        | Role::Text(_)
        | Role::Format(_) => Stay::Stands,
        // What stands in the body of an operator stands for each call of it; only of one that calls itself it is
        // the call as a whole that does (INCR-07, INCR-21).
        Role::Call { defop, .. } => {
            let defop = &scoped.defops[*defop];
            match (defop.stateful || defop.reads, defop.is_counted) {
                (true, _) => Stay::Moves,
                (false, true) => Stay::Stands,
                (false, false) => Stay::Apart,
            }
        }
        _ => Stay::Moves,
    }
}
