//! Controls, triggers and devices (`72-sources`): how their declarations are written, what
//! `control` and `fired?` read, and what the checker finds on that without types.
//!
//! The model is not determined at a declaration that is not written as its chapter says and at the
//! words of a Control that another package brings (box `library`), at the words of a device (box
//! `sources`), and at a `:default`, a bound or a `:slew` that reads, acts or has state
//! ([`COMPUTES`]).

use super::effect::{is_declaration, top_of};
use super::port::{Paths, is_free};
use super::{Context, Role, Scoped, Walk, finding};
use crate::calls::LARGE;
use crate::check::NUMBER_OF_FINDINGS;
use crate::effect::head_of;
use crate::leaf::{self, Kind};
use crate::part;
use crate::port::{ALL_AT_A_CONTROL, Element, How, Output, Owner, Read};
use crate::read::{Bracket, Item, Tree};
use crate::source::{Control, DEVICES};

/// The question of the model who computes the `:default` of a Control.
const COMPUTES: &str = "NR-73";

/// The words of a declaration `Control` (SRC-10, SRC-14, SRC-18, PORT-29).
const WORDS: [&str; 4] = [":default", ":range", ":slew", ":owner"];

/// Whether a declaration with this head brings something that islands read.
pub(super) fn is_source(head: &str) -> bool {
    matches!(head, "Control" | "Trigger") || DEVICES.iter().any(|&(kind, _)| kind == head)
}

impl<'a> Walk<'_, 'a> {
    /// Notes a declaration on the top level before the walk begins: its name and its outputs. The
    /// Controls and triggers are outputs of `show` (PORT-26, SRC-19).
    pub(super) fn source(&mut self, node: usize, head: &str, children: &[usize]) {
        let Some(name) = children.get(1).and_then(|&k| self.name(k)) else {
            return;
        };
        let device = DEVICES.iter().find(|&&(kind, _)| kind == head);
        let outside = &self.out.outside;
        let mut output = Output {
            owner: device.map_or(Owner::Show, |_| Owner::Device),
            name: device.map_or(name, |of| of.1).to_string(),
            element: Element::Other,
            events: true,
            init: None,
            first: None,
        };
        let index = outside.outputs.len();
        let name = name.to_string();
        match head {
            "Control" => {
                let Some(control) = self.control(node, index, &name, &children[2..]) else {
                    return;
                };
                output.events = false;
                (output.init, output.first) = (control.default, control.default);
                self.out.outside.sources.controls.push(control);
            }
            "Trigger" => {
                if children.len() != 2 {
                    return;
                }
                output.element = Element::Unit;
                let triggers = &mut self.out.outside.sources.triggers;
                triggers.entry(name.clone()).or_insert(index);
            }
            _ => {
                let devices = &mut self.out.outside.sources.devices;
                let port = device.map_or("", |of| of.1);
                devices.entry(name.clone()).or_insert((port, index));
            }
        }
        self.out.outside.sources.declared.push((node, name));
        let outside = &mut self.out.outside;
        match device {
            Some(_) => outside.outputs.push(output),
            None => outside.add("show", output),
        }
    }

    /// A leaf that is a name.
    pub(super) fn name(&self, node: usize) -> Option<&'a str> {
        self.tree.name(node)
    }

    /// `(Control name words…)`; none where it is not written so.
    fn control(&self, node: usize, output: usize, name: &str, rest: &[usize]) -> Option<Control> {
        let pairs = self.pairs(rest)?;
        let first = |word: &str| pairs.iter().find(|p| p.0 == word).map(|p| p.1);
        let range = first(":range");
        let bounds = range.and_then(|range| match &self.tree.nodes()[range].item {
            Item::Seq {
                bracket: Bracket::Square,
                children,
            } => <[usize; 2]>::try_from(children.as_slice()).ok(),
            _ => None,
        });
        let twice = |k: usize| pairs[..k].iter().any(|p| p.0 == pairs[k].0);
        let known = (0..pairs.len()).all(|k| WORDS.contains(&pairs[k].0) && !twice(k));
        let default = first(":default");
        let keyword = |k: usize| self.leaf(k).is_some_and(|t| leaf::kind(t) == Kind::Keyword);
        Some(Control {
            node,
            name: name.to_string(),
            output,
            default,
            has_range: range.is_some(),
            bounds,
            slew: first(":slew"),
            known: known
                && (range.is_none() || bounds.is_some() && default.is_some())
                && first(":owner").is_none_or(keyword),
        })
    }

    /// A declaration where the walk meets it: what stands in it is read on the top level.
    pub(super) fn source_form(&mut self, node: usize, children: &[usize], context: Context) {
        let sources = &self.out.outside.sources;
        let declared = sources.declared.binary_search_by_key(&node, |d| d.0);
        let control = sources.controls.iter().position(|c| c.node == node);
        self.out.roles[node] = Role::Source(control);
        let Some(control) = control else {
            match declared {
                Ok(_) if children.len() == 2 => {}
                Ok(_) => self.open(part::SOURCES),
                Err(_) => self.open_in_a_line(node, part::LIBRARY),
            }
            self.out.order.push(node);
            return;
        };
        let of = &self.out.outside.sources.controls[control];
        let typed = [of.default, of.slew];
        let bounds = of.bounds.filter(|_| of.default.is_some());
        if !of.known {
            self.open_in_a_line(node, part::LIBRARY);
        }
        let mut read = Vec::new();
        for pair in children[2..].chunks(2) {
            let word = self.leaf(pair[0]);
            match (&self.tree.nodes()[pair[1]].item, word) {
                (
                    Item::Seq {
                        bracket: Bracket::Square,
                        children,
                    },
                    Some(":range"),
                ) => read.extend(children),
                (_, Some(":default" | ":range" | ":slew")) => read.push(pair[1]),
                _ => {}
            }
        }
        // The model gives no type to what stands behind a word for the second time, or in a
        // `:range` that is no vector of two bounds beside a `:default`, and finds none there.
        let typed: Vec<usize> = typed
            .into_iter()
            .flatten()
            .chain(bounds.into_iter().flatten())
            .collect();
        let is_form = |k: &usize| matches!(self.tree.nodes()[*k].item, Item::Seq { .. });
        if read.iter().any(|k| is_form(k) && !typed.contains(k)) {
            self.unstated(part::LIBRARY);
        }
        self.children(node, &read, context);
    }

    /// Whether the node stands in a declaration.
    pub(super) fn in_a_declaration(&self, node: usize) -> bool {
        is_declaration(self.tree, top_of(self.tree, node))
    }

    /// A leaf that begins with a digit and is no number: what a declaration reads there, the
    /// library says (box `library`), so it is no finding (READ-20).
    pub(super) fn unknown_leaf(&mut self, node: usize) {
        self.out.order.push(node);
        self.open_in_a_line(node, part::LIBRARY);
    }

    /// The model is not determined at a declaration, and names its line.
    fn open_in_a_line(&mut self, node: usize, reason: &'static str) {
        let line = self.line(node);
        self.open(reason);
        self.out.outside.sources.open.insert(line);
    }

    /// `(control c words…)` reads the output `c` of `show` (PORT-25, PORT-26).
    pub(super) fn control_form(&mut self, node: usize, children: &[usize], context: Context) {
        let parts = match children {
            [_, name, rest @ ..] => self.name(*name).zip(self.pairs(rest)),
            _ => None,
        };
        let Some((name, pairs)) = parts else {
            return self.unread(node);
        };
        let name = name.to_string();
        let options = self.reader_options(&pairs, &[":init", ":read"]);
        if options.unknown {
            self.open(part::LIBRARY);
        }
        match options.how {
            How::Latest => {}
            How::All => self.open(ALL_AT_A_CONTROL),
            How::Else(reason) => self.open(reason),
        }
        self.beside_a_show(&name);
        let line = self.line(node);
        let outside = &self.out.outside;
        let mut found = Vec::new();
        // SRC-21.
        if outside.sources.triggers.contains_key(&name) {
            found.push(finding("E-QUELLE-03", line));
        }
        let output = outside.output("show", &name);
        if output.is_none() && !self.may_be_brought(node) {
            found.push(finding("E-PORT-03", line));
        }
        // PORT-30.
        let control = outside.sources.controls.iter().find(|c| c.name == name);
        if control.is_some_and(|c| c.default.is_none()) && options.init.is_none() {
            found.push(finding("E-PORT-02", line));
        }
        self.out.repeated.append(&mut found);
        self.out.roles[node] = Role::Read(self.out.outside.reads.len());
        self.reads(Read {
            node,
            output,
            events: false,
            seen: false,
            init: options.init,
            offset: None,
            input: None,
        });
        self.start_value(node, options.init, context);
    }

    /// Stops where a Control or a trigger is read beside an island that the program calls `show`:
    /// there the model finds none, though they are outputs of `show` all the same (PORT-26).
    pub(super) fn beside_a_show(&mut self, port: &str) {
        let outside = &self.out.outside;
        if outside.is_written("show") && outside.is_of_the_show(port) {
            self.unstated(part::FAULT);
        }
    }

    /// Notes a reader. The first one of a Control without a `:default` gives it its type.
    pub(super) fn reads(&mut self, read: Read) {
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

    /// `(fired? t)` reads the events of the trigger `t` (SRC-20). It is a `Bool` whatever stands in
    /// it, as every call of `send` is a `Unit` (EFFECT-19).
    pub(super) fn fired_form(&mut self, node: usize, children: &[usize]) {
        let name = match *children {
            [_, name] => self.name(name),
            _ => None,
        };
        let Some(name) = name else {
            self.unread(node);
            self.out.roles[node] = Role::Fired(None);
            return;
        };
        let output = self.out.outside.sources.triggers.get(name).copied();
        // SRC-21.
        if output.is_none() && !self.may_be_brought(node) {
            let found = finding("E-QUELLE-03", self.line(node));
            self.out.repeated.push(found);
        }
        self.out.roles[node] = Role::Fired(Some(self.out.outside.reads.len()));
        self.reads(Read {
            node,
            output,
            events: true,
            seen: true,
            init: None,
            offset: None,
            input: None,
        });
        self.out.order.push(node);
    }

    /// What only the whole program shows: two of one name (MOD-15), and what of the Controls the
    /// model does not compute.
    pub(super) fn sources(&mut self) {
        let outside = &self.out.outside;
        let sources = &outside.sources;
        let islands = outside.islands.iter();
        let mut named: Vec<(usize, &str, bool)> = islands
            .map(|island| (island.node, island.name.as_str(), true))
            .collect();
        named.extend(sources.declared.iter().map(|d| (d.0, d.1.as_str(), false)));
        named.sort_unstable();
        let mut found = Vec::new();
        let mut both = false;
        for (k, &(node, name, island)) in named.iter().enumerate() {
            // MOD-15; of two islands in one module ISLAND-16 speaks. MOD-16: in two modules both
            // have it.
            let module = self.modules.of(self.tree, node);
            let same = |of: &&(usize, &str, bool)| of.1 == name && !(of.2 && island);
            let elsewhere = |of: &(usize, &str, bool)| self.modules.of(self.tree, of.0) != module;
            let is_first = !named[..k].iter().any(|of| of.1 == name && of.2);
            let by_kind =
                named[..k].iter().any(|of| same(&of)) || named.iter().filter(same).any(elsewhere);
            let by_island =
                island && is_first && named.iter().any(|of| of.1 == name && of.2 && elsewhere(of));
            // Whether what both rules find is one finding or two, no rule says.
            both |= by_kind && by_island;
            if by_kind || by_island {
                found.push(finding("E-NAME-02", self.line(node)));
            }
        }
        let mut open = Vec::new();
        let mut paths = Paths::new(self.tree, &self.out);
        for control in &sources.controls {
            let free =
                |node: usize, paths: &mut Paths<'_>| is_free(self.tree, &self.out, paths, node);
            for part in control.computed() {
                match free(part, &mut paths) {
                    Ok(true) => {}
                    Ok(false) => open.push((control.node, COMPUTES)),
                    Err(reason) => open.push((control.node, reason)),
                }
            }
        }
        if paths.is_large() {
            self.unstated(LARGE);
        }
        if both {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        self.out.repeated.append(&mut found);
        for (node, reason) in open {
            self.open_in_a_line(node, reason);
        }
    }
}

/// Whether the values of a script only compute (`72-sources`, "Das Drehbuch eines Beispiels"); none
/// where the engine does not see it, or where one is a number that only its types make a `Float`:
/// the model computes a script without them.
pub(crate) fn values_compute(tree: &Tree<'_>, scoped: &Scoped, floats: &[bool]) -> Option<bool> {
    let mut paths = Paths::new(tree, scoped);
    for &value in tree.values() {
        if !is_free(tree, scoped, &mut paths, value).ok()? {
            return Some(false);
        }
        let inside = paths.reached(&[value]);
        let pointless = |node: usize| matches!(tree.nodes()[node].item, Item::Leaf(text) if !text.contains('.'));
        if (0..inside.len()).any(|node| inside[node] && floats[node] && pointless(node)) {
            return None;
        }
    }
    (!paths.is_large()).then_some(true)
}

/// The name that the declaration or the `defisland` on the top level has, if it is written with one.
pub(crate) fn declared_name<'a>(tree: &Tree<'a>, top: usize) -> Option<(&'a str, &'a str)> {
    let head = head_of(tree, top)?;
    let Item::Seq { children, .. } = &tree.nodes()[top].item else {
        return None;
    };
    match tree.nodes()[*children.get(1)?].item {
        Item::Leaf(name) if leaf::kind(name) == Kind::Name => Some((head, name)),
        _ => None,
    }
}
