//! `port` and the entries under `:in` and `:out` of an island (`61-ports`): how they are written,
//! which outputs a program has, who reads them, and what the checker finds on that without types.

use std::collections::HashSet;
use std::sync::Arc;

use super::defop::{Declared, Reading};
use super::device::is_a_declaration;
use super::events::Paths;
use super::source::is_source;
use super::{Context, Role, Step, Walk};
use crate::calls::LARGE;
use crate::device::Ports;
use crate::effect::{BUILT_IN, SIGNATURES, TARGETS};
use crate::island::Island;
use crate::leaf::{self, Kind};
use crate::module;
use crate::part::{self, FAULT};
use crate::port::{Entry, How, Options, Output, Outside, Owner, Read, to_input};
use crate::read::Tree;

/// The type of what a pen delivers, which the checker does not know (SRC-03).
const PEN_EVENT: &str = "PenEvent";

impl<'a> Walk<'_, 'a> {
    /// What stands outside of `main`, before the walk begins: a reader may stand before what it reads. An
    /// island whose head has a fault is none, and what one reads of it is like a hole (FIND-12); whether an
    /// `:offset` in a head is a fault hangs on the outputs of all of them (PORT-23).
    pub(super) fn outside(&mut self) {
        self.gather_outside(&HashSet::new());
        let faults = self.faults_of_heads();
        if !faults.is_empty() {
            self.gather_outside(&faults.iter().map(|fault| fault.0).collect());
            self.out.outside.faults = faults;
        }
    }

    fn gather_outside(&mut self, faulty: &HashSet<usize>) {
        let tree = self.tree;
        self.out.outside = Outside::default();
        // The name of an island is taken however and wherever it is written (FIND-11), but a pattern defines nothing
        // (MATCH-01).
        let none = &self.definitions.no_definitions;
        let named = (0..tree.nodes().len())
            .filter(|node| tree.head(*node) == Some("defisland") && !none.contains(node));
        let named = named.filter_map(|node| tree.name(*tree.children(node).get(1)?));
        for name in named {
            // What one reads of two islands with one name is like a hole (TYPE-33).
            if !self.out.outside.written.insert(name.to_string()) {
                self.out.outside.hidden.insert(name.to_string());
            }
        }
        for &top in tree.tops() {
            let children = tree.children(top);
            if let Some(head) = tree.head(top).filter(|head| is_a_declaration(head)) {
                self.declare(top, head);
            }
            match tree.head(top) {
                // One that the program gives the name to declares nothing (LET-11).
                Some("Stored") if !self.has_the_name("Stored") => self.stored_name(children),
                Some("defisland") => {
                    if let Some(island) = self.head_of_island(top, children) {
                        self.outputs_of(island, faulty.contains(&top));
                    }
                }
                // Of one that the program gives the name to no rule says what it is, as of a source.
                Some("Timeline") if !self.has_the_name("Timeline") => self.timeline(top, children),
                Some(head) if is_source(head) => self.source(top, head, children),
                _ => {}
            }
        }
        for &top in tree.tops() {
            if tree.head(top) == Some("Venue") {
                self.declare_in_a_venue(top);
            }
        }
        self.pictures();
        self.outputs_of_main();
        self.out.outside.heads.sort_unstable();
    }

    /// The outputs of an island, and what the show sends to it. One whose head has a fault has none (FIND-12).
    fn outputs_of(&mut self, island: Island, is_faulty: bool) {
        let outside = &mut self.out.outside;
        if is_faulty {
            outside.hidden.insert(island.name);
            return;
        }
        let owner = Owner::Island(outside.islands.len());
        for entry in &island.outputs {
            let output = Output {
                events: entry.events,
                is_unread: entry.is_unread,
                is_of_a_hole: self.tree.is_blank(entry.of),
                init: entry.init,
                ..Output::new(owner, &entry.word)
            };
            outside.add(&island.name, output);
        }
        // What the show sends to an input without `:from` (SRC-08).
        for entry in island.inputs.iter().filter(|entry| entry.from.is_none()) {
            let name = to_input(&island.name, &entry.word);
            let output = Output {
                events: entry.events,
                is_unread: entry.is_unread,
                ..Output::new(Owner::Show, &name)
            };
            outside.add("show", output);
        }
        let entries = island.inputs.iter().chain(&island.outputs);
        let inits = entries.filter_map(|entry| entry.init);
        outside.heads.extend(inits.chain(island.size));
        outside.islands.push(island);
    }

    /// The outputs of `main` (PORT-32): what its expressions send to, unless that is an island, a
    /// declaration, an output for a picture, `show` or `system`. Where the arrow is missing, nobody reads what the
    /// `send` sends.
    fn outputs_of_main(&mut self) {
        let tree = self.tree;
        for main in self.out.main(tree) {
            for node in main..self.out.ends[main] {
                let Some(&[_, value, arrow, target]) = tree.call_of(node) else {
                    continue;
                };
                let Some(target) = tree
                    .name(target)
                    .filter(|_| tree.head(node) == Some("send"))
                else {
                    continue;
                };
                let outside = &mut self.out.outside;
                let is_taken = BUILT_IN.contains(&target)
                    || outside.declared.contains_key(target)
                    || outside.sink(target).is_some()
                    || outside.written.contains(target);
                if !is_taken && outside.of_main(target).is_none() {
                    let is_unread = tree.leaf(arrow) != Some("->");
                    let output = Output {
                        first: (!is_unread).then_some(value),
                        is_unread,
                        ..Output::new(Owner::Main, target)
                    };
                    outside.add("main", output);
                }
            }
        }
        self.outputs_to_come();
    }

    /// The outputs of `main` that something reads and no `send` brings, where one that comes into a hole there may
    /// (FIND-17).
    fn outputs_to_come(&mut self) {
        let tree = self.tree;
        let mut main = self.out.main(tree).into_iter();
        if !main.any(|main| (main..tree.end(main)).any(|node| self.is_a_hole(node))) {
            return;
        }
        let read = (0..tree.nodes().len()).filter_map(|node| match *tree.children(node) {
            [head, main, name, ..] if tree.leaf(head) == Some("port") => {
                tree.name(name).filter(|_| tree.leaf(main) == Some("main"))
            }
            _ => None,
        });
        let mut read: Vec<&str> = read.collect();
        for entry in self.out.outside.islands.iter().flat_map(|of| &of.inputs) {
            let is_of_main = entry.from.and_then(|from| tree.leaf(from)) == Some("main");
            let name = tree.name(entry.name).map(module::written);
            read.extend(name.filter(|_| is_of_main));
        }
        let outside = &mut self.out.outside;
        for name in read {
            let is_taken = BUILT_IN.contains(&name)
                || outside.declared.contains_key(name)
                || outside.written.contains(name);
            if !is_taken && outside.of_main(name).is_none() {
                let output = Output {
                    may_come: true,
                    ..Output::new(Owner::Main, name)
                };
                outside.add("main", output);
            }
        }
    }

    /// What is wrong in the head of an island that is written as one, each with the island and the line: another
    /// word after `:resume` or `:nan-guard` than `true` or `false` (STORE-25, ISLAND-44), and an `:offset` that does not
    /// belong to an input (PORT-23).
    fn faults_of_heads(&self) -> Vec<(usize, u32)> {
        let mut faults = Vec::new();
        for island in &self.out.outside.islands {
            for word in [island.resume, island.guard].into_iter().flatten() {
                if !matches!(self.leaf(word), Some("true" | "false")) {
                    faults.push((island.node, self.line(island.node)));
                }
            }
            if !island.says_how_it_catches_up(self.tree) {
                faults.push((island.node, self.line(island.node)));
            }
            for entry in &island.inputs {
                let source = entry.from.and_then(|from| self.leaf(from));
                let output = source.and_then(|source| self.out.outside.output(source, &entry.word));
                if let (Some(output), Some(offset)) = (output, entry.options.offset)
                    && !self.offset_fits(output, offset, island.samples)
                {
                    faults.push((island.node, self.line(entry.node)));
                }
            }
        }
        faults
    }

    /// The types that the entries name (PORT-17), those of the inputs too: an input has the type that its entry names
    /// (PORT-42), and gives it to what the show sends to it (SRC-08).
    pub(super) fn types_of_ports(&mut self) {
        self.types_of_what_is_brought();
        let mut islands = std::mem::take(&mut self.out.outside.islands);
        for (index, island) in islands.iter_mut().enumerate() {
            for entry in &mut island.outputs {
                entry.declared = self.type_of_a_port(entry);
                let names =
                    |of: &&mut Output| of.owner == Owner::Island(index) && of.name == entry.word;
                for output in self.out.outside.outputs.iter_mut().filter(names) {
                    // Of two of one name the type says nothing (E-NAME-02).
                    output.is_double |= output.declared.is_some();
                    output
                        .declared
                        .get_or_insert_with(|| entry.declared.clone());
                }
            }
        }
        for island in &mut islands {
            for entry in &mut island.inputs {
                if self.is_as_the_pen_says(entry) {
                    entry.is_of_a_pen = true;
                    continue;
                }
                entry.declared = self.type_of_a_port(entry);
                if entry.from.is_some() {
                    continue;
                }
                let outside = &mut self.out.outside;
                let output = outside.output("show", &to_input(&island.name, &entry.word));
                if let Some(output) = output {
                    outside.outputs[output]
                        .declared
                        .get_or_insert_with(|| entry.declared.clone());
                }
            }
        }
        self.out.outside.islands = islands;
        // A `Folder` delivers the name of each file that is written, or why it is not (FILE-89).
        let result = [Declared::String, Declared::Named(self.out.error)];
        let result = Declared::Result(Arc::new(result));
        let outside = &mut self.out.outside;
        for device in &outside.sources.devices {
            if let Ports::Files(port) = device.kind.ports
                && let Some(output) = device.output(port)
            {
                outside.outputs[output].declared = Some(result.clone());
            }
        }
    }

    /// Whether an input reads events of a pen and names them as the pen does, or a port that the device does not have:
    /// the checker does not know the type of these events (SRC-03).
    fn is_as_the_pen_says(&self, entry: &Entry) -> bool {
        let is_named = |of: usize| self.leaf(of) == Some(PEN_EVENT);
        let outside = &self.out.outside;
        let source = entry.from.and_then(|from| self.leaf(from));
        let Some(source) = source.filter(|_| is_named(entry.of)) else {
            return false;
        };
        let Some(device) = outside.sources.device(source) else {
            return false;
        };
        let text = |of: usize, events: bool| match events {
            true => events_of(&self.tree.text(of)),
            false => self.tree.text(of),
        };
        let delivers = |name: &str| match device.kind.ports {
            Ports::Brings(outputs) => {
                let mut outputs = outputs.iter().filter(|of| of.name == name);
                match outputs.any(|of| of.is_of_a_pen()) {
                    true => events_of(PEN_EVENT),
                    false => String::new(),
                }
            }
            _ => device
                .entry(name)
                .map_or(String::new(), |of| text(of.of, of.events)),
        };
        let has_none = outside.output(source, &entry.word).is_none();
        let gives_these = has_none || delivers(&entry.word) == text(entry.of, entry.events);
        let is_a_type_of_the_program = self.definitions.types.contains_key(PEN_EVENT);
        !is_a_type_of_the_program && gives_these
    }

    pub(super) fn type_of_a_port(&mut self, entry: &Entry) -> Declared {
        let mut reading = Reading::default();
        let declared = self.type_in(entry, &mut reading);
        self.read_types(&reading);
        declared
    }

    /// The type of an entry of a device that nobody reads and that has one the device can deliver: the checker looks at
    /// it, and nothing computes with it. None where it is one that the engine lacks.
    pub(super) fn type_of_an_idle_port(&mut self, entry: &Entry) -> Option<Declared> {
        let mut reading = Reading::default();
        let declared = self.type_in(entry, &mut reading);
        let is_lacking = reading.drops_what_the_engine_lacks();
        self.read_types(&reading);
        (!is_lacking).then_some(declared)
    }

    /// The type of a port that nobody reads: the checker does not look at it. None where it is none that the
    /// engine knows.
    pub(super) fn type_of_an_unread_port(&self, entry: &Entry) -> Option<Declared> {
        let mut reading = Reading::default();
        let declared = self.type_in(entry, &mut reading);
        reading.is_understood().then_some(declared)
    }

    fn type_in(&self, entry: &Entry, reading: &mut Reading<'a>) -> Declared {
        let of = match entry.events && self.definitions.types.contains_key("Events") {
            true => self.tree.children(entry.node)[1],
            false => entry.of,
        };
        self.declared(of, 0, reading)
    }

    /// The entries in a vector (PORT-01, DEVICE-01), each of which may say these words; none where one of them is
    /// not written as one.
    pub(super) fn entries(&self, vector: usize, words: &[&str]) -> Option<Vec<Entry>> {
        let entries = self.tree.square(vector)?.iter();
        entries.map(|&k| self.entry(k, words)).collect()
    }

    fn entry(&self, node: usize, known: &[&str]) -> Option<Entry> {
        let &[name, of, ref pairs @ ..] = self.tree.call_of(node)? else {
            return None;
        };
        let word = self.name(name)?;
        let pairs = self.tree.pairs(pairs)?;
        if pairs.iter().any(|(word, _)| !known.contains(word)) {
            return None;
        }
        let options = reader_options(self.tree, &pairs, known);
        let events = self.tree.head(of) == Some("Events");
        // PORT-21.
        if events && (options.read || options.init.is_some()) {
            return None;
        }
        let one = match self.tree.call_of(of) {
            Some(&[_, one]) if events => Some(one),
            _ => None,
        };
        let first = |word: &str| pairs.iter().find(|p| p.0 == word).map(|p| p.1);
        Some(Entry {
            node,
            name,
            word: module::written(word).to_string(),
            of: one.unwrap_or(of),
            declared: Declared::Untyped,
            events,
            is_unread: events && one.is_none(),
            is_of_a_pen: false,
            from: first(":from"),
            init: options.init,
            on: first(":on").is_some(),
            to: first(":to"),
            at: first(":at"),
            count: first(":count"),
            fallback: first(":fallback"),
            options,
        })
    }

    /// The boxes of the model at the words of a reader or an entry.
    fn open_options(&mut self, node: usize, options: &Options) {
        if options.unknown || options.offset.is_some_and(|k| self.number(k).is_none()) {
            self.open_at(node, SIGNATURES);
        }
        if let How::Else(reason) = options.how {
            self.open_at(node, reason);
        }
    }

    pub(super) fn number(&self, node: usize) -> Option<&'a str> {
        self.leaf(node).filter(|t| leaf::kind(t) == Kind::Number)
    }

    /// `(port q n words…)`: reads the output `n` of the island `q`.
    pub(super) fn port_form(&mut self, node: usize, children: &[usize], context: Context) {
        let parts = match children {
            [_, source, port, rest @ ..] => {
                let names = self.name(*source).zip(self.name(*port));
                names.zip(self.tree.pairs(rest))
            }
            _ => None,
        };
        let Some(((source, port), pairs)) = parts else {
            return self.nobody_knows(node, SIGNATURES);
        };
        let options = reader_options(self.tree, &pairs, &[":read", ":init", ":offset"]);
        self.open_options(node, &options);
        self.no_word(options.no_word);
        self.of_a_source(node, (children[1], children[2]), false);
        self.reader(node, node, (source, port), &options, None);
        self.steps.push(Step::Leave(node));
        self.start_value(options.init, context);
    }

    /// `(merge a b)` (EACH-33). What it gives without an argument, its signature would say.
    pub(super) fn merge_form(&mut self, node: usize, args: &[usize], context: Context) {
        if args.is_empty() {
            self.open_at(node, SIGNATURES);
        }
        self.out.roles[node] = Role::Merge(args.to_vec());
        self.children(node, args, context);
    }

    /// The input `k` of an island: it reads what `(port q n)` with the same words reads (PORT-20).
    pub(super) fn input(&mut self, island: usize, k: usize) {
        let of = &self.out.outside.islands[island];
        let (name, entry) = (of.name.clone(), of.inputs[k].clone());
        self.open_options(entry.node, &entry.options);
        self.no_word(entry.options.no_word);
        let source = entry.from.map(|from| self.leaf(from).unwrap_or(""));
        let outside = &self.out.outside;
        let is_a_trigger = |source: &str| outside.sources.triggers.contains_key(source);
        let to_it = to_input(&name, &entry.word);
        let read = match source {
            // SRC-08.
            None => ("show", to_it.as_str()),
            // SRC-22.
            Some(trigger) if is_a_trigger(trigger) => ("show", trigger),
            Some(source) => (source, entry.word.as_str()),
        };
        if let Some(from) = entry.from {
            self.of_a_source(entry.node, (from, entry.name), true);
        }
        if entry.on {
            self.open_at(entry.node, SIGNATURES);
        }
        self.reader(entry.name, entry.node, read, &entry.options, Some(&entry));
        let read = self
            .out
            .outside
            .reads
            .last_mut()
            .expect("it was just noted");
        read.seen = entry.events || entry.options.how == How::All;
        // The model gives such an input the one value of a Control as its events.
        let control = read
            .output
            .and_then(|output| self.out.outside.sources.control(output));
        if entry.events && control.is_some() {
            self.open_at(entry.node, part::FAULT);
        }
    }

    /// What stands under `:out` of an island beside its names. What `:to` names is an output for a picture or light
    /// (PORT-45, PORT-47).
    pub(super) fn output_entries(&mut self, island: usize) {
        for k in 0..self.out.outside.islands[island].outputs.len() {
            let entry = self.out.outside.islands[island].outputs[k].clone();
            self.open_options(entry.node, &entry.options);
            if entry.options.no_word.is_some() {
                self.open_at(entry.node, SIGNATURES);
            }
            if let Some(to) = entry.to {
                let target = self.tree.text(to);
                if BUILT_IN.contains(&target.as_str()) {
                    self.open_at(entry.node, TARGETS);
                } else if let Some(sink) = self.out.outside.sink(&target) {
                    if let Some(own) = self.out.outside.own(island, &entry.word) {
                        self.out.outside.outputs[own].to = Some(sink);
                    }
                } else {
                    self.is_no_output(entry.node, (to, &target));
                }
            }
        }
    }

    /// Notes a reader and what the checker finds on it, in the line of the node `at`. It may be this input of an
    /// island.
    fn reader(
        &mut self,
        node: usize,
        at: usize,
        (source, port): (&str, &str),
        options: &Options,
        input: Option<&Entry>,
    ) {
        let (line, is_input) = (self.line(at), input.is_some());
        let output = self.out.outside.output(source, port);
        if source == "show" {
            self.beside_a_show(node, port);
        }
        let reads_all = options.how == How::All;
        // A hole behind `:read` may still be `:all`, and one for the type of the port one with Events (FIND-17).
        let reads_somehow = options.no_word.is_some_and(|word| self.is_a_hole(word));
        let mut events = reads_all;
        if let Some(output) = output {
            let of = &self.out.outside.outputs[output];
            // What `show` sends to an input has the type of the input itself (SRC-08), also where an island before it
            // has the same names (E-NAME-02).
            let own = input.filter(|entry| entry.from.is_none());
            let is_of_a_hole = own.map_or(of.is_of_a_hole, |own| self.tree.is_blank(own.of));
            let of = own.map_or((of.events, of.init), |own| (own.events, own.options.init));
            events |= of.0;
            let begins = of.1.is_some() || self.out.outside.outputs[output].before.is_some();
            let is_unneeded = events || reads_somehow || is_of_a_hole;
            let has_no_start = options.init.is_none() && !begins;
            // PORT-21: at an input that names events its head is not written as one.
            let is_too_much = of.0 && !is_input && (options.read || options.init.is_some());
            let is_a_control = self.out.outside.sources.control(output).is_some();
            let may_come = self.out.outside.outputs[output].may_come;
            if may_come {
                let reader = (line, !is_unneeded && has_no_start);
                self.out.effects.to_come.push(reader);
            } else if !is_unneeded && has_no_start {
                self.found("E-PORT-02", line);
                if is_a_control {
                    self.out.outside.sources.without_start.insert(output);
                }
            }
            if is_too_much {
                self.found("E-FORM-03", line);
            }
            // A Control read as an output of `show` (PORT-41).
            if reads_all && is_a_control {
                self.open_at(node, SIGNATURES);
            }
        }
        self.out.roles[node] = Role::Read(self.out.outside.reads.len());
        self.reads_from(Read {
            node,
            output,
            events,
            seen: events && output.is_some(),
            init: options.init,
            offset: options.offset,
            no_word: options.no_word,
            is_input,
        });
    }

    /// Whether something stands in the place of a name, and just the same in the declaration of a source: the model
    /// compares the texts.
    fn is_declared_as_no_name(&self, named: usize) -> bool {
        let tree = self.tree;
        let is_the_same = |&top: &usize| {
            let declared = tree.children(top).get(1);
            let declared = declared.filter(|_| tree.head(top) != Some("defisland"));
            declared.is_some_and(|&of| self.leaf(of).is_none() && tree.text(of) == tree.text(named))
        };
        self.leaf(named).is_none() && tree.tops().iter().any(is_the_same)
    }

    /// What the checker finds at the name of what is read and at the output it is read from: each rule for itself, so
    /// that a name which two things have can give two findings.
    fn of_a_source(&mut self, at: usize, (named, called): (usize, usize), is_input: bool) {
        if self.is_declared_as_no_name(named) {
            return self.open_at(at, FAULT);
        }
        let [source, port] = [named, called].map(|node| self.leaf(node).unwrap_or_default());
        // An input is written like every name that something binds.
        let port = module::written(port);
        let outside = &self.out.outside;
        let mut devices = outside.sources.devices.iter();
        let is_a_device = outside.sources.device(source).is_some();
        let declared = outside.declared.get(source).copied();
        let has_none = outside.output(source, port).is_none();
        let is_an_island = outside.is_an_island(source);
        let is_written = outside.written.contains(source);
        let is_a_trigger = outside.sources.triggers.contains_key(source);
        let is_built_in = source == "main" || BUILT_IN.contains(&source);
        let is_known = is_built_in || is_written || declared.is_some();
        let is_wrong = [
            // SRC-02. Without its entries nobody knows what a device brings, and which of the two is meant where an
            // island has its name.
            has_none && !is_written && devices.any(|of| of.name == source && of.entries.is_some()),
            // SRC-23.
            is_a_trigger && !is_input,
            // PORT-18, PORT-19. An island with a fault is like a hole, and so are two with one name (TYPE-33).
            has_none
                && match source {
                    "main" => true,
                    // What a use may bring, that a program may have (MOD-52). An input binds the name, whatever the
                    // module sees.
                    "show" if is_input => !self.is_unsure(called),
                    "show" => !self.may_be_brought(called),
                    _ => is_an_island,
                },
            // PORT-51.
            declared == Some(true) && !is_written && !is_a_trigger && !is_a_device,
            // PORT-44.
            !is_known && !self.may_be_brought(named),
        ];
        let mut devices = outside.sources.devices.iter();
        let is_unsaid = has_none && devices.any(|of| of.name == source && of.entries.is_none());
        if source == "system" {
            self.open_at(at, TARGETS);
        } else if is_unsaid {
            // What it brings a hole leaves open, and the model fails there.
            self.open_at(at, FAULT);
        } else if declared == Some(false) {
            // The model stops at a declaration that it does not know, but not at the name of a `Venue`.
            self.open_at(at, FAULT);
        }
        for _ in is_wrong.into_iter().filter(|&is_wrong| is_wrong) {
            self.found("E-PORT-03", self.line(at));
        }
    }

    /// PORT-23: `:offset` stands at events that an island on the sample clock reads, and is a whole
    /// number of at least 0. What is no number has no finding.
    fn offset_fits(&self, output: usize, offset: usize, samples: bool) -> bool {
        let Some(text) = self.number(offset) else {
            return true;
        };
        let is_negative = text.strip_prefix('-');
        let is_negative = is_negative.is_some_and(|digits| digits.bytes().any(|b| b != b'0'));
        self.out.outside.outputs[output].events && samples && !text.contains('.') && !is_negative
    }

    /// What only the whole program shows: an `:offset` in an island that is not on the sample clock (PORT-23), and an
    /// `:init` in the head of an island that is not free of its surroundings (PORT-22).
    pub(super) fn readers(&mut self) {
        let mut paths = Paths::new(&self.out);
        let mut found = self.offsets(&mut paths);
        if !self.out.outside.heads.is_empty() {
            let reading = self.reading_or_acting();
            for island in &self.out.outside.islands {
                for entry in island.inputs.iter().chain(&island.outputs) {
                    if entry
                        .init
                        .is_some_and(|init| self.is_bound_outside(init, &reading))
                    {
                        found.push(("E-FREI-01", entry.node));
                    }
                }
            }
        }
        if paths.is_large() {
            self.unstated(LARGE);
        }
        for (code, node) in found {
            self.found(code, self.line(node));
        }
    }

    /// PORT-23 at a `port`: the islands that read there are those whose bodies reach it.
    fn offsets(&self, paths: &mut Paths<'_>) -> Vec<(&'static str, usize)> {
        let outside = &self.out.outside;
        let reads = outside.reads.iter().filter(|read| !read.is_input);
        let offsets = reads.filter_map(|read| Some((read.node, read.output?, read.offset?)));
        let offsets: Vec<(usize, usize, usize)> = offsets.collect();
        if offsets.is_empty() {
            return Vec::new();
        }
        let mut places = self.out.main(self.tree);
        let whole = outside.islands.iter().filter(|island| !island.samples);
        places.extend(whole.flat_map(|island| &island.body));
        let reached = paths.reached(&places);
        let wrong = offsets
            .into_iter()
            .filter(|&(node, output, offset)| !self.offset_fits(output, offset, !reached[node]));
        wrong.map(|(node, ..)| ("E-FORM-03", node)).collect()
    }
}

/// How the type of events of these is written.
fn events_of(of: &str) -> String {
    format!("(Events {of})")
}

pub(super) fn reader_options(tree: &Tree<'_>, pairs: &[(&str, usize)], known: &[&str]) -> Options {
    let mut out = Options::default();
    let mut words = HashSet::new();
    for &(word, value) in pairs {
        if !words.insert(word) || !known.contains(&word) {
            out.unknown = true;
            continue;
        }
        match word {
            ":init" => out.init = Some(value),
            ":offset" => out.offset = Some(value),
            ":read" => {
                out.read = true;
                out.how = match tree.leaf(value) {
                    Some(":all") => How::All,
                    Some(":interpolated") => How::Else(part::LIBRARY),
                    word => {
                        out.no_word = (word != Some(":latest")).then_some(value);
                        How::Latest
                    }
                };
            }
            _ => {}
        }
    }
    out
}
