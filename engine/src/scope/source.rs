//! Controls, triggers and devices (`72-sources`): how their declarations are written, what
//! `control` and `fired?` read, and what the checker finds on that without types.
//!
//! The model is not determined at a declaration that is not written as its chapter says or that does not
//! stand on the top level, and at the words of a Control that another package brings (box `library`); nor at
//! the words of a device (box `sources`).

use std::collections::HashMap;

use super::effect::top_of;
use super::port::reader_options;
use super::{Context, Role, Step, Walk, unknown};
use crate::effect::SIGNATURES;
use crate::part;
use crate::port::{How, Output, Owner, Read};
use crate::read::Tree;
use crate::source::{Control, DEVICES};

/// The words of a declaration `Control` (SRC-10, SRC-14, SRC-18, PORT-29).
const WORDS: [&str; 4] = [":default", ":range", ":slew", ":owner"];

/// The names of the islands that every program has, and the question that says whether a declaration may have
/// one.
const BUILT_IN: [&str; 3] = ["main", "show", "system"];
const BUILT_IN_NAMES: &str = "NR-156";

/// Whether a declaration with this head brings something that islands read.
pub(super) fn is_source(head: &str) -> bool {
    matches!(head, "Control" | "Trigger") || DEVICES.iter().any(|&(kind, _)| kind == head)
}

impl<'a> Walk<'_, 'a> {
    /// Notes a declaration on the top level before the walk begins: its name and its outputs. The
    /// Controls and triggers are outputs of `show` (PORT-26, SRC-19).
    pub(super) fn source(&mut self, node: usize, head: &str, children: &[usize]) {
        // What the program defines hides what is built in (DEFOP-08, MOD-30); the model does not see it here.
        if self.definitions.meanings.contains_key(head) {
            return self.unstated(part::FAULT);
        }
        let Some(name) = children.get(1).and_then(|&k| self.name(k)) else {
            return;
        };
        let index = self.out.outside.outputs.len();
        match head {
            "Control" => {
                let Some(control) = self.control(node, index, name, &children[2..]) else {
                    return;
                };
                let output = Output {
                    init: control.default,
                    first: control.default,
                    ..Output::new(Owner::Show, name)
                };
                self.out.outside.add("show", output);
                self.out.outside.sources.controls.push(control);
            }
            "Trigger" => {
                if children.len() != 2 {
                    return;
                }
                let output = Output {
                    events: true,
                    ..Output::new(Owner::Show, name)
                };
                self.out.outside.add("show", output);
                let triggers = &mut self.out.outside.sources.triggers;
                triggers.entry(name.to_string()).or_insert(index);
            }
            _ => {
                let device = DEVICES.iter().find(|&&(kind, _)| kind == head);
                let port = device.map_or("", |of| of.1);
                // Two that open one device (DEVICE-59).
                let devices = &self.out.outside.sources.devices;
                if devices.values().any(|&(other, _)| other == port) {
                    self.unstated(part::DEVICES);
                }
                self.out.outside.outputs.push(Output {
                    events: true,
                    ..Output::new(Owner::Device, port)
                });
                let devices = &mut self.out.outside.sources.devices;
                devices.entry(name.to_string()).or_insert((port, index));
            }
        }
    }

    /// A leaf that is a name.
    pub(super) fn name(&self, node: usize) -> Option<&'a str> {
        self.tree.name(node)
    }

    /// `(Control name words…)`; none where it is not written so.
    fn control(&self, node: usize, output: usize, name: &str, rest: &[usize]) -> Option<Control> {
        let pairs = self.tree.pairs(rest)?;
        let first = |word: &str| pairs.iter().find(|p| p.0 == word).map(|p| p.1);
        let range = first(":range");
        let bounds = range.and_then(|range| self.square(range)?.try_into().ok());
        let twice = |k: usize| pairs[..k].iter().any(|p| p.0 == pairs[k].0);
        let is_known = (0..pairs.len()).all(|k| WORDS.contains(&pairs[k].0) && !twice(k));
        let default = first(":default");
        Some(Control {
            node,
            name: name.to_string(),
            output,
            default,
            has_range: range.is_some(),
            bounds,
            slew: first(":slew"),
            known: is_known
                && (range.is_none() || bounds.is_some() && default.is_some())
                && first(":owner").is_none_or(|owner| self.keyword(owner).is_some()),
        })
    }

    /// A declaration where the walk meets it: what stands in a Control is read on the top level.
    pub(super) fn source_form(&mut self, node: usize, children: &[usize], context: Context) {
        let tree = self.tree;
        let controls = &self.out.outside.sources.controls;
        let control = controls.iter().position(|c| c.node == node);
        let name = children.get(1).and_then(|&k| self.name(k));
        let is_written = match tree.head(node) {
            Some("Control") => control.is_some(),
            Some("Trigger") => name.is_some() && children.len() == 2,
            _ => name.is_some(),
        };
        let Some(name) = name.filter(|_| is_written) else {
            return self.hole(node, part::LIBRARY);
        };
        self.out
            .outside
            .sources
            .declared
            .push((node, name.to_string()));
        self.out.roles[node] = Role::Source(control);
        let Some(control) = control else {
            if children.len() > 2 {
                self.unstated(part::DEVICES);
            }
            return self.out.order.push(node);
        };
        self.steps.push(Step::Declared(control, self.opened));
        let of = &self.out.outside.sources.controls[control];
        if !of.known {
            self.open(part::LIBRARY);
        }
        let mut read: Vec<usize> = Vec::new();
        let mut words = Vec::new();
        for (word, value) in tree.pairs(&children[2..]).unwrap_or_default() {
            if matches!(word, ":default" | ":range" | ":slew") && !words.contains(&word) {
                words.push(word);
                read.push(value);
            }
        }
        self.children(node, &read, context);
    }

    /// What stands in a Control is behind: whether the model was not determined at something in it.
    pub(super) fn declared_control(&mut self, control: usize, opened: usize) {
        self.out.outside.sources.controls[control].known &= self.opened == opened;
    }

    /// Whether the node stands in a declaration.
    pub(super) fn in_a_declaration(&self, node: usize) -> bool {
        unknown::declares(self.tree, top_of(self.tree, node))
    }

    /// `(control c words…)` reads the output `c` of `show` (PORT-25, PORT-26).
    pub(super) fn control_form(&mut self, node: usize, children: &[usize], context: Context) {
        let parts = match children {
            [_, name, rest @ ..] => self.name(*name).zip(self.tree.pairs(rest)),
            _ => None,
        };
        let Some((name, pairs)) = parts else {
            return self.nobody_knows(node, SIGNATURES);
        };
        let is_brought = self.may_be_brought(children[1]);
        let options = reader_options(self.tree, &pairs, &[":init", ":read"]);
        if options.unknown {
            self.open(part::LIBRARY);
        }
        match options.how {
            How::Latest => {}
            // PORT-41.
            How::All => self.open(SIGNATURES),
            How::Else(reason) => self.open(reason),
        }
        self.beside_a_show(name);
        let line = self.line(node);
        let outside = &self.out.outside;
        let is_a_trigger = outside.sources.triggers.contains_key(name);
        let output = outside.output("show", name);
        let control = outside.sources.controls.iter().find(|c| c.name == name);
        let has_no_default = control.is_some_and(|c| c.default.is_none());
        // SRC-21.
        if is_a_trigger {
            self.found("E-QUELLE-03", line);
        }
        // PORT-18.
        if output.is_none() && !is_brought {
            self.found("E-PORT-03", line);
        }
        // PORT-30.
        if has_no_default && options.init.is_none() {
            self.found("E-PORT-02", line);
        }
        self.out.roles[node] = Role::Read(self.out.outside.reads.len());
        self.reads_from(Read {
            node,
            output,
            events: false,
            seen: false,
            init: options.init,
            offset: None,
            is_input: false,
        });
        self.steps.push(Step::Leave(node));
        self.start_value(options.init, context);
    }

    /// Stops where a Control or a trigger is read beside an island that the program calls `show`:
    /// there the model finds none, though they are outputs of `show` all the same (PORT-26).
    pub(super) fn beside_a_show(&mut self, port: &str) {
        let outside = &self.out.outside;
        let mut islands = outside.islands.iter();
        if islands.any(|island| island.name == "show") && outside.is_of_the_show(port) {
            self.unstated(part::FAULT);
        }
    }

    /// Notes a reader. The first one of a Control without a `:default` gives it its type.
    pub(super) fn reads_from(&mut self, read: Read) {
        let outside = &mut self.out.outside;
        if let Some(output) = read
            .output
            .filter(|&k| outside.sources.control(k).is_some())
        {
            let output = &mut outside.outputs[output];
            output.first = output.first.or(read.init);
        }
        outside.reads.push(read);
    }

    /// `(fired? t)` reads the events of the trigger `t` (SRC-20).
    pub(super) fn fired_form(&mut self, node: usize, children: &[usize]) {
        let name = match *children {
            [_, name] => self.name(name),
            _ => None,
        };
        let Some(name) = name else {
            return self.nobody_knows(node, SIGNATURES);
        };
        let output = self.out.outside.sources.triggers.get(name).copied();
        // SRC-21.
        if output.is_none() && !self.may_be_brought(children[1]) {
            self.found("E-QUELLE-03", self.line(node));
        }
        self.out.roles[node] = Role::Fired(self.out.outside.reads.len());
        self.reads_from(Read {
            node,
            output,
            events: true,
            seen: true,
            init: None,
            offset: None,
            is_input: false,
        });
        self.out.order.push(node);
    }

    /// What only the whole program shows: two of one name (ISLAND-16, MOD-15, MOD-16), and which expressions of
    /// a Control are not free of their surroundings (PORT-37 to PORT-39), nor which values of a
    /// script (ADR-0091).
    pub(super) fn sources(&mut self) {
        let mut found = self.named_twice();
        let (tree, mut declared) = (self.tree, self.tree.tops().iter().copied());
        let has_the_name_of_an_island = |top: usize| {
            let name = tree.children(top).get(1).and_then(|&name| tree.leaf(name));
            unknown::declares(tree, top) && name.is_some_and(|name| BUILT_IN.contains(&name))
        };
        if declared.any(has_the_name_of_an_island) {
            self.open(BUILT_IN_NAMES);
        }
        let sources = &self.out.outside.sources;
        if !self.tree.values().is_empty() {
            let needing = self.needing_their_place();
            let mut values = self.tree.values().iter();
            self.out.binds_values =
                values.any(|&value| self.is_bound_to_its_place(value, &needing));
        }
        if !sources.controls.is_empty() {
            let (reading, needing) = (self.reading_or_acting(), self.needing_their_place());
            let mut unknown = Vec::new();
            for (k, control) in sources.controls.iter().enumerate() {
                let children = self.tree.children(control.node);
                let pairs = self.tree.pairs(&children[2..]).unwrap_or_default();
                let first = |word: &str| pairs.iter().find(|p| p.0 == word).map(|p| p.1);
                let parts = [":default", ":range", ":slew"]
                    .into_iter()
                    .filter_map(first);
                let bound = parts.filter(|&part| self.is_bound_outside(part, &reading));
                found.extend(bound.map(|_| ("E-FREI-01", control.node)));
                let is_bound = |part: usize| self.is_bound_to_its_place(part, &needing);
                if control.computed().any(is_bound)
                    || self.out.is_incomplete(self.tree, control.node)
                {
                    unknown.push(k);
                }
            }
            for k in unknown {
                self.out.outside.sources.controls[k].known = false;
            }
        }
        for (code, node) in found {
            self.found(code, self.line(node));
        }
    }

    /// The islands and declarations whose name another one has. Two islands and two `Stored` have rules of
    /// their own (ISLAND-16, STORE-12).
    fn named_twice(&self) -> Vec<(&'static str, usize)> {
        #[derive(Clone, Copy, PartialEq)]
        enum Named {
            Island,
            Stored,
            Source,
        }
        let outside = &self.out.outside;
        let islands = outside.met.iter();
        let islands = islands.map(|(node, name)| (*node, name.as_str(), Named::Island));
        let stored = outside.stored.all.iter();
        let stored = stored.map(|of| (of.node, of.name.as_str(), Named::Stored));
        let sources = outside.sources.declared.iter();
        let sources = sources.map(|(node, name)| (*node, name.as_str(), Named::Source));
        let mut by_name: HashMap<&str, Vec<(usize, Named)>> = HashMap::new();
        for (node, name, what) in islands.chain(stored).chain(sources) {
            by_name.entry(name).or_default().push((node, what));
        }
        let module = |node: usize| self.modules.of(self.tree, node);
        let mut found = Vec::new();
        for named in by_name.values().filter(|named| named.len() > 1) {
            for what in [Named::Island, Named::Stored] {
                let alike = named.iter().filter(|of| of.1 == what).map(|of| of.0);
                let alike: Vec<usize> = alike.collect();
                if what == Named::Island {
                    // ISLAND-16; STORE-12 is found where the walk meets the `Stored`.
                    found.extend(alike.iter().skip(1).copied());
                }
                // MOD-16.
                if let Some((&first, rest)) = alike.split_first() {
                    let elsewhere = rest.iter().any(|&other| module(other) != module(first));
                    found.extend(elsewhere.then_some(first));
                }
            }
            // MOD-15: at the later one, and in two modules at both, unless one of the rules above says it.
            for &(node, what) in named {
                let others = named.iter().filter(|&&(other, _)| {
                    other < node || other != node && module(other) != module(node)
                });
                let others: Vec<Named> = others.map(|of| of.1).collect();
                if !others.is_empty() && (what == Named::Source || !others.contains(&what)) {
                    found.push(node);
                }
            }
        }
        found.into_iter().map(|node| ("E-NAME-02", node)).collect()
    }
}

/// The name that the declaration or the `defisland` on the top level has, if it is written with one.
pub(crate) fn declared_name<'a>(tree: &Tree<'a>, top: usize) -> Option<(&'a str, &'a str)> {
    Some((tree.head(top)?, tree.name(*tree.children(top).get(1)?)?))
}
