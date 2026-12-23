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
//! Whether the name of a record or a case is one that the condition of a `reset-when` reads from
//! outside, where it builds a value there, no rule says (#456): the engine stops for
//! [`RECORD_FINDINGS`]. Two more points no rule says, and it stops there for [`RENEWED`] (#373):
//! whether the condition of a `reset-when` reads the name from outside where it reads it only
//! through a `prev` on a name of the body, and whether a form not written as one, a call with a
//! wrong number of arguments, or a `prev` that looks back at what nobody knows, is state that the
//! condition of an `every-when` reads.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

use crate::Finding;
use crate::check::RENEWED;
use crate::read::{Item, Tree};
use crate::scope::{FN_FINDINGS, NAMES, RECORD_FINDINGS, Role, Scoped, Target};

/// Where a node stands: how many bodies of a `reset-when` and of an `every-when` are around it.
#[derive(Clone, Copy, Default)]
struct Depth {
    reset: usize,
    every: usize,
}

struct Places {
    parent: Vec<Option<usize>>,
    depth: Vec<Depth>,
    /// For each node the bindings that read it: that of a `let` or a parameter, or the names in the
    /// patterns of a `match` over it.
    bound: Vec<Vec<usize>>,
    /// For each binding the leaves of its uses, and whether a `prev` looks back at it there.
    uses: Vec<Vec<(usize, bool)>>,
}

fn places(tree: &Tree<'_>, scoped: &Scoped) -> Places {
    let nodes = tree.nodes();
    let mut out = Places {
        parent: vec![None; nodes.len()],
        depth: vec![Depth::default(); nodes.len()],
        bound: vec![Vec::new(); nodes.len()],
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
        out.bound[scoped.value_of(binding).unwrap_or(of.reads)].push(binding);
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
        for &binding in &places.bound[node] {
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
                delay: None,
                ..
            } => name_depth(scoped.uses[used].binding),
            Role::Prev { .. } | Role::EveryWhen { .. } => depth(id),
            ref role if role.cells() > 0 => depth(id),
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
    let odd = odd.filter(|(_, role)| role.may_be_state());
    let odd = spread(&places, odd.map(|(id, _)| (id, 0)).collect(), in_body);

    // EVERY-15: how far out the names lie that a node reads.
    let names: Vec<_> = scoped
        .uses
        .iter()
        .map(|used| (used.node, name_depth(used.binding).every))
        .collect();
    let looked = spread(&places, names.clone(), |_, _| true);
    let names = spread(&places, names, |_, through_prev| !through_prev);
    let built = scoped.roles.iter().enumerate();
    let built = built
        .filter(|(_, role)| role.is_built())
        .map(|(id, _)| (id, 0));
    let built = spread(&places, built.collect(), |_, through_prev| !through_prev);

    let mut found = Vec::new();
    let (mut unsure, mut of_a_type) = (false, false);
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
                    of_a_type |= outside(built[condition]);
                }
            }
            _ => {}
        }
    }
    if of_a_type {
        scoped.unstated.get_or_insert(RECORD_FINDINGS);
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

/// Where the value of a function that reads where it stands goes.
struct Flow<'s> {
    scoped: &'s Scoped,
    parent: Vec<Option<usize>>,
    /// For each node the innermost body around it that is a context for `(entered?)`: a branch
    /// of an `if` or an `xfade`, an expression of the body of a `for-each`, `every-when` or `reset-when`
    /// (FN-18).
    context: Vec<Option<usize>>,
    /// For each binding the leaves of its uses.
    uses: Vec<Vec<usize>>,
    /// For each leaf that is a use, its binding.
    binding: Vec<Option<usize>>,
    /// For each node the innermost binding in whose expression it stands.
    within: Vec<Option<usize>>,
}

/// What a place does with a function.
enum Goes {
    /// It calls it, in the call at this node.
    Called(usize),
    /// It passes it to this parameter of a `defop`, in the call at this node.
    Passed(usize, usize, usize),
    /// Anything else.
    Away,
}

/// Whether a `defop` or a method calls a function that a call gives it in another context than its
/// body, itself or through one that it passes it on to.
#[derive(Clone, Copy, PartialEq)]
enum Calls {
    /// It does not.
    Here,
    /// It does.
    Elsewhere,
    /// It does, and a method lies on the way.
    ThroughAMethod,
    /// The rules do not say what this comes to.
    Unknown,
}

impl Flow<'_> {
    fn goes(&self, node: usize) -> Goes {
        let Some(parent) = self.parent[node] else {
            return Goes::Away;
        };
        match &self.scoped.roles[parent] {
            Role::Call { defop, args, .. } => match args.iter().position(|&a| a == node) {
                Some(k) if k < self.scoped.defops[*defop].params.len() => {
                    Goes::Passed(*defop, k, parent)
                }
                _ => Goes::Away,
            },
            Role::Apply(used) if self.scoped.uses[*used].node == node => Goes::Called(parent),
            _ => Goes::Away,
        }
    }

    /// Whether the node stands in a context that does not hold `of`.
    fn elsewhere(&self, node: usize, of: usize) -> bool {
        self.context[node].is_some_and(|context| of < context || of >= self.scoped.ends[context])
    }

    /// What the `defop` or the method does with its parameter. Unknown is what it does where it
    /// neither calls it nor passes it on, or passes it on in another context to one that never
    /// calls it: FN-24 speaks of a call, and the model gives the hint. Of a method FN-24 does not
    /// speak at all, FN-17 does without the line of its hint, and the model gives none (#456).
    fn calls(&self, defop: usize, param: usize) -> Calls {
        let mut todo = vec![(defop, param, false, false)];
        let mut seen = HashSet::new();
        let (mut other, mut passed, mut by_a_method) = (false, false, false);
        while let Some((defop, param, outside, method)) = todo.pop() {
            if !seen.insert((defop, param, outside, method)) {
                continue;
            }
            let of = &self.scoped.defops[defop];
            // Which instance the call takes, its type says (IFACE-11), which is not known here.
            if let Some((interface, number)) = of.method {
                let instances = self.scoped.interfaces[interface].instances.values();
                let methods = instances.filter_map(|of| of[number]);
                todo.extend(methods.map(|of| (of, param, outside, true)));
                continue;
            }
            // A method in an instance may lack the parameter that its interface has (IFACE-09).
            let Some(binding) = of.params.get(param).and_then(|&leaf| self.binding[leaf]) else {
                continue;
            };
            for &used in &self.uses[binding] {
                match self.goes(used) {
                    Goes::Called(call) => {
                        let outside = outside || self.elsewhere(call, of.node);
                        other |= outside && !method;
                        by_a_method |= outside && method;
                    }
                    Goes::Passed(defop, k, call) => {
                        let outside = outside || self.elsewhere(call, of.node);
                        passed |= outside;
                        todo.push((defop, k, outside, method));
                    }
                    Goes::Away => return Calls::Unknown,
                }
            }
        }
        if other {
            Calls::Elsewhere
        } else if by_a_method {
            Calls::ThroughAMethod
        } else if passed {
            Calls::Unknown
        } else {
            Calls::Here
        }
    }
}

/// Adds the hints on a function that reads something of its context and is called in another one
/// than it stands in (FN-17, FN-18, FN-21, FN-24, FN-26; FN-16 for the bare name of a `defop`).
/// Where such a function goes another way than to the head of a call of its name or to a
/// parameter of a `defop`, the engine stops. Gives the calls with such a hint.
pub(crate) fn add_elsewhere(tree: &Tree<'_>, scoped: &mut Scoped) -> HashSet<usize> {
    let nodes = tree.nodes();
    // Which nodes read the context they stand in: `(entered?)` outside an own branch, a call
    // that reads at its call, a bare name of such a `defop`, and what holds one.
    let mut reads = vec![false; nodes.len()];
    // The same through an operator with state that reads at its call. A function that calls one
    // is an error (FN-13); whether it reads what the hint speaks of, no rule says, nor whether one
    // does that calls an operator which reads only through a bare name.
    let mut through_state = vec![false; nodes.len()];
    let mut sources = Vec::new();
    let mut any = false;
    for id in (0..nodes.len()).rev() {
        let called = match scoped.roles[id] {
            Role::Call {
                defop,
                branch: None,
                ..
            }
            | Role::Bare { defop, .. } => {
                let of = &scoped.defops[defop];
                let unsure = of.stateful || of.reads_by_a_name();
                Some(of.reads).filter(|&r| r).map(|_| unsure)
            }
            _ => None,
        };
        reads[id] =
            matches!(scoped.roles[id], Role::Entered { branch: None, .. }) || called == Some(false);
        through_state[id] = called == Some(true);
        // Naming an operator does not call it: what a `fn` reads only by holding its name, the
        // engine does not know.
        let named = |k: usize| matches!(scoped.roles[k], Role::Bare { .. }) && reads[k];
        if let Item::Seq { children, .. } = &nodes[id].item {
            // What stands in a branch is read there, also behind a `fn` in the branch.
            let branches = match &scoped.roles[id] {
                Role::If {
                    then, otherwise, ..
                } => vec![*then, *otherwise],
                Role::ForEach { body, .. } => body.clone(),
                Role::Fade { branches, .. } => branches.clone(),
                _ => Vec::new(),
            };
            let here = || {
                let all = children.iter().copied();
                all.filter(|k| !branches.contains(k))
            };
            let held = here().any(named);
            let read = here().any(|k| reads[k] && !named(k));
            reads[id] |= read;
            through_state[id] |= held || here().any(|k| through_state[k]);
        }
        let source = matches!(scoped.roles[id], Role::Fn { .. } | Role::Bare { .. })
            && (reads[id] || through_state[id]);
        if source {
            sources.push(id);
        }
        any |= matches!(
            scoped.roles[id],
            Role::If { .. }
                | Role::Fade { .. }
                | Role::ForEach { .. }
                | Role::ResetWhen { .. }
                | Role::EveryWhen { .. }
        );
    }
    // Whether a function called in a branch of a `match` is called in another context, the rules on
    // the hint say (FN-18), but the model gives none there.
    let called = |role: &Role| matches!(role, Role::Apply(_) | Role::Call { .. });
    if !sources.is_empty() && scoped.in_a_match(called) {
        scoped.unstated.get_or_insert(RECORD_FINDINGS);
    }
    // Without a context in the program, no call stands in another one. Without a call of the value
    // of a name no function is called at all, and what counts is only whether one is passed on.
    let applied = scoped
        .roles
        .iter()
        .any(|role| matches!(role, Role::Apply(_)));
    if sources.is_empty() || !any {
        return HashSet::new();
    }
    let mut flow = Flow {
        scoped,
        parent: vec![None; nodes.len()],
        context: vec![None; nodes.len()],
        uses: vec![Vec::new(); scoped.bindings.len()],
        binding: vec![None; nodes.len()],
        within: vec![None; nodes.len()],
    };
    let mut bound = vec![None; nodes.len()];
    for (binding, of) in scoped.bindings.iter().enumerate() {
        bound[of.expression] = Some(binding);
        flow.binding[of.name] = Some(binding);
        flow.within[of.expression] = Some(binding);
    }
    // A node comes before what stands in it.
    for (id, node) in nodes.iter().enumerate() {
        let Item::Seq { children, .. } = &node.item else {
            continue;
        };
        for &child in children {
            flow.parent[child] = Some(id);
            flow.context[child] = flow.context[id];
            flow.within[child] = flow.within[child].or(flow.within[id]);
        }
        match &scoped.roles[id] {
            Role::If {
                then, otherwise, ..
            } => {
                flow.context[*then] = Some(*then);
                flow.context[*otherwise] = Some(*otherwise);
            }
            Role::Fade { branches, .. } => {
                for &branch in branches {
                    flow.context[branch] = Some(branch);
                }
            }
            Role::ResetWhen { body, .. }
            | Role::EveryWhen { body, .. }
            | Role::ForEach { body, .. } => {
                for &k in body {
                    flow.context[k] = Some(k);
                }
            }
            _ => {}
        }
    }
    for used in &scoped.uses {
        flow.uses[used.binding].push(used.node);
    }
    // The calls that get the hint, one finding each (FN-21).
    let mut calls = Vec::new();
    let (mut unsure, mut through_a_method) = (false, false);
    for &source in sources.iter().rev() {
        let before = calls.len();
        if let Some(binding) = bound[source] {
            for &used in &flow.uses[binding] {
                match flow.goes(used) {
                    Goes::Called(call) => {
                        if flow.elsewhere(call, source) {
                            calls.push(call);
                        }
                    }
                    // FN-24 speaks of the function, wherever its name stands; the model follows
                    // no name, and no example does.
                    Goes::Passed(defop, k, call) => {
                        let calls = flow.calls(defop, k);
                        unsure |= calls != Calls::Here || flow.elsewhere(call, source);
                    }
                    Goes::Away => unsure |= applied,
                }
            }
        } else {
            match flow.goes(source) {
                Goes::Passed(defop, k, call) => {
                    match flow.calls(defop, k) {
                        Calls::Here => {}
                        Calls::Elsewhere => calls.push(call),
                        Calls::ThroughAMethod => through_a_method = true,
                        Calls::Unknown => unsure = true,
                    }
                    // Whether a call of the name in whose expression it stands is one of its
                    // calls, no rule says.
                    let uses = flow.within[source].map_or(&[][..], |of| &flow.uses[of]);
                    unsure |= uses.iter().any(|&used| match flow.goes(used) {
                        Goes::Called(call) => flow.elsewhere(call, source),
                        _ => false,
                    });
                }
                _ => unsure |= applied,
            }
        }
        unsure |= !reads[source] && calls.len() > before;
    }
    if through_a_method {
        scoped.unstated.get_or_insert(RECORD_FINDINGS);
    }
    if unsure {
        scoped.unstated.get_or_insert(FN_FINDINGS);
    }
    calls.sort_unstable();
    let mut seen = HashSet::new();
    let mut lines = HashSet::new();
    for call in calls {
        let found = Finding {
            code: "W-HINWEIS-03".to_string(),
            line: nodes[call].line,
        };
        // Two calls in a line have a finding each; two functions at one call, no rule says how
        // many.
        if seen.insert(call) {
            if !lines.insert(found.line) {
                scoped.repeated.push(found);
            } else {
                scoped.findings.push(found);
            }
        } else {
            scoped.unstated.get_or_insert(FN_FINDINGS);
        }
    }
    seen
}
