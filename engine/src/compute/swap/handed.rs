//! Which functions arrive where the body of an `every-when` calls one: at the head of a call, or where it hands a
//! function to a form, an operator, a `fn` or a method that calls it (EVERY-25).
//!
//! The model that judges the engine reads three things otherwise than the rules (#837). It loses a function that goes
//! through one operator twice, and one that a pattern takes out of a value, as `(match o ((Some f) (f 1)))` does. And in
//! an operator over a type variable a method calls a function for it as soon as that of any instance does, and not only
//! that of the instance that the call takes (IFACE-11). So each question has two readings here, and where they give two
//! answers, the engine stops ([`super::slower::are_the_same_code`]).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use super::Side;
use super::forms::Version;
use super::slower::told_apart;
use crate::compute::instances::Types;
use crate::hints::value_place;
use crate::part::FAULT;
use crate::scope::{Declared, Role, Scoped};

/// How many expressions the engine looks at to follow the functions of a program, how many of them for one, and through
/// how many operators, each of which hands on what it gets.
const MOST_VISITED: usize = 1 << 22;
const MOST_FOR_ONE: usize = 1 << 12;
const DEEPEST: usize = 200;

/// The reason to stop at more.
const FOLLOWED: &str = "a function that is handed on further than the engine follows";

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
    calls_it: RefCell<HashMap<Asked, bool>>,
    gives_back: RefCell<HashMap<Asked, bool>>,
    visited: Cell<usize>,
    /// Whether something came that the model reads otherwise than the rules.
    pub(super) is_misread: Cell<bool>,
    /// Whether it is read as the rules say, and not as the model does.
    pub(super) by_rule: Cell<bool>,
}

/// A parameter, for which reading it is asked, and by which methods the types differ that the type variables around it
/// stand for.
type Asked = (usize, bool, Vec<Vec<usize>>);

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
            is_misread: Cell::default(),
            by_rule: Cell::default(),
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

/// The parameters that a call gives an argument to, one for each method that it may run, each with what the type
/// variables around it stand for.
struct Given {
    call: usize,
    params: Vec<(usize, Types)>,
}

/// Whether the type holds a type variable.
fn is_open(of: &Declared) -> bool {
    matches!(of, Declared::Variable(_)) || of.args().iter().any(is_open)
}

impl Version<'_> {
    /// Whether a function can arrive anywhere by a name.
    pub(super) fn hands_on(&self) -> bool {
        self.handed.any
    }

    /// The name that a `let` gives to the expression at this node.
    fn name_of(&self, node: usize) -> Option<usize> {
        let binding = *self.handed.bound.get(&node)?;
        self.origins.bound(binding).map(|_| binding)
    }

    /// Where the argument at this node goes, if the call is one of an operator or a method of the program, or of a `fn`
    /// that a `let` binds.
    fn given_to(&self, node: usize, around: &Types) -> Option<Given> {
        let (tree, scoped) = (self.side.tree, self.side.scoped);
        let call = tree.parent(node)?;
        let param = |params: &[usize], k: usize| {
            let leaf = params.get(k)?;
            self.handed.bound.get(leaf).copied()
        };
        let params = match &scoped.roles[call] {
            Role::Call { defop, args, .. } => {
                let k = args.iter().position(|&arg| arg == node)?;
                let within = match self.handed.by_rule.get() {
                    true => self.types_at(call, around),
                    false => Types::default(),
                };
                let called = match scoped.defops[*defop].method {
                    None => vec![*defop],
                    Some(_) => self.methods_at(call, *defop, &within),
                };
                let params = called
                    .into_iter()
                    .filter_map(|of| Some((param(&scoped.defops[of].params, k)?, within.clone())));
                params.collect()
            }
            Role::Apply(used) => {
                let binding = &scoped.bindings[scoped.uses[*used].binding];
                let Role::Fn { params, .. } = &scoped.roles[binding.expression] else {
                    return None;
                };
                let args = &tree.children(call)[1..];
                let k = args.iter().position(|&arg| arg == node)?;
                let param = param(params, k).into_iter();
                param.map(|param| (param, around.clone())).collect()
            }
            _ => return None,
        };
        Some(Given { call, params })
    }

    /// The methods that a call may run, in which the type variables stand for these: that of the instance for its type. In
    /// an operator over a type variable the model takes that of each instance.
    fn methods_at(&self, call: usize, method: usize, within: &Types) -> Vec<usize> {
        let (scoped, typed) = (self.side.scoped, &self.side.checked.typed);
        if self.handed.by_rule.get() {
            return scoped
                .method_at(method, within.of.first())
                .into_iter()
                .collect();
        }
        let of = typed.fixed.get(&call).and_then(|fixed| fixed.first());
        if of.is_some_and(is_open) {
            self.handed.is_misread.set(true);
        }
        match (of, scoped.defops[method].method) {
            (Some(Declared::Variable(_)), Some((interface, number))) => {
                let instances = scoped.interfaces[interface].instances.values();
                instances.filter_map(|methods| methods[number]).collect()
            }
            _ => scoped.method_at(method, of).into_iter().collect(),
        }
    }

    /// The places whose value this one gives, from the inside out: through a `let` and a `do`, and through each call
    /// that gives it back.
    fn way_of(&self, node: usize, around: &Types, deep: usize) -> Result<Vec<usize>, &'static str> {
        let (tree, scoped) = (self.side.tree, self.side.scoped);
        let mut places = vec![value_place(tree, scoped, node)];
        let mut at = 0;
        while let Some(&place) = places.get(at) {
            self.handed.visit()?;
            at += 1;
            if let Some(call) = self.given_back(place, around, deep)? {
                places.push(value_place(tree, scoped, call));
            }
        }
        Ok(places)
    }

    /// The call that gives back the argument at this node.
    fn given_back(
        &self,
        node: usize,
        around: &Types,
        deep: usize,
    ) -> Result<Option<usize>, &'static str> {
        let Some(Given { call, params }) = self.given_to(node, around) else {
            return Ok(None);
        };
        for (param, within) in params {
            if self.gives_back(param, &within, deep + 1)? {
                return Ok(Some(call));
            }
        }
        Ok(None)
    }

    /// Whether the value of this parameter arrives at the end of the body.
    fn gives_back(&self, param: usize, around: &Types, deep: usize) -> Result<bool, &'static str> {
        let asked = self.asked(param, around)?;
        if let Some(&known) = self.handed.gives_back.borrow().get(&asked) {
            return Ok(known);
        }
        if deep > DEEPEST {
            return Err(FOLLOWED);
        }
        // An operator that calls itself on the way to the end gives nothing back.
        let mut known = self.handed.gives_back.borrow_mut();
        known.insert(asked.clone(), false);
        drop(known);
        let form = self.side.scoped.bindings[param].form();
        let end = self.side.tree.children(form).last();
        let places = self.arrivals(param, around, deep)?;
        let gives = places.iter().any(|place| Some(place) == end);
        self.handed.gives_back.borrow_mut().insert(asked, gives);
        Ok(gives)
    }

    fn asked(&self, param: usize, around: &Types) -> Result<Asked, &'static str> {
        let types = told_apart(self.side.scoped, around)?;
        Ok((param, self.handed.by_rule.get(), types))
    }

    /// Where the value of this name arrives, also by each name that a `let` gives it.
    fn arrivals(
        &self,
        binding: usize,
        around: &Types,
        deep: usize,
    ) -> Result<Vec<usize>, &'static str> {
        let (mut names, mut seen) = (vec![binding], HashSet::from([binding]));
        let mut places = Vec::new();
        while let Some(name) = names.pop() {
            for &used in &self.handed.uses[name] {
                for place in self.way_of(used, around, deep)? {
                    let further = self.name_of(place);
                    names.extend(further.filter(|&name| seen.insert(name)));
                    places.push(place);
                }
            }
        }
        Ok(places)
    }

    /// Whether something calls the function that arrives at this place, around which the type variables stand for these.
    pub(super) fn is_called(&self, node: usize, around: &Types) -> Result<bool, &'static str> {
        let mut places = vec![(node, around.clone())];
        let mut seen = HashSet::new();
        while let Some((node, around)) = places.pop() {
            if !self.stays(node) {
                continue;
            }
            let Some(Given { params, .. }) = self.given_to(node, &around) else {
                return Ok(true);
            };
            for (param, within) in params {
                let asked = self.asked(param, &within)?;
                if !seen.insert(asked.clone()) {
                    continue;
                }
                if let Some(&known) = self.handed.calls_it.borrow().get(&asked) {
                    if known {
                        return Ok(true);
                    }
                    continue;
                }
                let further = self.arrivals(param, &within, 0)?.into_iter();
                places.extend(further.map(|place| (place, within.clone())));
            }
        }
        Ok(false)
    }

    /// Whether the body with this parameter calls the function that it gets.
    pub(super) fn calls_it(&self, param: usize, around: &Types) -> Result<bool, &'static str> {
        let asked = self.asked(param, around)?;
        if let Some(&known) = self.handed.calls_it.borrow().get(&asked) {
            return Ok(known);
        }
        let mut calls = false;
        for place in self.arrivals(param, around, 0)? {
            if self.is_called(place, around)? {
                calls = true;
                break;
            }
        }
        self.handed.calls_it.borrow_mut().insert(asked, calls);
        Ok(calls)
    }

    /// Whether the value of this place does not go on from there without a call: under a name, out of a `let` or a `do`,
    /// at the end of an operator, a `fn` or a method, or as the default of a parameter.
    fn stays(&self, node: usize) -> bool {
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
    /// lies. By the rules one that a pattern takes out of a value stands for that value: what makes it says which function
    /// is called.
    pub(super) fn functions_at(
        &self,
        frames: &mut Frames,
        (node, calls): In,
    ) -> Result<Vec<In>, &'static str> {
        let (tree, scoped) = (self.side.tree, self.side.scoped);
        let (mut out, mut seen) = (Vec::new(), HashSet::new());
        // Each with whether it is a value out of which a pattern takes the function.
        let mut todo = vec![(node, calls, false)];
        let by_rule = self.handed.by_rule.get();
        let mut visited = 0;
        while let Some((node, calls, is_opened)) = todo.pop() {
            self.handed.visit()?;
            visited += 1;
            if !seen.insert(node) {
                self.handed.is_misread.set(true);
                if !by_rule {
                    continue;
                }
                if visited > MOST_FOR_ONE {
                    return Err(FOLLOWED);
                }
            }
            if let Some(binding) = self.origins.binding(node) {
                if let Some((value, calls)) = self.given_at(frames, binding, calls) {
                    todo.push((value, calls, is_opened));
                } else if self.is_a_function_of_a_pattern(binding) {
                    self.handed.is_misread.set(true);
                    if by_rule {
                        todo.push((scoped.bindings[binding].reads, calls, true));
                    }
                } else if is_opened {
                    // Out of a value that a `fn` gets, for one: where that is made is not followed.
                    return Err(FAULT);
                }
                continue;
            }
            match &scoped.roles[node] {
                Role::Fn { .. } => out.push((node, calls)),
                Role::Body { .. } => {
                    let end = *tree.children(node).last().expect("a body");
                    todo.push((end, calls, is_opened));
                }
                &Role::Bare { defop, .. } => {
                    let within = frames.within(self, calls, node);
                    let code = match scoped.defops[defop].method {
                        Some(_) => scoped.method_at(defop, frames.types(within).of.first()),
                        None => Some(defop),
                    };
                    out.extend(code.map(|code| (scoped.defops[code].node, within)));
                }
                &Role::Call { defop, .. } if scoped.defops[defop].method.is_none() => {
                    let end = *scoped.defops[defop].body.last().expect("a body");
                    todo.push((end, frames.within(self, calls, node), is_opened));
                }
                _ if is_opened => out.push((node, calls)),
                role @ (Role::Call { .. } | Role::Apply(_)) => {
                    // What it gives back of its arguments, behind what a `fn` gives itself.
                    let around = frames.types(calls);
                    for &arg in tree.children(node)[1..].iter().rev() {
                        if self.given_back(arg, around, 0)?.is_some() {
                            todo.push((arg, calls, false));
                        }
                    }
                    if let Role::Apply(used) = role {
                        let binding = &scoped.bindings[scoped.uses[*used].binding];
                        if let Role::Fn { .. } = scoped.roles[binding.expression] {
                            let end = tree.children(binding.expression).last();
                            todo.push((*end.expect("a body"), calls, false));
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(out)
    }

    /// Whether a pattern binds this name, to a function or a value that holds one.
    fn is_a_function_of_a_pattern(&self, binding: usize) -> bool {
        let Side {
            scoped, checked, ..
        } = self.side;
        let leaf = scoped.bindings[binding].expression;
        let holds = checked.held.get(&leaf).is_some_and(|of| of.function);
        holds && matches!(scoped.roles[leaf], Role::Caught)
    }

    /// What gives a name its value in these calls: what its `let` binds to it, or what the innermost call hands to the
    /// parameter.
    fn given_at(&self, frames: &Frames, binding: usize, calls: usize) -> Option<In> {
        if let Some(value) = self.origins.bound(binding) {
            return Some((value, calls));
        }
        let scoped = self.side.scoped;
        let of = &scoped.bindings[binding];
        let Role::Defop(operator) = scoped.roles[of.form()] else {
            return None;
        };
        let &(around, call, _) = frames.all.get(calls).filter(|_| calls != NONE)?;
        let Role::Call { defop, args, .. } = &scoped.roles[call] else {
            return None;
        };
        let params = &scoped.defops[operator].params;
        let k = params.iter().position(|&leaf| leaf == of.expression)?;
        let arg = *args.get(k).filter(|_| *defop == operator)?;
        let calls = if scoped.is_default(arg) {
            calls
        } else {
            around
        };
        Some((arg, calls))
    }

    /// The defaults that this call of an operator leaves to parameters that the operator calls, in which the type variables
    /// stand for these.
    pub(super) fn defaults_called(
        &self,
        call: usize,
        around: &Types,
    ) -> Result<Vec<usize>, &'static str> {
        let scoped = self.side.scoped;
        let Role::Call { defop, args, .. } = &scoped.roles[call] else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        for (&arg, param) in args.iter().zip(&scoped.defops[*defop].params) {
            let param = self.handed.bound.get(param);
            if let Some(&param) = param.filter(|_| scoped.is_default(arg))
                && self.calls_it(param, &self.types_at(call, around))?
            {
                out.push(arg);
            }
        }
        Ok(out)
    }
}
