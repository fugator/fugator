//! The hint on a function that reads something of the context in which it stands and is called in
//! another one (`W-HINWEIS-03`): `(entered?)` (FN-17, FN-18), `tick-dt` and `tick-rate` (FN-19), and
//! `random` and `new-id` (FN-20). It stands at the call of the name that a `let` binds to the
//! function, or to the bare name of a `defop` (FN-16), and at the call of a `defop` that passes the
//! function on and calls it in another context (FN-24).
//!
//! A call that passes over two things has its hint once (FIND-06). The model gives one for each
//! function, so the engine stops there.

use std::collections::{HashMap, HashSet};

use crate::part;
use crate::read::Tree;
use crate::scope::{Role, Scoped};
use crate::time::Moment;

/// Where the functions of a program stand, and where they are called.
struct Program<'s, 'a> {
    tree: &'s Tree<'a>,
    scoped: &'s Scoped,
    /// For each node the innermost branch or body around it that is a context for `(entered?)` (FN-18).
    context: Vec<Option<usize>>,
    /// The calls of the value of each name.
    calls: HashMap<usize, Vec<usize>>,
    /// The leaves of the uses of each name.
    uses: Vec<Vec<usize>>,
    /// The name that a `let` binds to the value of an expression.
    names: HashMap<usize, usize>,
    /// The binding of each leaf that binds a name.
    bindings: HashMap<usize, usize>,
}

/// What a function reads where it stands.
struct Reading<'r> {
    /// Whether the `fn` at this node reads it.
    by_a_fn: &'r dyn Fn(usize) -> bool,
    /// Whether the bare name of this `defop` does.
    by_a_name: &'r dyn Fn(usize) -> bool,
    /// The innermost context of this kind around a node.
    context: &'r [Option<usize>],
}

/// The branches of an `if`, also of one with too few or too many parts, of a `match` or of an `xfade`, or the
/// body of a `for-each`.
fn branches_of<'s>(tree: &'s Tree<'_>, scoped: &'s Scoped, node: usize) -> &'s [usize] {
    match &scoped.roles[node] {
        Role::If { .. } => &tree.children(node)[2..],
        Role::Apart(_) if tree.head(node) == Some("if") => {
            tree.children(node).get(2..).unwrap_or_default()
        }
        Role::Match { branches, .. } | Role::Fade { branches, .. } => branches,
        Role::ForEach { body, .. } => body,
        _ => &[],
    }
}

/// For each node the innermost branch of an `if`, a `match` or an `xfade`, or expression in the body of a
/// `for-each`, `every-when` or `reset-when`, around it (FN-18).
fn contexts(tree: &Tree<'_>, scoped: &Scoped) -> Vec<Option<usize>> {
    let mut contexts = vec![None; tree.nodes().len()];
    // A node comes before what stands in it.
    for node in 0..contexts.len() {
        for &child in tree.children(node) {
            contexts[child] = contexts[node];
        }
        let inside: &[usize] = match &scoped.roles[node] {
            Role::ResetWhen { body, .. } | Role::EveryWhen { body, .. } => body,
            _ => branches_of(tree, scoped, node),
        };
        for &child in inside {
            contexts[child] = Some(child);
        }
    }
    contexts
}

impl<'s, 'a> Program<'s, 'a> {
    fn new(tree: &'s Tree<'a>, scoped: &'s Scoped) -> Program<'s, 'a> {
        let mut calls: HashMap<usize, Vec<usize>> = HashMap::new();
        for (node, role) in scoped.roles.iter().enumerate() {
            if let Role::Apply(used) = *role {
                calls
                    .entry(scoped.uses[used].binding)
                    .or_default()
                    .push(node);
            }
        }
        let mut uses = vec![Vec::new(); scoped.bindings.len()];
        for used in &scoped.uses {
            uses[used.binding].push(used.node);
        }
        let leaves = scoped.bindings.iter().enumerate();
        let by_a_let = leaves
            .clone()
            .filter(|(_, of)| scoped.roles[of.form()].is_let());
        Program {
            tree,
            scoped,
            context: contexts(tree, scoped),
            calls,
            uses,
            names: by_a_let
                .map(|(binding, of)| (of.expression, binding))
                .collect(),
            bindings: leaves.map(|(binding, of)| (of.name, binding)).collect(),
        }
    }

    /// Whether the innermost context around the node does not hold `of`.
    fn is_elsewhere(&self, contexts: &[Option<usize>], node: usize, of: usize) -> bool {
        contexts[node].is_some_and(|around| of < around || of >= self.scoped.ends[around])
    }

    /// The calls with a hint for what is read, each as often as a function there reads it: at the name that a
    /// `let` binds to a `fn` (FN-17).
    fn at_calls(&self, reading: &Reading<'_>, found: &mut Vec<usize>) {
        for &(function, binding) in &self.scoped.functions {
            if (reading.by_a_fn)(function) {
                self.of_a_name(function, binding, reading, found);
            }
        }
    }

    /// The same at the name that a `let` binds to the bare name of a `defop` (FN-16), and at a call that passes a
    /// function on (FN-24).
    fn at_names(&self, reading: &Reading<'_>, found: &mut Vec<usize>) {
        let is_reading = |node: usize| match self.scoped.roles[node] {
            Role::Fn { .. } => (reading.by_a_fn)(node),
            Role::Bare { defop, .. } => (reading.by_a_name)(defop),
            _ => false,
        };
        for &(name, binding) in &self.scoped.bare_names {
            if is_reading(name) {
                self.of_a_name(name, binding, reading, found);
            }
        }
        for (call, role) in self.scoped.roles.iter().enumerate() {
            if let Role::Call { defop, .. } = *role
                && self.passed(call, defop).any(|(param, arg)| {
                    is_reading(arg) && self.calls_elsewhere(defop, param, reading.context)
                })
            {
                found.push(call);
            }
        }
    }

    /// The arguments of a call, each with the number of the parameter it goes to, also where they do not fit
    /// the parameters: then one that goes to none is left out.
    fn passed(&self, call: usize, defop: usize) -> impl Iterator<Item = (usize, usize)> {
        let defop = &self.scoped.defops[defop];
        let args = &self.tree.children(call)[1..];
        let (first, rest) = args.split_at(args.len().min(defop.positional()));
        let named = rest.as_chunks().0.iter().filter_map(|&[option, value]| {
            let param = defop.number_of(self.tree.keyword(option)?)?;
            Some((param, value))
        });
        first.iter().copied().enumerate().chain(named)
    }

    fn of_a_name(&self, of: usize, binding: usize, reading: &Reading<'_>, found: &mut Vec<usize>) {
        let calls = self.calls.get(&binding).into_iter().flatten();
        found.extend(calls.filter(|&&call| self.is_elsewhere(reading.context, call, of)));
    }

    /// Whether this `defop` calls its parameter in another context than its body, through the names that a `let`
    /// binds to it and the `defop` it passes it on to; what else gets it counts as calling it there (FN-23,
    /// FN-24), and so does a call with no parameter for it.
    fn calls_elsewhere(&self, defop: usize, param: usize, contexts: &[Option<usize>]) -> bool {
        let mut left = vec![(defop, param, false)];
        let mut seen = HashSet::new();
        while let Some((defop, param, away)) = left.pop() {
            let of = &self.scoped.defops[defop];
            if of.method.is_some() || !seen.insert((defop, param, away)) {
                continue;
            }
            // `_` binds nothing (DEFOP-36).
            let leaf = of.params.get(param).copied();
            let Some(&first) = leaf.and_then(|leaf| self.bindings.get(&leaf)) else {
                continue;
            };
            let mut names = vec![first];
            let mut k = 0;
            while let Some(&name) = names.get(k) {
                k += 1;
                for &used in &self.uses[name] {
                    let place = value_place(self.tree, used);
                    if let Some(&further) = self.names.get(&place) {
                        if !names.contains(&further) {
                            names.push(further);
                        }
                        continue;
                    }
                    let call = self.tree.parent(place);
                    let given = call.and_then(|call| match &self.scoped.roles[call] {
                        Role::Call { defop, .. } if self.scoped.defops[*defop].method.is_none() => {
                            let mut passed = self.passed(call, *defop);
                            let (param, _) = passed.find(|&(_, arg)| arg == place)?;
                            Some((call, *defop, param))
                        }
                        _ => None,
                    });
                    if let Some((call, defop, param)) = given {
                        let away = away || self.is_elsewhere(contexts, call, of.node);
                        left.push((defop, param, away));
                    } else if away || self.is_elsewhere(contexts, used, of.node) {
                        return true;
                    }
                }
            }
        }
        false
    }
}

/// The place whose value the node gives: a `let` and a `do` give what stands last in them.
pub(crate) fn value_place(tree: &Tree<'_>, mut node: usize) -> usize {
    while let Some(up) = tree.parent(node)
        && tree.children(up).last() == Some(&node)
        && matches!(tree.head(up), Some("let" | "do"))
    {
        node = up;
    }
    node
}

/// Which `defop` read something where they are called: those that do so themselves, and those that call one
/// without state there.
fn through_calls(
    scoped: &Scoped,
    mut reads: Vec<bool>,
    is_there: impl Fn(usize, usize) -> bool,
) -> Vec<bool> {
    let mut callers = vec![Vec::new(); reads.len()];
    for (defop, of) in scoped.defops.iter().enumerate() {
        for node in of.node..scoped.ends[of.node] {
            if let Some(called) = pure_call(scoped, node)
                && is_there(node, of.node)
            {
                callers[called].push(defop);
            }
        }
    }
    let mut grown: Vec<usize> = (0..reads.len()).filter(|&defop| reads[defop]).collect();
    while let Some(defop) = grown.pop() {
        for &caller in &callers[defop] {
            if !std::mem::replace(&mut reads[caller], true) {
                grown.push(caller);
            }
        }
    }
    reads
}

/// The `defop` without state that is called here (DEFOP-19).
fn pure_call(scoped: &Scoped, node: usize) -> Option<usize> {
    match scoped.roles[node] {
        Role::Call { defop, .. } => {
            let of = &scoped.defops[defop];
            (of.method.is_none() && !of.stateful).then_some(defop)
        }
        _ => None,
    }
}

/// For each node, and for the end, how many nodes before it are such.
fn counted(count: usize, is_such: impl Fn(usize) -> bool) -> Vec<usize> {
    let mut before = vec![0; count + 1];
    for node in 0..count {
        before[node + 1] = before[node] + usize::from(is_such(node));
    }
    before
}

/// Which nodes read `(entered?)` where they stand: outside of their own branches and element bodies (FN-12,
/// FN-17), also through an operator without state that they call or name (FN-22).
fn reads_the_bit(tree: &Tree<'_>, scoped: &Scoped) -> Vec<bool> {
    let mut reads = vec![false; scoped.roles.len()];
    for node in (0..reads.len()).rev() {
        let itself = match scoped.roles[node] {
            Role::Entered { branch, .. } => branch.is_none(),
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                let of = &scoped.defops[defop];
                of.reads && !of.stateful
            }
            _ => false,
        };
        let branches = branches_of(tree, scoped, node);
        let mut here = tree
            .children(node)
            .iter()
            .filter(|child| !branches.contains(child));
        reads[node] = itself || here.any(|&child| reads[child]);
    }
    reads
}

/// Adds the hints to the findings of a program.
pub(crate) fn add(tree: &Tree<'_>, scoped: &mut Scoped) {
    if scoped.functions.is_empty() && scoped.bare_names.is_empty() && !passes_a_function(scoped) {
        return;
    }
    let program = Program::new(tree, scoped);
    let count = scoped.roles.len();
    // FN-16, FN-17, FN-24.
    let bit = reads_the_bit(tree, scoped);
    let reading = Reading {
        by_a_fn: &|node| bit[node],
        by_a_name: &|defop| scoped.defops[defop].reads,
        context: &program.context,
    };
    let (mut found, mut passing) = (Vec::new(), Vec::new());
    program.at_calls(&reading, &mut found);
    program.at_names(&reading, &mut passing);

    // FN-19: outside of the bodies of the `every-when` in it.
    let length = |role: &Role| matches!(role, Role::Moment(Moment::TickDt | Moment::TickRate));
    if scoped.roles.iter().any(length) {
        let slower = &scoped.slower;
        let is_there = |node: usize, of: usize| slower[node] == slower[of];
        let itself = |of: usize| {
            let mut nodes = of..scoped.ends[of];
            nodes.any(|node| length(&scoped.roles[node]) && is_there(node, of))
        };
        let of_defops = scoped.defops.iter().map(|of| itself(of.node)).collect();
        let of_defops = through_calls(scoped, of_defops, is_there);
        let by_a_call = |of: usize| {
            let mut nodes = of..scoped.ends[of];
            nodes.any(|node| {
                let called = pure_call(scoped, node);
                called.is_some_and(|defop| of_defops[defop]) && is_there(node, of)
            })
        };
        let reading = Reading {
            by_a_fn: &|node| itself(node) || by_a_call(node),
            by_a_name: &|defop| of_defops[defop],
            context: slower,
        };
        let (mut of_calls, mut of_names) = (Vec::new(), Vec::new());
        program.at_calls(&reading, &mut of_calls);
        program.at_names(&reading, &mut of_names);
        let there: HashSet<usize> = found.iter().chain(&passing).copied().collect();
        found.extend(of_calls.iter().filter(|call| !there.contains(call)));
        passing.extend(of_names.iter().filter(|call| !there.contains(call)));
    }

    // FN-20: at each call.
    let placed = |role: &Role| matches!(role, Role::Make(maker) if maker.reads_its_place());
    if scoped.roles.iter().any(placed) {
        let own = counted(count, |node| placed(&scoped.roles[node]));
        let itself = |of: usize| own[scoped.ends[of]] > own[of];
        let of_defops = scoped.defops.iter().map(|of| itself(of.node)).collect();
        let of_defops = through_calls(scoped, of_defops, |_, _| true);
        let called = counted(count, |node| {
            pure_call(scoped, node).is_some_and(|defop| of_defops[defop])
        });
        let there: HashSet<usize> = found.iter().copied().collect();
        for &(function, binding) in &scoped.functions {
            if itself(function) || called[scoped.ends[function]] > called[function] {
                let calls = program.calls.get(&binding).into_iter().flatten();
                found.extend(calls.filter(|call| !there.contains(call)));
            }
        }
    }

    found.append(&mut passing);
    found.sort_unstable();
    let is_twice = found.windows(2).any(|pair| pair[0] == pair[1]);
    if is_twice {
        scoped.unstated.get_or_insert(part::FAULT);
    }
    for call in found {
        scoped.found("W-HINWEIS-03", tree.nodes()[call].line);
    }
}

/// Whether a `defop` gets a function as it is written, or the bare name of a `defop`.
fn passes_a_function(scoped: &Scoped) -> bool {
    let is_a_function =
        |&arg: &usize| matches!(scoped.roles[arg], Role::Fn { .. } | Role::Bare { .. });
    scoped.roles.iter().any(|role| match role {
        Role::Call { args, .. } => args.iter().any(is_a_function),
        _ => false,
    })
}
