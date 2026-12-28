//! What can fail, what has no value then, and what there is to find on it (FAIL-34, FAIL-37 to FAIL-41, FAIL-43).
//!
//! A call can fail where its operator can, or a part that it runs. From there two things go over the text. What can
//! fail, or lack, goes from the inside out up to the `catch` around it, and from a part to each place that runs or
//! reads it ([`Program::spread`]). A value that is missing goes on to what needs it ([`Program::way_on`]): from an
//! expression to the form around it, from a name to its uses, from a function to its calls; and on that way lies what
//! stays as it was: a cell, an effect, a port ([`Program::what_stays`]).
//!
//! At some places the model says something else than its rules (#752). The engine stops where a hint hangs on one.

use std::collections::{BTreeSet, HashMap, HashSet};

use super::Checker;
use super::loose::Loose;
use crate::calls::{self, LARGE};
use crate::desk;
use crate::device::Ports;
use crate::effect::Goal;
use crate::hints;
use crate::leaf;
use crate::library::Generic;
use crate::part::FAULT;
use crate::read::{Tree, is_of_a_try};
use crate::scope::{Given, Hole, KERN_FORMS, Role, Scoped, Sets, Target, What};
use crate::timeline::{Timeline, Track};

/// What stays as it was, one bit for each kind: a cell, an effect or a port, and a `send` to a port for events.
type Stays = u8;
const CELL: Stays = 1;
const EFFECT: Stays = 2;
const EVENTS: Stays = 4;
/// The model says that something stays here, against the rules.
const WRONG: Stays = 8;

/// A place on the way of a value that is missing.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Place {
    /// An expression, by its node.
    Node(usize),
    /// A name, by its binding.
    Name(usize),
}

/// How far that way goes.
#[derive(Clone, Copy)]
struct Reach {
    /// To what does not run without the value (FAIL-06).
    resting: bool,
    /// From the end of an operator to its calls.
    outward: bool,
    /// Where the value itself would go: into the parameters of an operator and the names of a pattern.
    into: bool,
}

/// Where a call fails, its operator does: each call has its own hint.
const AT_A_CALL: Reach = Reach {
    resting: true,
    outward: false,
    into: false,
};
/// The sizes of two rasters are no failure of the call around.
const AT_SIZES: Reach = Reach {
    outward: true,
    ..AT_A_CALL
};
/// What a `try` gives instead goes where its value goes.
const OF_A_TRY: Reach = Reach {
    resting: false,
    outward: true,
    into: true,
};

/// The parts from which something comes to other places: for each its places.
type From = HashMap<usize, Vec<usize>>;

struct Program<'c, 't, 'a> {
    checker: &'c Checker<'t, 'a>,
    names: hints::Program<'c, 'a>,
    calls: calls::Program<'t, 'a>,
    /// For each binding the leaves that need its value in this tick.
    uses: Vec<Vec<usize>>,
    /// The names that a form binds.
    bound: HashMap<usize, Vec<usize>>,
    /// For each node the innermost `fn` around it.
    functions: Vec<Option<usize>>,
    /// The sequence of each of its steps.
    sequences: HashMap<usize, usize>,
    /// For each track of a `Timeline` the forms that name it (LINE-09).
    tracks: HashMap<usize, Vec<usize>>,
    /// What stays where an expression has no value, and what stays where a form lacks one of its parts.
    of_a_value: HashMap<usize, Stays>,
    of_a_form: HashMap<usize, Stays>,
    /// Both in the order of the text.
    staying: Vec<(usize, Stays)>,
    /// Something that can have no value is handed to an operator that the name of a definition like a hole means only
    /// for the model.
    is_handed_on: bool,
}

impl Checker<'_, '_> {
    /// The hints on what can fail (FAIL-37 to FAIL-41), and what a lamp falls back to although it can (FAIL-43).
    pub(super) fn what_may_fail(&mut self) {
        let is_met = |role: &Role| matches!(role, Role::Catch(_)) || fails(role);
        let sizes = self.sizes_that_may_differ();
        let are_loose = !sizes.calls.is_empty() || sizes.is_misread;
        let devices = self.scoped.outside.sources.devices.iter();
        let lamps = devices.flat_map(|of| of.values_of_chains(self.tree));
        let lamps: Vec<usize> = lamps.map(|(_, value)| value).collect();
        if !are_loose && lamps.is_empty() && !self.scoped.roles.iter().any(is_met) {
            return;
        }
        let mut program = Program::new(self);
        program.what_stays();
        let mut found = BTreeSet::new();
        let mut is_wrong = program.stops_nothing(&mut found);
        is_wrong |= program.catches_nothing(&sizes, &mut found);
        is_wrong |= program.keeps_something(&sizes, &mut found);
        is_wrong |= program.gives_another_value(&mut found);
        is_wrong |= program.falls_back_to_what_fails(&lamps, &mut found);
        is_wrong |= program.is_handed_on;
        let is_large = program.calls.is_large() || sizes.is_large;
        if is_wrong || sizes.is_misread {
            self.unstated.get_or_insert(FAULT);
        }
        if is_large {
            self.unstated.get_or_insert(LARGE);
        }
        for (code, node) in found {
            match self.is_in_a_second_head(node) {
                true => {
                    self.unstated.get_or_insert(FAULT);
                }
                false => self.found_there(code, self.line(node)),
            }
        }
    }

    /// Whether it stands in an `:init` of an island whose name an island before it has, too ([`Outside::is_a_second_one`]).
    ///
    /// [`Outside::is_a_second_one`]: crate::port::Outside::is_a_second_one
    fn is_in_a_second_head(&self, node: usize) -> bool {
        let (outside, ends) = (&self.scoped.outside, &self.scoped.ends);
        let mut islands = outside.islands.iter().enumerate();
        islands.any(|(k, island)| {
            let is_in_it = |init: usize| (init..ends[init]).contains(&node);
            island.inits().any(is_in_it) && outside.is_a_second_one(k)
        })
    }
}

/// Whether it is a `raise` or an operator with `!` (FAIL-34), also one that is not called as it must be.
pub(super) fn fails(role: &Role) -> bool {
    let (Role::Generic { of, .. }
    | Role::Miscalled {
        gives: Given::Generic(of),
        ..
    }) = role
    else {
        return false;
    };
    *of == Generic::Raise || of.that_fails().is_some()
}

/// For each track of a `Timeline` the forms that name it, whether or not they can read it.
fn tracks_read(tree: &Tree<'_>, scoped: &Scoped) -> HashMap<usize, Vec<usize>> {
    let timelines = &scoped.outside.timelines;
    let tracks = timelines
        .iter()
        .flat_map(|of| of.tracks.iter().map(move |track| (of, track)));
    let readers = scoped.all(|role| matches!(role, Role::Reads(_)));
    let readers = readers.into_iter();
    let readers = readers.filter_map(|node| Some((tree.text(*tree.children(node).get(1)?), node)));
    let readers: Vec<(String, usize)> = readers.collect();
    let named = |(of, track): (&Timeline, &Track)| {
        let name = format!("{}.{}", of.name, track.name);
        let readers = readers.iter().filter(|(text, _)| *text == name);
        (track.node, readers.map(|&(_, node)| node).collect())
    };
    tracks.map(named).collect()
}

/// Whether it is a call, of whatever.
fn is_a_call(role: &Role) -> bool {
    !matches!(
        role,
        Role::Other
            | Role::Apart(_)
            | Role::Definition
            | Role::Defop(_)
            | Role::Branch { .. }
            | Role::Pattern { .. }
            | Role::Group { .. }
            | Role::Line(_)
    )
}

impl<'c, 't, 'a> Program<'c, 't, 'a> {
    fn new(checker: &'c Checker<'t, 'a>) -> Self {
        let (tree, scoped) = (checker.tree, checker.scoped);
        let mut uses = vec![Vec::new(); scoped.bindings.len()];
        for of in scoped.uses.iter().filter(|of| !of.in_prev) {
            uses[of.binding].push(of.node);
        }
        let mut bound: HashMap<usize, Vec<usize>> = HashMap::new();
        for (binding, of) in scoped.bindings.iter().enumerate() {
            bound.entry(of.form()).or_default().push(binding);
        }
        let mut functions: Vec<Option<usize>> = Vec::with_capacity(scoped.roles.len());
        for node in 0..scoped.roles.len() {
            // What is around a node comes before it.
            let up = tree.parent(node);
            functions.push(up.and_then(|up| match scoped.roles[up] {
                Role::Fn { .. } => Some(up),
                _ => functions[up],
            }));
        }
        let sequences = scoped.sequences.all.iter();
        let sequences = sequences.flat_map(|of| of.steps.iter().map(|&(step, _)| (step, of.node)));
        Program {
            checker,
            names: hints::Program::new(tree, scoped, &checker.meant),
            calls: calls::Program::new(tree, scoped, checker.meant.clone()),
            uses,
            bound,
            functions,
            sequences: sequences.collect(),
            tracks: tracks_read(tree, scoped),
            of_a_value: HashMap::new(),
            of_a_form: HashMap::new(),
            staying: Vec::new(),
            is_handed_on: false,
        }
    }

    /// Finds what stays as it was: a cell without a new value (FAIL-07), the state in a call that does not run
    /// (FAIL-03), an effect (EFFECT-12) and a port (FAIL-08).
    fn what_stays(&mut self) {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let (mut values, mut forms) = (Vec::new(), Vec::new());
        let acting = scoped.reaching(|node, _| scoped.acts_at(tree, node));
        for (node, role) in scoped.roles.iter().enumerate() {
            if role.cells() > 0 {
                forms.push((node, CELL));
            }
            match role {
                Role::Prev { target, delay, .. } => {
                    let source = self.source_of_a_cell(*target);
                    // The model does not follow a name to the cell of a `readback`.
                    let is_missed = delay.is_some() && matches!(target, Target::Name(_));
                    values.extend(
                        source.map(|(of, stays)| (of, if is_missed { WRONG } else { stays })),
                    );
                }
                Role::EveryWhen { body, .. } => values.extend(body.last().map(|&of| (of, CELL))),
                Role::Call { defop, .. } => {
                    if scoped.defops[*defop].stateful {
                        forms.push((node, CELL));
                    }
                    if acting[*defop] {
                        forms.push((node, EFFECT));
                    }
                }
                _ => {}
            }
        }
        let outside = &scoped.outside;
        for node in scoped.acts() {
            let is_an_event = matches!(
                scoped.roles[node],
                Role::Send { goal: Goal::Own(of), .. } if outside.outputs[of].events
            );
            forms.push((node, if is_an_event { EVENTS } else { EFFECT }));
        }
        let islands = outside.islands.iter();
        let entries = islands.flat_map(|island| island.inputs.iter().chain(&island.outputs));
        let mut ports: Vec<usize> = entries.map(|entry| entry.node).collect();
        ports.extend(outside.sources.controls.iter().map(|of| of.node));
        for device in &outside.sources.devices {
            let brings_some = device.file.is_some() || !device.kind.brings().is_empty();
            ports.extend(brings_some.then_some(device.node));
            // Where a lamp has nothing to fall back to, that is an error by itself (FAIL-43).
            let is_a_port = device.kind.ports != Ports::Lamps;
            let entries = device.entries.iter().flatten().filter(|_| is_a_port);
            ports.extend(entries.map(|entry| entry.node));
        }
        ports.extend(outside.stored.all.iter().map(|of| of.node));
        // What a cue brings a Control to, and what a `Send` sends (CUE-62, CUE-64).
        ports.extend(outside.sources.board.pairs().map(|(_, value)| value));
        ports.extend(
            outside
                .sources
                .board
                .actions()
                .filter_map(|of| match of.what {
                    desk::What::Send { value, .. } => Some(value),
                    _ => None,
                }),
        );
        values.extend(ports.into_iter().map(|node| (node, EFFECT)));
        // Where a sequence waits or asks, its place stays (STEP-30).
        for sequence in &scoped.sequences.all {
            let steps = sequence.steps.iter();
            let waiting = steps.filter(|(_, what)| matches!(what, What::Waits | What::Asked));
            values.extend(waiting.map(|&(step, _)| (step, CELL)));
        }
        for (all, by_node) in [
            (&values, &mut self.of_a_value),
            (&forms, &mut self.of_a_form),
        ] {
            for &(node, stays) in all {
                *by_node.entry(node).or_default() |= stays;
            }
        }
        // The cell of a `readback` lies where it stands (GPU-54), also where it looks back at a name.
        let of_a_name = scoped.uses.iter().filter(|of| of.in_prev);
        let of_a_name = of_a_name.filter(|of| {
            let around = tree.parent(of.node).map(|form| &scoped.roles[form]);
            matches!(around, Some(Role::Prev { delay: Some(_), .. }))
        });
        let of_a_name = of_a_name.map(|of| (of.node, CELL));
        self.staying = values.into_iter().chain(forms).chain(of_a_name).collect();
        self.staying.sort_unstable();
    }

    /// The expression whose value goes into the cell of a `prev`. That of a parameter of an operator is state of the
    /// operator, and that of a `fn` is `E-REIN-01`.
    fn source_of_a_cell(&self, target: Target) -> Option<(usize, Stays)> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let used = match target {
            Target::Expression(of) => return Some((of, CELL)),
            // The model gives one over a hole a cell, against HOLE-04.
            Target::Unsaid(of) => {
                let is_a_hole = tree.leaf(of).map(leaf::kind) == Some(leaf::Kind::Blank);
                return is_a_hole.then_some((of, WRONG));
            }
            Target::Name(used) => used,
        };
        let binding = scoped.uses[used].binding;
        let of = &scoped.bindings[binding];
        // The model takes another expression for the source, that at the same place in what lies around.
        let wrong = |form: usize, number: usize| Some((*tree.children(form).get(number)?, WRONG));
        match &scoped.roles[of.form()] {
            Role::Body { .. } => Some((of.expression, CELL)),
            Role::Branch { value, .. } => Some((*value, CELL)),
            Role::ForEach { pairs, .. } => match scoped.value_of(binding) {
                Some(collection) => Some((collection, CELL)),
                None => wrong(*tree.children(of.form()).get(1)?, 2 * pairs.len() + 1),
            },
            Role::Defop(_) => None,
            _ => match tree.parent(of.form()) {
                Some(around) => wrong(around, 1),
                None => Some((*tree.tops().get(1)?, WRONG)),
            },
        }
    }

    /// Where a value that is missing goes on from a place, and what stays there.
    fn way_on(&mut self, place: Place, reach: Reach) -> (Vec<Place>, Stays) {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let node = match place {
            Place::Node(node) => node,
            Place::Name(binding) => return (self.needing(binding), 0),
        };
        let mut stays = self.of_a_value.get(&node).copied().unwrap_or_default();
        if let Some(&binding) = self.names.names.get(&node) {
            return (vec![Place::Name(binding)], stays);
        }
        let Some(form) = tree.parent(node) else {
            return (Vec::new(), stays); // Nobody needs the value of `main` (TICK-01).
        };
        let is_an_argument = tree.children(form).first() != Some(&node);
        // What comes there may need no value from it (FIND-17); the model goes on from a method that two interfaces have.
        if self.checker.meant.is_not_chosen(form) {
            let called = self.called_at(form).map(|of| &scoped.roles[of]);
            let is_a_method =
                |role: &Role| matches!(role, Role::Hole { of, .. } if *of == Hole::Method);
            self.is_handed_on |= is_an_argument && called.is_some_and(is_a_method);
            return (Vec::new(), stays);
        }
        let of_the_form = self.of_a_form.get(&form).copied().unwrap_or_default();
        let on = |form: usize| vec![Place::Node(form)];
        let children = tree.children(form);
        let is_first = children.get(1) == Some(&node);
        let is_last = children.last() == Some(&node);
        let is_followed = !self.followed_at(form).is_empty();
        self.is_handed_on |= is_followed && is_an_argument;
        match &scoped.roles[form] {
            Role::Waits(waiting) if waiting.value == Some(node) => {
                let sequence = self.sequences.get(&form);
                return (
                    sequence.into_iter().map(|&of| Place::Node(of)).collect(),
                    stays,
                );
            }
            Role::Sequence(_) | Role::Repeat { .. } | Role::Together(_) => {
                return (Vec::new(), stays);
            }
            role if is_first && self.asks(form) => {
                stays |= of_the_form;
                let rest = &children[2..];
                if reach.resting {
                    stays |= rest
                        .iter()
                        .fold(0, |stays, &of| stays | self.staying_in(of));
                }
                let mut more = on(form);
                if reach.into {
                    // The names of a `for-each` belong to itself, those of a pattern to the branch.
                    let is_with_branches = matches!(role, Role::Match { .. } | Role::Fade { .. });
                    let branches = rest.iter().copied().filter(|_| is_with_branches);
                    let forms = [form].into_iter().chain(branches);
                    let names = forms.filter_map(|form| self.bound.get(&form)).flatten();
                    more.extend(names.map(|&name| Place::Name(name)));
                }
                return (more, stays);
            }
            // It needs only its `start`; without another part its state stays (STATES-31 to STATES-33).
            Role::States { .. } => {
                let more = if is_first { on(form) } else { Vec::new() };
                return (more, stays | of_the_form);
            }
            Role::Source(None) if let Some(readers) = self.tracks.get(&node) => {
                return (readers.iter().copied().map(Place::Node).collect(), stays);
            }
            Role::Catch(_) | Role::Island => return (Vec::new(), stays),
            // Without its text it gives the picture (LETTER-45).
            _ if children.get(2) == Some(&node) && scoped.form_at(tree, form) == Some("hud") => {
                return (Vec::new(), stays);
            }
            Role::Body { .. }
            | Role::Fn { .. }
            | Role::ResetWhen { .. }
            | Role::EveryWhen { .. }
            | Role::ForEach { .. }
            | Role::Defop(_)
                if !is_last =>
            {
                return (Vec::new(), stays); // Nobody needs an expression before the last one of a body (FAIL-04).
            }
            Role::Fn { .. } => {
                let (calls, others) = self.calls.goes_to(form, &mut Vec::new());
                let others = others.into_iter().filter(|_| reach.outward);
                let others = others.filter_map(|at| tree.parent(at));
                let more = calls.into_iter().chain(others).map(Place::Node);
                return (more.collect(), stays);
            }
            Role::Defop(_) => {
                let calls = self.checker.meant.calls_of(form).iter();
                let calls = calls.filter(|_| reach.outward);
                return (calls.map(|&call| Place::Node(call)).collect(), stays);
            }
            // It looks back at what the value was (FAIL-07).
            Role::Prev { delay: None, .. } if !scoped.is_like_a_hole(tree, form) => {
                let more = if is_first { Vec::new() } else { on(form) };
                return (more, stays);
            }
            Role::Fade {
                branches, resets, ..
            } if branches.contains(&node) => {
                // The model takes it for the value of an option.
                if *resets && branches.first() == Some(&node) {
                    stays |= WRONG;
                }
                return (on(form), stays);
            }
            _ => {}
        }
        stays |= of_the_form;
        if scoped.acts_at(tree, form) {
            return (Vec::new(), stays);
        }
        if let Some(to) = self.names.given_to(node) {
            let given = to.parameters.iter();
            let params = given.filter_map(|&(function, k)| self.names.param(function, k));
            let params: Vec<Place> = params.map(Place::Name).collect();
            let is_a_size = || {
                self.checker.lifts.contains(&form)
                    && self.checker.lifted_there(form).contains(&node)
            };
            // A `_` needs no value (FAIL-02), only a raster from which the call has its size.
            if params.is_empty() && !is_a_size() {
                return (Vec::new(), stays & !of_the_form);
            }
            if !params.is_empty() && reach.into {
                return (params, stays);
            }
        }
        (on(form), stays)
    }

    /// Whether the form needs its first part to run any other (FAIL-06).
    fn asks(&self, form: usize) -> bool {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        match &scoped.roles[form] {
            Role::If { .. }
            | Role::Match { .. }
            | Role::Fade { .. }
            | Role::ForEach { .. }
            | Role::ResetWhen { .. }
            | Role::EveryWhen { .. } => true,
            _ => scoped.form_at(tree, form) == Some("when"),
        }
    }

    /// Whether the node is a branch of an `if` or a `when`.
    fn is_a_branch(&self, node: usize, form: usize) -> bool {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        match scoped.roles[form] {
            Role::If { condition, .. } => condition != node,
            _ => {
                let is_last = tree.children(form).last() == Some(&node);
                is_last && scoped.form_at(tree, form) == Some("when")
            }
        }
    }

    /// Where the value of a name is needed: at its uses, and for one in a `fn` that gets it from outside at the outermost
    /// such `fn` (FN-03).
    fn needing(&self, binding: usize) -> Vec<Place> {
        let scoped = self.checker.scoped;
        let form = scoped.bindings[binding].form();
        let is_outside = |&function: &usize| form < function || form >= scoped.ends[function];
        let uses = self.uses[binding].iter().map(|&used| {
            let mut at = used;
            while let Some(function) = self.functions[at].filter(is_outside) {
                at = function;
            }
            Place::Node(at)
        });
        uses.collect()
    }

    /// What stays in an expression that does not run.
    fn staying_in(&self, node: usize) -> Stays {
        let from = self.staying.partition_point(|&(at, _)| at < node);
        let inside = self.staying[from..].iter();
        let mut inside = inside.take_while(|&&(at, _)| at < self.checker.scoped.ends[node]);
        let mut all = 0;
        while let Some(&(_, stays)) = inside.next().filter(|_| all & !WRONG == 0) {
            all |= stays;
        }
        all
    }

    /// What stays as it was where a value is missing at one of these nodes, for each of them.
    fn stays_after(&mut self, nodes: &[usize], reach: Reach) -> HashMap<Place, Stays> {
        let mut found: HashMap<Place, Stays> = HashMap::new();
        let mut before: HashMap<Place, Vec<Place>> = HashMap::new();
        let mut todo: Vec<Place> = nodes.iter().map(|&node| Place::Node(node)).collect();
        while let Some(place) = todo.pop() {
            if found.contains_key(&place) {
                continue;
            }
            let (more, stays) = self.way_on(place, reach);
            found.insert(place, stays);
            for &next in &more {
                before.entry(next).or_default().push(place);
            }
            todo.extend(more);
        }
        let mut todo: Vec<Place> = found.keys().copied().collect();
        while let Some(place) = todo.pop() {
            let stays = found[&place];
            for &from in before.get(&place).into_iter().flatten() {
                let of = found.get_mut(&from).expect("a place on the way");
                if *of | stays != *of {
                    *of |= stays;
                    todo.push(from);
                }
            }
        }
        found
    }

    /// The parts that a call of a definition runs, under whichever name: its body and the defaults of what the call does not
    /// give, or the method, each one that it may be; for a bare name all of it (FAIL-34).
    fn computed_at(&self, node: usize) -> Vec<usize> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let behind = match scoped.roles[node] {
            Role::Apply(used) => scoped.function_behind(tree, used),
            Role::Call { .. } => Some(node),
            _ => None,
        };
        let called = behind.and_then(|behind| match scoped.roles[behind] {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => Some(defop),
            _ => None,
        });
        let is_whole = |&of: &usize| !scoped.defops[of].free && scoped.defops[of].method.is_none();
        if let Some(defop) = called.filter(is_whole) {
            return self.computed_in(node, defop);
        }
        self.checker
            .ways
            .leads_by_its_place(scoped, behind.unwrap_or(node))
    }

    /// The parts of this operator that a call of it runs.
    fn computed_in(&self, call: usize, defop: usize) -> Vec<usize> {
        let of = &self.checker.scoped.defops[defop];
        let defaults = of.defaults.iter().enumerate();
        let left_out = defaults.filter_map(|(number, default)| {
            let given = self.names.given_for(call, of.node, number);
            default.filter(|_| given.is_none())
        });
        of.body.iter().copied().chain(left_out).collect()
    }

    /// What says which function a call runs: itself, or what stands behind the name at its head.
    fn called_at(&self, node: usize) -> Option<usize> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        match scoped.roles[node] {
            Role::Apply(used) => scoped.place_behind(tree, used),
            _ => Some(node),
        }
    }

    /// To which definitions the model follows the name of one that is like a hole, also under a second name.
    fn followed_at(&self, node: usize) -> &'c [usize] {
        let called = self.called_at(node);
        called.map_or(&[], |of| self.checker.scoped.followed_by_the_model(of))
    }

    /// The parts that the name of a definition runs which is like a hole, also under a second name, as the model has it.
    fn computed_by_the_model(&self, node: usize) -> Vec<usize> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let is_a_name = tree.leaf(node).is_some();
        let followed = self.followed_at(node);
        let parts = followed
            .iter()
            .flat_map(|&of| match scoped.defops[of].free || is_a_name {
                true => vec![scoped.defops[of].node],
                false => self.computed_in(node, of),
            });
        parts.collect()
    }

    /// The function that a call runs which gets the value of this expression: the `fn` or the operator, also behind names.
    fn run_by(&self, node: usize) -> Option<usize> {
        let scoped = self.checker.scoped;
        let (mut at, mut seen) = (node, HashSet::new());
        loop {
            match scoped.roles[at] {
                Role::Fn { .. } => return Some(at),
                Role::Bare { defop, .. } => {
                    let of = &scoped.defops[defop];
                    return of.method.is_none().then_some(of.node);
                }
                Role::Name(used) if seen.insert(at) => {
                    let of = &scoped.bindings[scoped.uses[used].binding];
                    if !scoped.roles[of.form()].is_let() {
                        return None;
                    }
                    at = of.expression;
                }
                _ => return None,
            }
        }
    }

    /// From these nodes to each place that can fail, or lack a value, as they do: a node takes it to all that is around
    /// up to a `catch`, and a part to the places to which something comes from there.
    fn spread(&self, nodes: impl IntoIterator<Item = usize>, from: &From) -> Vec<bool> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let mut found = vec![false; scoped.roles.len()];
        let mut around = found.clone();
        let mut todo: Vec<usize> = nodes.into_iter().collect();
        while let Some(node) = todo.pop() {
            if std::mem::replace(&mut found[node], true) {
                continue;
            }
            let mut at = Some(node);
            while let Some(part) = at.filter(|&part| !std::mem::replace(&mut around[part], true)) {
                todo.extend(from.get(&part).into_iter().flatten());
                let up = tree.parent(part);
                at = up.filter(|&up| !matches!(scoped.roles[up], Role::Catch(_)));
            }
        }
        found
    }

    /// The calls that can fail (FAIL-34), and those of which only the model or only the rules say it.
    fn failing(&self) -> (Vec<usize>, Vec<usize>) {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let mut from = From::new();
        let mut unsaid = Vec::new();
        for (node, role) in scoped.roles.iter().enumerate() {
            if tree.head(node).is_none() || !is_a_call(role) {
                continue;
            }
            let is_of_the_language = tree
                .head(node)
                .is_some_and(|head| KERN_FORMS.contains(&head) || head == "for-each");
            let is_defined = matches!(role, Role::Call { .. } | Role::Apply(_));
            let mut parts = self.computed_at(node);
            if !is_defined && !parts.is_empty() || is_defined && is_of_the_language {
                // Where the library mixes, an instance can fail; and an operator can have the name of a form.
                unsaid.extend(parts.drain(..).map(|part| (part, node)));
            }
            let followed = self.computed_by_the_model(node).into_iter();
            unsaid.extend(followed.map(|part| (part, node)));
            if !is_of_the_language {
                let args = tree.children(node)[1..].iter();
                parts.extend(args.filter_map(|&arg| self.run_by(arg)));
            }
            for part in parts {
                from.entry(part).or_default().push(node);
            }
        }
        let first = || scoped.all(fails);
        let found = self.spread(first(), &from);
        let mut only = Vec::new();
        if !unsaid.is_empty() {
            for (part, node) in unsaid {
                from.entry(part).or_default().push(node);
            }
            let all = self.spread(first(), &from);
            only.extend((0..all.len()).filter(|&node| all[node] && !found[node]));
        }
        let found = (0..found.len()).filter(|&node| found[node]);
        (found.collect(), only)
    }

    /// Whether something in it can have no value (FAIL-38), for each `catch` with its expression, and whether the model
    /// says so.
    fn lacking(&self, sizes: &Loose) -> Vec<(usize, bool, bool)> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let mut first: Vec<usize> = self.checker.lacking.keys().copied().collect();
        first.extend(&scoped.blanks);
        let mut from = From::new();
        let mut unsaid = Vec::new();
        let mut by_the_model = Vec::new();
        // What the rules say: sizes that may differ, a circle of calls, and a native operator that does not say that it
        // cannot fail (NATIVE-29).
        let mut by_the_rules = Vec::new();
        by_the_rules.extend(scoped.all(|role| matches!(role, Role::Native(of) if !of.total)));
        // The model takes a case that the program defines for what a parameter calls, and so a method without an instance.
        let is_built = |role: &Role| matches!(*role, Role::Case { of, .. } if of < scoped.option);
        let mut called: Vec<usize> = scoped.all(is_built);
        first.extend(&sizes.calls);
        let comes_back = |part: usize, node: usize| part <= node && node < scoped.ends[part];
        for (node, role) in scoped.roles.iter().enumerate() {
            // The run sees which keyword comes there (DRAW-96, LETTER-22).
            let chooses = |pair: &[usize]| {
                let word = tree.leaf(pair[0]).unwrap_or_default();
                let is_a_choice =
                    word == ":blend" || Sets::of(word).is_some_and(|of| of.choice().is_some());
                is_a_choice && tree.keyword(pair[1]).is_none()
            };
            let lacks = match role {
                _ if scoped.is_unfinished(tree, node) => true,
                Role::Apart(_) | Role::Hole { .. } | Role::Prev { start: None, .. } => false,
                // What a parameter calls, only its call says.
                Role::Apply(used) => {
                    let form = scoped.bindings[scoped.uses[*used].binding].form();
                    !scoped.roles[form].is_let()
                }
                // What is no built-in form can have a keyword of that name for something else.
                Role::Call { .. } | Role::Record { .. } | Role::Case { .. } => false,
                Role::List(_) | Role::Map(_) => false,
                role => fails(role) || tree.children(node).windows(2).any(chooses),
            };
            if lacks {
                first.push(node);
            }
            // What a second name stands for comes with the name.
            let (parts, followed) = match role {
                Role::Apply(_) => (Vec::new(), Vec::new()),
                _ => (self.computed_at(node), self.computed_by_the_model(node)),
            };
            if followed.iter().any(|&part| comes_back(part, node)) {
                called.push(node);
            }
            by_the_model.extend(followed.into_iter().map(|part| (part, node)));
            if parts.is_empty() {
                let is_a_method = |defop: usize| scoped.defops[defop].method.is_some();
                if matches!(*role, Role::Call { defop, .. } if is_a_method(defop)) {
                    called.push(node);
                }
                continue;
            }
            if !matches!(role, Role::Call { .. } | Role::Bare { .. }) {
                unsaid.extend(parts.iter().map(|&part| (part, node)));
                continue;
            }
            if parts.iter().any(|&part| comes_back(part, node)) {
                first.push(node);
            } else if self.is_on_a_circle(node, &parts) {
                by_the_rules.push(node);
            }
            for part in parts {
                from.entry(part).or_default().push(node);
            }
        }
        for of in scoped.uses.iter().filter(|of| !of.in_prev) {
            let binding = &scoped.bindings[of.binding];
            if scoped.roles[binding.form()].is_let() {
                from.entry(binding.expression).or_default().push(of.node);
            }
        }
        self.first_values(&mut from, &mut unsaid);
        let is_agreed = [&unsaid, &by_the_model].iter().all(|of| of.is_empty())
            && by_the_rules.is_empty()
            && called.is_empty();
        let mut of_both = from.clone();
        for (part, node) in by_the_model {
            of_both.entry(part).or_default().push(node);
        }
        let of_the_model = self.spread(first.iter().chain(&called).copied(), &of_both);
        for &(part, node) in &unsaid {
            from.entry(part).or_default().push(node);
        }
        let of_the_rules = match is_agreed {
            true => of_the_model.clone(),
            false => self.spread(first.into_iter().chain(by_the_rules), &from),
        };
        let nodes = |of: Vec<bool>| (0..of.len()).filter(|&node| of[node]).collect::<Vec<_>>();
        let (of_the_model, of_the_rules) = (nodes(of_the_model), nodes(of_the_rules));
        let is_in = |all: &[usize], node: usize| {
            let next = all.get(all.partition_point(|&at| at < node));
            next.is_some_and(|&at| at < scoped.ends[node])
        };
        let catches = scoped.roles.iter().enumerate();
        let catches = catches.filter_map(|(node, role)| match *role {
            Role::Catch(of) => Some((node, is_in(&of_the_rules, of), is_in(&of_the_model, of))),
            _ => None,
        });
        catches.collect()
    }

    /// Whether a call stands in a definition that these lead back to, through others (PURE-25).
    fn is_on_a_circle(&self, node: usize, parts: &[usize]) -> bool {
        let scoped = self.checker.scoped;
        let is_counted = |node: usize| {
            let around = scoped.defop_around(node);
            around.is_some_and(|defop| scoped.defops[defop].is_counted)
        };
        is_counted(node) && parts.iter().any(|&part| is_counted(part))
    }

    /// What a port, a Control, a `Stored` and a `File` have before their first message: the expression from which it comes to
    /// each place that reads it (FAIL-38). That of a `File` the model does not follow.
    fn first_values(&self, from: &mut From, unsaid: &mut Vec<(usize, usize)>) {
        let scoped = self.checker.scoped;
        let outside = &scoped.outside;
        let mut inputs: HashMap<usize, &[usize]> = HashMap::new();
        for (binding, of) in scoped.bindings.iter().enumerate() {
            if matches!(scoped.roles[of.form()], Role::Island) {
                inputs.insert(of.expression, &self.uses[binding]);
            }
        }
        for read in &outside.reads {
            let start = read.init.or_else(|| outside.outputs[read.output?].init);
            let Some(start) = start else {
                continue;
            };
            let mut devices = outside.sources.devices.iter();
            if devices.any(|of| of.content.is_some() && of.content == read.output) {
                unsaid.push((start, read.node));
                continue;
            }
            let places = from.entry(start).or_default();
            match inputs.get(&read.node).filter(|_| read.is_input) {
                Some(uses) => places.extend(*uses),
                None => places.push(read.node),
            }
        }
        for (node, role) in scoped.roles.iter().enumerate() {
            if let Role::Content { of: Some(of), .. } = *role
                && let Some(start) = outside.stored.all[of].start
            {
                from.entry(start).or_default().push(node);
            }
        }
    }

    /// Each `try`, as it was written: its node, and whether it holds (FAIL-22, FAIL-23).
    fn tries(&self) -> Vec<(usize, bool)> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let is_one = |node: usize| tree.leaf(node).is_some_and(is_of_a_try);
        let mut found = Vec::new();
        for (node, role) in scoped.roles.iter().enumerate() {
            let Role::Match { branches, .. } = role else {
                continue;
            };
            let first = branches.first().map(|&branch| &scoped.roles[branch]);
            if !matches!(first, Some(&Role::Branch { expression, .. }) if is_one(expression)) {
                continue;
            }
            let name = self.names.names.get(&node);
            let name = name.map(|&binding| &scoped.bindings[binding]);
            found.push(match name.filter(|of| is_one(of.name)) {
                Some(of) => (of.form(), true),
                None => (node, false),
            });
        }
        found
    }

    /// FAIL-37, at each place where something can fail and something would stay then. Whether the model says something
    /// else than its rules.
    fn keeps_something(
        &mut self,
        sizes: &Loose,
        found: &mut BTreeSet<(&'static str, usize)>,
    ) -> bool {
        let (calls, unsaid) = self.failing();
        let mut is_wrong = false;
        for (nodes, reach) in [(&calls, AT_A_CALL), (&sizes.calls, AT_SIZES)] {
            let stays = self.stays_after(nodes, reach);
            for &node in nodes {
                match stays[&Place::Node(node)] {
                    0 => {}
                    WRONG => is_wrong = true,
                    _ => {
                        found.insert(("W-HINWEIS-30", node));
                    }
                }
            }
        }
        let stays = self.stays_after(&unsaid, AT_A_CALL);
        is_wrong |= unsaid.iter().any(|&node| stays[&Place::Node(node)] != 0);
        is_wrong
    }

    /// FAIL-38, at each `catch` in which nothing can fail.
    fn catches_nothing(&self, sizes: &Loose, found: &mut BTreeSet<(&'static str, usize)>) -> bool {
        let mut is_wrong = false;
        for (node, by_the_rules, by_the_model) in self.lacking(sizes) {
            is_wrong |= by_the_rules != by_the_model;
            if !by_the_rules {
                found.insert(("W-HINWEIS-31", node));
            }
        }
        is_wrong
    }

    /// FAIL-39, at each `try` in an exact island whose value goes into a cell, and FAIL-40, at each with `:hold` whose
    /// value goes to a port for events.
    fn gives_another_value(&mut self, found: &mut BTreeSet<(&'static str, usize)>) -> bool {
        let tries = self.tries();
        let nodes: Vec<usize> = tries.iter().map(|&(node, _)| node).collect();
        let stays = self.stays_after(&nodes, OF_A_TRY);
        let mut in_cells = Vec::new();
        for &(node, holds) in &tries {
            let stays = stays[&Place::Node(node)];
            if stays & (CELL | WRONG) != 0 {
                in_cells.push((node, stays));
            }
            if holds && stays & EVENTS != 0 {
                found.insert(("W-HINWEIS-33", node));
            }
        }
        let islands = self.checker.scoped.outside.islands.iter();
        let exact = islands.filter(|island| island.exact);
        let exact: Vec<usize> = exact.flat_map(|island| island.body.clone()).collect();
        if in_cells.is_empty() || exact.is_empty() {
            return false;
        }
        self.calls.follow_all();
        let inside = self.calls.belonging(&exact);
        in_cells.retain(|&(node, _)| inside.holds(node));
        let (sure, wrong): (Vec<_>, Vec<_>) = in_cells
            .into_iter()
            .partition(|(_, stays)| stays & CELL != 0);
        found.extend(sure.into_iter().map(|(node, _)| ("W-HINWEIS-32", node)));
        !wrong.is_empty()
    }

    /// FAIL-43, at each of these values that a lamp falls back to: nothing in it can fail, and no call in it runs in a
    /// circle, unless a `catch` in it, or in what it calls, catches that.
    fn falls_back_to_what_fails(
        &self,
        lamps: &[usize],
        found: &mut BTreeSet<(&'static str, usize)>,
    ) -> bool {
        if lamps.is_empty() {
            return false;
        }
        let (calls, unsaid) = self.failing();
        let mut is_wrong = false;
        for &value in lamps {
            let holds = |calls: &[usize]| {
                let mut nodes = self.uncaught(value).into_iter();
                nodes.any(|node| calls.binary_search(&node).is_ok())
            };
            if holds(&calls) {
                found.insert(("E-GERAET-02", value));
                continue;
            }
            // The model looks also at a default that no call leaves out.
            let [by_the_rules, by_the_model] =
                [false, true].map(|whole| self.runs_in_a_circle(value, whole));
            is_wrong |= by_the_rules != by_the_model || !by_the_rules && holds(&unsaid);
            if by_the_rules {
                found.insert(("E-GERAET-02", value));
            }
        }
        is_wrong
    }

    /// What stands in this part and in no `catch` that lies in it, too.
    fn uncaught(&self, part: usize) -> Vec<usize> {
        let scoped = self.checker.scoped;
        let (mut nodes, mut node) = (Vec::new(), part);
        while node < scoped.ends[part] {
            nodes.push(node);
            node = match scoped.roles[node] {
                Role::Catch(_) => scoped.ends[node],
                _ => node + 1,
            };
        }
        nodes
    }

    /// Whether what this part calls leads back to itself, where no `catch` lies between. Of an operator that is called
    /// counts what the call runs, or its `whole` text.
    fn runs_in_a_circle(&self, part: usize, whole: bool) -> bool {
        let scoped = self.checker.scoped;
        let leads_to = |part: usize| {
            let nodes = self.uncaught(part).into_iter();
            let parts = nodes.flat_map(|node| match scoped.roles[node] {
                Role::Call { defop, .. } if whole && scoped.defops[defop].method.is_none() => {
                    vec![scoped.defops[defop].node]
                }
                Role::Hole { .. } if whole => self.computed_by_the_model(node),
                Role::Apply(_) if whole => {
                    let mut parts = self.computed_at(node);
                    parts.extend(self.computed_by_the_model(node));
                    parts
                }
                _ => self.computed_at(node),
            });
            parts.collect::<Vec<_>>()
        };
        // The parts that are gone through, each with what it leads to and is not looked at yet.
        let mut open = vec![(part, leads_to(part))];
        let (mut inside, mut seen) = (HashSet::from([part]), HashSet::from([part]));
        while let Some((part, next)) = open.last_mut() {
            let Some(next) = next.pop() else {
                inside.remove(part);
                open.pop();
                continue;
            };
            if inside.contains(&next) {
                return true;
            }
            if seen.insert(next) {
                inside.insert(next);
                open.push((next, leads_to(next)));
            }
        }
        false
    }

    /// FAIL-41, at each `raise` before the last expression of a body.
    fn stops_nothing(&self, found: &mut BTreeSet<(&'static str, usize)>) -> bool {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let is_a_raise =
            |node: usize| fails(&scoped.roles[node]) && tree.head(node) == Some("raise");
        let mut is_wrong = false;
        for raise in (0..scoped.roles.len()).filter(|&node| is_a_raise(node)) {
            let mut at = raise;
            let form = loop {
                let form = tree.parent(at);
                match form.filter(|&form| self.is_a_branch(at, form)) {
                    Some(form) => at = form,
                    None => break form,
                }
            };
            let main = || scoped.main(tree);
            let body = match form.map(|form| &scoped.roles[form]) {
                None => &main(),
                Some(
                    Role::Body { body, .. }
                    | Role::Fn { body, .. }
                    | Role::ResetWhen { body, .. }
                    | Role::EveryWhen { body, .. }
                    | Role::ForEach { body, .. },
                ) => body,
                Some(Role::Defop(defop)) => &scoped.defops[*defop].body,
                Some(Role::Island) => {
                    let mut islands = scoped.outside.islands.iter();
                    match islands.find(|island| Some(island.node) == form) {
                        Some(island) => &island.body,
                        None => continue,
                    }
                }
                Some(_) => continue,
            };
            if body.contains(&at) && body.last() != Some(&at) {
                // The model does not look at the body of a method.
                is_wrong |= matches!(
                    form.map(|form| &scoped.roles[form]),
                    Some(Role::Defop(defop)) if scoped.defops[*defop].free
                );
                found.insert(("W-HINWEIS-34", raise));
            }
        }
        is_wrong
    }
}
