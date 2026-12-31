//! On which sides the program runs each function, on the CPU, in GPU bodies or on both (INCR-43): what is fixed work on the
//! GPU is not small on the CPU, and what comes to a parameter may be another thing on each side (INCR-28).

use std::collections::{HashMap, HashSet};

use super::Checker;
use super::elements::{Elements, NOTHING};
use super::types::Name;
use crate::calls::LARGE;
use crate::hints::Program;
use crate::meant::Meant;
use crate::read::Tree;
use crate::scope::{Hole, Role, Scoped};

/// How many functions, each once for what its names are worth and for its side, the engine follows before it stops.
const MOST_FOLLOWED: usize = 1 << 14;

/// A side on which something computes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Side {
    Cpu,
    Gpu,
}

/// The sides on which a function runs: whether on the CPU, and whether on the GPU.
type Runs = [bool; 2];

/// Where the parts of a program compute.
#[derive(Default)]
pub(crate) struct Sides {
    /// For each node whether it computes in a GPU body as the text writes it, or per texel, since the call there is lifted
    /// (GPU-05). Empty where nothing computes on the GPU: then there is nothing more to say.
    there: Vec<bool>,
    /// For each node the innermost function around it.
    around: Vec<Option<usize>>,
    /// For each function the sides on which the program runs it.
    runs: HashMap<usize, Runs>,
}

impl Sides {
    /// Whether this node computes on the GPU wherever the function around it runs.
    pub(crate) fn is_there(&self, node: usize) -> bool {
        self.there.get(node) == Some(&true)
    }

    /// The sides on which this node computes: as the text writes it, or where the function runs in whose body it stands.
    pub(crate) fn of(&self, node: usize) -> &'static [Side] {
        if self.is_there(node) {
            return &[Side::Gpu];
        }
        let around = self.around.get(node).copied().flatten();
        match around.map(|function| self.runs[&function]) {
            None | Some([true, false]) => &[Side::Cpu],
            Some([false, true]) => &[Side::Gpu],
            Some([true, true]) => &[Side::Cpu, Side::Gpu],
            Some([false, false]) => &[],
        }
    }

    /// For each side the functions that are named in some places on this side, and not in all, each with those places. One that
    /// gives the function a further name counts where that name stands.
    pub(crate) fn named_on(
        &self,
        tree: &Tree<'_>,
        scoped: &Scoped,
        meant: &Meant,
        named: &HashMap<usize, Vec<usize>>,
    ) -> [HashMap<usize, Vec<usize>>; 2] {
        let mut found = [HashMap::new(), HashMap::new()];
        if self.there.is_empty() {
            return found;
        }
        let program = Program::new(tree, scoped, meant);
        // What stands at the head of a call computes where that does.
        let sides_at = |name: usize| {
            let call = tree
                .parent(name)
                .filter(|&call| tree.children(call)[0] == name)
                .filter(|&call| matches!(scoped.roles[call], Role::Call { .. } | Role::Apply(_)));
            self.of(call.unwrap_or(name))
        };
        for (&function, places) in named {
            let sides: Vec<Vec<Side>> = (places.iter())
                .map(|&place| {
                    let names = program.names_behind(place);
                    match names.is_empty() {
                        true => sides_at(place).to_vec(),
                        false => names.into_iter().flat_map(sides_at).copied().collect(),
                    }
                })
                .collect();
            for (found, side) in found.iter_mut().zip([Side::Cpu, Side::Gpu]) {
                let here = places.iter().zip(&sides);
                let here = here.filter(|(_, sides)| sides.contains(&side));
                let here: Vec<usize> = here.map(|(&place, _)| place).collect();
                if !here.is_empty() && here.len() < places.len() {
                    found.insert(function, here);
                }
            }
        }
        found
    }
}

/// What may run a function.
enum Runner {
    /// This call.
    Call(usize),
    /// A form that gets it here, and that is no way to give it on.
    Form(usize),
    /// The library, which mixes with it here.
    Mixing(usize),
}

/// A function that runs, or none for what stands in none, with what its names are worth and with its side.
type Run = (Option<usize>, usize, Side);

impl Checker<'_, '_> {
    /// Finds the sides on which the program runs each function.
    pub(super) fn sides_of_functions(&mut self) -> Sides {
        if self.places.is_all_on_the_cpu() {
            return Sides::default();
        }
        let (tree, scoped) = (self.tree, self.scoped);
        let mut there = scoped.inside(&self.places.written.bodies);
        for &call in &self.places.written.lifted {
            there[call] = true;
        }
        let mut around: Vec<Option<usize>> = Vec::with_capacity(there.len());
        for node in 0..there.len() {
            // What is around a node comes before it.
            let up = tree.parent(node);
            around.push(up.and_then(|up| match is_one(tree, scoped, up) {
                true => Some(up),
                false => around[up],
            }));
        }
        let mut runners: HashMap<Option<usize>, Vec<Runner>> = HashMap::new();
        for node in 0..there.len() {
            let mut add = |runner: Runner| runners.entry(around[node]).or_default().push(runner);
            if scoped.mixes(tree, node) {
                add(Runner::Mixing(node));
            }
            match &scoped.roles[node] {
                Role::Call { .. } | Role::Apply(_) => add(Runner::Call(node)),
                role if gets_functions(tree, node, role) => {
                    let parts = tree.children(node).iter().copied();
                    parts
                        .filter(|&part| self.is_a_function(part))
                        .for_each(|part| add(Runner::Form(part)));
                }
                _ => {}
            }
        }
        let functions = (0..there.len()).filter(|&node| is_one(tree, scoped, node));
        let functions: Vec<usize> = functions.collect();
        let runs = HashMap::new();
        let sides = Sides {
            there,
            around,
            runs,
        };
        let mut walk = Walk {
            elements: Elements::new(self),
            sides,
            runners,
            seen: HashSet::new(),
        };
        walk.follow(vec![(None, NOTHING, Side::Cpu)]);
        for function in functions {
            walk.begin_with(function);
        }
        let is_large = walk.elements.is_large || walk.seen.len() > MOST_FOLLOWED;
        let sides = walk.sides;
        if is_large {
            self.unstated.get_or_insert(LARGE);
        }
        sides
    }

    /// Whether this expression is a function.
    pub(super) fn is_a_function(&self, node: usize) -> bool {
        self.of[node].is_some() && self.types.name(self.typ(node)) == Some(Name::Function)
    }

    /// For each function that a form gets, and that is neither written there nor a name, what those compute that come there.
    pub(super) fn bodies_given(&mut self) -> HashMap<usize, Vec<usize>> {
        let (tree, scoped) = (self.tree, self.scoped);
        let is_one = |&node: &usize| {
            let role = &scoped.roles[node];
            !matches!(role, Role::Fn { .. } | Role::Bare { .. } | Role::Name(_))
                && self.is_a_function(node)
                && (tree.parent(node)).is_some_and(|up| gets_functions(tree, up, &scoped.roles[up]))
        };
        let others: Vec<usize> = (0..scoped.roles.len()).filter(is_one).collect();
        if others.is_empty() {
            return HashMap::new();
        }
        let mut elements = Elements::new(self);
        let given = others.into_iter().map(|delegate| {
            let functions = elements.from(delegate, NOTHING).into_iter();
            let bodies = functions.flat_map(|function| elements.run_by(function, None, None));
            (delegate, bodies.map(|(body, _)| body).collect())
        });
        let given = given.collect();
        if elements.is_large {
            self.unstated.get_or_insert(LARGE);
        }
        given
    }
}

/// Whether this node is a `fn`, a `defop` or a method of an instance.
fn is_one(tree: &Tree<'_>, scoped: &Scoped, node: usize) -> bool {
    match scoped.roles[node] {
        Role::Fn { .. } => true,
        Role::Defop(defop) => scoped.defops[defop].free || tree.head(node) == Some("defop"),
        _ => false,
    }
}

/// Whether this is a form of the language or of the library that may run a function that stands in it: what only gives it on
/// does not, such as a `let`, or a record that holds it.
fn gets_functions(tree: &Tree<'_>, node: usize, role: &Role) -> bool {
    let is_none = match role {
        Role::Fn { .. } | Role::Defop(_) | Role::Record { .. } | Role::Case { .. } => true,
        Role::Branch { .. } | Role::Pattern { .. } | Role::Param => true,
        Role::Other | Role::Apart(_) | Role::Definition => true,
        Role::Hole { of, .. } => !matches!(of, Hole::Anything),
        _ => tree.head(node) == Some("let"),
    };
    !is_none && tree.call_of(node).is_some()
}

/// Follows the functions that run.
struct Walk<'c, 't, 'a> {
    elements: Elements<'c, 't, 'a>,
    sides: Sides,
    /// For each function what may run another one there.
    runners: HashMap<Option<usize>, Vec<Runner>>,
    seen: HashSet<Run>,
}

impl Walk<'_, '_, '_> {
    /// Notes the side of these functions and of those that they run: what is called there, also through a parameter, what a
    /// form gets that is no way to give it on, and what the library mixes with there, on the GPU where it mixes texel by texel
    /// (FADE-52).
    fn follow(&mut self, mut todo: Vec<Run>) {
        while let Some(run) = todo.pop() {
            if !self.seen.insert(run) {
                continue;
            }
            if self.elements.is_large || self.seen.len() > MOST_FOLLOWED {
                return;
            }
            let (around, worth, side) = run;
            if let Some(function) = around {
                self.sides.runs.entry(function).or_default()[usize::from(side == Side::Gpu)] = true;
            }
            let mut begun = Vec::new();
            for runner in self.runners.get(&around).into_iter().flatten() {
                let elements = &mut self.elements;
                let at = |node: usize| match self.sides.is_there(node) {
                    true => Side::Gpu,
                    false => side,
                };
                match *runner {
                    Runner::Call(call) => {
                        let called = elements.called_at(call, worth).into_iter();
                        begun.extend(called.map(|function| (function, Some(call), at(call))));
                    }
                    Runner::Form(part) => {
                        let given = elements.from(part, worth).into_iter();
                        begun.extend(given.map(|function| (function, None, at(part))));
                    }
                    Runner::Mixing(node) => {
                        let by_texel = elements.mixing_at(node, worth, true);
                        let others = elements.mixing_at(node, worth, false);
                        let others = others.difference(&by_texel);
                        begun.extend(others.map(|&function| (function, None, at(node))));
                        let by_texel = by_texel.into_iter();
                        begun.extend(by_texel.map(|function| (function, None, Side::Gpu)));
                    }
                }
            }
            for (function, call, side) in begun {
                let form = Some(self.elements.form_of(function));
                let bodies = self.elements.run_by(function, call, Some(worth));
                todo.extend(bodies.into_iter().map(|(_, worth)| (form, worth, side)));
            }
        }
    }

    /// Follows a function that nothing runs: where a call stands of which a hole leaves open whether it leads there (FIND-17),
    /// else as it is written.
    fn begin_with(&mut self, function: usize) {
        if self.sides.runs.contains_key(&function) {
            return;
        }
        self.sides.runs.insert(function, Runs::default());
        let mut sides = Runs::default();
        for call in self.elements.left_open_to(function) {
            let sides_there = self.computes_on(call);
            sides = [sides[0] | sides_there[0], sides[1] | sides_there[1]];
        }
        if sides == Runs::default() {
            sides = self.computes_on(function);
        }
        let bodies = self.elements.bodies_begun(function);
        for (side, _) in [Side::Cpu, Side::Gpu]
            .into_iter()
            .zip(sides)
            .filter(|of| of.1)
        {
            let begun = bodies.iter();
            self.follow(
                begun
                    .map(|&(_, worth)| (Some(function), worth, side))
                    .collect(),
            );
        }
    }

    /// The sides on which this node computes, as far as they are known by now.
    fn computes_on(&mut self, node: usize) -> Runs {
        if !self.sides.is_there(node)
            && let Some(function) = self.sides.around[node]
        {
            self.begin_with(function);
        }
        let sides = self.sides.of(node);
        [Side::Cpu, Side::Gpu].map(|side| sides.contains(&side))
    }
}
