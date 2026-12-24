//! `port` and the entries under `:in` and `:out` of an island (`61-ports`): how they are written,
//! which outputs a program has, who reads them, and what the checker finds on that without types.

use std::collections::HashSet;

use super::defop::{Declared, Reading};
use super::events::Paths;
use super::source::is_source;
use super::{Context, Role, Step, Walk, unknown};
use crate::calls::LARGE;
use crate::effect::{BUILT_IN, SIGNATURES};
use crate::island::Island;
use crate::leaf::{self, Kind};
use crate::part;
use crate::port::{Entry, How, Options, Output, Outside, Owner, Read, to_input};
use crate::read::Tree;

/// Where something reads an output.
struct At {
    /// The reader.
    node: usize,
    /// Its line.
    line: u32,
    /// The name of the output.
    port: usize,
}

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
            if unknown::declares(tree, top) {
                let name = children.get(1).map(|&k| tree.text(k));
                self.out.outside.declared.extend(name);
            }
            match tree.head(top) {
                Some("Stored") => self.stored_name(children),
                Some("defisland") => {
                    if let Some(island) = self.head_of_island(top, children) {
                        self.outputs_of(island, faulty.contains(&top));
                    }
                }
                Some(head) if is_source(head) => self.source(top, head, children),
                _ => {}
            }
        }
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
    /// declaration, `show` or `system`.
    fn outputs_of_main(&mut self) {
        let tree = self.tree;
        for main in self.out.main(tree) {
            for node in main..self.out.ends[main] {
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
                    || outside.declared.contains(target)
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
    /// the input reads: what the show sends to it, or an output of an island.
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
                    entry.from.is_none()
                        || matches!(outside.outputs[output].owner, Owner::Island(_))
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

    fn type_of_a_port(&mut self, entry: &Entry) -> Declared {
        let of = match entry.events && self.definitions.types.contains_key("Events") {
            true => self.tree.children(entry.node)[1],
            false => entry.of,
        };
        let mut reading = Reading::default();
        let declared = self.declared(of, 0, &mut reading);
        self.read_types(&reading);
        declared
    }

    /// The entries under `:in` or `:out` (PORT-01); none where one of them is not written as one.
    pub(super) fn entries(&self, side: Option<usize>, inputs: bool) -> Option<Vec<Entry>> {
        let Some(side) = side else {
            return Some(Vec::new());
        };
        let entries = self.tree.square(side)?.iter();
        entries.map(|&k| self.entry(k, inputs)).collect()
    }

    fn entry(&self, node: usize, inputs: bool) -> Option<Entry> {
        let &[name, of, ref pairs @ ..] = self.tree.call_of(node)? else {
            return None;
        };
        let word = self.name(name)?;
        let known: &[&str] = match inputs {
            true => &[":from", ":init", ":read", ":offset", ":on"],
            false => &[":init", ":to"],
        };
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
            word: word.to_string(),
            of: one.unwrap_or(of),
            declared: Declared::Untyped,
            events,
            is_unread: events && one.is_none(),
            from: first(":from"),
            init: options.init,
            elsewhere: first(":on").or(first(":to")).is_some(),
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

    fn number(&self, node: usize) -> Option<&'a str> {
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
        if self.out.outside.sources.triggers.contains_key(source) {
            // SRC-23: it is an output of `show`.
            self.found("E-PORT-03", self.line(node));
        } else if !self.out.outside.knows(source)
            && (self.out.outside.declared.contains(source) || !self.may_be_brought(children[1]))
        {
            // PORT-44, PORT-51.
            self.unstated_at(node, part::DEVICES);
        }
        let at = At {
            node,
            line: self.line(node),
            port: children[2],
        };
        self.reader(at, (source, port), &options, false);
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
        let is_brought = entry.from.is_some_and(|from| {
            let is_declared = source.is_some_and(|source| outside.declared.contains(source));
            !is_declared && self.may_be_brought(from)
        });
        let is_known =
            is_brought || source.is_none_or(|source| outside.knows(source) || is_a_trigger(source));
        let to_it = to_input(&name, &entry.word);
        let read = match source {
            // SRC-08.
            None => ("show", to_it.as_str()),
            // SRC-22.
            Some(trigger) if is_a_trigger(trigger) => ("show", trigger),
            Some(source) => (source, entry.word.as_str()),
        };
        // PORT-19, where an island has the name of a trigger too (E-NAME-02).
        let has_none = |island: &str| {
            outside.has_outputs(island) && outside.output(island, &entry.word).is_none()
        };
        let lacks_it = source.is_some_and(|source| is_a_trigger(source) && has_none(source));
        if lacks_it {
            self.found("E-PORT-03", self.line(entry.node));
        }
        if entry.elsewhere || !is_known {
            self.unstated_at(entry.node, part::DEVICES);
        }
        let at = At {
            node: entry.name,
            line: self.line(entry.node),
            port: entry.name,
        };
        self.reader(at, read, &entry.options, true);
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

    /// What stands under `:out` of an island beside its names.
    pub(super) fn output_entries(&mut self, island: usize) {
        for k in 0..self.out.outside.islands[island].outputs.len() {
            let entry = self.out.outside.islands[island].outputs[k].clone();
            self.open_options(entry.node, &entry.options);
            if entry.elsewhere {
                self.unstated_at(entry.node, part::DEVICES);
            }
        }
    }

    /// Notes a reader and what the checker finds on it.
    fn reader(
        &mut self,
        At {
            node,
            line,
            port: named,
        }: At,
        (source, port): (&str, &str),
        options: &Options,
        is_input: bool,
    ) {
        let output = self.out.outside.output(source, port);
        let is_brought = source == "show" && self.may_be_brought(named);
        if output.is_none() && self.out.outside.has_outputs(source) && !is_brought {
            // PORT-18, PORT-19, SRC-02.
            self.found("E-PORT-03", line);
        }
        if source == "show" {
            self.beside_a_show(node, port);
        }
        let reads_all = options.how == How::All;
        let mut events = reads_all;
        if let Some(output) = output {
            let of = &self.out.outside.outputs[output];
            events |= of.events;
            let has_no_start = options.init.is_none() && of.init.is_none();
            // PORT-21: at an input that names events its head is not written as one.
            let is_too_much = of.events && !is_input && (options.read || options.init.is_some());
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
                        found.push(("E-FREI-01", entry.node));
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
        wrong.map(|(node, ..)| ("E-FORM-03", node)).collect()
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
