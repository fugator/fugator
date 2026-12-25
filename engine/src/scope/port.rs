//! `port` and the entries under `:in` and `:out` of an island (`61-ports`): how they are written,
//! which outputs a program has, who reads them, and what the checker finds on that without types.

use std::collections::HashSet;

use super::defop::{Declared, Reading};
use super::device::is_a_declaration;
use super::events::Paths;
use super::source::is_source;
use super::{Context, KERN_FORMS, Role, Step, Walk};
use crate::calls::LARGE;
use crate::device::Ports;
use crate::effect::{BUILT_IN, SIGNATURES, TARGETS};
use crate::island::Island;
use crate::leaf::{self, Kind};
use crate::part::{self, FAULT};
use crate::port::{Entry, How, Options, Output, Outside, Owner, Read, to_input};
use crate::read::Tree;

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
        // The name of an island is taken however and wherever it is written (FIND-11).
        let named = (0..tree.nodes().len()).filter(|&node| tree.head(node) == Some("defisland"));
        let named = named.filter_map(|node| tree.name(*tree.children(node).get(1)?));
        self.out.outside.written = named.map(str::to_string).collect();
        for &top in tree.tops() {
            let children = tree.children(top);
            // A chain is an expression, also where it stands for the call of something that is declared (DEFOP-31).
            let head = tree.head(top).filter(|_| !tree.is_a_chain(top));
            if let Some(head) = head.filter(|head| is_a_declaration(head)) {
                self.declare(top, head);
            }
            match head {
                // One that the program gives the name to declares nothing (LET-11).
                Some("Stored") if !self.has_the_name("Stored") => self.stored_name(children),
                Some("defisland") => {
                    if let Some(island) = self.head_of_island(top, children) {
                        self.outputs_of(island, faulty.contains(&top));
                    }
                }
                Some(head) if is_source(head) => self.source(top, head, children),
                _ => {}
            }
        }
        for &top in tree.tops() {
            if tree.head(top) == Some("Venue") && !tree.is_a_chain(top) {
                self.declare_in_a_venue(top);
            }
        }
        self.pictures();
        self.outputs_of_main();
        self.out.outside.heads.sort_unstable();
    }

    /// The outputs of an island, and what the show sends to it. One whose head has a fault has none, and it
    /// hides a later one of its name.
    fn outputs_of(&mut self, island: Island, is_faulty: bool) {
        let outside = &mut self.out.outside;
        if is_faulty {
            if !outside
                .islands
                .iter()
                .any(|other| other.name == island.name)
            {
                outside.hidden.insert(island.name);
            }
            return;
        }
        let owner = Owner::Island(outside.islands.len());
        for entry in &island.outputs {
            let output = Output {
                events: entry.events,
                is_unread: entry.is_unread,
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
        outside.heads.extend(entries.filter_map(|entry| entry.init));
        outside.islands.push(island);
    }

    /// The outputs of `main` (PORT-32): what its expressions send to, unless that is an island, a
    /// declaration, an output for a picture, `show` or `system`.
    fn outputs_of_main(&mut self) {
        let tree = self.tree;
        for main in self.out.main(tree) {
            for node in main..self.out.ends[main] {
                let misread = tree.misread_goal(node).map(str::to_string);
                self.out.outside.misread.extend(misread);
                let Some(&[_, value, _, target]) = tree.call_of(node) else {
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
                    let output = Output {
                        first: Some(value),
                        ..Output::new(Owner::Main, target)
                    };
                    outside.add("main", output);
                }
            }
        }
    }

    /// What is wrong in the head of an island that is written as one, each with the island and the line: another
    /// word after `:resume` than `true` or `false` (STORE-25), and an `:offset` that does not belong to an
    /// input (PORT-23).
    fn faults_of_heads(&self) -> Vec<(usize, u32)> {
        let mut faults = Vec::new();
        for island in &self.out.outside.islands {
            let resume = island.resume.map(|word| self.leaf(word));
            if resume.is_some_and(|word| !matches!(word, Some("true" | "false"))) {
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

    /// The types that the entries name (PORT-17). The checker reads that of an input only where it knows what
    /// the input reads: what the show sends to it, or an output of an island or of a device that names its types.
    pub(super) fn types_of_ports(&mut self) {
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
                let outside = &self.out.outside;
                let output = match entry.from.map(|from| self.leaf(from)) {
                    None => outside.output("show", &to_input(&island.name, &entry.word)),
                    Some(source) => source.and_then(|source| outside.output(source, &entry.word)),
                };
                let is_known = output.is_some_and(|output| {
                    let of = &outside.outputs[output];
                    let is_typed = match of.owner {
                        Owner::Island(_) => true,
                        Owner::Device(k) => {
                            let names = outside.sources.devices[k].names_its_outputs();
                            names || of.declared.is_some()
                        }
                        Owner::Main | Owner::Show => false,
                    };
                    entry.from.is_none() || is_typed
                });
                if !is_known {
                    continue;
                }
                entry.declared = self.type_of_a_port(entry);
                if let Some(output) = output.filter(|_| entry.from.is_none()) {
                    let output = &mut self.out.outside.outputs[output];
                    output
                        .declared
                        .get_or_insert_with(|| entry.declared.clone());
                }
            }
        }
        self.out.outside.islands = islands;
    }

    pub(super) fn type_of_a_port(&mut self, entry: &Entry) -> Declared {
        let mut reading = Reading::default();
        let declared = self.type_in(entry, &mut reading);
        self.read_types(&reading);
        declared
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
        let &[name, of, ref pairs @ ..] = self.part_of(node)? else {
            return None;
        };
        let word = self.name(name)?;
        let pairs = self.tree.pairs(pairs)?;
        if pairs.iter().any(|(word, _)| !known.contains(word)) {
            return None;
        }
        let options = reader_options(self.tree, &pairs, known);
        let kind = self.part_of(of);
        let events = kind.is_some_and(|kind| self.leaf(kind[0]) == Some("Events"));
        // PORT-21.
        if events && (options.read || options.init.is_some()) {
            return None;
        }
        let one = match kind {
            Some(&[_, one]) if events => Some(one),
            _ => None,
        };
        let first = |word: &str| pairs.iter().find(|p| p.0 == word).map(|p| p.1);
        Some(Entry {
            node,
            name,
            word: word.to_string(),
            of: one.unwrap_or(of),
            declared: Declared::Untyped,
            events,
            is_unread: events && one.is_none(),
            from: first(":from"),
            init: options.init,
            on: first(":on").is_some(),
            to: first(":to"),
            at: first(":at"),
            count: first(":count"),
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
        self.of_a_source(node, (children[1], children[2]), false);
        self.reader(node, node, (source, port), &options, None);
        self.steps.push(Step::Leave(node));
        self.start_value(options.init, context);
    }

    /// The input `k` of an island: it reads what `(port q n)` with the same words reads (PORT-20).
    pub(super) fn input(&mut self, island: usize, k: usize) {
        let of = &self.out.outside.islands[island];
        let (name, entry) = (of.name.clone(), of.inputs[k].clone());
        self.open_options(entry.node, &entry.options);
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
        let mut events = reads_all;
        if let Some(output) = output {
            let of = &self.out.outside.outputs[output];
            // What `show` sends to an input has the type of the input itself (SRC-08), also where an island before it
            // has the same names (E-NAME-02).
            let own = input.filter(|entry| entry.from.is_none());
            let of = own.map_or((of.events, of.init), |own| (own.events, own.options.init));
            events |= of.0;
            let begins = of.1.is_some() || self.out.outside.outputs[output].before.is_some();
            let has_no_start = options.init.is_none() && !begins;
            // PORT-21: at an input that names events its head is not written as one.
            let is_too_much = of.0 && !is_input && (options.read || options.init.is_some());
            let is_a_control = self.out.outside.sources.control(output).is_some();
            if !events && has_no_start {
                self.found("E-PORT-02", line);
            }
            if is_too_much {
                self.found("E-FORM-03", line);
            }
            // A Control read as an output of `show` (PORT-41).
            if reads_all && is_a_control {
                self.open_at(node, SIGNATURES);
            }
        }
        // What a `Folder` says of each file, whether it was written, is a `Result` (FILE-89).
        let devices = &self.out.outside.sources.devices;
        let is_a_result = devices.iter().any(|of| {
            matches!(of.kind.ports, Ports::Files(name) if name == port) && of.name == source
        });
        if is_a_result && output.is_some() {
            self.open_at(node, part::LIBRARY);
        }
        self.out.roles[node] = Role::Read(self.out.outside.reads.len());
        self.reads_from(Read {
            node,
            output,
            events,
            seen: events && output.is_some(),
            init: options.init,
            offset: options.offset,
            is_input,
        });
    }

    /// What the checker finds at the name of what is read and at the output it is read from: each rule for itself, so
    /// that a name which two things have can give two findings.
    fn of_a_source(&mut self, at: usize, (named, called): (usize, usize), is_input: bool) {
        let [source, port] = [named, called].map(|node| self.leaf(node).unwrap_or_default());
        let outside = &self.out.outside;
        let mut devices = outside.sources.devices.iter();
        let is_a_device = outside.sources.device(source).is_some();
        let declared = outside.declared.get(source).copied();
        let has_none = outside.output(source, port).is_none();
        let is_an_island = outside.is_an_island(source);
        let is_a_trigger = outside.sources.triggers.contains_key(source);
        let is_built_in = source == "main" || BUILT_IN.contains(&source);
        let is_known = is_built_in || outside.written.contains(source) || declared.is_some();
        let is_wrong = [
            // SRC-02. Without its entries nobody knows what a device brings.
            has_none
                && !is_an_island
                && devices.any(|of| of.name == source && of.entries.is_some()),
            // SRC-23.
            is_a_trigger && !is_input,
            // PORT-18, PORT-19. An island with a fault is like a hole.
            has_none
                && match source {
                    "main" => true,
                    // What a use may bring, that a program may have (MOD-52).
                    "show" => !self.may_be_brought(called),
                    _ => is_an_island,
                },
            // PORT-51.
            declared == Some(true) && !is_an_island && !is_a_trigger && !is_a_device,
            // PORT-44.
            !is_known && !self.may_be_brought(named),
        ];
        if source == "main" && self.out.outside.misread.contains(port) {
            self.unstated_at(at, FAULT);
        }
        if source == "system" {
            self.open_at(at, TARGETS);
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

    /// What only the whole program shows: an `:offset` in an island that is not on the sample clock (PORT-23),
    /// an `:init` in the head of an island that is not free of its surroundings (PORT-22), and events where
    /// none may be read (EVERY-11, PREV-13).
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
                        found.push(("E-FREI-01", self.line(entry.node)));
                    }
                }
            }
        }
        let unclear = self.events_elsewhere(&mut paths, &mut found);
        if paths.is_large() {
            self.unstated(LARGE);
        }
        if let Some(node) = unclear {
            self.open_at(node, SIGNATURES);
        }
        for (code, line) in found {
            self.found(code, line);
        }
    }

    /// PORT-23 at a `port`: the islands that read there are those whose bodies reach it.
    fn offsets(&self, paths: &mut Paths<'_>) -> Vec<(&'static str, u32)> {
        let outside = &self.out.outside;
        let reads = outside.reads.iter().filter(|read| !read.is_input);
        let offsets = reads.filter_map(|read| Some((read.node, read.output?, read.offset?)));
        let offsets: Vec<(usize, usize, usize)> = offsets.collect();
        if offsets.is_empty() {
            return Vec::new();
        }
        let mut places = self.out.main(self.tree);
        let mut names = HashSet::from(["main"]);
        for island in &outside.islands {
            if names.insert(&island.name) && !island.samples {
                places.extend(&island.body);
            }
        }
        let reached = paths.reached(&places);
        let wrong = offsets
            .into_iter()
            .filter(|&(node, output, offset)| !self.offset_fits(output, offset, !reached[node]));
        wrong
            .map(|(node, ..)| ("E-FORM-03", self.line(node)))
            .collect()
    }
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
                    Some(":latest") => How::Latest,
                    Some(":all") => How::All,
                    Some(":interpolated") => How::Else(part::LIBRARY),
                    _ => How::Else(SIGNATURES),
                };
            }
            _ => {}
        }
    }
    out
}

impl<'a> Tree<'a> {
    /// The output to which a `send` in a chain sends, where the model takes this for a chain without asking whether a
    /// name in sight hides `|>`, or takes the chain for none, as it does not ask whether one hides the head of a stage.
    fn misread_goal(&self, node: usize) -> Option<&'a str> {
        let is_a_stage = |node: usize| self.nodes()[node].chain().is_some();
        match self.head(node) {
            Some("|>") if self.is_written_like_a_chain(node) => {
                let mut stages = self.children(node).iter().skip(2);
                stages.find_map(|&stage| match *self.call_of(stage)? {
                    [send, _, goal] if self.leaf(send) == Some("send") => self.name(goal),
                    _ => None,
                })
            }
            Some("send") if is_a_stage(node) => {
                let mut last = node;
                while !self.is_a_chain(last) {
                    last = self.parent(last)?;
                }
                let is_like_a_form = |node: usize| {
                    let head = self.head(node).filter(|&head| head != "for-each");
                    is_a_stage(node) && head.is_some_and(|head| KERN_FORMS.contains(&head))
                };
                let is_none = (last..self.end(last)).any(is_like_a_form);
                self.name(*self.children(node).get(3).filter(|_| is_none)?)
            }
            _ => None,
        }
    }
}
