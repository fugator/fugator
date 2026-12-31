//! What a program has beside `main`: ports (`61-ports`, `60-islands`), effects (`62-effects`), `Stored`
//! (`65-stored`), Controls (`72-sources`) and devices (`86-devices`), with their types. The type of a port of an island stands in
//! its head, and that of a Control its `:default` says; that of an output of `main` the checker of the model does not
//! know where a reader reads it ([`super::result`]).

use std::collections::HashSet;

use super::timeline::OnTop;
use super::types::{ANY, FLOAT, INT, Left, Name, Type, Types, UNIT};
use super::waiting::Later;
use super::{Checker, MISFIT, SIGNATURES};
use crate::device::{self, Shows};
use crate::effect::Goal;
use crate::library::Vector;
use crate::port::{Entry, How, Output, Owner, Read};
use crate::scope::{Declared, Role};
use crate::source::Control;

impl Checker<'_, '_> {
    /// What stands in the heads of the islands and in the declarations.
    pub(super) fn walk_outside(&mut self) {
        let scoped = self.scoped;
        let outside = &scoped.outside;
        for entry in outside.islands.iter().flat_map(|island| &island.outputs) {
            let of = self.type_of_a_port(&entry.declared, entry.events, entry.is_unread);
            if let Some(init) = entry.init {
                self.walk_these([init]);
                self.start_of_a_port(of, init);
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
                let of = self.type_of_a_port(&entry.declared, entry.events, entry.is_unread);
                self.walk_these([init]);
                self.start_of_a_port(of, init); // DEVICE-17
            }
            for (lamp, value) in device.values_of_chains(self.tree) {
                self.walk_these([value]);
                if device::is_a_lamp(self.tree, lamp) {
                    let of = self.declared(&lamp.declared);
                    self.expect(of, self.typ(value), value, MISFIT); // FALLBACK-11
                }
            }
            let otherwise = device.option(":else");
            if let Some(otherwise) = otherwise.filter(|_| device.kind.name == "File") {
                self.walk_these([otherwise]);
                let is_read = device
                    .content
                    .is_some_and(|k| outside.outputs[k].declared.is_some());
                if let Some(entry) = device.file.as_ref().filter(|_| is_read) {
                    let of = self.type_of_a_port(&entry.declared, false, false);
                    self.start_of_a_port(of, otherwise); // FILE-41
                }
            }
        }
        for entry in outside.islands.iter().flat_map(|island| &island.inputs) {
            self.input(entry);
        }
        for (k, stored) in outside.stored.all.iter().enumerate() {
            let of = self.type_of_a_stored(k);
            if of == ANY && stored.of != Declared::Untyped {
                self.report("E-SPEICHER-01", self.line(stored.node));
            }
            self.stored.push(of);
            if let Some(start) = stored.start {
                self.walk_these([start]);
                self.expect(of, self.typ(start), start, MISFIT); // STORE-14
            }
        }
        for (k, control) in outside.sources.controls.iter().enumerate() {
            self.slew_of(control);
            // Where a reader begins with nothing, what hangs on its type has no finding of its own (TYPE-36).
            if control.default.is_none() && outside.sources.without_start.contains(&control.output)
            {
                self.at_end
                    .push(Later::GivenUp(self.controls[k].unwrap_or(ANY)));
            }
        }
    }

    /// The `:slew` of a Control is a `Float` (SRC-14).
    pub(super) fn slew_of(&mut self, control: &Control) {
        if let Some(slew) = control.slew {
            self.walk_these([slew]);
            self.expect(FLOAT, self.typ(slew), slew, MISFIT);
        }
    }

    /// The types of the Controls and the tracks, before anything reads them: what reads another one comes after that, and
    /// what reads itself so reads any type (E-FREI-01).
    pub(super) fn types_on_top(&mut self) {
        let controls = 0..self.scoped.outside.sources.controls.len();
        self.controls = vec![None; controls.len()];
        let tracks = self.begin_with_the_tracks();
        // Beside the definitions alone no other Control says anything of its type.
        let controls = controls.filter(|_| self.alone.is_none());
        let all: Vec<OnTop> = controls.map(OnTop::Control).chain(tracks).collect();
        for first in all {
            // Each with those that it reads and that nobody has looked at.
            let mut within = vec![(first, self.read_on_top(first))];
            while let Some((of, reads)) = within.last_mut() {
                let (of, next) = (*of, reads.pop());
                match next {
                    Some(read) if within.iter().any(|of| of.0 == read) => {}
                    Some(read) => within.push((read, self.read_on_top(read))),
                    None => {
                        within.pop();
                        if self.type_on_top(of).is_some() {
                            continue;
                        }
                        match of {
                            OnTop::Control(k) => {
                                self.controls[k] = Some(self.type_of_a_control(k));
                            }
                            OnTop::Track(k, n) => {
                                self.tracks[k][n] = Some(self.type_of_a_track(k, n));
                            }
                        }
                    }
                }
            }
        }
    }

    pub(super) fn control_of(&self, output: usize) -> Option<usize> {
        let mut controls = self.scoped.outside.sources.controls.iter();
        controls.position(|control| control.output == output)
    }

    /// The type of a Control is that of its `:default`, which nothing outside of it fixes (SRC-25) and which the bounds of
    /// its `:range` have, too (SRC-10). Without a `:default` its readers say it, all of them together (SRC-29).
    pub(super) fn type_of_a_control(&mut self, control: usize) -> Type {
        let control = &self.scoped.outside.sources.controls[control];
        let before = self.met_so_far();
        let of = match control.default {
            Some(default) => {
                self.walk_these([default]);
                self.typ(default)
            }
            None => self.types.left(self.line(control.node), Left::Waits),
        };
        for bound in control.bounds.into_iter().flatten() {
            self.walk_these([bound]);
            self.expect(of, self.typ(bound), bound, MISFIT);
        }
        self.meet_since(before.names, control.node);
        if self.types.has_function(of) {
            self.leave_open_at(control.node, SIGNATURES);
            return ANY;
        }
        if control.has_bounds_to_come {
            // They may make a `Float` of the number (FIND-17).
            self.holes.push(of);
        } else if control.default.is_some() {
            self.fixed_alone(of, control.node, before);
        }
        of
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

    /// The `:init` of a port has its type (PORT-43); at events stands none (PORT-21).
    fn start_of_a_port(&mut self, of: Type, init: usize) {
        if self.types.name(of) != Some(Name::Events) {
            self.expect(of, self.typ(init), init, MISFIT);
        }
    }

    /// The name of an input has the type that its entry names, and so has its `:init` (PORT-20): that is the type of the
    /// port that it reads (PORT-42). After a finding there neither says more.
    fn input(&mut self, entry: &Entry) {
        self.walk_these(entry.init);
        let Role::Read(read) = self.scoped.roles[entry.name] else {
            return;
        };
        let named = self.type_of_a_port(&entry.declared, entry.events, entry.is_unread);
        let output = self.scoped.outside.reads[read].output;
        let output = output.filter(|_| entry.from.is_some());
        let of = match output.is_none_or(|output| self.names_the_type_of(output, named, entry)) {
            true => named,
            false => ANY,
        };
        if let Some(init) = entry.init {
            self.start_of_a_port(of, init);
        }
        let of = match entry.options.how {
            // Behind a word that no reader knows it is of any type (PORT-17).
            _ if self.is_no_way(entry.options.no_word) => ANY,
            How::All if self.types.name(of) != Some(Name::Events) => self.events_of(of),
            _ => of,
        };
        self.bind(entry.name, of);
    }

    /// Whether the type that an input names is that of the output that it reads, as far as that shows here (PORT-42):
    /// what an output of `main` has, its sends say later.
    fn names_the_type_of(&mut self, output: usize, named: Type, entry: &Entry) -> bool {
        let of = &self.scoped.outside.outputs[output];
        let node = entry.node;
        let of = match (&of.declared, of.owner) {
            (_, Owner::Main) => {
                match self.sent.get(&output) {
                    // A clip that sends comes before the islands.
                    Some(&of) => self.soon(Later::Named { of, named, node }),
                    None => {
                        let named_there = self.named_of_main.entry(output).or_default();
                        named_there.push((named, node));
                    }
                }
                if self.is_open_output(output) {
                    self.at_end.push(Later::NamedInTheEnd {
                        output,
                        named,
                        node,
                    });
                }
                return true;
            }
            _ if of.is_double => return true,
            (_, Owner::Show) if of.events => self.events_of(UNIT), // SRC-22
            (_, Owner::Show) => match self.type_of_the_control(output) {
                Some(of) => of,
                None => return true,
            },
            (Some(declared), _) => self.type_of_a_port(declared, of.events, of.is_unread),
            // The entry of the device names a type that nobody can tell.
            (None, _) => {
                let fits = named == ANY
                    || self.types.name(named) == Some(Name::Events) && {
                        let of = self.types.args(named)[0];
                        self.types.now(of) == ANY
                    };
                if !fits {
                    self.report("E-TYP-09", self.line(node));
                }
                return fits;
            }
        };
        self.names(of, named, node)
    }

    /// An input names this type, and what it reads has that one: another is a finding in the line of the entry, and a
    /// value on the GPU is of another than its texel here.
    pub(super) fn names(&mut self, of: Type, named: Type, node: usize) -> bool {
        let met = self.types.met();
        let is_it = self.types.unify(of, named) && self.types.met() == met;
        if !is_it {
            self.report("E-TYP-09", self.line(node));
        }
        is_it
    }

    /// What an entry names: one that says a wrong type fits every other.
    pub(super) fn type_of_a_port(
        &mut self,
        declared: &Declared,
        events: bool,
        is_unread: bool,
    ) -> Type {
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

    /// What a reader reads of `main` or a trigger, or of what does not exist: any type, or events of any.
    fn of_no_island(&mut self, read: &Read) -> Type {
        let known = self.known.clone().zip(read.output);
        let of = known.as_ref();
        let of = of.and_then(|(known, output)| known.outputs[*output].as_ref());
        let is_to_come = |(_, output): &(_, usize)| {
            let of = &self.scoped.outside.outputs[*output];
            of.may_come || of.owner == Owner::Main && of.is_unread
        };
        let value = match of {
            Some(of) => self.declared(of),
            // What a hole may bring to `main` begins with what the reader says (PORT-43).
            None if known.as_ref().is_some_and(is_to_come) => {
                read.init.map_or(ANY, |init| self.typ(init))
            }
            None => ANY,
        };
        match read.seen || self.is_all_of_a_control(read) {
            true => self.events_of(value),
            false => value,
        }
    }

    /// Whether it is a `(control c :read :all)`. It gives events of what it gives else (PORT-41), as `(port show c :read
    /// :all)` gives those of any type.
    fn is_all_of_a_control(&self, read: &Read) -> bool {
        read.events && read.output.is_some() && self.tree.head(read.node) == Some("control")
    }

    /// Whether a word stands behind `:read` that no reader knows (DATA-47).
    fn is_no_way(&self, word: Option<usize>) -> bool {
        word.is_some_and(|word| !self.tree.is_blank(word))
    }

    /// `(port q n)` and `(control n)`: the type of the port, or events of it (PORT-17), and its start value has it, too
    /// (PORT-43). Of two outputs with one name nobody knows which is meant. A hole behind `:read` says whether it is a
    /// value or events, and one behind the `:channels` of an `AudioIn` whether it is one sample or two (FIND-17).
    pub(super) fn read(&mut self, read: usize) -> Type {
        let read = &self.scoped.outside.reads[read];
        let is_to_come = read.no_word.is_some_and(|word| self.tree.is_blank(word));
        let output = read.output.map(|k| &self.scoped.outside.outputs[k]);
        let is_all_of_a_control = self.is_all_of_a_control(read);
        let of = match output.map(|output| (output.owner, &output.declared)) {
            // `control` with `:read :all` gives events of what it gives else (PORT-41), `port` those of any type.
            Some((Owner::Show, _)) if !read.events || is_all_of_a_control => {
                match self.type_of_the_control(read.output.expect("it is there")) {
                    Some(of) => of,
                    None if is_to_come => return self.hole(read.node),
                    None => return self.of_no_island(read),
                }
            }
            // A Control that is not there says nothing of its type, and its reader expects any.
            None if self.reads_a_control(read) => ANY,
            Some((_, Some(declared))) => {
                let output = output.filter(|output| !output.is_double);
                let Some(output) = output else {
                    return match is_to_come {
                        true => self.hole(read.node),
                        false => self.of_no_island(read),
                    };
                };
                self.type_of_a_port(declared, output.events, output.is_unread)
            }
            Some((Owner::Main, _)) if read.output.is_some_and(|k| self.is_open_output(k)) => {
                self.of_an_open_output(read)
            }
            _ if is_to_come => return self.hole(read.node),
            _ => return self.of_no_island(read),
        };
        if let Some(init) = read.init {
            self.start_of_a_port(of, init);
        }
        let is_a_port = output.is_some_and(|output| output.owner != Owner::Show);
        if is_to_come && is_a_port && self.types.name(of) != Some(Name::Events) {
            let events = self.events_of(of);
            return self.one_of(read.node, vec![of, events]);
        }
        if output.is_some_and(|output| output.is_mono_or_stereo) {
            let stereo = self.types.atom(Name::Vector(Vector::STEREO));
            return self.one_of(read.node, vec![FLOAT, stereo]);
        }
        if self.is_no_way(read.no_word) {
            return ANY;
        }
        match read.events && self.types.name(of) != Some(Name::Events) {
            true if output.is_some_and(|output| output.is_unread) => ANY,
            true => self.events_of(of),
            false => of,
        }
    }

    fn is_open_output(&self, output: usize) -> bool {
        let open = self.open_outputs.as_ref();
        open.is_some_and(|open| open.contains(&output))
    }

    /// The type of an output of `main` that no send says alone: its readers say it too, and a cell that begins with one
    /// has it as with a name (PREV-07).
    fn of_an_open_output(&mut self, read: &Read) -> Type {
        let fresh = self.types.var(self.line(read.node));
        let output = read.output.expect("it is there");
        let of = self.type_of_an_output(output, fresh);
        // What waits there at a swap says it too.
        let known = self.known.clone();
        if let Some(given) = known.as_ref().and_then(|of| of.outputs[output].as_ref()) {
            let given = self.declared(given);
            self.types.unify(of, given);
        }
        self.like_names.push(read.node);
        // Without a start value the reader has its finding (PORT-07).
        if read.init.is_none() && !read.seen {
            self.at_end.push(Later::GivenUp(of));
        }
        of
    }

    /// The outputs of `main` that somebody reads, where the sends leave the type of one of them open: it delivers what
    /// `main` reads of an output, or a hole stands there.
    pub(super) fn outputs_left_open(&mut self) -> Option<HashSet<usize>> {
        if self.open_outputs.is_some() {
            return None;
        }
        let outside = &self.scoped.outside;
        let reads = outside.reads.iter().filter_map(|read| read.output);
        let of_main = reads.filter(|&k| outside.outputs[k].owner == Owner::Main);
        let read: HashSet<usize> = of_main.filter(|k| self.sent.contains_key(k)).collect();
        let is_open = read.iter().any(|k| self.types.has_hole(self.sent[k]));
        is_open.then_some(read)
    }

    /// Whether what is sent to this output of `main` may be of this type.
    pub(super) fn takes_what_is_sent(&mut self, output: usize, of: &Declared) -> bool {
        let of = self.declared(of);
        let sent = self.sent.get(&output).copied();
        sent.is_some_and(|sent| self.types.fits(of, sent))
    }

    /// The type of this output of `main`, the same for whoever sends to it or reads it (PORT-34): the one that comes first
    /// in the round says it.
    fn type_of_an_output(&mut self, output: usize, got: Type) -> Type {
        // Who reads it in a hole may still fix it.
        if self.may_be_read {
            self.at_end.push(Later::BesideAHole(got));
        }
        if let Some(&of) = self.sent.get(&output) {
            return of;
        }
        self.sent.insert(output, got);
        for (named, node) in self.named_of_main.remove(&output).unwrap_or_default() {
            self.soon(Later::Named {
                of: got,
                named,
                node,
            });
        }
        got
    }

    /// The type of the Control of this output, any where two have its name, and none where nothing names it.
    fn type_of_the_control(&self, output: usize) -> Option<Type> {
        let controls = &self.scoped.outside.sources.controls;
        let control = self.control_of(output)?;
        let name = &controls[control].name;
        if controls.iter().filter(|of| of.name == *name).count() > 1 {
            return Some(ANY);
        }
        self.controls[control]
    }

    /// Whether a reader reads a Control of a name that none has: `(control c)` and `(port show c)`.
    fn reads_a_control(&self, read: &Read) -> bool {
        let tree = self.tree;
        let parts = tree.children(read.node);
        match tree.head(read.node) {
            Some("control") => true,
            Some("port") => parts.get(1).and_then(|&of| tree.leaf(of)) == Some("show"),
            _ => false,
        }
    }

    /// `(merge a b)` gives any type, as what a reader reads of `main`: the model does not ask whether these are events
    /// (box `signatures`). It says so once more with the one type that they all have ([`Known::merged`]).
    pub(super) fn merge(&mut self, node: usize, args: &[usize]) -> Type {
        let args: Vec<Type> = args.iter().map(|&arg| self.typ(arg)).collect();
        self.soon(Later::Merged {
            args: args.clone(),
            node,
        });
        match self.known.as_ref().is_some_and(|known| known.merged) {
            true => self.of_one_type(&args, node),
            false => ANY,
        }
    }

    /// The type of the first of these, all of them being of one type, as with one signature. What the checker does not know
    /// of one of them another may say, but it says nothing about the others.
    fn of_one_type(&mut self, args: &[Type], node: usize) -> Type {
        let line = self.line(node);
        let mut fresh = Vec::new();
        let args = args
            .iter()
            .map(|&of| self.types.opened(of, line, &mut fresh));
        let args: Vec<Type> = args.collect();
        self.at_end.extend(fresh.into_iter().map(Later::GivenUp));
        let Some((&first, others)) = args.split_first() else {
            return ANY;
        };
        for &other in others {
            if !self.types.unify(first, other) {
                self.give_up(&args);
            }
        }
        first
    }

    /// Of arguments of two types only the signature of `merge` could say what it gives, which the model does not know.
    pub(super) fn merged(&mut self, args: &[Type], node: usize) {
        let numbers = self.once_open_numbers();
        let args: Vec<Type> = args
            .iter()
            .map(|&of| self.as_it_runs(of, &numbers))
            .collect();
        let mut pairs = args.iter().flat_map(|&a| args.iter().map(move |&b| (a, b)));
        // Beyond the limit nothing is compared any more, and the engine stops for that.
        if pairs.any(|(a, b)| self.types.is_large() || !self.types.fits(a, b)) {
            self.leave_open_at(node, SIGNATURES);
        }
    }

    /// What was once open of the types of the numbers without a point.
    fn once_open_numbers(&self) -> HashSet<u32> {
        let numbers = self.literals.iter();
        let numbers = numbers.filter_map(|&(_, of)| self.types.last_open(of));
        numbers.collect()
    }

    /// The type, but an `Int` where a hole may still make a `Float` of one of these numbers: a tick has an `Int` (NUM-08).
    fn as_it_runs(&mut self, of: Type, numbers: &HashSet<u32>) -> Type {
        if self.types.is_too_deep(of) {
            return of;
        }
        let Some(name) = self.types.name(of).filter(|&name| name != Name::Any) else {
            let is_one = self
                .types
                .last_open(of)
                .is_some_and(|v| numbers.contains(&v));
            return if is_one { INT } else { of };
        };
        let parts = self.types.args(of).to_vec();
        if parts.is_empty() {
            return of;
        }
        let parts: Vec<Type> = parts
            .into_iter()
            .map(|part| self.as_it_runs(part, numbers))
            .collect();
        self.types.made(name, &parts)
    }

    /// `(send value -> q)` is a `Unit` (EFFECT-19). Its value has the type of the port at an own output of
    /// an island (PORT-17), at an output of `main` that of the first message to it (PORT-34), and any at
    /// another goal. What an `output` gives, its output says.
    pub(super) fn send(&mut self, value: usize, goal: Goal) -> Type {
        let got = self.typ(value);
        match goal {
            Goal::Main(output) => {
                let want = self.type_of_an_output(output, got);
                self.expect(want, got, value, MISFIT);
            }
            Goal::Own(output) => {
                let output = &self.scoped.outside.outputs[output];
                if let Some(declared) = output.declared.as_ref().filter(|_| !output.is_double) {
                    let want = self.value_of_a_port(declared);
                    self.expect(want, got, value, MISFIT);
                }
            }
            Goal::Shown(sink) | Goal::Told(sink) => self.shown(sink, got, value),
            Goal::Stored(_) | Goal::None => {}
        }
        UNIT
    }

    /// The type of what a program gives to an output for a picture (DEVICE-67) or for sound, to a device as a
    /// message, or to a lamp: its own type, and where it stands for several a list of it (DEVICE-82, DEVICE-83).
    fn shown(&mut self, sink: usize, got: Type, node: usize) {
        let outside = &self.scoped.outside;
        match outside.sinks[sink].shows {
            Shows::Picture | Shows::Sent(_) => self.soon(Later::Presented { of: got, node }),
            Shows::Sound(_) => self.soon(Later::Heard { of: got, node }),
            Shows::Messages(device) => self.soon(Later::Told {
                of: got,
                device,
                node,
            }),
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

    /// A function type stands at no port (FN-27), also at an output of `main` and at a Control, where only a reader may
    /// say so (SRC-29).
    pub(super) fn no_function_is_sent(&mut self) {
        let of_controls = self.controls.iter().flatten();
        let all: Vec<Type> = self.sent.values().chain(of_controls).copied().collect();
        if all.into_iter().any(|of| self.types.has_function(of)) {
            self.leave_open(SIGNATURES);
        }
    }

    /// `(Save x value)` is a `Unit` (STORE-15), and its value has the type of the `Stored`.
    pub(super) fn save(&mut self, of: Option<usize>, value: usize) -> Type {
        let want = self.of_a_stored(of);
        self.expect(want, self.typ(value), value, MISFIT);
        UNIT
    }

    /// `(stored x)` has the type of the `Stored`: any where two have its name, for nothing says which is meant (TYPE-36).
    pub(super) fn of_a_stored(&mut self, of: Option<usize>) -> Type {
        let Some(of) = of else {
            return ANY;
        };
        let all = &self.scoped.outside.stored.all;
        let named = all.iter().filter(|other| other.name == all[of].name);
        if named.count() > 1 {
            return ANY;
        }
        match self.stored.get(of) {
            Some(&known) => known,
            // In the body of an operator, which comes before the declarations.
            None => self.type_of_a_stored(of),
        }
    }

    /// The type that a `Stored` names; any where a value of it would hold events, lie on the GPU, or be nothing without its
    /// file, its font or its picture: none of these is kept (STORE-07).
    fn type_of_a_stored(&mut self, stored: usize) -> Type {
        let scoped = self.scoped;
        let of = self.declared(&scoped.outside.stored.all[stored].of);
        let is_not_kept = |types: &Types, of: Type| {
            matches!(
                types.name(of),
                Some(
                    Name::Raster(_)
                        | Name::Events
                        | Name::Audio
                        | Name::Layout
                        | Name::ToWrite { is_a_picture: true }
                )
            )
        };
        match self.carries(of, is_not_kept) {
            true => ANY,
            false => of,
        }
    }

    /// For each output the type of its values as a tick needs it: where a hole leaves open what is sent to one of `main`,
    /// a number without a point is an `Int` and else a reader begins with a value of that type.
    pub(super) fn types_in_a_tick(&mut self) -> Vec<Option<Declared>> {
        let outside = &self.scoped.outside;
        let numbers = self.once_open_numbers();
        let mut types = self.types_of_outputs();
        for (k, of) in types.iter_mut().enumerate() {
            if of.is_some() || outside.outputs[k].owner != Owner::Main {
                continue;
            }
            let reads = outside.reads.iter().filter(|read| read.output == Some(k));
            let starts = reads.filter_map(|read| self.of[read.init?]);
            let mut may_be: Vec<Type> = self.sent.get(&k).copied().into_iter().collect();
            may_be.extend(starts);
            *of = may_be.into_iter().find_map(|of| {
                let of = self.as_it_runs(of, &numbers);
                self.types.written(of)
            });
        }
        types
    }

    /// For each output the type of its values, where a signature can name it.
    pub(super) fn types_of_outputs(&self) -> Vec<Option<Declared>> {
        let outputs = &self.scoped.outside.outputs;
        let of = |(k, output): (usize, &Output)| {
            output.declared.clone().or_else(|| {
                let of = match output.owner {
                    Owner::Main => *self.sent.get(&k)?,
                    Owner::Show if output.events => UNIT, // SRC-19
                    Owner::Show => self.controls[self.control_of(k)?]?,
                    _ => return None,
                };
                self.types.written(of)
            })
        };
        outputs.iter().enumerate().map(of).collect()
    }
}
