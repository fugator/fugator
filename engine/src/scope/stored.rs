//! `Stored`, `(stored x)` and `(Save x value)` (`65-stored`): how they are written, and what the
//! checker finds on them without types.
//!
//! The model is not determined at a declaration that is not written as one or that stands somewhere
//! else than on the top level, and at a `Save` there (box `library`), at a `stored` or `Save` with
//! other arguments ([`SIGNATURES`]), and where an exact island saves ([`JOURNAL`]).

use std::collections::HashMap;
use std::sync::Arc;

use super::defop::Reading;
use super::events::Paths;
use super::{Context, Declared, Role, Spelling, Walk};
use crate::calls::LARGE;
use crate::effect::SIGNATURES;
use crate::leaf::{self, Kind};
use crate::part;
use crate::stored::Stored;

/// The box of the model where a change stands in a journal (STORE-02).
const JOURNAL: &str = "journal";

/// The words of a declaration `Stored` (STORE-11).
pub(super) const WORDS: [&str; 4] = [":type", ":else", ":file", ":was"];

impl Walk<'_, '_> {
    /// Notes the name in a `Stored` on the top level before the walk begins: a `(stored x)` may stand
    /// before it.
    pub(super) fn stored_name(&mut self, children: &[usize]) {
        if let Some(name) = children.get(1).and_then(|&k| self.name(k)) {
            let names = &mut self.out.outside.stored.names;
            names.insert(name.to_string());
        }
    }

    /// A `Stored` that does not stand on the top level. A `(stored x)` may name it all the same.
    pub(super) fn stored_elsewhere(&mut self, node: usize, children: &[usize]) {
        self.stored_name(children);
        self.hole(node, part::LIBRARY);
    }

    /// `(Stored name words…)` on the top level. Its expression after `:else` stands on the top level,
    /// too.
    pub(super) fn stored_form(&mut self, node: usize, children: &[usize], context: Context) {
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
            return self.hole(node, part::LIBRARY);
        };
        let line = self.line(node);
        let stored = &mut self.out.outside.stored;
        // STORE-12.
        if !stored.written.insert(name.to_string()) {
            self.found("E-NAME-02", line);
        }
        let start = first(&pairs, ":else");
        let file = first(&pairs, ":file");
        let is_a_string = |node: usize| {
            let text = tree.leaf(node);
            text.is_some_and(|text| leaf::kind(text) == Kind::String)
        };
        let is_wrong = |k: usize| {
            let (word, before) = (pairs[k].0, &pairs[..k]);
            !WORDS.contains(&word) || before.iter().any(|pair| pair.0 == word)
        };
        let faults = [
            first(&pairs, ":type").is_none() || start.is_none(), // STORE-09
            file.is_some_and(|file| !is_a_string(file) && !self.holds_a_hole(file)), // STORE-10
            (0..pairs.len()).any(is_wrong),                      // STORE-11
        ];
        if faults.contains(&true) {
            for _ in faults.iter().filter(|&&fault| fault) {
                self.found("E-FORM-03", line);
            }
            self.out.outside.stored.faulty.insert(name.to_string());
            return self.apart(node, &[], context);
        }
        let written = first(&pairs, ":type").expect("STORE-09");
        let of = self.type_of_stored(written, node);
        let stored = &mut self.out.outside.stored;
        self.out.roles[node] = Role::Stored;
        stored.all.push(Stored {
            node,
            name: name.to_string(),
            of,
            written,
            spelled: Arc::default(),
            on_disk: Arc::default(),
            start,
            file: file.and_then(|file| leaf::text_of(tree.leaf(file)?)),
            was,
        });
        self.children(node, start.as_slice(), context);
    }

    /// The type after `:type`: no events are kept (STORE-07) and no function (STORE-08). What follows
    /// from such a type is no finding.
    fn type_of_stored(&mut self, written: usize, node: usize) -> Declared {
        let tree = self.tree;
        // The type in the lists and the `Option` around it.
        let mut inner = written;
        while let Some(&[head, of]) = tree.call_of(inner)
            && matches!(tree.leaf(head), Some("List" | "Option"))
        {
            inner = of;
        }
        let events = match tree.call_of(inner) {
            Some(&[head, of]) if tree.leaf(head) == Some("Events") => {
                (!self.definitions.types.contains_key("Events")).then_some(of)
            }
            _ => None,
        };
        let mut reading = Reading::default();
        let of = self.declared(events.unwrap_or(written), 0, &mut reading);
        self.read_types(&reading);
        let code = match (&of, events) {
            (of, _) if of.holds_a_function() => "E-FUNKTION-02",
            (_, Some(_)) => "E-SPEICHER-01",
            _ => return of,
        };
        self.of_a_type(code, self.line(node));
        Declared::Untyped
    }

    /// `(stored x)` reads the `Stored` `x` (STORE-01).
    pub(super) fn stored_call(&mut self, node: usize, children: &[usize]) {
        let &[_, name] = children else {
            return self.nobody_knows(node, SIGNATURES);
        };
        self.out.roles[node] = Role::Content { name, of: None };
        self.out.order.push(node);
    }

    /// `(Save x value)` below the top level (STORE-01).
    pub(super) fn save_call(&mut self, node: usize, children: &[usize], context: Context) {
        let &[_, name, value] = children else {
            return self.nobody_knows(node, SIGNATURES);
        };
        let place = self.place(node);
        self.out.effects.acts.push(place);
        self.out.roles[node] = Role::Save {
            name,
            value,
            of: None,
        };
        self.children(node, &[value], context);
    }

    /// What only the whole program shows: what a `(stored x)` and a `Save` mean (STORE-13), whether two islands
    /// save into one `Stored` (STORE-06) or an exact one saves (STORE-02), and whether an `:else` is
    /// free of its surroundings (PURE-21).
    pub(super) fn stored(&mut self) {
        let tree = self.tree;
        let all = &self.out.outside.stored.all;
        let modules = self.modules;
        let spelled = all.iter().map(|stored| {
            let (text, named) = (tree.text(stored.written), stored.of.named());
            let spelled = Arc::new(self.out.spelled(tree, modules, &text, &named));
            let on_disk = match modules.called.types.is_empty() {
                true => Arc::clone(&spelled),
                false => {
                    let out = &self.out;
                    let of =
                        out.spelled_as(tree, |word| modules.told_in_the_text(word), &text, &named);
                    Arc::new(of)
                }
            };
            (spelled, on_disk)
        });
        let spelled: Vec<(Arc<Spelling>, Arc<Spelling>)> = spelled.collect();
        for (stored, spelled) in self.out.outside.stored.all.iter_mut().zip(spelled) {
            (stored.spelled, stored.on_disk) = spelled;
        }
        let (mut found, mut unknown, mut saves) = (Vec::new(), Vec::new(), Vec::new());
        let stored = &self.out.outside.stored;
        for (node, role) in self.out.roles.iter_mut().enumerate() {
            let (name, of) = match role {
                Role::Content { name, of } => (*name, of),
                Role::Save { name, of, .. } => {
                    saves.extend(tree.name(*name).map(|name| (node, name)));
                    (*name, of)
                }
                _ => continue,
            };
            let word = tree.leaf(name);
            *of = word.and_then(|name| stored.of(name));
            if !word.is_some_and(|name| stored.names.contains(name)) {
                unknown.push((node, name));
            }
        }
        // What is no name, no module brings (MOD-52).
        unknown.retain(|&(_, name)| tree.name(name).is_none() || !self.may_be_brought(name));
        found.extend(unknown.into_iter().map(|(node, _)| ("E-SPEICHER-02", node)));
        self.savers(&saves, &mut found);
        if !self.out.outside.stored.all.is_empty() {
            let needing = self.needing_their_place();
            for stored in &self.out.outside.stored.all {
                let is_bound = |start: usize| self.is_bound_to_its_place(start, &needing);
                if stored.start.is_some_and(is_bound) {
                    found.push(("E-FREI-01", stored.node));
                }
            }
        }
        for (code, node) in found {
            self.found(code, self.line(node));
        }
    }

    /// Which islands save (STORE-02, STORE-06): `main` through its expressions, every other through what stands in
    /// its `defisland`.
    fn savers(&mut self, saves: &[(usize, &str)], found: &mut Vec<(&'static str, usize)>) {
        if saves.is_empty() {
            return;
        }
        let mut paths = Paths::new(&self.out);
        let outside = &self.out.outside;
        let is_exact = |name: &str| outside.islands.iter().any(|of| of.exact && of.name == name);
        let mut islands = vec![("main", paths.reached(&self.out.main(self.tree)))];
        for island in &outside.islands {
            islands.push((&island.name, paths.reached(&[island.node])));
        }
        let mut is_journaled = false;
        // For each name the island that saves into it first.
        let mut first: HashMap<&str, &str> = HashMap::new();
        for &(save, name) in saves {
            for (island, _) in islands.iter().filter(|(_, reached)| reached[save]) {
                is_journaled |= is_exact(island);
                if *first.entry(name).or_insert(island) != *island {
                    found.push(("E-SPEICHER-03", save));
                }
            }
        }
        let is_large = paths.is_large();
        if is_journaled {
            self.open(JOURNAL);
        }
        if is_large {
            self.unstated(LARGE);
        }
    }
}
