//! The two hints on a cue where a body reaches into calls (RESET-05, EVERY-15): to what belongs
//! to a body belong the operators that it calls or names and the functions whose names it reads or that
//! it calls, with the names they bind; a parameter reads what the arguments of the calls in the body
//! read.
//!
//! Where the value of a `fn` goes another way to its calls than through names, parameters and
//! results, the model does not know which body it belongs to: in a program with both forms it
//! gives neither hint and, without an error, no value (box `fn-flow`).
//!
//! Every body is looked at by itself, so the work is that of the bodies times the program; it is
//! counted, and too much of it stops the engine.

use std::collections::{HashMap, HashSet};

use crate::collection::Operation;
use crate::hints::value_place;
use crate::read::Tree;
use crate::scope::{Role, Scoped, Target};

/// How many nodes the two hints visit for one program before the engine stops.
const MOST_VISITED: usize = 1 << 26;

/// The reason to stop at more.
pub(crate) const LARGE: &str = "more calls than the hints follow";

/// The box of the model where the value of a `fn` goes another way to its calls (63-transitions).
const FN_FLOW: &str = "fn-flow";

struct Program<'s, 'a> {
    tree: &'s Tree<'a>,
    scoped: &'s Scoped,
    /// For each leaf that binds a name, and for each expression that a `let` binds to one, the binding.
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
    /// The same with its bare names.
    met: Vec<Vec<usize>>,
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

/// Whether what stands here computes on the CPU: outside of every body, or in a `fn` or a `defop` that
/// something there calls or gets, other than what takes it to the GPU (GPU-05).
pub(crate) fn runs_on_the_cpu(tree: &Tree<'_>, scoped: &Scoped, node: usize) -> Result<bool, &'static str> {
    let mut program = Program::new(tree, scoped);
    let is_a_body = |&k: &usize| {
        let is_a_function = match scoped.roles[k] {
            Role::Fn { .. } => true,
            Role::Defop(defop) => !scoped.defops[defop].free,
            _ => false,
        };
        is_a_function || scoped.gpu_bodies.iter().any(|body| body.node == k)
    };
    let (mut todo, mut seen) = (vec![node], HashSet::new());
    while let Some(place) = todo.pop() {
        let mut around = std::iter::successors(tree.parent(place), |&k| tree.parent(k));
        let Some(body) = around.find(is_a_body) else {
            return Ok(true);
        };
        if !seen.insert(body) {
            continue;
        }
        let (mut places, mut functions) = (Vec::new(), Vec::new());
        match scoped.roles[body] {
            Role::Fn { .. } => functions.push(body),
            Role::Defop(defop) => {
                places.extend(&program.called[defop]);
                let is_bare = |&&k: &&usize| matches!(scoped.roles[k], Role::Bare { .. });
                functions.extend(program.met[defop].iter().filter(is_bare));
            }
            // The body of a loop over a pool has no name.
            _ => {}
        }
        for function in functions {
            let (calls, others) = program.goes_to(function, &mut Vec::new());
            places.extend(calls.into_iter().chain(others));
        }
        if program.is_large() {
            return Err(LARGE);
        }
        todo.extend(places.into_iter().filter(|place| !scoped.goes_to_the_gpu.contains(place)));
    }
    Ok(false)
}

impl<'s, 'a> Program<'s, 'a> {
    fn new(tree: &'s Tree<'a>, scoped: &'s Scoped) -> Program<'s, 'a> {
        let count = scoped.roles.len();
        let mut program = Program {
            tree,
            scoped,
            bound: vec![None; count],
            used: vec![None; count],
            uses: vec![Vec::new(); scoped.bindings.len()],
            applied: HashMap::new(),
            calls: HashMap::new(),
            named: vec![Vec::new(); scoped.bindings.len()],
            called: vec![Vec::new(); scoped.defops.len()],
            met: vec![Vec::new(); scoped.defops.len()],
            visited: 0,
        };
        for (node, role) in scoped.roles.iter().enumerate() {
            match *role {
                Role::Call { defop, .. } => {
                    program.called[defop].push(node);
                    program.met[defop].push(node);
                }
                Role::Bare { defop, .. } => program.met[defop].push(node),
                _ => {}
            }
        }
        for (binding, of) in scoped.bindings.iter().enumerate() {
            program.bound[of.expression] = Some(binding);
        }
        for (used, of) in scoped.uses.iter().enumerate() {
            program.used[of.node] = Some(used);
            program.uses[of.binding].push(of.node);
        }
        program
    }

    fn is_large(&self) -> bool {
        self.visited > MOST_VISITED
    }

    /// The binding that the value at `node` is given to: the name of a `let`, or the parameter whose argument it is.
    fn holder(&self, node: usize) -> Option<usize> {
        if self.bound[node].is_some() {
            return self.bound[node];
        }
        let call = self.tree.parent(node)?;
        let (params, args) = match &self.scoped.roles[call] {
            Role::Call { defop, args, .. } => (&self.scoped.defops[*defop].params, &args[..]),
            Role::Apply(used) => {
                let binding = &self.scoped.bindings[self.scoped.uses[*used].binding];
                match &self.scoped.roles[binding.expression] {
                    Role::Fn { params, .. } => (params, &self.tree.children(call)[1..]),
                    _ => return None,
                }
            }
            _ => return None,
        };
        let k = args.iter().position(|&arg| arg == node)?;
        self.bound[*params.get(k)?]
    }

    /// The calls of the `fn` at `node`: through the names a `let` binds to it, the parameters it is
    /// given to and the `let`, `do`, `fn` and `defop` whose result it is. None where it goes anywhere
    /// else, and where `known` lacks the calls of a `fn` it needs, that `fn`.
    fn follow(
        &mut self,
        node: usize,
        known: &HashMap<usize, Option<Vec<usize>>>,
    ) -> Result<Option<Vec<usize>>, usize> {
        let mut found = Vec::new();
        let mut todo = vec![node];
        let mut seen = HashSet::from([node]);
        while let Some(at) = todo.pop() {
            self.visited += 1;
            let Some(up) = self.tree.parent(at) else {
                return Ok(None);
            };
            let children = self.tree.children(up);
            match &self.scoped.roles[up] {
                Role::Apply(_) | Role::Call { .. } if children[0] == at => {
                    found.push(up);
                    continue;
                }
                // `retain` calls it with each element (FADE-42).
                Role::Operation {
                    of: Operation::Retain,
                    ..
                } => {
                    found.push(up);
                    continue;
                }
                _ => {}
            }
            let is_last = children.last() == Some(&at);
            let further = if let Some(binding) = self.holder(at) {
                self.uses[binding].clone()
            } else if value_place(self.tree, at) != at {
                vec![value_place(self.tree, at)]
            } else {
                match &self.scoped.roles[up] {
                    Role::Fn { .. } if is_last => match known.get(&up) {
                        Some(Some(calls)) => calls.clone(),
                        Some(None) => return Ok(None),
                        None => return Err(up),
                    },
                    Role::Defop(defop) if is_last => self.called[*defop].clone(),
                    _ => return Ok(None),
                }
            };
            todo.extend(further.into_iter().filter(|&next| seen.insert(next)));
        }
        Ok(Some(found))
    }

    /// Where a function that stands here goes: each call of it, through the names a `let` binds to it, the
    /// parameters it is given to and the `let`, `do`, `fn` and `defop` whose result it is; and each place at
    /// which it goes anywhere else. These `fn` are around, each the result of the next.
    fn goes_to(&mut self, node: usize, around: &mut Vec<usize>) -> (Vec<usize>, Vec<usize>) {
        let (mut calls, mut others) = (Vec::new(), Vec::new());
        let mut todo = vec![node];
        let mut seen = HashSet::from([node]);
        around.push(node);
        while let Some(at) = todo.pop().filter(|_| !self.is_large()) {
            self.visited += 1;
            let Some(up) = self.tree.parent(at) else {
                others.push(at);
                continue;
            };
            let children = self.tree.children(up);
            let is_last = children.last() == Some(&at);
            let further = match &self.scoped.roles[up] {
                Role::Apply(_) | Role::Call { .. } if children[0] == at => {
                    calls.push(up);
                    continue;
                }
                Role::Operation {
                    of: Operation::Retain,
                    ..
                } => {
                    calls.push(up);
                    continue;
                }
                role => {
                    if let Some(binding) = self.holder(at) {
                        self.uses[binding].clone()
                    } else if value_place(self.tree, at) != at {
                        vec![value_place(self.tree, at)]
                    } else {
                        match role {
                            Role::Fn { .. } if is_last && !around.contains(&up) => {
                                // So deep in one another no program is that the engine follows.
                                self.visited += around.len() * self.scoped.roles.len();
                                let (given, lost) = self.goes_to(up, around);
                                others.extend(lost);
                                given
                            }
                            Role::Defop(defop) if is_last => self.called[*defop].clone(),
                            _ => {
                                others.push(at);
                                continue;
                            }
                        }
                    }
                }
            };
            todo.extend(further.into_iter().filter(|&next| seen.insert(next)));
        }
        around.pop();
        (calls, others)
    }

    /// What belongs to the places.
    fn belonging(&mut self, places: &[usize]) -> Inside {
        let mut inside = vec![false; self.scoped.roles.len()];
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
                    Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                        todo.push(self.scoped.defops[defop].node);
                    }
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
        let mut top = vec![None; self.scoped.roles.len()];
        for root in roots {
            if top[root].is_none() {
                top[root..self.scoped.ends[root]].fill(Some(root));
            }
        }
        Inside { top }
    }

    /// What an expression at this node reads: the places whose values it reads, itself or through
    /// names bound inside, and whether it reads a name bound elsewhere. A `prev` reads the cell of its name,
    /// not its value.
    fn read_by(&mut self, node: usize, inside: &Inside) -> (Vec<usize>, bool) {
        let mut seen = HashSet::from([node]);
        let mut places = vec![node];
        let mut todo = vec![node];
        let mut outer = false;
        while let Some(place) = todo.pop() {
            for leaf in place..self.scoped.ends[place] {
                self.visited += 1;
                let Some(used) = self.used[leaf] else {
                    continue;
                };
                let used = &self.scoped.uses[used];
                if !inside.holds(self.scoped.bindings[used.binding].form()) {
                    outer = true;
                } else if !used.in_prev {
                    for value in self.values_of(used.binding, inside) {
                        if seen.insert(value) {
                            places.push(value);
                            todo.push(value);
                        }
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
                _ => self.tree.children(c).get(k + 1).copied(),
            })
            .collect();
        self.visited += args.len();
        args
    }

    /// Whether `(entered?)` at `node`, or a call that reads it there, reads the bit of a context
    /// inside (ENTER-06, DEFOP-17).
    fn bit_inside(&mut self, node: usize, inside: &Inside) -> bool {
        let mut todo = vec![node];
        let mut seen = HashSet::new();
        while let Some(node) = todo.pop() {
            let top = inside.top[node].expect("the node is inside");
            let mut at = node;
            while at != top {
                self.visited += 1;
                let up = self.tree.parent(at).expect("the top is above");
                if let Role::If {
                    then, otherwise, ..
                } = self.scoped.roles[up]
                    && (at == then || at == otherwise)
                {
                    return true;
                }
                if matches!(self.scoped.roles[up], Role::Branch { expression, .. } if at == expression)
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
                todo.extend(self.met[defop].iter().filter(|&&c| inside.holds(c)));
            }
            if self.visited > MOST_VISITED {
                break;
            }
        }
        false
    }

    /// Whether a condition reads state that lies inside, itself or through a name (RESET-05).
    fn reads_state(&mut self, places: &[usize], inside: &Inside) -> bool {
        for &place in places {
            for node in place..self.scoped.ends[place] {
                self.visited += 1;
                if self.visited > MOST_VISITED {
                    return false;
                }
                let (cell, bit) = match self.scoped.roles[node] {
                    Role::Prev { target, delay, .. } => match target {
                        Target::Name(used) if delay.is_none() => {
                            let binding = &self.scoped.bindings[self.scoped.uses[used].binding];
                            (inside.holds(binding.form()), false)
                        }
                        Target::Unsaid(_) => (false, false),
                        _ => (true, false),
                    },
                    Role::EveryWhen { .. } => (true, false),
                    Role::Entered { .. } => (false, true),
                    Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                        let of = &self.scoped.defops[defop];
                        (of.stateful, of.reads)
                    }
                    ref role => (role.cells() > 0, false),
                };
                if cell || bit && self.bit_inside(node, inside) {
                    return true;
                }
            }
        }
        false
    }

    /// Finds the calls of each `fn`, each after those it needs, and what stands in the expressions of names. No
    /// where one goes another way to its calls.
    fn follow_all(&mut self) -> bool {
        let scoped = self.scoped;
        let is_a_fn = |&node: &usize| matches!(scoped.roles[node], Role::Fn { .. });
        let mut known: HashMap<usize, Option<Vec<usize>>> = HashMap::new();
        for first in (0..scoped.roles.len()).filter(is_a_fn) {
            let mut waiting = vec![first];
            let mut open = HashSet::from([first]);
            while let Some(&node) = waiting.last() {
                if known.contains_key(&node) {
                    waiting.pop();
                    continue;
                }
                match self.follow(node, &known) {
                    Ok(calls) => {
                        known.insert(node, calls);
                    }
                    Err(needed) if open.insert(needed) => waiting.push(needed),
                    // Each needs the other.
                    Err(_) => {
                        known.insert(node, None);
                    }
                }
                if self.visited > MOST_VISITED {
                    return true;
                }
            }
        }
        for (function, calls) in known {
            let Some(calls) = calls else {
                return false;
            };
            for &call in &calls {
                self.applied.entry(call).or_default().push(function);
            }
            self.calls.insert(function, calls);
        }
        for &(function, binding) in &scoped.functions {
            self.named[binding].push(function);
        }
        true
    }
}

/// Adds the two hints to the findings of a program.
pub(crate) fn add(tree: &Tree<'_>, scoped: &mut Scoped) {
    let nodes = tree.nodes();
    let line = |node: usize| nodes[node].line;
    let resets = scoped.all(|role| matches!(role, Role::ResetWhen { .. }));
    let everies = scoped.all(|role| matches!(role, Role::EveryWhen { .. }));
    // What each cue lets begin anew: the body of a `reset-when`, and each branch of an `xfade` that
    // says `:inactive :reset` (FADE-25).
    let mut renewed: Vec<&[usize]> = Vec::new();
    for role in &scoped.roles {
        match role {
            Role::ResetWhen { body, .. } => renewed.push(body),
            Role::Fade {
                resets: true,
                branches,
                ..
            } => {
                for &branch in branches {
                    if let Role::Branch { expression, .. } = &scoped.roles[branch] {
                        renewed.push(std::slice::from_ref(expression));
                    }
                }
            }
            _ => {}
        }
    }
    if renewed.is_empty() || everies.is_empty() {
        return;
    }
    let mut program = Program::new(tree, scoped);
    if !program.follow_all() {
        return scoped.open(FN_FLOW);
    }
    // Each has its hints once in a line (FIND-06).
    let mut found = HashSet::new();
    // RESET-05: a beat in what a cue lets begin anew.
    for body in &renewed {
        let inside = program.belonging(body);
        for &every in &everies {
            let Role::EveryWhen { condition, .. } = scoped.roles[every] else {
                continue;
            };
            program.visited += 1;
            let hint = ("W-HINWEIS-13", line(every));
            if program.is_large() || found.contains(&hint) || !inside.holds(every) {
                continue;
            }
            let places = program.read_by(condition, &inside).0;
            if program.reads_state(&places, &inside) {
                found.insert(hint);
            }
        }
    }
    // EVERY-15: a cue in the body of an `every-when`.
    for &every in &everies {
        let Role::EveryWhen { body, .. } = &scoped.roles[every] else {
            continue;
        };
        if resets.is_empty() || program.is_large() {
            break;
        }
        let inside = program.belonging(body);
        for &reset in &resets {
            let Role::ResetWhen { condition, .. } = scoped.roles[reset] else {
                continue;
            };
            program.visited += 1;
            let hint = ("W-HINWEIS-14", line(reset));
            if program.is_large() || found.contains(&hint) || !inside.holds(reset) {
                continue;
            }
            if program.read_by(condition, &inside).1 {
                found.insert(hint);
            }
        }
    }
    if program.is_large() {
        scoped.unstated.get_or_insert(LARGE);
    }
    for (code, line) in found {
        scoped.found(code, line);
    }
}
