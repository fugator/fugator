//! `Stored`, `(stored x)` and `(Save x value)` (`65-stored`): how they are written, and what the
//! checker finds on them without types.
//!
//! The model is not determined at a declaration that is not written as one or that stands somewhere
//! else than on the top level, and at a `Save` there (box `library`), at a `stored` or `Save` with
//! other arguments ([`SIGNATURES`]), and where an exact island saves ([`JOURNAL`]).

use std::collections::BTreeSet;
use std::rc::Rc;

use super::defop::Reading;
use super::effect::Place;
use super::port::{Paths, is_free};
use super::{Context, Declared, Role, Walk, finding};
use crate::calls::LARGE;
use crate::check::{LINE_OF_A_FINDING, NUMBER_OF_FINDINGS};
use crate::effect::SIGNATURES;
use crate::leaf::{self, Kind};
use crate::part::{self, FAULT};
use crate::stored::Stored;

/// The box of the model where a change stands in a journal (STORE-02).
const JOURNAL: &str = "journal";

/// The words of a declaration `Stored` (STORE-11).
const WORDS: [&str; 4] = [":type", ":else", ":file", ":was"];

impl Walk<'_, '_> {
    /// Notes the name in a `Stored` on the top level before the walk begins: a `(stored x)` may stand
    /// before it.
    pub(super) fn stored_name(&mut self, children: &[usize]) {
        if let Some(name) = children.get(1).and_then(|&k| self.name(k)) {
            let names = &mut self.out.outside.stored.names;
            names.insert(name.to_string());
        }
    }

    /// `(Stored name words…)` on the top level. Its expression after `:else` stands on the top level,
    /// too.
    pub(super) fn stored_form(
        &mut self,
        node: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let tree = self.tree;
        let parts = match children {
            [_, name, rest @ ..] => tree.name(*name).zip(tree.pairs(rest)),
            _ => None,
        };
        let first = |pairs: &[(&str, usize)], word: &str| {
            let pair = pairs.iter().find(|pair| pair.0 == word);
            pair.map(|pair| pair.1)
        };
        let names = |node: usize| -> Option<Vec<String>> {
            let names = tree.square(node)?.iter();
            names.map(|&k| tree.name(k).map(str::to_string)).collect()
        };
        let parts = parts.and_then(|(name, pairs)| {
            let was = first(&pairs, ":was").map_or(Some(Vec::new()), names)?;
            Some((name, pairs, was))
        });
        let Some((name, pairs, was)) = parts else {
            self.not_read(node, part::LIBRARY);
            return Ok(());
        };
        let line = self.line(node);
        // STORE-09.
        let (written, start) = (first(&pairs, ":type"), first(&pairs, ":else"));
        if written.is_none() || start.is_none() {
            self.out.findings.push(finding("E-FORM-03", line));
        }
        let mut wrong = Vec::new();
        for (k, &(word, value)) in pairs.iter().enumerate() {
            // STORE-10: only the first `:file` counts.
            let again = pairs[..k].iter().any(|pair| pair.0 == word);
            let is_string = || {
                let text = self.leaf(value);
                text.is_some_and(|text| leaf::kind(text) == Kind::String)
            };
            if word == ":file" && !again && !is_string() {
                wrong.push(value);
            }
            // STORE-11.
            if again || !WORDS.contains(&word) {
                wrong.push(value);
            }
        }
        for value in wrong {
            self.at_the_declaration("E-FORM-03", value, node);
        }
        let of = match written {
            Some(written) => self.type_of_stored(written, node)?,
            None => Declared::Untyped,
        };
        let stored = &mut self.out.outside.stored;
        // STORE-12.
        if stored.of(name).is_some() {
            self.out.repeated.push(finding("E-NAME-02", line));
        }
        self.out.roles[node] = Role::Stored(stored.all.len());
        stored.all.push(Stored {
            node,
            name: name.to_string(),
            of,
            written: written.map_or(String::new(), |written| tree.text(written)),
            defined: Rc::default(),
            start,
            was,
        });
        self.children(node, start.as_slice(), context);
        Ok(())
    }

    /// A finding at a declaration on something in it. In which of two lines it stands, no rule says.
    fn at_the_declaration(&mut self, code: &str, of: usize, node: usize) {
        if self.line(of) != self.line(node) {
            self.unstated(LINE_OF_A_FINDING);
        }
        self.out.findings.push(finding(code, self.line(node)));
    }

    /// The type after `:type`: no events are kept (STORE-07) and no function (STORE-08). What follows
    /// from such a type is no finding.
    fn type_of_stored(&mut self, written: usize, node: usize) -> Result<Declared, &'static str> {
        let tree = self.tree;
        // The type in the lists around it.
        let mut inner = written;
        while let Some(&[head, of]) = tree.call_of(inner)
            && tree.leaf(head) == Some("List")
        {
            inner = of;
        }
        let events = match tree.call_of(inner) {
            Some(&[head, of]) if tree.leaf(head) == Some("Events") => {
                (!self.types.contains_key("Events")).then_some(of)
            }
            _ => None,
        };
        let mut reading = Reading::default();
        let of = self.declared(events.unwrap_or(written), 0, &mut reading)?;
        for wrong in reading.wrong {
            self.at_the_definition("E-TYP-03", wrong, node);
        }
        let code = match (&of, events) {
            (of, _) if matches!(of.innermost(), Declared::Function(_)) => "E-FUNKTION-02",
            (_, Some(_)) => "E-SPEICHER-01",
            _ => return Ok(of),
        };
        self.at_the_declaration(code, written, node);
        Ok(Declared::Untyped)
    }

    /// A form at which the model is not determined: nothing in it is read.
    pub(super) fn not_read(&mut self, node: usize, reason: &'static str) {
        self.open(reason);
        self.unread(node);
    }

    /// `(stored x)` reads the `Stored` `x` (STORE-01).
    pub(super) fn stored_call(&mut self, node: usize, children: &[usize]) {
        let &[_, name] = children else {
            // Whether it has the type of a `Stored`, and so a finding beside it, no rule says.
            self.unstated(NUMBER_OF_FINDINGS);
            return self.unread(node);
        };
        self.out.roles[node] = Role::Content { name, of: None };
        self.out.order.push(node);
        self.names_a_stored(node, name);
    }

    /// STORE-13: the name of a `Stored` stands here.
    fn names_a_stored(&mut self, node: usize, name: usize) {
        let name = self.leaf(name);
        if !name.is_some_and(|name| self.out.outside.stored.names.contains(name)) {
            let found = finding("E-SPEICHER-02", self.line(node));
            self.out.repeated.push(found);
        }
    }

    /// `(Save x value)` below the top level (STORE-01).
    pub(super) fn save_call(&mut self, node: usize, children: &[usize], context: Context) {
        let &[_, name, value] = children else {
            self.open(SIGNATURES);
            self.out.roles[node] = Role::Act;
            self.out.order.push(node);
            return;
        };
        self.out.effects.acts.push(Place {
            node,
            in_fn: !self.fns.is_empty(),
            in_start: !self.starts.is_empty(),
        });
        self.out.roles[node] = Role::Save {
            name,
            value,
            of: None,
        };
        self.names_a_stored(node, name);
        // The model breaks off where a bracket stands for the name.
        if self.leaf(name).is_none() {
            self.unstated(FAULT);
        }
        self.children(node, &[value], context);
    }

    /// What only the whole program shows: what a `(stored x)` and a `Save` mean, whether two islands
    /// save into one `Stored` (STORE-06) or an exact one saves (STORE-02), and whether an `:else` is
    /// free of its environment (PURE-21).
    pub(super) fn stored(&mut self) {
        let tree = self.tree;
        let all = &self.out.outside.stored.all;
        let named = all.iter().map(|stored| match stored.of.innermost() {
            &Declared::Named(of) => self.out.definitions(tree, self.modules, &[of]),
            _ => BTreeSet::new(),
        });
        let named: Vec<BTreeSet<String>> = named.collect();
        for (stored, named) in self.out.outside.stored.all.iter_mut().zip(named) {
            stored.defined = Rc::new(named);
        }
        let outside = &self.out.outside;
        let mut saves = Vec::new();
        for (node, role) in self.out.roles.iter_mut().enumerate() {
            let (name, stored) = match role {
                Role::Content { name, of } => (*name, of),
                Role::Save { name, of, .. } => {
                    saves.push((node, *name));
                    (*name, of)
                }
                _ => continue,
            };
            *stored = tree.leaf(name).and_then(|name| outside.stored.of(name));
        }
        let mut paths = Paths::new(tree, &self.out);
        let mut found = Vec::new();
        let (mut open, mut unsure) = (None, None);
        if !saves.is_empty() {
            let mut islands = vec![("main", false, paths.reached(&self.out.main(tree)))];
            for island in &outside.islands {
                islands.push((&island.name, island.exact, paths.reached(&island.body)));
            }
            // For each name the island that saves into it first.
            let mut first: Vec<(&str, &str)> = Vec::new();
            for &(save, name) in &saves {
                let name = tree.leaf(name).unwrap_or("");
                for (island, exact, reached) in &islands {
                    if !reached[save] {
                        continue;
                    }
                    if *exact {
                        open = Some(JOURNAL);
                    }
                    match first.iter().find(|of| of.0 == name) {
                        None => first.push((name, island)),
                        Some(of) if of.1 == *island => {}
                        Some(_) => found.push(finding("E-SPEICHER-03", self.line(save))),
                    }
                }
            }
        }
        let mut bound = Vec::new();
        for stored in &outside.stored.all {
            let Some(start) = stored.start else {
                continue;
            };
            match is_free(tree, &self.out, &mut paths, start) {
                Ok(true) => {}
                Ok(false) => bound.push(finding("E-FREI-01", self.line(stored.node))),
                Err(reason) => unsure = Some(reason),
            }
        }
        if paths.is_large() {
            unsure = Some(LARGE);
        }
        self.out.findings.append(&mut found);
        self.out.repeated.append(&mut bound);
        if let Some(reason) = open {
            self.open(reason);
        }
        if let Some(reason) = unsure {
            self.unstated(reason);
        }
    }
}
