//! What a program has beside `main`: ports (`61-ports`, `60-islands`), effects (`62-effects`), `Stored`
//! (`65-stored`) and Controls (`72-sources`), with their types; and [`check`], which asks for all of
//! them.
//!
//! The type of a port of an island stands in its head. That of an output of `main`, and of a Control
//! (NR-137), the checker does not know where a reader reads it (box `signatures` of `20-expressions`):
//! it finds nothing where such a value stands wrong, and its number literals stay as they are beside
//! it. So the engine types a program that reads one twice: once as the model does, and that gives the
//! findings; then with the types that these values have ([`Known`]). Where the second one finds more,
//! the engine stops.

use std::collections::HashMap;

use super::types::{ANY, FLOAT, INT, Name, Type, UNIT};
use super::waiting::Later;
use super::{Checked, Checker, MISFIT, SIGNATURES, raster, sources};
use crate::Finding;
use crate::effect::Goal;
use crate::part::FAULT;
use crate::port::{Element, Entry, Output, Owner, TYPE_AT_A_PORT};
use crate::read::Tree;
use crate::scope::{Declared, Role, Scoped};
use crate::source::Control;

/// Two questions of the model: whether an input may name another type than the port has that it reads,
/// and whether a number without a point is a `Float` at a port.
const ANOTHER_TYPE: &str = "NR-135";
const NUMBER_AT_A_PORT: &str = "NR-136";

/// How often the checker looks for the types of the outputs of `main`: one of them can have the type
/// of what `main` reads from another.
const ROUNDS: usize = 4;

/// What the engine knows of a program without an error beyond what the checker of the model does.
pub(super) struct Known {
    /// For each number literal whether it is a `Float`, as the first view said.
    pub(super) floats: Vec<bool>,
    /// The type of each output, where there is one.
    pub(super) outputs: Vec<Option<Declared>>,
}

/// Checks a program of which the engine lacks no part.
pub(crate) fn check(tree: &Tree<'_>, scoped: &Scoped) -> Checked {
    let mut checker = Checker::typed(tree, scoped, None);
    let floats = checker.floats();
    checker.finish();
    let stored = in_bodies(scoped).then(|| checker.what_counts());
    let mut elements = checker.elements();
    let mut first = checker.checked(floats);
    if let Some(with) = stored {
        blind_in_bodies(tree, scoped, &with, &mut first);
    }
    sources::add_findings(tree, scoped, &mut first);
    let is_wrong = first.findings.iter().any(Finding::is_error);
    if !is_wrong {
        // Without an error it still has no value where nobody knows a part of it (ADR-0010).
        let open = scoped.unknown.or(scoped.boxed);
        first.open = first.open.or(open);
    }
    let reads_more = scoped.outside.reads.iter().any(|read| {
        let output = read.output.map(|k| &scoped.outside.outputs[k]);
        output.is_some_and(|output| !matches!(output.owner, Owner::Island(_)))
    });
    let has_more = reads_more || raster::computes_on_the_gpu(scoped);
    if is_wrong || first.unstated.is_some() || first.open.is_some() || !has_more {
        first.elements = elements.into_iter().map(|(of, _)| (of, true)).collect();
        return first;
    }
    let mut known = Known {
        floats: first.typed.floats.clone(),
        outputs: vec![None; scoped.outside.outputs.len()],
    };
    for _ in 0..ROUNDS {
        let outputs: Vec<Option<Declared>> = elements.iter().map(|(_, of)| of.clone()).collect();
        let is_as_before = outputs == known.outputs;
        known.outputs = outputs;
        if is_as_before {
            break;
        }
        elements = Checker::typed(tree, scoped, Some(&known)).elements();
    }
    let mut checker = Checker::typed(tree, scoped, Some(&known));
    let reason = match reads_more {
        true => TYPE_AT_A_PORT,
        false => raster::SIGNATURES,
    };
    if !checker.found.is_empty() {
        checker.leave_open(reason);
    }
    checker.on_the_gpu();
    let second = checker.checked(known.floats.clone());
    first.unstated = second.unstated;
    first.open = second.open;
    first.elements = elements.into_iter().map(|(of, _)| (of, true)).collect();
    first.seen = Some(std::mem::replace(&mut first.held, second.held));
    first.held_on_the_gpu = second.held_on_the_gpu;
    first.typed = second.typed;
    first
}

/// Whether an operator reads or saves a `Stored`.
fn in_bodies(scoped: &Scoped) -> bool {
    let within = |id: usize| {
        let mut defops = scoped.defops.iter();
        defops.any(|defop| defop.node <= id && id < scoped.ends[defop.node])
    };
    let mut roles = scoped.roles.iter().enumerate();
    roles.any(|(id, role)| matches!(role, Role::Content { .. } | Role::Save { .. }) && within(id))
}

/// The model types the bodies of the operators before it knows the types of the `Stored`: what they read
/// or save there has none for it, and it finds nothing where such a value stands wrong. That is a fault of
/// the model ([`FAULT`]), so the engine stops where these types make a difference.
fn blind_in_bodies(tree: &Tree<'_>, scoped: &Scoped, with: &Counts, first: &mut Checked) {
    let mut checker = Checker::blind(tree, scoped);
    checker.finish();
    let without = checker.what_counts();
    if without.found != with.found {
        first.unstated.get_or_insert(FAULT);
    } else if without != *with {
        first.open.get_or_insert(FAULT);
    }
}

/// What a program does that hangs on the types: the findings, whether it stops, the numbers, and which
/// instances its calls take.
#[derive(PartialEq)]
struct Counts {
    found: Vec<(u32, &'static str)>,
    open: Option<&'static str>,
    floats: Vec<bool>,
    instances: HashMap<usize, Vec<Declared>>,
}

impl<'t, 'a> Checker<'t, 'a> {
    /// Types a program as if nothing were known of a `Stored` in the bodies of its operators.
    fn blind(tree: &'t Tree<'a>, scoped: &'t Scoped) -> Checker<'t, 'a> {
        let checker = Checker::new(tree, scoped, None, super::Types::new(), HashMap::new());
        let checker = Checker {
            is_blind: true,
            ..checker
        };
        checker.rounds()
    }

    fn what_counts(&mut self) -> Counts {
        let instances = self.fixed().into_iter().filter(|&(id, _)| {
            let (Role::Call { defop, .. } | Role::Bare { defop, .. }) = self.scoped.roles[id] else {
                return true;
            };
            let variables = self.scoped.defops[defop].variables.clone();
            let mut variables = self.scoped.variables[variables].iter();
            variables.any(|variable| !variable.needs.is_empty())
        });
        Counts {
            found: self.found.iter().copied().collect(),
            open: self.open,
            floats: self.floats(),
            instances: instances.collect(),
        }
    }

    /// What stands in the heads of the islands and in the declarations.
    pub(super) fn walk_outside(&mut self) {
        let scoped = self.scoped;
        let outside = &scoped.outside;
        for entry in outside.islands.iter().flat_map(|island| &island.outputs) {
            if let Some(init) = entry.init {
                self.walk_these([init]);
                self.start_of_a_port(entry, init);
            }
        }
        for entry in outside.islands.iter().flat_map(|island| &island.inputs) {
            self.input(entry);
        }
        for stored in &outside.stored.all {
            let of = self.declared(&stored.of);
            self.stored.push(of);
            if let Some(start) = stored.start {
                self.walk_these([start]);
                self.expect(of, self.typ(start), start, MISFIT); // STORE-14
            }
        }
        for control in &outside.sources.controls {
            self.control(control);
        }
    }

    /// The bounds of a `:range` have the type of the `:default` (SRC-10), and `:slew` is a `Float`
    /// (SRC-14).
    pub(super) fn control(&mut self, control: &Control) {
        self.walk_these(control.default);
        for bound in control.bounds.into_iter().flatten() {
            self.walk_these([bound]);
            if let Some(default) = control.default {
                self.expect(self.typ(default), self.typ(bound), bound, MISFIT);
            }
        }
        if let Some(slew) = control.slew {
            self.walk_these([slew]);
            self.expect(FLOAT, self.typ(slew), slew, MISFIT);
        }
    }

    /// The type of one value of a port of an island (PORT-17).
    fn value_of_a_port(&mut self, of: Option<&Declared>) -> Type {
        let of = of.map(|of| self.declared(of)).unwrap_or(ANY);
        if self.types.has_function(of) {
            self.leave_open(SIGNATURES);
            return ANY;
        }
        of
    }

    /// The `:init` of a port has its type; at events stands none (PORT-21).
    fn start_of_a_port(&mut self, entry: &Entry, init: usize) {
        if !entry.events {
            let want = self.value_of_a_port(entry.declared.as_ref());
            self.at_the_end(want, init);
        }
    }

    /// The name of an input has the type of what it reads, and its `:init` that of the port (PORT-20).
    fn input(&mut self, entry: &Entry) {
        self.walk_these(entry.init);
        let Role::Read(read) = self.scoped.roles[entry.name] else {
            return;
        };
        let read = &self.scoped.outside.reads[read];
        let output = read.output.map(|k| (k, &self.scoped.outside.outputs[k]));
        let own = Some(entry.declared.as_ref());
        let (declared, events) = match (output, entry.from) {
            // What the show sends to it has the type that it names (SRC-08).
            (_, None) => (own, entry.events),
            (Some((_, output)), _) if matches!(output.owner, Owner::Island(_)) => {
                (Some(output.declared.as_ref()), output.events)
            }
            _ => (None, false),
        };
        let of = match declared {
            None => match output {
                Some((k, output)) => self.of_no_island(k, output, read.events),
                None if read.events => self.events_of(ANY),
                None => ANY,
            },
            Some(declared) => {
                let [mine, value] = [own.flatten(), declared].map(|of| self.value_of_a_port(of));
                if entry.events != events || !self.types.fits(mine, value) {
                    self.leave_open(ANOTHER_TYPE);
                    return;
                }
                if let Some(init) = entry.init.filter(|_| !events) {
                    self.at_the_end(value, init);
                }
                match read.events {
                    true => self.events_of(value),
                    false => value,
                }
            }
        };
        self.bind(entry.name, of);
    }

    fn events_of(&mut self, of: Type) -> Type {
        self.types.made(Name::Events, &[of])
    }

    /// What a reader reads of `main`, `show` or a device: any type, or events of any.
    fn of_no_island(&mut self, output: usize, of: &Output, events: bool) -> Type {
        let known = self.known.and_then(|known| known.outputs[output].as_ref());
        let value = match known {
            Some(known) => self.declared(known),
            // Without a type its reader has none that is known.
            None => ANY,
        };
        match events || of.events {
            true => self.events_of(value),
            false => value,
        }
    }

    /// `(port q n)` and `(control n)`: the type of the port, or events of it (PORT-17).
    pub(super) fn read(&mut self, read: usize) -> Type {
        let read = &self.scoped.outside.reads[read];
        match read.output {
            Some(k) => {
                let output = &self.scoped.outside.outputs[k];
                if !matches!(output.owner, Owner::Island(_)) {
                    return self.of_no_island(k, output, read.events);
                }
                let value = self.value_of_a_port(output.declared.as_ref());
                if let Some(init) = read.init.filter(|_| !output.events) {
                    self.at_the_end(value, init);
                }
                match read.events {
                    true => self.events_of(value),
                    false => value,
                }
            }
            None if read.events => self.events_of(ANY),
            None => ANY,
        }
    }

    /// A value at a port has the type of the port. Whether a number without a point is a `Float` there is
    /// a question, so the uses of all names meet first.
    fn at_the_end(&mut self, want: Type, node: usize) {
        self.at_end.push(Later::AtAPort {
            want,
            got: self.typ(node),
            node,
        });
    }

    pub(super) fn at_a_port(&mut self, want: Type, got: Type, node: usize) {
        if self.is_a_number_at_a_float(want, got) {
            self.leave_open(NUMBER_AT_A_PORT);
            let open = self.types.open(got);
            self.asked.extend(open);
            self.run_waiting();
        }
        self.expect(want, got, node, MISFIT);
    }

    fn is_a_number_at_a_float(&self, want: Type, got: Type) -> bool {
        let mut todo = vec![(want, got)];
        while let Some((want, got)) = todo.pop() {
            if self.types.is_open(got) {
                if self.types.is_number(got) && self.types.now(want) == FLOAT {
                    return true;
                }
                continue;
            }
            let (a, b) = (self.types.args(want), self.types.args(got));
            if self.types.name(want) == self.types.name(got) && a.len() == b.len() {
                todo.extend(a.iter().copied().zip(b.iter().copied()));
            }
        }
        false
    }

    /// `(send value -> q)` is a `Unit` (EFFECT-19). Its value has the type of the port at an own output of
    /// an island (PORT-17), at an output of `main` that of the first message to it (PORT-34), and any at
    /// another goal.
    pub(super) fn send(&mut self, value: usize, goal: Goal) -> Type {
        let got = self.typ(value);
        match goal {
            Goal::Main(output) => {
                let want = *self.sent.entry(output).or_insert(got);
                self.expect(want, got, value, MISFIT);
            }
            Goal::Own(output) => {
                let declared = self.scoped.outside.outputs[output].declared.as_ref();
                let want = self.value_of_a_port(declared);
                self.at_the_end(want, value);
            }
            _ => {}
        }
        UNIT
    }

    /// `(Save x value)` is a `Unit` (STORE-15), and its value has the type of the `Stored`.
    pub(super) fn save(&mut self, of: Option<usize>, value: usize) -> Type {
        let want = self.of_a_stored(of);
        self.expect(want, self.typ(value), value, MISFIT);
        UNIT
    }

    /// `(stored x)` has the type of the `Stored`.
    pub(super) fn of_a_stored(&mut self, of: Option<usize>) -> Type {
        let Some(of) = of else {
            return ANY;
        };
        match self.stored.get(of) {
            Some(&known) => known,
            // In the body of an operator, which comes before the declarations.
            None if self.is_blind => ANY,
            None => {
                let scoped = self.scoped;
                self.declared(&scoped.outside.stored.all[of].of)
            }
        }
    }

    /// For each output the type of its values, as a tick needs it and as a checker that knows it does.
    fn elements(&mut self) -> Vec<(Element, Option<Declared>)> {
        let outputs = &self.scoped.outside.outputs;
        let of = |(k, output): (usize, &Output)| {
            if matches!(output.owner, Owner::Island(_)) || output.first.is_none() {
                return (output.element, output.declared.clone());
            }
            let of = match output.owner {
                Owner::Main => self.sent.get(&k).copied(),
                _ => output.first.map(|first| self.typ(first)),
            };
            let declared = of.and_then(|of| self.types.written(of));
            let element = declared.as_ref().map_or(Element::Other, element_of);
            (element, declared)
        };
        outputs.iter().enumerate().map(of).collect()
    }
}

/// The type of the values of a port as a tick needs it.
fn element_of(of: &Declared) -> Element {
    match of {
        Declared::Int => Element::Int,
        Declared::Float => Element::Float,
        Declared::Bool => Element::Bool,
        Declared::String => Element::String,
        Declared::Unit => Element::Unit,
        Declared::Keyword => Element::Keyword,
        Declared::ShowTime => Element::ShowTime,
        Declared::Duration => Element::Duration,
        Declared::Id => Element::Id,
        Declared::Named(of) => Element::Defined(*of),
        _ => Element::Other,
    }
}
