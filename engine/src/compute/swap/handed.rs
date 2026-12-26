//! Which functions arrive, as the model that judges the engine reads it, where the body of an `every-when` calls one: at
//! the head of a call, or where it hands a function to a form, an operator, a `fn` or a method that calls it (EVERY-25),
//! each under any name ([`crate::meant`]).
//! The model reads some of that otherwise than the rules (#837); what these say stands in [`super::called`], and where
//! the two differ, the engine stops.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use super::Side;
use super::forms::Version;
use crate::compute::instances::Types;
use crate::hints::value_place;
use crate::scope::{Role, Scoped};

/// How many expressions the engine looks at to follow the functions of a program, how many of them for one, and through
/// how many operators, each of which hands on what it gets.
pub(super) const MOST_VISITED: usize = 1 << 22;
pub(super) const MOST_FOR_ONE: usize = 1 << 12;
pub(super) const DEEPEST: usize = 200;

/// The reason to stop at more.
pub(super) const FOLLOWED: &str = "a function that is handed on further than the engine follows";

/// The number of [`Frames`] that stands for no call.
pub(super) const NONE: usize = 0;

/// An expression in an instance: its node, and the number of the calls around it.
type In = (usize, usize);

/// The calls in which the code runs.
pub(super) struct Frames {
    /// The number of those around, the call, and what the type variables stand for in what it calls.
    all: Vec<(usize, usize, Types)>,
    numbers: HashMap<(usize, usize), usize>,
}

impl Frames {
    /// These calls, the outermost first, and the number of all of them.
    pub(super) fn of(version: &Version<'_>, calls: &[usize]) -> (Frames, usize) {
        let mut out = Frames {
            all: vec![(NONE, 0, Types::default())],
            numbers: HashMap::new(),
        };
        let calls = calls
            .iter()
            .fold(NONE, |around, &call| out.within(version, around, call));
        (out, calls)
    }

    /// The number of this call within these.
    pub(super) fn within(&mut self, version: &Version<'_>, around: usize, call: usize) -> usize {
        if let Some(&number) = self.numbers.get(&(around, call)) {
            return number;
        }
        let types = version.types_at(call, self.types(around));
        self.all.push((around, call, types));
        self.numbers.insert((around, call), self.all.len() - 1);
        self.all.len() - 1
    }

    pub(super) fn types(&self, calls: usize) -> &Types {
        &self.all[calls].2
    }
}

/// Where the functions of a version go. What is asked once of a parameter is kept.
pub(super) struct Handed {
    /// Whether a function can have a name or go anywhere at all.
    any: bool,
    /// The binding of each parameter, and of each expression to which a `let` gives a name.
    bound: HashMap<usize, usize>,
    /// Of each binding the leaves of its uses.
    uses: Vec<Vec<usize>>,
    calls_it: RefCell<HashMap<usize, bool>>,
    gives_back: RefCell<HashMap<usize, bool>>,
    visited: Cell<usize>,
}

impl Handed {
    pub(super) fn of(scoped: &Scoped) -> Handed {
        let mut uses = vec![Vec::new(); scoped.bindings.len()];
        for used in &scoped.uses {
            uses[used.binding].push(used.node);
        }
        let bindings = scoped.bindings.iter().enumerate();
        let mut roles = scoped.roles.iter();
        Handed {
            any: roles.any(|role| matches!(role, Role::Fn { .. } | Role::Bare { .. })),
            bound: bindings.map(|(k, of)| (of.expression, k)).collect(),
            uses,
            calls_it: RefCell::default(),
            gives_back: RefCell::default(),
            visited: Cell::default(),
        }
    }

    fn visit(&self) -> Result<(), &'static str> {
        self.visited.set(self.visited.get() + 1);
        match self.visited.get() > MOST_VISITED {
            true => Err(FOLLOWED),
            false => Ok(()),
        }
    }
}

/// The parameters that a call gives an argument to, one for each method that it may run (IFACE-42).
struct Given {
    call: usize,
    params: Vec<usize>,
}

impl Version<'_> {
    /// Whether a function can arrive anywhere by a name.
    pub(super) fn hands_on(&self) -> bool {
        self.handed.any
    }

    /// The binding of the parameter at this leaf.
    pub(super) fn binding_of(&self, param: usize) -> Option<usize> {
        self.handed.bound.get(&param).copied()
    }

    /// The name that a `let` gives to the expression at this node.
    fn name_of(&self, node: usize) -> Option<usize> {
        let binding = *self.handed.bound.get(&node)?;
        self.origins.bound(binding).map(|_| binding)
    }

    /// Where the argument at this node goes, if the call is one of an operator, a `fn` or a method of the program.
    fn given_to(&self, node: usize) -> Option<Given> {
        let Side {
            tree,
            scoped,
            checked,
            ..
        } = self.side;
        let call = tree.parent(node)?;
        tree.children(call)[1..].binary_search(&node).ok()?;
        let given = checked.meant.given_to(tree, scoped, call, node);
        let params = given.into_iter().filter_map(|(function, k)| {
            let leaf = scoped.params_of(function).get(k)?;
            self.binding_of(*leaf)
        });
        let runs_any = !checked.meant.by(call).is_empty();
        runs_any.then(|| Given {
            call,
            params: params.collect(),
        })
    }

    /// The code that this call runs in these calls, or for which the bare name of an operator here stands: of a method
    /// that of the instance for the type there (IFACE-11).
    fn code_of(&self, frames: &mut Frames, node: usize, calls: usize) -> Option<usize> {
        let (tree, scoped) = (self.side.tree, self.side.scoped);
        let at = match scoped.roles[node] {
            Role::Apply(used) => scoped.function_behind(tree, used)?,
            _ => node,
        };
        let (Role::Call { defop, .. } | Role::Bare { defop, .. }) = scoped.roles[at] else {
            return Some(at);
        };
        let code = match scoped.defops[defop].method {
            Some(_) => {
                let within = frames.within(self, calls, at);
                scoped.method_at(defop, frames.types(within).of.first())?
            }
            None => defop,
        };
        Some(scoped.defops[code].node)
    }

    /// The places whose value this one gives, from the inside out: through a `let` and a `do`, and through each call
    /// that gives it back.
    fn way_of(&self, node: usize, deep: usize) -> Result<Vec<usize>, &'static str> {
        let (tree, scoped) = (self.side.tree, self.side.scoped);
        let mut places = vec![value_place(tree, scoped, node)];
        let mut at = 0;
        while let Some(&place) = places.get(at) {
            self.handed.visit()?;
            at += 1;
            if let Some(call) = self.given_back(place, deep)? {
                places.push(value_place(tree, scoped, call));
            }
        }
        Ok(places)
    }

    /// The call that gives back the argument at this node.
    fn given_back(&self, node: usize, deep: usize) -> Result<Option<usize>, &'static str> {
        let Some(Given { call, params }) = self.given_to(node) else {
            return Ok(None);
        };
        for param in params {
            if self.gives_back(param, deep + 1)? {
                return Ok(Some(call));
            }
        }
        Ok(None)
    }

    /// Whether the value of this parameter arrives at the end of the body.
    fn gives_back(&self, param: usize, deep: usize) -> Result<bool, &'static str> {
        if let Some(&known) = self.handed.gives_back.borrow().get(&param) {
            return Ok(known);
        }
        if deep > DEEPEST {
            return Err(FOLLOWED);
        }
        // An operator that calls itself on the way to the end gives nothing back.
        self.handed.gives_back.borrow_mut().insert(param, false);
        let form = self.side.scoped.bindings[param].form();
        let end = self.side.tree.children(form).last();
        let places = self.arrivals(param, deep)?;
        let gives = places.iter().any(|place| Some(place) == end);
        self.handed.gives_back.borrow_mut().insert(param, gives);
        Ok(gives)
    }

    /// Where the value of this name arrives, also by each name that a `let` gives it.
    fn arrivals(&self, binding: usize, deep: usize) -> Result<Vec<usize>, &'static str> {
        let (mut names, mut seen) = (vec![binding], HashSet::from([binding]));
        let mut places = Vec::new();
        while let Some(name) = names.pop() {
            for &used in &self.handed.uses[name] {
                for place in self.way_of(used, deep)? {
                    let further = self.name_of(place);
                    names.extend(further.filter(|&name| seen.insert(name)));
                    places.push(place);
                }
            }
        }
        Ok(places)
    }

    /// Whether something calls the function that arrives at this place.
    pub(super) fn is_called(&self, node: usize) -> Result<bool, &'static str> {
        let mut places = vec![node];
        let mut seen = HashSet::new();
        while let Some(node) = places.pop() {
            if !self.stays(node) {
                continue;
            }
            let Some(Given { params, .. }) = self.given_to(node) else {
                return Ok(true);
            };
            for param in params {
                if !seen.insert(param) {
                    continue;
                }
                if let Some(&known) = self.handed.calls_it.borrow().get(&param) {
                    if known {
                        return Ok(true);
                    }
                    continue;
                }
                places.extend(self.arrivals(param, 0)?);
            }
        }
        Ok(false)
    }

    /// Whether the body with this parameter calls the function that it gets.
    pub(super) fn calls_it(&self, param: usize) -> Result<bool, &'static str> {
        if let Some(&known) = self.handed.calls_it.borrow().get(&param) {
            return Ok(known);
        }
        let mut calls = false;
        for place in self.arrivals(param, 0)? {
            if self.is_called(place)? {
                calls = true;
                break;
            }
        }
        self.handed.calls_it.borrow_mut().insert(param, calls);
        Ok(calls)
    }

    /// Whether the value of this place does not go on from there without a call: under a name, out of a `let` or a `do`,
    /// at the end of an operator, a `fn` or a method, or as the default of a parameter.
    pub(super) fn stays(&self, node: usize) -> bool {
        let (tree, scoped) = (self.side.tree, self.side.scoped);
        let is_an_end = tree.parent(node).is_some_and(|up| {
            let is_a_function = matches!(scoped.roles[up], Role::Fn { .. } | Role::Defop(_));
            is_a_function && tree.children(up).last() == Some(&node)
        });
        self.name_of(node).is_none()
            && value_place(tree, scoped, node) == node
            && !is_an_end
            && !scoped.is_default(node)
    }

    /// The functions that the expression at this node gives in these calls, each by its code and the calls in which that
    /// lies.
    pub(super) fn functions_at(
        &self,
        frames: &mut Frames,
        of: In,
    ) -> Result<Vec<In>, &'static str> {
        let (tree, scoped) = (self.side.tree, self.side.scoped);
        let (mut out, mut todo, mut seen) = (Vec::new(), vec![of], HashSet::new());
        while let Some((node, calls)) = todo.pop() {
            self.handed.visit()?;
            // The model loses here what goes through one operator twice.
            if !seen.insert(node) {
                continue;
            }
            if let Some(binding) = self.origins.binding(node) {
                todo.extend(self.given_at(frames, binding, calls));
                continue;
            }
            match &scoped.roles[node] {
                Role::Fn { .. } => out.push((node, calls)),
                Role::Body { .. } => {
                    todo.push((*tree.children(node).last().expect("a body"), calls))
                }
                Role::Bare { .. } => {
                    let within = frames.within(self, calls, node);
                    let code = self.code_of(frames, node, calls);
                    out.extend(code.map(|code| (code, within)));
                }
                Role::Call { .. } | Role::Apply(_) => {
                    // What it gives back of its arguments, behind what the function gives itself.
                    for &arg in tree.children(node)[1..].iter().rev() {
                        if self.given_back(arg, 0)?.is_some() {
                            todo.push((arg, calls));
                        }
                    }
                    if let Some(code) = self.code_of(frames, node, calls) {
                        let within = match scoped.roles[code] {
                            Role::Fn { .. } => calls,
                            _ => frames.within(self, calls, node),
                        };
                        todo.push((*tree.children(code).last().expect("a body"), within));
                    }
                }
                _ => {}
            }
        }
        Ok(out)
    }

    /// What gives a name its value in these calls: what its `let` binds to it, or what the innermost call hands to the
    /// parameter.
    fn given_at(&self, frames: &mut Frames, binding: usize, calls: usize) -> Option<In> {
        if let Some(value) = self.origins.bound(binding) {
            return Some((value, calls));
        }
        let (tree, scoped) = (self.side.tree, self.side.scoped);
        let of = &scoped.bindings[binding];
        let &(around, call, _) = frames.all.get(calls).filter(|_| calls != NONE)?;
        if self.code_of(frames, call, around)? != of.form() {
            return None;
        }
        let k = scoped.params_of(of.form());
        let k = k.iter().position(|&leaf| leaf == of.expression)?;
        let written = match &scoped.roles[call] {
            Role::Call { args, .. } => args.get(k),
            Role::Apply(_) => tree.children(call)[1..].get(k),
            // No text calls the function whose bare name stands there.
            _ => return None,
        };
        match written.filter(|&&arg| !scoped.is_default(arg)) {
            Some(&arg) => Some((arg, around)),
            None => Some((self.default_of(of.form(), k)?, calls)),
        }
    }

    /// The default of this parameter of an operator.
    fn default_of(&self, function: usize, k: usize) -> Option<usize> {
        let scoped = self.side.scoped;
        match scoped.roles[function] {
            Role::Defop(defop) => scoped.defops[defop].defaults.get(k).copied().flatten(),
            _ => None,
        }
    }

    /// The defaults that this call of an operator leaves to parameters that the operator calls.
    pub(super) fn defaults_called(&self, call: usize) -> Result<Vec<usize>, &'static str> {
        let (tree, scoped) = (self.side.tree, self.side.scoped);
        let function = match scoped.roles[call] {
            Role::Call { defop, .. } if scoped.defops[defop].method.is_none() => defop,
            Role::Apply(used) => {
                let behind = scoped.function_behind(tree, used);
                match behind.map(|at| &scoped.roles[at]) {
                    Some(&Role::Bare { defop, .. }) if scoped.defops[defop].method.is_none() => {
                        defop
                    }
                    _ => return Ok(Vec::new()),
                }
            }
            _ => return Ok(Vec::new()),
        };
        let mut out = Vec::new();
        for (k, param) in scoped.defops[function].params.iter().enumerate() {
            let is_left = match &scoped.roles[call] {
                Role::Call { args, .. } => args.get(k).is_some_and(|&arg| scoped.is_default(arg)),
                _ => k >= tree.children(call).len() - 1,
            };
            let default = self
                .default_of(scoped.defops[function].node, k)
                .filter(|_| is_left);
            if let (Some(default), Some(param)) = (default, self.binding_of(*param))
                && self.calls_it(param)?
            {
                out.push(default);
            }
        }
        Ok(out)
    }
}
