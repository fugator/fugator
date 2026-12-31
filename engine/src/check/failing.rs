//! What can fail, what has no value then, and what there is to find on it (FAIL-34, FAIL-37 to FAIL-41, FAIL-43).
//!
//! A call can fail where its operator can, or a part that it runs. From there two things go over the text. What can
//! fail, or lack, goes from the inside out up to the `catch` around it, and from a part to each place that runs or
//! reads it ([`Program::spread`]). A value that is missing goes on to what needs it ([`Program::way_on`]): from an
//! expression to the form around it, from a name to its uses, from a function to its calls; and on that way lies what
//! stays as it was: a cell, an effect, a port ([`Program::what_stays`]).
//!
//! Where a hole leaves open which of several functions a call runs, the call can fail only if it can with each of them
//! (FIND-17).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::Checker;
use super::loose::Loose;
use crate::calls::{self, LARGE};
use crate::desk;
use crate::device::Ports;
use crate::effect::Goal;
use crate::hints;
use crate::library::Generic;
use crate::part::FAULT;
use crate::read::{Tree, is_of_a_try};
use crate::scope::{Common, Given, KERN_FORMS, Role, Scoped, Sets, Target, What, circles};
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

/// The parts that a call may run, in groups of which one thing runs in any case: for each function that it may be the parts
/// of it, or none where the library may mix without one.
type Groups = Vec<Vec<Vec<usize>>>;

/// What comes to the calls from the parts that they run: to a call as soon as it comes from a part of each function of one
/// of its groups.
#[derive(Default)]
struct Leads {
    /// For each part the functions of which it is one, by their numbers.
    functions: HashMap<usize, Vec<usize>>,
    /// For each such function its group, and whether something came from it.
    groups: Vec<(usize, bool)>,
    /// For each group its call, and from how many of its functions nothing came yet.
    calls: Vec<(usize, usize)>,
}

impl Leads {
    fn add(&mut self, call: usize, groups: Groups) {
        for group in groups.into_iter().filter(|group| !group.is_empty()) {
            let number = self.calls.len();
            self.calls.push((call, group.len()));
            for parts in group {
                for part in parts {
                    let of = self.functions.entry(part).or_default();
                    of.push(self.groups.len());
                }
                self.groups.push((number, false));
            }
        }
    }

    fn of(from: &From) -> Leads {
        let mut leads = Leads::default();
        for (&part, places) in from {
            for &place in places {
                leads.add(place, vec![vec![vec![part]]]);
            }
        }
        leads
    }

    /// The calls to which something comes now that it came from this part.
    fn after(&mut self, part: usize) -> Vec<usize> {
        let mut found = Vec::new();
        for function in self.functions.remove(&part).unwrap_or_default() {
            let (group, came) = &mut self.groups[function];
            if !std::mem::replace(came, true) {
                let (call, left) = &mut self.calls[*group];
                *left -= 1;
                found.extend((*left == 0).then_some(*call));
            }
        }
        found
    }
}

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
}

impl Checker<'_, '_> {
    /// The hints on what can fail (FAIL-37 to FAIL-41), and what a lamp falls back to although it can (FAIL-43).
    pub(super) fn what_may_fail(&mut self) {
        let is_met = |role: &Role| matches!(role, Role::Catch(_)) || fails(role);
        let sizes = self.sizes_that_may_differ();
        let are_loose = !sizes.calls.is_empty();
        let devices = self.scoped.outside.sources.devices.iter();
        let lamps = devices.flat_map(|of| of.values_of_chains(self.tree));
        let lamps: Vec<usize> = lamps.map(|(_, value)| value).collect();
        if !are_loose && lamps.is_empty() && !self.scoped.roles.iter().any(is_met) {
            return;
        }
        let mut program = Program::new(self);
        program.what_stays();
        let mut found = BTreeSet::new();
        program.stops_nothing(&mut found);
        program.catches_nothing(&sizes, &mut found);
        let mut is_wrong = program.keeps_something(&sizes, &mut found);
        is_wrong |= program.gives_another_value(&mut found);
        is_wrong |= program.falls_back_to_what_fails(&lamps, &mut found);
        let is_large = program.calls.is_large() || sizes.is_large;
        if is_wrong {
            self.unstated.get_or_insert(FAULT);
        }
        if is_large {
            self.unstated.get_or_insert(LARGE);
        }
        for (code, node) in found {
            self.found_there(code, self.line(node));
        }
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
                Role::Prev { target, .. } => {
                    values.extend(self.source_of_a_cell(*target));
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
        // Of two declarations with one name the model finds nothing at the second (E-NAME-02).
        let controls = outside.sources.controls.iter();
        let controls = controls.filter(|of| outside.output("show", &of.name) == Some(of.output));
        ports.extend(controls.map(|of| of.node));
        let mut names = HashSet::new();
        let devices = outside.sources.devices.iter();
        for device in devices.filter(|device| names.insert(&device.name)) {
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
        self.staying = values.into_iter().chain(forms).collect();
        self.staying.sort_unstable();
    }

    /// The expression whose value goes into the cell of a `prev`. That of a parameter of an operator is state of the
    /// operator, and that of a `fn` is `E-REIN-01`.
    fn source_of_a_cell(&self, target: Target) -> Option<(usize, Stays)> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let used = match target {
            Target::Expression(of) => return Some((of, CELL)),
            // One over a hole has none (HOLE-04).
            Target::Unsaid(_) => return None,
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
            // What an input of an island looks back at comes from elsewhere.
            Role::Defop(_) | Role::Island => None,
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
        // What comes there may need no value from it (FIND-17).
        if self.checker.meant.is_not_chosen(form) {
            return (Vec::new(), stays);
        }
        let of_the_form = self.of_a_form.get(&form).copied().unwrap_or_default();
        let on = |form: usize| vec![Place::Node(form)];
        let children = tree.children(form);
        let is_first = children.get(1) == Some(&node);
        let is_last = children.last() == Some(&node);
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
            // Its state is the time of its fade, which hangs on no branch.
            Role::Fade { branches, .. } if branches.contains(&node) => return (on(form), stays),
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

    /// The parts that a call of a definition runs, under whichever name, in groups ([`Groups`]): its body and the defaults of
    /// what the call does not give, or the method, each one that it may be; for a bare name all of it (FAIL-34).
    fn groups_at(&self, node: usize) -> Groups {
        let scoped = self.checker.scoped;
        let Some(name) = self.checker.named_by(node) else {
            return Vec::new();
        };
        let is_called = self.checker.tree.leaf(node).is_none();
        let parts = |form: Option<usize>| match form.map(|form| (form, &scoped.roles[form])) {
            None => Vec::new(),
            Some((_, Role::Defop(of))) if is_called && !scoped.defops[*of].free => {
                self.computed_in(node, *of)
            }
            Some((form, _)) => vec![form],
        };
        let groups = self.checker.ways.alternatives(scoped, name).into_iter();
        groups
            .map(|group| group.into_iter().map(parts).collect())
            .collect()
    }

    /// Each part that a call of a definition may run.
    fn computed_at(&self, node: usize) -> Vec<usize> {
        self.groups_at(node).concat().concat()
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

    /// The functions that a call may run which gets the value of this expression, in groups ([`Groups`]): the `fn`, or the
    /// operator or the methods that the name of one leads to, also behind names.
    fn run_by(&self, node: usize) -> Groups {
        let scoped = self.checker.scoped;
        let (mut at, mut seen) = (node, HashSet::new());
        loop {
            match scoped.roles[at] {
                Role::Fn { .. } => return vec![vec![vec![at]]],
                Role::Bare { .. } => {
                    let groups = self.checker.ways.alternatives(scoped, at).into_iter();
                    let parts = |form: Option<usize>| form.into_iter().collect();
                    return groups
                        .map(|group| group.into_iter().map(parts).collect())
                        .collect();
                }
                Role::Name(used) if seen.insert(at) => {
                    let of = &scoped.bindings[scoped.uses[used].binding];
                    if !scoped.roles[of.form()].is_let() {
                        return Vec::new();
                    }
                    at = of.expression;
                }
                _ => return Vec::new(),
            }
        }
    }

    /// From these nodes to each place that can fail, or lack a value, as they do: a node takes it to all that is around
    /// up to a `catch`, and a part to the places to which something comes from there.
    fn spread(&self, nodes: impl IntoIterator<Item = usize>, mut leads: Leads) -> Vec<bool> {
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
                todo.extend(leads.after(part));
                let up = tree.parent(part);
                at = up.filter(|&up| !matches!(scoped.roles[up], Role::Catch(_)));
            }
        }
        found
    }

    /// The calls that can fail (FAIL-34), and those of which only the model says it.
    fn failing(&self) -> (Vec<usize>, Vec<usize>) {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let leads = |as_the_model: bool| {
            let mut leads = Leads::default();
            for (node, role) in scoped.roles.iter().enumerate() {
                // To the model an `xfade` that is not written as one mixes all the same (#1097).
                let is_no_fade = matches!(role, Role::Apart(_)) && tree.head(node) == Some("xfade");
                if as_the_model && is_no_fade {
                    let lerp = &scoped.interfaces[scoped.common(Common::Lerp)];
                    let methods = lerp.instances.values().flatten().flatten();
                    let forms = methods.map(|&of| vec![vec![scoped.defops[of].node]]);
                    leads.add(node, forms.collect());
                }
                // What a missing operator does with its arguments nobody knows (HOLE-03).
                let is_one = is_a_call(role) && !scoped.is_a_written_hole(tree, node);
                let Some(head) = tree.head(node).filter(|_| is_one) else {
                    continue;
                };
                let is_of_the_language = KERN_FORMS.contains(&head) || head == "for-each";
                // An operator can have the name of a form, and where the library mixes, a method can fail.
                let runs_others = matches!(role, Role::Call { .. } | Role::Apply(_));
                let runs_others = runs_others || scoped.mixes(tree, node);
                leads.add(node, self.groups_at(node));
                if !is_of_the_language || runs_others {
                    for &arg in &tree.children(node)[1..] {
                        leads.add(node, self.run_by(arg));
                    }
                }
            }
            leads
        };
        let found = self.spread(scoped.all(fails), leads(false));
        let mut roles = scoped.roles.iter();
        let mut only = Vec::new();
        if roles.any(|role| matches!(role, Role::Apart(_))) {
            let all = self.spread(scoped.all(fails), leads(true));
            only.extend((0..all.len()).filter(|&node| all[node] && !found[node]));
        }
        let found = (0..found.len()).filter(|&node| found[node]);
        (found.collect(), only)
    }

    /// Whether something in it can have no value (FAIL-38), for each `catch` with its expression.
    fn lacking(&self, sizes: &Loose) -> Vec<(usize, bool)> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let mut first: Vec<usize> = self.checker.lacking.keys().copied().collect();
        first.extend(&scoped.blanks);
        first.extend(&sizes.calls);
        let mut from = From::new();
        // Each call, or name, with the parts that it runs.
        let mut leads = Vec::new();
        for (node, role) in scoped.roles.iter().enumerate() {
            // The run sees which keyword comes there (DRAW-96, LETTER-22).
            let chooses = |pair: &[usize]| {
                let word = tree.leaf(pair[0]).unwrap_or_default();
                let is_a_choice =
                    word == ":blend" || Sets::of(word).is_some_and(|of| of.choice().is_some());
                is_a_choice && tree.keyword(pair[1]).is_none()
            };
            let lacks = match role {
                // What stands in the hole, or in what is like one, will say it (FIND-17).
                _ if scoped.is_unfinished(tree, node) || scoped.is_of_a_definition(node) => true,
                // It has its finding, and what it gives is like a hole (FIND-12).
                Role::Read(read) if tree.head(node) == Some("port") => {
                    let output = scoped.outside.reads[*read].output;
                    output.is_none_or(|output| scoped.outside.outputs[output].is_missing())
                }
                Role::Read(_)
                | Role::Apart(_)
                | Role::Hole { .. }
                | Role::Prev { start: None, .. } => false,
                // What a parameter calls, only its call says.
                Role::Apply(used) => {
                    let form = scoped.bindings[scoped.uses[*used].binding].form();
                    !scoped.roles[form].is_let()
                }
                // It does not say that it cannot fail (NATIVE-29).
                Role::Native(of) if !of.total => true,
                // What is no built-in form can have a keyword of that name for something else.
                Role::Call { .. } | Role::Record { .. } | Role::Case { .. } => false,
                Role::List(_) | Role::Map(_) => false,
                role => fails(role) || tree.children(node).windows(2).any(chooses),
            };
            if lacks {
                first.push(node);
            }
            // What a second name stands for comes with the name.
            if !matches!(role, Role::Apply(_)) {
                leads.push((node, self.computed_at(node)));
            }
        }
        for of in scoped.uses.iter().filter(|of| !of.in_prev) {
            let binding = &scoped.bindings[of.binding];
            if scoped.roles[binding.form()].is_let() {
                from.entry(binding.expression).or_default().push(of.node);
            }
        }
        self.first_values(&mut from);
        leads.retain(|(_, parts)| !parts.is_empty());
        for (node, parts) in &leads {
            for &part in parts {
                from.entry(part).or_default().push(*node);
            }
        }
        first.extend(self.leading_back(&leads));
        let found = self.spread(first, Leads::of(&from));
        let catches = scoped.roles.iter().enumerate();
        let catches = catches.filter_map(|(node, role)| match *role {
            Role::Catch(of) => Some((node, found[of..scoped.ends[of]].contains(&true))),
            _ => None,
        });
        catches.collect()
    }

    /// Of these calls and names, each with the parts that it runs, those that such a part leads back to, also through
    /// others: a recursion fails at its limit (PURE-59).
    fn leading_back(&self, leads: &[(usize, Vec<usize>)]) -> Vec<usize> {
        let scoped = self.checker.scoped;
        let parts: BTreeSet<usize> = leads.iter().flat_map(|(_, parts)| parts).copied().collect();
        let parts: Vec<usize> = parts.into_iter().collect();
        let number = |part: &usize| parts.binary_search(part).expect("one of the parts");
        let leads = leads
            .iter()
            .map(|(node, to)| (*node, to.iter().map(number)));
        let mut leads: Vec<(usize, Vec<usize>)> =
            leads.map(|(node, to)| (node, to.collect())).collect();
        leads.sort_unstable();
        let inside = |part: usize| {
            let at = |end: usize| leads.partition_point(|&(node, _)| node < end);
            &leads[at(part)..at(scoped.ends[part])]
        };
        let edges = parts.iter().map(|&part| {
            let to = inside(part).iter().flat_map(|(_, to)| to).copied();
            to.collect()
        });
        let edges: Vec<Vec<usize>> = edges.collect();
        let circles = circles(&edges);
        let mut back = Vec::new();
        for (&part, circle) in parts.iter().zip(&circles) {
            for (node, to) in inside(part).iter().filter(|_| circle.is_some()) {
                if to.iter().any(|&to| circles[to] == *circle) {
                    back.push(*node);
                }
            }
        }
        back
    }

    /// What a port, a Control, a `Stored` and a `File` have before their first message: the expression from which it comes to
    /// each place that reads it (FAIL-38).
    fn first_values(&self, from: &mut From) {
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
        let scoped = self.checker.scoped;
        let (calls, unsaid) = self.failing();
        let mut is_wrong = false;
        for (nodes, reach) in [(&calls, AT_A_CALL), (&sizes.calls, AT_SIZES)] {
            let stays = self.stays_after(nodes, reach);
            for &node in nodes {
                // It fails in its own work, where a `smooth` mixes: then its cell gets no new value.
                let own = match &scoped.roles[node] {
                    Role::Stateful { .. } | Role::Miscalled { counts: true, .. } => CELL,
                    Role::Reads(read) if read.by.has_state() => CELL,
                    _ => 0,
                };
                match own | stays[&Place::Node(node)] {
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
    fn catches_nothing(&self, sizes: &Loose, found: &mut BTreeSet<(&'static str, usize)>) {
        let without = self.lacking(sizes).into_iter().filter(|(_, lacks)| !lacks);
        found.extend(without.map(|(node, _)| ("W-HINWEIS-31", node)));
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

    /// Whether what this part calls leads into a circle of operators and methods, where no `catch` lies between; where a hole
    /// leaves open which one a name leads to, each of them must (FIND-17). Of an operator counts what a call of it runs, or
    /// its `whole` text.
    fn runs_in_a_circle(&self, part: usize, whole: bool) -> bool {
        let scoped = self.checker.scoped;
        let groups_at = |node: usize| match scoped.roles[node] {
            Role::Call { .. } | Role::Bare { .. } if whole => {
                let groups = self.checker.ways.alternatives(scoped, node).into_iter();
                let parts = |form: Option<usize>| form.into_iter().collect();
                groups
                    .map(|group| group.into_iter().map(parts).collect())
                    .collect()
            }
            Role::Call { .. } | Role::Bare { .. } => self.groups_at(node),
            Role::Apply(_) if !whole => self.groups_at(node),
            _ => Vec::new(),
        };
        // Each part that this one leads to, with the groups of what it calls.
        let mut parts: BTreeMap<usize, Groups> = BTreeMap::new();
        let mut todo = vec![part];
        while let Some(part) = todo.pop() {
            if parts.contains_key(&part) {
                continue;
            }
            let groups: Groups = (self.uncaught(part).into_iter())
                .flat_map(groups_at)
                .collect();
            todo.extend(groups.iter().flatten().flatten());
            parts.insert(part, groups);
        }
        // Those out of which no way leads round are left out, until none is any more.
        let mut round: BTreeSet<usize> = parts.keys().copied().collect();
        loop {
            let leads_round = |of: &Vec<usize>| of.iter().any(|part| round.contains(part));
            let goes_on = |part: &usize| {
                let mut groups = parts[part].iter().filter(|group| !group.is_empty());
                groups.any(|group| group.iter().all(leads_round))
            };
            let still: BTreeSet<usize> = round.iter().copied().filter(goes_on).collect();
            if still.len() == round.len() {
                return round.contains(&part);
            }
            round = still;
        }
    }

    /// FAIL-41, at each `raise` before the last expression of a body.
    fn stops_nothing(&self, found: &mut BTreeSet<(&'static str, usize)>) {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let is_a_raise =
            |node: usize| fails(&scoped.roles[node]) && tree.head(node) == Some("raise");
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
                found.insert(("W-HINWEIS-34", raise));
            }
        }
    }
}
