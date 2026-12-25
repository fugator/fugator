//! What a program has beside `main`: ports (`61-ports`, `60-islands`), effects (`62-effects`), `Stored`
//! (`65-stored`), Controls (`72-sources`) and devices (`86-devices`), with their types. The type of a port of an island stands in
//! its head; that of an output of `main` and of a Control the checker of the model does not know where a
//! reader reads it ([`super::result`]).

use std::collections::HashSet;

use super::types::{ANY, FLOAT, Name, Type, Types, UNIT};
use super::waiting::Later;
use super::{Checker, MISFIT, SIGNATURES};
use crate::device::Shows;
use crate::effect::Goal;
use crate::part::FAULT;
use crate::port::{Entry, How, Output, Owner, Read};
use crate::scope::{Declared, Role};
use crate::source::Control;

/// Two questions of the model: whether an input may name another type than the port has that it reads,
/// and whether a number without a point is a `Float` at a port.
const ANOTHER_TYPE: &str = "NR-135";
const NUMBER_AT_A_PORT: &str = "NR-136";

impl Checker<'_, '_> {
    /// What stands in the heads of the islands and in the declarations.
    pub(super) fn walk_outside(&mut self) {
        let scoped = self.scoped;
        let outside = &scoped.outside;
        for entry in outside.islands.iter().flat_map(|island| &island.outputs) {
            if let Some(init) = entry.init {
                self.walk_these([init]);
                self.start_of_a_port(entry, init);
            }
            // PORT-45.
            if let Some(sink) = entry.to.and_then(|to| outside.sink(&self.tree.text(to))) {
                let of = self.value_of_a_port(&entry.declared);
                self.shown(sink, of, entry.node);
            }
        }
        for device in &outside.sources.devices {
            for &entry in &device.starts {
                let entry = &device.entries.as_ref().expect("they are written as such")[entry];
                let init = entry.init.expect("it has a start value");
                self.walk_these([init]);
                self.start_of_a_port(entry, init); // DEVICE-17
            }
        }
        for entry in outside.islands.iter().flat_map(|island| &island.inputs) {
            self.input(entry);
        }
        for stored in &outside.stored.all {
            let of = self.declared(&stored.of);
            self.stored.push(of);
            let is_not_kept = |types: &Types, of: Type| {
                matches!(types.name(of), Some(Name::Raster(_) | Name::Events))
            };
            if self.carries(of, is_not_kept) {
                // Neither a value of the GPU nor events are kept (STORE-07). The model finds no raster, and events
                // not in a field or a payload.
                self.unstated.get_or_insert(FAULT);
            }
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
    /// (SRC-14). Without a `:default` nothing says what type the bounds have (box `library`).
    pub(super) fn control(&mut self, control: &Control) {
        if let Some(default) = control.default {
            self.walk_these([default]);
            for bound in control.bounds.into_iter().flatten() {
                self.walk_these([bound]);
                self.expect(self.typ(default), self.typ(bound), bound, MISFIT);
            }
        }
        if let Some(slew) = control.slew {
            self.walk_these([slew]);
            self.expect(FLOAT, self.typ(slew), slew, MISFIT);
        }
    }

    /// Each `:default` of a Control that is a function.
    pub(super) fn functions_of_controls(&self) -> HashSet<usize> {
        let controls = self.scoped.outside.sources.controls.iter();
        let defaults = controls.filter_map(|control| control.default);
        defaults
            .filter(|&default| self.types.is_function(self.typ(default)))
            .collect()
    }

    /// The type of one value of a port of an island (PORT-17).
    fn value_of_a_port(&mut self, of: &Declared) -> Type {
        let of = self.declared(of);
        if self.types.has_function(of) {
            self.leave_open(SIGNATURES);
            return ANY;
        }
        of
    }

    /// The `:init` of a port has its type; at events stands none (PORT-21).
    fn start_of_a_port(&mut self, entry: &Entry, init: usize) {
        if !entry.events {
            let want = self.value_of_a_port(&entry.declared);
            self.at_the_end(want, init);
        }
    }

    /// The name of an input has the type of what it reads, and its `:init` that of the port (PORT-20).
    fn input(&mut self, entry: &Entry) {
        let Role::Read(read) = self.scoped.roles[entry.name] else {
            self.walk_these(entry.init);
            return;
        };
        let read = &self.scoped.outside.reads[read];
        let output = read.output.map(|k| (k, &self.scoped.outside.outputs[k]));
        let of_an_island = output.and_then(|(_, output)| {
            let declared = output.declared.as_ref()?;
            Some((declared, output.events, output.is_unread))
        });
        let (declared, events, is_unread) = match (entry.from, of_an_island) {
            // What the show sends to it has the type that it names (SRC-08).
            (None, _) => (&entry.declared, entry.events, entry.is_unread),
            (Some(_), Some(of)) => of,
            (Some(_), None) => {
                self.walk_these(entry.init);
                let of = self.of_no_island(read);
                self.bind(entry.name, of);
                return;
            }
        };
        let mine = self.type_of_a_port(&entry.declared, entry.events, entry.is_unread);
        let of = self.type_of_a_port(declared, events, is_unread);
        if !self.types.fits(mine, of) {
            self.leave_open_at(entry.node, ANOTHER_TYPE);
            return;
        }
        self.walk_these(entry.init);
        if let Some(init) = entry.init.filter(|_| !events) {
            self.at_the_end(of, init);
        }
        let of = match entry.options.how {
            How::All if !events => self.events_of(of),
            _ => of,
        };
        self.bind(entry.name, of);
    }

    /// What an entry names: one that says a wrong type fits every other.
    fn type_of_a_port(&mut self, declared: &Declared, events: bool, is_unread: bool) -> Type {
        let value = self.value_of_a_port(declared);
        match events {
            true if is_unread => ANY,
            true => self.events_of(value),
            false => value,
        }
    }

    fn events_of(&mut self, of: Type) -> Type {
        self.types.made(Name::Events, &[of])
    }

    /// What a reader reads of `main`, `show` or a device, or of what does not exist: any type, or events
    /// of any.
    fn of_no_island(&mut self, read: &Read) -> Type {
        let known = self.known.zip(read.output);
        let of = known.and_then(|(known, output)| known.outputs[output].as_ref());
        let start = known.and_then(|(known, output)| {
            let start = read.init.filter(|_| known.as_the_start.contains(&output))?;
            Some(self.typ(start))
        });
        let value = of.map(|of| self.declared(of)).or(start).unwrap_or(ANY);
        match read.seen {
            true => self.events_of(value),
            false => value,
        }
    }

    /// `(port q n)` and `(control n)`: the type of the port, or events of it (PORT-17). Of two outputs with
    /// one name nobody knows which is meant.
    pub(super) fn read(&mut self, read: usize) -> Type {
        let read = &self.scoped.outside.reads[read];
        let output = read.output.map(|k| &self.scoped.outside.outputs[k]);
        let Some(output) = output.filter(|output| !output.is_double) else {
            return self.of_no_island(read);
        };
        let Some(declared) = &output.declared else {
            return self.of_no_island(read);
        };
        let value = self.value_of_a_port(declared);
        if let Some(init) = read.init.filter(|_| !output.events) {
            self.at_the_end(value, init);
        }
        match read.events {
            true if output.is_unread => ANY,
            true => self.events_of(value),
            false => value,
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
            self.leave_open_at(node, NUMBER_AT_A_PORT);
            let open = self.types.open(got);
            self.asked.extend(open);
            self.types.let_go = true; // The calls of own signs look at it.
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

    /// `(merge a b)` gives any type, as what a reader reads of `main`: the model does not ask whether these are events
    /// (box `signatures`). It says so once more with the type of the first one ([`Known::merged`]).
    pub(super) fn merge(&mut self, node: usize, args: &[usize]) -> Type {
        let args: Vec<Type> = args.iter().map(|&arg| self.typ(arg)).collect();
        let first = args.first().copied();
        self.soon(Later::Merged { args, node });
        let knows = self.known.is_some_and(|known| known.merged);
        first.filter(|_| knows).unwrap_or(ANY)
    }

    /// Of arguments of two types only the signature of `merge` could say what it gives, which the model does not know.
    /// A number without a point fits a `Float` there, and yet stays an `Int` in the model, so that some events are one
    /// and some the other ([`FAULT`], #786); that shows once each of these numbers has its type.
    pub(super) fn merged(&mut self, args: &[Type], node: usize) {
        let mut pairs = args.iter().flat_map(|&a| args.iter().map(move |&b| (a, b)));
        // Beyond the limit nothing is compared any more, and the engine stops for that.
        if pairs.any(|(a, b)| self.types.is_large() || !self.types.fits(a, b)) {
            let is_fixed = self.known.is_some_and(|known| known.floats.is_some());
            self.leave_open_at(node, if is_fixed { FAULT } else { SIGNATURES });
        }
    }

    /// `(send value -> q)` is a `Unit` (EFFECT-19). Its value has the type of the port at an own output of
    /// an island (PORT-17), at an output of `main` that of the first message to it (PORT-34), and any at
    /// another goal. What an `output` gives, its output says.
    pub(super) fn send(&mut self, value: usize, goal: Goal) -> Type {
        let got = self.typ(value);
        match goal {
            Goal::Main(output) => {
                let want = *self.sent.entry(output).or_insert(got);
                self.expect(want, got, value, MISFIT);
            }
            Goal::Own(output) => {
                let output = &self.scoped.outside.outputs[output];
                if let Some(declared) = output.declared.as_ref().filter(|_| !output.is_double) {
                    let want = self.value_of_a_port(declared);
                    self.at_the_end(want, value);
                }
            }
            Goal::Shown(sink) => self.shown(sink, got, value),
            Goal::Stored(_) | Goal::None => {}
        }
        UNIT
    }

    /// The type of what a program gives to an output for a picture (DEVICE-67), or to a lamp: its own type, and
    /// where it stands for several a list of it (DEVICE-82, DEVICE-83).
    fn shown(&mut self, sink: usize, got: Type, node: usize) {
        let outside = &self.scoped.outside;
        match outside.sinks[sink].shows {
            Shows::Picture => self.soon(Later::Presented { of: got, node }),
            Shows::Light { device, entry } => {
                let lamp = outside.lamp(device, entry);
                let of = self.declared(&lamp.declared);
                let of = match lamp.events {
                    true => self.events_of(of),
                    false => of,
                };
                let want = match lamp.count {
                    Some(_) => self.types.list(of),
                    None => of,
                };
                self.expect(want, got, node, MISFIT);
            }
        }
    }

    /// A function type stands at no port (FN-27). At an output of `main` the model lets it by, and sends the
    /// function ([`FAULT`]).
    pub(super) fn no_function_is_sent(&mut self) {
        let sent: Vec<Type> = self.sent.values().copied().collect();
        if sent.into_iter().any(|of| self.types.has_function(of)) {
            self.leave_open(FAULT);
        }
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

    /// For each output the type of its values, where a signature can name it.
    pub(super) fn types_of_outputs(&self) -> Vec<Option<Declared>> {
        let outputs = &self.scoped.outside.outputs;
        let of = |(k, output): (usize, &Output)| {
            output.declared.clone().or_else(|| {
                let of = match output.owner {
                    Owner::Main => *self.sent.get(&k)?,
                    Owner::Show if output.events => UNIT, // SRC-19
                    _ => self.typ(output.first?),
                };
                self.types.written(of)
            })
        };
        outputs.iter().enumerate().map(of).collect()
    }
}
