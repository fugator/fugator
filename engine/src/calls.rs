//! The two hints on a cue where a body reaches into calls (RESET-05, EVERY-15): to what belongs
//! to a body belong the operators that it calls or names and the functions whose names it reads or that
//! it calls, with the names they bind; a parameter reads what the arguments of the calls in the body
//! read.
//!
//! Where the value of a `fn` goes another way to its calls than through names, parameters and
//! results, the model does not know which body it belongs to: in a program with both forms, of which one
//! belongs to such a `fn`, it gives neither hint and, without an error, no value (box `fn-flow`).
//!
//! Every body is looked at by itself, so the work is that of the bodies times the program; it is
//! counted, and too much of it stops the engine.
//!
//! The same way of a function says where its body computes: outside every GPU body or only in some
//! ([`Runs`]).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use crate::check::Ways;
use crate::collection::Operation;
use crate::hints::value_place;
use crate::meant::{self, Meant};
use crate::read::Tree;
use crate::scope::{Given, Role, Scoped, Target};

/// How many nodes the two hints visit for one program before the engine stops.
const MOST_VISITED: usize = 1 << 26;

/// The reason to stop at more.
pub(crate) const LARGE: &str = "more calls than the hints follow";

/// The box of the model where the value of a `fn` goes another way to its calls (63-transitions).
const FN_FLOW: &str = "fn-flow";

/// Where the functions of a program go, and what belongs to its bodies.
pub(crate) struct Program<'s, 'a> {
    tree: &'s Tree<'a>,
    scoped: &'s Scoped,
    /// Which functions each call runs.
    meant: Arc<Meant>,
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
    /// For each `defop` of [`Scoped::defops`], the calls by its own name and its bare names.
    met: Vec<Vec<usize>>,
    /// The nodes that bring something from elsewhere, once the calls of each `fn` are known.
    reaches: Vec<usize>,
    /// For each node the innermost part of a form, itself or one around it, that has an own bit of `entered?`: a branch, or
    /// the body of a `for-each`.
    parts: Vec<Option<usize>>,
    visited: usize,
}

/// What belongs to a body: whole expressions, none of them in another, each by its node with the end of what
/// stands in it.
#[derive(Default)]
pub(crate) struct Inside {
    roots: BTreeMap<usize, usize>,
}

impl Inside {
    /// The expression that the node lies in.
    fn top(&self, node: usize) -> Option<usize> {
        let (&root, &end) = self.roots.range(..=node).next_back()?;
        (node < end).then_some(root)
    }

    pub(crate) fn holds(&self, node: usize) -> bool {
        self.top(node).is_some()
    }

    /// Adds an expression that does not lie in another one.
    fn add(&mut self, root: usize, end: usize) {
        let within: Vec<usize> = self.roots.range(root..end).map(|(&root, _)| root).collect();
        for root in within {
            self.roots.remove(&root);
        }
        self.roots.insert(root, end);
    }

    /// Those of these nodes that lie inside.
    fn those_of<'n>(
        &self,
        nodes: &'n [usize],
    ) -> impl Iterator<Item = (usize, usize)> + use<'_, 'n> {
        self.roots.iter().flat_map(|(&root, &end)| {
            let from = nodes.partition_point(|&node| node < root);
            let nodes = nodes[from..].iter().take_while(move |&&node| node < end);
            nodes.map(move |&node| (root, node))
        })
    }
}

/// Where the functions of a program compute (GPU-80): what stands in the body of one has the place of each
/// call of it, and of each place where a value that stands for it goes with no call to see.
pub(crate) struct Runs<'s, 'a> {
    program: Program<'s, 'a>,
    /// Which calls lift an operator over a raster: that computes in a GPU body.
    lifted: HashSet<usize>,
    /// For each node whether it lies in a body that is written to compute on the GPU.
    written: Vec<bool>,
    /// For each node the innermost function around it.
    around: Vec<Option<usize>>,
    /// Where the names of methods lead.
    ways: Rc<Ways>,
    /// The places at which a call gets something that it may compute in a GPU body, only a hole says it (FIND-17).
    undecided: Rc<HashSet<usize>>,
    /// The functions that compute on the top level, too, each with the calls that lead there ([`Ways`]).
    on_top: HashSet<Run>,
}

/// A function, with the calls of the operators around the name of a method through which its type comes, from the
/// inside out: only these lead further from there.
type Run = (usize, Vec<usize>);

/// How many of them the engine follows.
const MOST_RUNS: usize = 1 << 14;

impl<'s, 'a> Runs<'s, 'a> {
    /// Looks at every function of the program, or says why the engine stops.
    pub(crate) fn new(
        tree: &'s Tree<'a>,
        scoped: &'s Scoped,
        meant: Arc<Meant>,
        ways: Rc<Ways>,
        lifted: HashSet<usize>,
        mut written: Vec<bool>,
        undecided: Rc<HashSet<usize>>,
    ) -> Result<Runs<'s, 'a>, &'static str> {
        // An operator that is not chosen yet may make a GPU body of what it gets (FIND-17).
        for (node, role) in scoped.roles.iter().enumerate() {
            if matches!(role, Role::Fn { .. }) && undecided.contains(&node) {
                written[node..scoped.ends[node]].fill(true);
            }
        }
        let is_a_function = |node: usize| match scoped.roles[node] {
            Role::Fn { .. } => true,
            Role::Defop(defop) => scoped.defops[defop].method.is_none(),
            _ => false,
        };
        let mut around: Vec<Option<usize>> = Vec::with_capacity(scoped.roles.len());
        for node in 0..scoped.roles.len() {
            // What is around a node comes before it.
            let up = tree.parent(node);
            around.push(up.and_then(|up| match is_a_function(up) {
                true => Some(up),
                false => around[up],
            }));
        }
        let mut runs = Runs {
            program: Program::new(tree, scoped, meant),
            lifted,
            written,
            around,
            ways,
            undecided,
            on_top: HashSet::new(),
        };
        let functions = (0..scoped.roles.len()).filter(|&node| is_a_function(node));
        let mut found: Vec<Run> = functions.map(|function| (function, Vec::new())).collect();
        let mut seen: HashSet<Run> = found.iter().cloned().collect();
        let mut todo = Vec::new();
        let mut inside: HashMap<Run, Vec<Run>> = HashMap::new();
        let mut places: HashMap<usize, Vec<Place>> = HashMap::new();
        let mut next = 0;
        while let Some(run) = found.get(next).cloned() {
            next += 1;
            let (function, calls) = &run;
            if !places.contains_key(function) {
                let of = runs.runs_from(*function);
                places.insert(*function, of);
            }
            // Of an operator whose call gives the type that one leads further.
            let by = calls
                .first()
                .filter(|&&call| runs.is_called_at(*function, call));
            for place in &places[function] {
                if runs.written[place.at] || by.is_some_and(|&by| by != place.by) {
                    continue;
                }
                let Some(around) = runs.around[place.at] else {
                    todo.push(run.clone());
                    continue;
                };
                let calls = match &place.calls[..] {
                    [] => calls[usize::from(by.is_some())..].to_vec(),
                    given => given.to_vec(),
                };
                let around = (around, calls);
                if seen.insert(around.clone()) {
                    found.push(around.clone());
                }
                inside.entry(around).or_default().push(run.clone());
            }
            if runs.program.is_large() || found.len() > scoped.roles.len() + MOST_RUNS {
                return Err(LARGE);
            }
        }
        while let Some(run) = todo.pop() {
            if !runs.on_top.contains(&run) {
                todo.extend(inside.remove(&run).into_iter().flatten());
                runs.on_top.insert(run);
            }
        }
        Ok(runs)
    }

    /// Whether what stands here computes on the top level, outside every GPU body (GPU-07).
    pub(crate) fn is_on_top(&self, node: usize) -> bool {
        let is_on_top = |function| self.on_top.contains(&(function, Vec::new()));
        !self.written[node] && self.around[node].is_none_or(is_on_top)
    }

    /// Whether this is a call of this operator, or its bare name.
    fn is_called_at(&self, function: usize, call: usize) -> bool {
        let scoped = self.program.scoped;
        match (&scoped.roles[function], &scoped.roles[call]) {
            (&Role::Defop(of), &(Role::Call { defop, .. } | Role::Bare { defop, .. })) => {
                of == defop
            }
            _ => false,
        }
    }

    /// Where the function at this node is called, but for the calls that lift it, and where a value that
    /// stands for it goes with no call to see (FN-05).
    pub(crate) fn places_of(&mut self, function: usize) -> Vec<usize> {
        let places = self.runs_from(function).into_iter();
        places.map(|place| place.at).collect()
    }

    fn runs_from(&mut self, function: usize) -> Vec<Place> {
        let scoped = self.program.scoped;
        let mut places = Vec::new();
        let values = match scoped.roles[function] {
            // A method is called by the name that its interface declares, and by the library where it mixes.
            Role::Defop(defop) if scoped.defops[defop].free => {
                let mut ways = self.ways.to(function);
                ways.retain(|(at, _)| !self.lifted.contains(at));
                let mut places = Vec::new();
                for (value, calls) in ways {
                    // The bare name goes to its calls, as any other value that stands for a function.
                    let at = match scoped.roles[value] {
                        Role::Bare { .. } => self.goes_to(value),
                        _ => vec![value],
                    };
                    places.extend(at.into_iter().map(|at| Place {
                        at,
                        by: value,
                        calls: calls.clone(),
                    }));
                }
                return places;
            }
            Role::Defop(defop) => {
                let met = self.program.met[defop].clone().into_iter();
                let (calls, names): (Vec<usize>, Vec<usize>) =
                    met.partition(|&node| matches!(scoped.roles[node], Role::Call { .. }));
                let calls = calls.into_iter().filter(|call| !self.lifted.contains(call));
                places.extend(calls.map(|at| Place::new(at, at)));
                names
            }
            _ => vec![function],
        };
        for value in values {
            let goes_to = self.goes_to(value).into_iter();
            places.extend(goes_to.map(|at| Place::new(at, value)));
        }
        places
    }

    /// The calls of the function that this value is, and each place where it goes anywhere else, but for one of which
    /// nobody knows whether it is called there (FIND-17).
    pub(crate) fn goes_to(&mut self, node: usize) -> Vec<usize> {
        let (mut places, mut others) = self.program.goes_to(node, &mut Vec::new());
        others.retain(|place| !self.undecided.contains(place));
        places.extend(others);
        places
    }

    pub(crate) fn is_large(&self) -> bool {
        self.program.is_large()
    }
}

/// A place where a function runs.
struct Place {
    at: usize,
    /// The call, or the value that stands for the function.
    by: usize,
    /// For a method the calls of the operators around that give its type.
    calls: Vec<usize>,
}

impl Place {
    fn new(at: usize, by: usize) -> Place {
        Place {
            at,
            by,
            calls: Vec::new(),
        }
    }
}

/// Whether this is a call of `retain`, also one that does not fit.
fn is_a_retain(role: &Role) -> bool {
    let of = match role {
        Role::Operation { of, .. } => of,
        Role::Miscalled {
            gives: Given::Of(of),
            ..
        } => of,
        _ => return false,
    };
    *of == Operation::Retain
}

impl<'s, 'a> Program<'s, 'a> {
    pub(crate) fn new(
        tree: &'s Tree<'a>,
        scoped: &'s Scoped,
        meant: Arc<Meant>,
    ) -> Program<'s, 'a> {
        let count = scoped.roles.len();
        let mut program = Program {
            tree,
            scoped,
            meant,
            bound: vec![None; count],
            used: vec![None; count],
            uses: vec![Vec::new(); scoped.bindings.len()],
            applied: HashMap::new(),
            calls: HashMap::new(),
            named: vec![Vec::new(); scoped.bindings.len()],
            met: vec![Vec::new(); scoped.defops.len()],
            reaches: Vec::new(),
            parts: Vec::new(),
            visited: 0,
        };
        for (node, role) in scoped.roles.iter().enumerate() {
            if let Role::Call { defop, .. } | Role::Bare { defop, .. } = *role {
                program.met[defop].push(node);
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

    pub(crate) fn is_large(&self) -> bool {
        self.visited > MOST_VISITED
    }

    /// The bindings that the value at `node` is given to: the name of a `let`, or the parameter whose argument it is,
    /// one for each method that the call may run.
    fn holders(&self, node: usize) -> Vec<usize> {
        if let Some(binding) = self.bound[node] {
            return vec![binding];
        }
        let Some(call) = self.tree.parent(node) else {
            return Vec::new();
        };
        let given = self.meant.given_to(self.tree, self.scoped, call, node);
        let params = given.into_iter().filter_map(|(function, number)| {
            let leaf = *self.scoped.params_of(function).get(number)?;
            self.bound[leaf]
        });
        params.collect()
    }

    /// The uses of these names.
    fn uses_of(&self, bindings: &[usize]) -> Vec<usize> {
        let uses = bindings.iter().flat_map(|&binding| &self.uses[binding]);
        uses.copied().collect()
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
                role if is_a_retain(role) => {
                    found.push(up);
                    continue;
                }
                _ => {}
            }
            let is_last = children.last() == Some(&at);
            let holders = self.holders(at);
            let further = if !holders.is_empty() {
                self.uses_of(&holders)
            } else if value_place(self.tree, self.scoped, at) != at {
                vec![value_place(self.tree, self.scoped, at)]
            } else {
                match &self.scoped.roles[up] {
                    Role::Fn { .. } if is_last => match known.get(&up) {
                        Some(Some(calls)) => calls.clone(),
                        Some(None) => return Ok(None),
                        None => return Err(up),
                    },
                    Role::Defop(_) if is_last => self.meant.calls_of(up).to_vec(),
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
    pub(crate) fn goes_to(
        &mut self,
        node: usize,
        around: &mut Vec<usize>,
    ) -> (Vec<usize>, Vec<usize>) {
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
                role if is_a_retain(role) => {
                    calls.push(up);
                    continue;
                }
                role => {
                    let holders = self.holders(at);
                    if !holders.is_empty() {
                        self.uses_of(&holders)
                    } else if value_place(self.tree, self.scoped, at) != at {
                        vec![value_place(self.tree, self.scoped, at)]
                    } else {
                        match role {
                            Role::Fn { .. } if is_last && !around.contains(&up) => {
                                // So deep in one another no program is that the engine follows.
                                self.visited += around.len() * self.scoped.roles.len();
                                let (given, lost) = self.goes_to(up, around);
                                others.extend(lost);
                                given
                            }
                            Role::Defop(_) if is_last => self.meant.calls_of(up).to_vec(),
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

    /// What belongs to the places, once each `fn` is followed ([`Program::follow_all`]).
    pub(crate) fn belonging(&mut self, places: &[usize]) -> Inside {
        let mut inside = Inside::default();
        let mut todo = places.to_vec();
        while let Some(root) = todo.pop() {
            self.visited += 1;
            if inside.holds(root) {
                continue;
            }
            let end = self.scoped.ends[root];
            let from = self.reaches.partition_point(|&node| node < root);
            let reaches = self.reaches[from..].iter().take_while(|&&node| node < end);
            for &node in reaches {
                self.visited += 1;
                // What is inside already brought what it reaches.
                if inside.holds(node) {
                    continue;
                }
                match self.scoped.roles[node] {
                    Role::Bare { defop, .. } => todo.push(self.scoped.defops[defop].node),
                    _ => {
                        todo.extend(self.applied.get(&node).into_iter().flatten());
                        todo.extend(self.meant.by(node));
                    }
                }
                if let Some(used) = self.used[node] {
                    todo.extend(&self.named[self.scoped.uses[used].binding]);
                }
            }
            inside.add(root, end);
        }
        inside
    }

    /// The nodes that bring something from elsewhere into what they belong to, in reading order.
    fn all_that_reach(&self) -> Vec<usize> {
        let reaches = |&node: &usize| {
            let is_named = |used: usize| !self.named[self.scoped.uses[used].binding].is_empty();
            matches!(self.scoped.roles[node], Role::Bare { .. })
                || self.applied.contains_key(&node)
                || !self.meant.by(node).is_empty()
                || self.used[node].is_some_and(is_named)
        };
        (0..self.scoped.roles.len()).filter(reaches).collect()
    }

    /// What an expression at this node reads: the places whose values it reads, itself or through
    /// names bound inside, and whether it reads a name bound elsewhere. A `prev` reads the cell of its name,
    /// not its value. What such a place binds itself gets its value there, or at the call of its `fn` that the
    /// expression reads, too.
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
                let form = self.scoped.bindings[used.binding].form();
                let is_bound_there = (place..self.scoped.ends[place]).contains(&form);
                if !inside.holds(form) {
                    outer = true;
                } else if !used.in_prev && !is_bound_there {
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
        let meant = self.meant.clone();
        let of = &self.scoped.bindings[binding];
        let (form, leaf) = (of.form(), of.reads);
        let (params, calls) = match &self.scoped.roles[form] {
            Role::Fn { params, .. } => {
                (params, self.calls.get(&form).map_or(&[][..], Vec::as_slice))
            }
            Role::Defop(defop) => (&self.scoped.defops[*defop].params, meant.calls_of(form)),
            Role::ForEach { .. } => return self.scoped.value_of(binding).into_iter().collect(),
            // It is a part of the state of its `states` (STATES-09), as a `prev` reads one: no value of now.
            Role::Group { .. } => return Vec::new(),
            Role::Line(_) => {
                let Role::States { events, .. } = &self.scoped.roles[leaf] else {
                    unreachable!("a line stands in a `states`");
                };
                return events.iter().copied().collect();
            }
            _ => return vec![leaf],
        };
        let Some(k) = params.iter().position(|&p| p == leaf) else {
            return Vec::new();
        };
        let calls = calls.iter().filter(|&&c| inside.holds(c));
        let args: Vec<usize> = calls.filter_map(|&c| self.arg_of(c, k, form)).collect();
        self.visited += args.len();
        args
    }

    /// What the functions that this call may run give; nothing where the text does not say which they are.
    pub(crate) fn given_by(&self, call: usize) -> Vec<usize> {
        let runs = self.meant.by(call).iter();
        let given = runs.filter_map(|&of| self.scoped.body_of(of).last());
        given.copied().collect()
    }

    /// The expressions that the value of this name may come from; none where nobody knows all of them.
    pub(crate) fn sources_of(&mut self, binding: usize) -> Option<Vec<usize>> {
        let scoped = self.scoped;
        let of = &scoped.bindings[binding];
        let (form, leaf) = (of.form(), of.reads);
        let (params, calls, defaults) = match &scoped.roles[form] {
            Role::Body { .. } | Role::Branch { .. } => return Some(vec![leaf]),
            Role::ForEach { .. } => return Some(vec![scoped.value_of(binding)?]),
            Role::Fn { params, .. } => {
                let (calls, others) = self.goes_to(form, &mut Vec::new());
                if !others.is_empty() {
                    return None;
                }
                (params, calls, Vec::new())
            }
            Role::Defop(defop) => {
                let defop = &scoped.defops[*defop];
                let defaults = defop.defaults.iter().flatten().copied().collect();
                (&defop.params, self.meant.calls_of(form).to_vec(), defaults)
            }
            // What an island or a `states` binds, its cells and its ports hold.
            _ => return None,
        };
        let number = params.iter().position(|&param| param == leaf)?;
        let args = calls
            .into_iter()
            .filter_map(|call| self.arg_of(call, number, form));
        let sources: Vec<usize> = args.chain(defaults).collect();
        (!sources.is_empty()).then_some(sources)
    }

    /// The argument that this call gives to the parameter of this number.
    fn arg_of(&self, call: usize, number: usize, function: usize) -> Option<usize> {
        if let Role::Operation { args, .. } = &self.scoped.roles[call] {
            return args.get(number).copied();
        }
        let args = &self.tree.children(call)[1..];
        let number_of = |arg| meant::number_of(self.tree, self.scoped, args, arg, function);
        let arg = (0..args.len()).find(|&arg| number_of(arg) == Some(number))?;
        Some(args[arg])
    }

    /// Whether `(entered?)` at `node`, or a call that reads it there, reads the bit of a context
    /// inside (ENTER-06, DEFOP-17).
    fn bit_inside(&mut self, node: usize, inside: &Inside) -> bool {
        let mut todo = vec![node];
        let mut seen = HashSet::new();
        while let Some(node) = todo.pop() {
            self.visited += 1;
            let top = inside.top(node).expect("the node is inside");
            if self.parts[node].is_some_and(|part| part > top) {
                return true;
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

    /// Whether a condition reads state that lies inside, itself or through a name (RESET-05); what the pattern of a group
    /// binds is a part of that of its `states` (STATES-09). A `prev` over a hole lays no cell (HOLE-04).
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
                    // That of a bare name has its state, whatever it counts to (FN-15).
                    Role::Apart(ref args) if self.tree.head(node) == Some("pulse-every") => {
                        let is_of_it = |&of: &usize| self.tree.is_of_a_bare_name(of);
                        (args.iter().any(is_of_it), false)
                    }
                    ref role => (role.cells() > 0 || self.is_of_a_state(node, inside), false),
                };
                if cell || bit && self.bit_inside(node, inside) {
                    return true;
                }
            }
        }
        false
    }

    /// Whether the node is a name that the pattern of a group binds in a `states` that lies inside.
    fn is_of_a_state(&self, node: usize, inside: &Inside) -> bool {
        self.used[node].is_some_and(|used| {
            let form = self.scoped.bindings[self.scoped.uses[used].binding].form();
            matches!(self.scoped.roles[form], Role::Group { .. }) && inside.holds(form)
        })
    }

    /// Whether the node is a part of the form around it that has an own bit of `entered?` (ENTER-01, ENTER-06,
    /// STEP-37).
    fn has_an_own_bit(&self, node: usize, form: usize) -> bool {
        match &self.scoped.roles[form] {
            Role::If {
                then, otherwise, ..
            } => node == *then || node == *otherwise && !self.tree.goes_on(node),
            Role::Branch { expression, .. } => node == *expression,
            Role::ForEach { body, .. } => body.contains(&node),
            // Each thing it comes to is a context of its own (STEP-37).
            Role::Sequence(_) => true,
            // What stands behind the condition of an `if` with too few or too many branches (FIND-09).
            Role::Apart(parts) => {
                self.tree.head(form) == Some("if") && parts.iter().skip(1).any(|&part| part == node)
            }
            _ => false,
        }
    }

    /// Finds the calls of each `fn`, each after those it needs, and what stands in the expressions of names. Gives
    /// those that go another way to their calls: such a one has none.
    pub(crate) fn follow_all(&mut self) -> Vec<usize> {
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
                    return Vec::new();
                }
            }
        }
        let mut lost = Vec::new();
        for (function, calls) in known {
            let Some(calls) = calls else {
                lost.push(function);
                continue;
            };
            for &call in &calls {
                self.applied.entry(call).or_default().push(function);
            }
            self.calls.insert(function, calls);
        }
        for &(function, binding) in &scoped.functions {
            self.named[binding].push(function);
        }
        self.reaches = self.all_that_reach();
        for node in 0..scoped.roles.len() {
            // A form comes before its parts.
            let around = self.tree.parent(node);
            let part = around
                .filter(|&form| self.has_an_own_bit(node, form))
                .map(|_| node);
            let part = part.or_else(|| self.parts[around?]);
            self.parts.push(part);
        }
        lost
    }
}

/// The two hints of a program.
#[derive(Default)]
pub(crate) struct Hints {
    /// Each with its line.
    pub(crate) found: BTreeSet<(&'static str, u32)>,
    /// The box of the model at a function that nobody follows.
    pub(crate) open: Option<&'static str>,
    /// Why the engine stops.
    pub(crate) unstated: Option<&'static str>,
}

/// Finds them, once it is known which functions each call runs.
pub(crate) fn hints(tree: &Tree<'_>, scoped: &Scoped, meant: Arc<Meant>) -> Hints {
    let nodes = tree.nodes();
    let line = |node: usize| nodes[node].line;
    let resets = scoped.all(|role| matches!(role, Role::ResetWhen { .. }));
    let everies = scoped.all(|role| matches!(role, Role::EveryWhen { .. }));
    // What each cue lets begin anew: the body of a `reset-when`, and each branch of an `xfade` that
    // says `:inactive :reset` (FADE-25).
    let mut renewed: Vec<(usize, &[usize])> = Vec::new();
    for (node, role) in scoped.roles.iter().enumerate() {
        match role {
            Role::ResetWhen { body, .. } => renewed.push((node, body)),
            Role::Fade {
                resets: true,
                branches,
                ..
            } => {
                for &branch in branches {
                    if let Role::Branch { expression, .. } = &scoped.roles[branch] {
                        renewed.push((branch, std::slice::from_ref(expression)));
                    }
                }
            }
            _ => {}
        }
    }
    if renewed.is_empty() || everies.is_empty() {
        return Hints::default();
    }
    let mut program = Program::new(tree, scoped, meant);
    let lost = program.follow_all();
    let of_the_lost = program.belonging(&lost);
    let mut places = renewed.iter().flat_map(|(_, body)| *body).chain(&everies);
    if places.any(|&place| of_the_lost.holds(place)) {
        return Hints {
            open: Some(FN_FLOW),
            ..Hints::default()
        };
    }
    // Each has its hints once in a line (FIND-06).
    let mut found = BTreeSet::new();
    // RESET-05: a beat in what a cue lets begin anew. What belongs to another such body says nothing more:
    // there is no state that only the inner one holds.
    let mut met = Inside::default();
    for (form, body) in renewed {
        if program.is_large() {
            break;
        }
        if met.holds(form) {
            continue;
        }
        let inside = program.belonging(body);
        for (_, every) in inside.those_of(&everies) {
            let Role::EveryWhen { condition, .. } = scoped.roles[every] else {
                unreachable!("an every-when");
            };
            program.visited += 1;
            let hint = ("W-HINWEIS-13", line(every));
            if program.is_large() || found.contains(&hint) {
                continue;
            }
            let places = program.read_by(condition, &inside).0;
            if program.reads_state(&places, &inside) {
                found.insert(hint);
            }
        }
        for (root, end) in inside.roots {
            if !met.holds(root) {
                met.add(root, end);
            }
        }
    }
    // EVERY-15: a cue in the body of an `every-when`, of those around it in one expression the innermost:
    // what comes from outside of the others comes from outside of that one.
    let mut beats: Vec<Option<usize>> = Vec::new();
    for node in 0..scoped.roles.len() {
        // A form comes before its parts.
        let form = tree.parent(node);
        let is_a_body = form.is_some_and(|form| {
            matches!(&scoped.roles[form], Role::EveryWhen { body, .. } if body.contains(&node))
        });
        beats.push(match is_a_body {
            true => Some(node),
            false => form.and_then(|form| beats[form]),
        });
    }
    let mut below: HashMap<usize, Vec<usize>> = HashMap::new();
    for &reset in &resets {
        if let Some(beat) = beats[reset] {
            below.entry(beat).or_default().push(reset);
        }
    }
    for &every in &everies {
        let Role::EveryWhen { body, .. } = &scoped.roles[every] else {
            unreachable!("an every-when");
        };
        if program.is_large() {
            break;
        }
        let inside = program.belonging(body);
        let mut cues = Vec::new();
        for (&root, &end) in &inside.roots {
            if body.contains(&root) {
                cues.extend(below.get(&root).into_iter().flatten());
                continue;
            }
            let from = resets.partition_point(|&reset| reset < root);
            for &reset in resets[from..].iter().take_while(|&&reset| reset < end) {
                program.visited += 1;
                if beats[reset].is_none_or(|beat| beat <= root || body.contains(&beat)) {
                    cues.push(reset);
                }
            }
        }
        for reset in cues {
            let Role::ResetWhen { condition, .. } = scoped.roles[reset] else {
                unreachable!("a reset-when");
            };
            program.visited += 1;
            let hint = ("W-HINWEIS-14", line(reset));
            if program.is_large() || found.contains(&hint) {
                continue;
            }
            if program.read_by(condition, &inside).1 {
                found.insert(hint);
            }
        }
    }
    Hints {
        found,
        open: None,
        unstated: program.is_large().then_some(LARGE),
    }
}
