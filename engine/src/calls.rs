//! The two hints on a cue where a body reaches into calls (RESET-05, EVERY-15): to what belongs
//! to a body belong the operators that it calls and the functions whose names it reads or that it
//! calls, with the names they bind; a parameter reads what the arguments of the calls in the body
//! read.
//!
//! Where the value of a `fn` goes another way to its calls than through names, parameters and
//! results, the engine does not know which body it belongs to: in a program with both forms it
//! gives neither hint and, without an error, no value (box `fn-flow`). It stops where a function
//! is the bare name of a `defop`, and where a chain gives one to a call it writes out.
//!
//! Every body is looked at by itself, so the work is that of the bodies times the program; it is
//! counted, and too much of it stops the engine.

use std::collections::HashMap;

use crate::Finding;
use crate::check::RENEWED;
use crate::collection::Operation;
use crate::read::{Item, Tree};
use crate::scope::{FN_FINDINGS, Interface, NAMES, RECORD_FINDINGS, Role, Scoped, Target};

/// How many nodes the two hints visit for one program before the engine stops.
const MOST_VISITED: usize = 1 << 26;

/// The reason to stop at more.
pub(crate) const LARGE: &str = "more calls than the hints follow";

/// The box of the model where the value of a `fn` goes another way to its calls (63-transitions).
const FN_FLOW: &str = "fn-flow";

struct Program<'s> {
    scoped: &'s Scoped,
    children: Vec<&'s [usize]>,
    parent: Vec<Option<usize>>,
    /// For each node that is the expression of a binding, that binding.
    bound: Vec<Option<usize>>,
    /// For each leaf that is a use, that use.
    used: Vec<Option<usize>>,
    /// For each binding the leaves of its uses.
    uses: Vec<Vec<usize>>,
    /// For each call of the value of a name, the `fn` it can call.
    applied: HashMap<usize, Vec<usize>>,
    /// For each `fn`, the calls that call it.
    calls: HashMap<usize, Vec<usize>>,
    /// For each binding of a `let`, the `fn` that stand in its expression.
    named: Vec<Vec<usize>>,
    /// For each `defop` of [`Scoped::defops`], the calls of it.
    called: Vec<Vec<usize>>,
    /// Which nodes a chain wrote out (DEFOP-31).
    stage: Vec<bool>,
    /// Which uses are what a `prev` looks back at.
    looked: Vec<bool>,
    /// Whether a `fn` is an argument of a call that a chain wrote out.
    chained: bool,
    visited: usize,
}

/// What belongs to a body: the nodes, each with the outermost of the places it was reached by.
struct Inside {
    top: Vec<Option<usize>>,
}

impl Inside {
    fn holds(&self, node: usize) -> bool {
        self.top[node].is_some()
    }
}

impl<'s> Program<'s> {
    /// The binding that the value at `node` is given to as an argument.
    fn parameter(&self, node: usize) -> Option<usize> {
        let call = self.parent[node]?;
        // The arguments of a call of a `defop` in the order of its parameters.
        let mut args = None;
        let params = match &self.scoped.roles[call] {
            Role::Call {
                defop, args: of, ..
            } => {
                args = Some(of);
                &self.scoped.defops[*defop].params
            }
            Role::Apply(used) => {
                let binding = self.scoped.uses[*used].binding;
                match &self.scoped.roles[self.scoped.bindings[binding].expression] {
                    Role::Fn { params, .. } => params,
                    _ => return None,
                }
            }
            _ => return None,
        };
        let k = match args {
            Some(args) => args.iter().position(|&a| a == node)?,
            None => self.children[call]
                .iter()
                .skip(1)
                .position(|&a| a == node)?,
        };
        let leaf = *params.get(k)?;
        self.bound[leaf]
    }

    /// The calls of the `fn` at `node`: through the names a `let` binds to it, the parameters it is
    /// given to and the `let`, `fn` and `defop` whose result it is. None where it goes anywhere
    /// else, and where `known` lacks the calls of a `fn` it needs, that `fn`.
    fn follow(
        &mut self,
        node: usize,
        known: &HashMap<usize, Option<Vec<usize>>>,
    ) -> Result<Option<Vec<usize>>, usize> {
        let mut found = Vec::new();
        let mut seen = vec![node];
        let mut todo = vec![node];
        let mut met = std::collections::HashSet::from([node]);
        while let Some(at) = todo.pop() {
            self.visited += 1;
            let Some(up) = self.parent[at] else {
                return Ok(None);
            };
            if let Role::Apply(used) = self.scoped.roles[up]
                && self.scoped.uses[used].node == at
            {
                found.push(up);
                continue;
            }
            // The call has the value of the chain as its first argument (DEFOP-31). The model
            // counts the arguments without it here, and follows another parameter; the value of
            // such a call it does not follow.
            if self.stage[up] || self.stage[at] {
                self.chained = true;
                return Ok(None);
            }
            // `retain` calls it with each element (FADE-42).
            if let Role::Operation {
                of: Operation::Retain,
                options,
                ..
            } = &self.scoped.roles[up]
                && options.iter().any(|&(_, value)| value == at)
            {
                found.push(up);
                continue;
            }
            // A value given to `_` is bound to nothing and goes nowhere (LET-09, DEFOP-36).
            let unused = match &self.scoped.roles[up] {
                // One argument too many has no parameter; that is a finding of its own (DEFOP-34).
                Role::Call { defop, args, .. } => args
                    .iter()
                    .position(|&a| a == at)
                    .and_then(|k| self.scoped.defops[*defop].params.get(k))
                    .is_some_and(|&param| self.bound[param].is_none()),
                _ => false,
            };
            if unused {
                continue;
            }
            let holder = self.bound[at]
                .filter(|_| !matches!(self.scoped.roles[at], Role::Arg | Role::Param(_)))
                .or_else(|| self.parameter(at));
            let last = self.children[up].last() == Some(&at);
            seen.clear();
            if let Some(binding) = holder {
                seen.extend(&self.uses[binding]);
            } else {
                match &self.scoped.roles[up] {
                    // A `do` is a `let` without names (LET-14); the engine does not follow
                    // a value out of it, as the model does not.
                    Role::Body { bound, .. } if last && !bound.is_empty() => {
                        seen.push(up);
                    }
                    Role::Fn { .. } if last => match known.get(&up) {
                        Some(Some(calls)) => seen.extend(calls),
                        Some(None) => return Ok(None),
                        None => return Err(up),
                    },
                    Role::Defop(defop) if last => seen.extend(&self.called[*defop]),
                    _ => return Ok(None),
                }
            }
            todo.extend(seen.iter().copied().filter(|&next| met.insert(next)));
        }
        Ok(Some(found))
    }

    /// What belongs to the places.
    fn belonging(&mut self, places: &[usize]) -> Inside {
        let mut inside = vec![false; self.parent.len()];
        self.visited += inside.len();
        let mut roots = Vec::new();
        let mut todo = places.to_vec();
        while let Some(root) = todo.pop() {
            if inside[root] {
                continue;
            }
            roots.push(root);
            let mut node = root;
            while node < self.scoped.ends[root] {
                // What is inside already brought what it reaches.
                if inside[node] {
                    node = self.scoped.ends[node];
                    continue;
                }
                inside[node] = true;
                self.visited += 1;
                match self.scoped.roles[node] {
                    Role::Call { defop, .. } => todo.push(self.scoped.defops[defop].node),
                    Role::Apply(_)
                    | Role::Operation {
                        of: Operation::Retain,
                        ..
                    } => todo.extend(self.applied.get(&node).into_iter().flatten()),
                    _ => {}
                }
                if let Some(used) = self.used[node] {
                    todo.extend(&self.named[self.scoped.uses[used].binding]);
                }
                node += 1;
            }
        }
        roots.sort_unstable();
        let mut top = vec![None; self.parent.len()];
        for root in roots {
            if top[root].is_none() {
                top[root..self.scoped.ends[root]].fill(Some(root));
            }
        }
        Inside { top }
    }

    /// What an expression at this node reads: the places whose values it reads, itself or through
    /// names bound inside, and whether it reads a name bound elsewhere. With `through_prev` it
    /// follows what a `prev` looks back at, too.
    fn read_by(&mut self, node: usize, inside: &Inside, through_prev: bool) -> (Vec<usize>, bool) {
        let mut seen = std::collections::HashSet::from([node]);
        let mut places = vec![node];
        let mut todo = vec![node];
        let mut outer = false;
        while let Some(place) = todo.pop() {
            for leaf in place..self.scoped.ends[place] {
                self.visited += 1;
                let Some(used) = self.used[leaf] else {
                    continue;
                };
                let binding = self.scoped.uses[used].binding;
                let of = &self.scoped.bindings[binding];
                if !inside.holds(of.form()) {
                    outer = true;
                    continue;
                }
                if self.looked[used] && !through_prev {
                    continue;
                }
                for value in self.values_of(binding, inside) {
                    if seen.insert(value) {
                        places.push(value);
                        todo.push(value);
                    }
                }
            }
            if self.visited > MOST_VISITED {
                break;
            }
        }
        (places, outer)
    }

    /// Where the value of a name bound inside comes from: its expression, for a name in a pattern
    /// the value that is matched, or for a parameter the arguments of the calls inside.
    fn values_of(&mut self, binding: usize, inside: &Inside) -> Vec<usize> {
        let of = &self.scoped.bindings[binding];
        let (form, leaf) = (of.form(), of.reads);
        let (params, calls) = match &self.scoped.roles[form] {
            Role::Fn { params, .. } => (params, self.calls.get(&form)),
            Role::Defop(defop) => (&self.scoped.defops[*defop].params, self.called.get(*defop)),
            Role::ForEach { .. } => return self.scoped.value_of(binding).into_iter().collect(),
            _ => return vec![leaf],
        };
        let Some(k) = params.iter().position(|&p| p == leaf) else {
            return Vec::new();
        };
        let calls = calls.into_iter().flatten().filter(|&&c| inside.holds(c));
        let args: Vec<usize> = calls
            .filter_map(|&c| match &self.scoped.roles[c] {
                Role::Call { args, .. } | Role::Operation { args, .. } => args.get(k).copied(),
                _ => self.children[c].get(k + 1).copied(),
            })
            .collect();
        self.visited += args.len();
        args
    }

    /// Whether `(entered?)` at `node`, or a call that reads it there, reads the bit of a context
    /// inside (ENTER-06, DEFOP-17).
    fn bit_inside(&mut self, node: usize, inside: &Inside) -> bool {
        let mut todo = vec![node];
        let mut seen = std::collections::HashSet::new();
        while let Some(node) = todo.pop() {
            let top = inside.top[node].expect("the node is inside");
            let mut at = node;
            while at != top {
                self.visited += 1;
                let up = self.parent[at].expect("the top is above");
                if let Role::If {
                    then, otherwise, ..
                } = self.scoped.roles[up]
                    && (at == then || at == otherwise)
                {
                    return true;
                }
                if matches!(self.scoped.roles[up], Role::Branch { expression, fade: Some(_), .. }
                    if at == expression)
                {
                    return true;
                }
                if let Role::ForEach { body, .. } = &self.scoped.roles[up]
                    && body.contains(&at)
                {
                    return true;
                }
                at = up;
            }
            if let Role::Defop(defop) = self.scoped.roles[top]
                && seen.insert(defop)
            {
                todo.extend(self.called[defop].iter().filter(|&&c| inside.holds(c)));
            }
            if self.visited > MOST_VISITED {
                break;
            }
        }
        false
    }

    /// Whether a condition reads state that lies inside, itself or through a name (RESET-05).
    fn state_read(&mut self, places: &[usize], inside: &Inside) -> bool {
        for &place in places {
            for node in place..self.scoped.ends[place] {
                self.visited += 1;
                if self.visited > MOST_VISITED {
                    return false;
                }
                if !inside.holds(node) {
                    continue;
                }
                let (cell, bit) = match self.scoped.roles[node] {
                    Role::Prev {
                        target: Target::Name(used),
                        delay: None,
                        ..
                    } => {
                        let binding = self.scoped.uses[used].binding;
                        (inside.holds(self.scoped.bindings[binding].form()), false)
                    }
                    Role::Prev { .. } | Role::EveryWhen { .. } => (true, false),
                    ref role if role.cells() > 0 => (true, false),
                    Role::Entered { .. } => (false, true),
                    Role::Call { defop, .. } => {
                        let of = &self.scoped.defops[defop];
                        (of.stateful, of.reads)
                    }
                    _ => (false, false),
                };
                if cell || bit && self.bit_inside(node, inside) {
                    return true;
                }
            }
        }
        false
    }
}

/// Adds the two hints to the findings of a program with calls.
pub(crate) fn add(tree: &Tree<'_>, scoped: &mut Scoped) {
    let of = |wanted: fn(&Role) -> bool| -> Vec<usize> {
        let roles = scoped.roles.iter().enumerate();
        roles
            .filter(|(_, role)| wanted(role))
            .map(|(id, _)| id)
            .collect()
    };
    let resets = of(|role| matches!(role, Role::ResetWhen { .. }));
    let everies = of(|role| matches!(role, Role::EveryWhen { .. }));
    // What each cue lets begin anew: the body of a `reset-when`, and each branch of an `xfade` that
    // says `:inactive :reset` (FADE-25).
    let mut renewed: Vec<Vec<usize>> = Vec::new();
    for role in &scoped.roles {
        match role {
            Role::ResetWhen { body, .. } => renewed.push(body.clone()),
            Role::Fade {
                resets: true,
                branches,
                ..
            } => {
                let of_branch = |&branch: &usize| match scoped.roles[branch] {
                    Role::Branch { expression, .. } => vec![expression],
                    _ => unreachable!("a branch"),
                };
                renewed.extend(branches.iter().map(of_branch));
            }
            _ => {}
        }
    }
    if renewed.is_empty() || everies.is_empty() {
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
    // What a bare name of a `defop` brings into a body, the engine does not follow.
    let bare = scoped.roles.iter().any(|role| {
        matches!(role, Role::Bare { defop, .. }
        if scoped.defops[*defop].stateful || scoped.defops[*defop].reads
            || renewed.iter().any(|body| {
                let node = scoped.defops[*defop].node;
                body[0] > node && body[0] < scoped.ends[node]
            }))
    });
    if bare {
        scoped.unstated.get_or_insert(FN_FINDINGS);
        return;
    }
    // Which instance a call of a method takes, and so what it brings into a body, its type says,
    // which is not known here.
    if scoped.interfaces.iter().any(Interface::has_methods) {
        scoped.unstated.get_or_insert(RECORD_FINDINGS);
        return;
    }
    let mut found = Vec::new();
    let (mut unsure, mut of_a_type) = (false, false);
    let mut problem = None;
    let (lost, chained);
    {
        let nodes = tree.nodes();
        let mut program = Program {
            scoped,
            children: vec![&[][..]; nodes.len()],
            parent: vec![None; nodes.len()],
            bound: vec![None; nodes.len()],
            used: vec![None; nodes.len()],
            uses: vec![Vec::new(); scoped.bindings.len()],
            applied: HashMap::new(),
            calls: HashMap::new(),
            named: vec![Vec::new(); scoped.bindings.len()],
            called: vec![Vec::new(); scoped.defops.len()],
            stage: nodes.iter().map(|n| n.written().is_empty()).collect(),
            looked: vec![false; scoped.uses.len()],
            chained: false,
            visited: 0,
        };
        for role in &scoped.roles {
            if let Role::Prev {
                target: Target::Name(used),
                ..
            } = *role
            {
                program.looked[used] = true;
            }
        }
        for (id, node) in nodes.iter().enumerate() {
            if let Item::Seq { children, .. } = &node.item {
                program.children[id] = children;
                for &child in children {
                    program.parent[child] = Some(id);
                }
            }
            if let Role::Call { defop, .. } = scoped.roles[id] {
                program.called[defop].push(id);
            }
        }
        for (binding, of) in scoped.bindings.iter().enumerate() {
            program.bound[of.expression] = Some(binding);
        }
        for (used, of) in scoped.uses.iter().enumerate() {
            program.used[of.node] = Some(used);
            program.uses[of.binding].push(of.node);
        }
        // The calls of each `fn`, each after those it needs.
        let fns: Vec<usize> = (0..nodes.len())
            .filter(|&id| matches!(scoped.roles[id], Role::Fn { .. }))
            .collect();
        let mut known: HashMap<usize, Option<Vec<usize>>> = HashMap::new();
        for &first in &fns {
            let mut waiting = vec![first];
            let mut open = std::collections::HashSet::from([first]);
            while let Some(&node) = waiting.last() {
                if known.contains_key(&node) {
                    waiting.pop();
                    continue;
                }
                match program.follow(node, &known) {
                    Ok(calls) => {
                        known.insert(node, calls);
                    }
                    Err(needed) if open.insert(needed) => waiting.push(needed),
                    // Each needs the other.
                    Err(_) => {
                        known.insert(node, None);
                    }
                }
                if program.visited > MOST_VISITED {
                    break;
                }
            }
        }
        lost = fns.iter().any(|f| !matches!(known.get(f), Some(Some(_))));
        for &f in &fns {
            let calls = known.remove(&f).flatten().unwrap_or_default();
            for &call in &calls {
                program.applied.entry(call).or_default().push(f);
            }
            program.calls.insert(f, calls);
            // The name of the innermost `let` in whose expression the `fn` stands.
            let mut at = f;
            while let Some(up) = program.parent[at] {
                if let Some(binding) = program.bound[at]
                    && scoped.roles[scoped.bindings[binding].form()].is_let()
                {
                    program.named[binding].push(f);
                    break;
                }
                at = up;
                program.visited += 1;
                if program.visited > MOST_VISITED {
                    break;
                }
            }
        }
        // RESET-05: a beat in what a cue lets begin anew.
        let mut hinted = vec![false; nodes.len()];
        for body in &renewed {
            if lost || program.visited > MOST_VISITED {
                break;
            }
            let inside = program.belonging(body);
            for &every in &everies {
                let Role::EveryWhen { condition, .. } = scoped.roles[every] else {
                    continue;
                };
                program.visited += 1;
                if hinted[every] || !inside.holds(every) {
                    continue;
                }
                let places = program.read_by(condition, &inside, false).0;
                if program.state_read(&places, &inside) {
                    hinted[every] = true;
                    found.push(("W-HINWEIS-13", nodes[every].line));
                } else {
                    // What may be state, where it is written wrong or nobody knows it.
                    unsure |= places
                        .iter()
                        .any(|&p| (p..scoped.ends[p]).any(|k| scoped.roles[k].may_be_state()));
                }
            }
        }
        // EVERY-15: a cue in the body of an `every-when`.
        for &every in &everies {
            if lost || program.visited > MOST_VISITED {
                break;
            }
            let Role::EveryWhen { body, .. } = &scoped.roles[every] else {
                continue;
            };
            let inside = program.belonging(body);
            for &reset in &resets {
                let Role::ResetWhen { condition, .. } = scoped.roles[reset] else {
                    continue;
                };
                program.visited += 1;
                if hinted[reset] || !inside.holds(reset) {
                    continue;
                }
                let (places, outer) = program.read_by(condition, &inside, false);
                if outer {
                    hinted[reset] = true;
                    found.push(("W-HINWEIS-14", nodes[reset].line));
                } else {
                    unsure |= program.read_by(condition, &inside, true).1;
                    // Whether the name of a record or a case is one from outside, no rule says.
                    if program.visited > MOST_VISITED {
                        break;
                    }
                    let mut of_places = places.iter().map(|&p| &scoped.roles[p..scoped.ends[p]]);
                    of_a_type |= of_places.any(|roles| roles.iter().any(Role::is_built));
                }
            }
        }
        if program.visited > MOST_VISITED {
            problem = Some(LARGE);
        }
        chained = program.chained;
    }
    // Where a `fn` goes to its calls in such a way, no rule says which body it belongs to: the
    // two hints are not given, and a program without an error stops as the model does.
    if lost {
        scoped.boxed.get_or_insert(FN_FLOW);
    }
    if chained {
        scoped.unstated.get_or_insert(FN_FINDINGS);
    }
    if let Some(problem) = problem {
        scoped.unstated.get_or_insert(problem);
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
