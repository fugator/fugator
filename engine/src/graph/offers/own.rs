//! The nodes that a program defines itself: the calls of its operators, and its records and cases; and what reads what it
//! declares.

use std::collections::HashSet;
use std::ops::Range;

use super::{Input, Item};
use crate::edit::module_at;
use crate::leaf::{Initial, initial};
use crate::meaning::{Meaning, Meanings};
use crate::module::{brought_to, carried};
use crate::read::{self, Tree, is_space};

/// What reads a declaration with this head: the node with its name.
const READ_BY: [(&str, &str); 7] = [
    ("Control", "control"),
    ("Trigger", "fired?"),
    ("Image", "texture"),
    ("Video", "texture"),
    ("Sound", "audio"),
    ("Model", "model"),
    ("Stored", "stored"),
];

/// The topic of what the module defines and declares in which the new node is to go, where that has no name.
const HERE: &str = "This program";

/// A module of a text.
pub(super) struct Module<'t> {
    text: &'t str,
    tree: Tree<'t>,
    pub(super) name: Option<&'t str>,
}

/// All modules of a text, each with its place; none where one of them cannot be read.
pub(super) fn modules(text: &str) -> Option<Vec<(Range<usize>, Module<'_>)>> {
    let mut found = Vec::new();
    let mut at = 0;
    loop {
        let range = module_at(text, at).ok()?;
        let own = &text[range.clone()];
        let tree = read::read(own).ok()?;
        let names = tree.tops().iter().filter_map(|&top| match tree.head(top) {
            // It can have points in it.
            Some("module") => tree.leaf(*tree.children(top).get(1)?),
            _ => None,
        });
        let name = names.into_iter().next();
        let end = range.end;
        let module = Module {
            text: own,
            tree,
            name,
        };
        found.push((range, module));
        // The next one begins behind the line that divides them.
        match text[end..].find('\n') {
            Some(line) if end + line + 1 < text.len() => at = end + line + 1,
            _ => return Some(found),
        }
    }
}

/// The nodes that the program defines, those of the module first in which this byte of its text stands, but for an operator
/// that leads to the one in whose body that is.
pub(super) fn items(text: &str, at: usize) -> Vec<Item> {
    gathered(text, at, true)
}

/// All nodes that the program defines, those of the module first in which this byte of its text stands.
pub(super) fn all(text: &str, at: usize) -> Vec<Item> {
    gathered(text, at, false)
}

/// The names of what the other modules define that the one of this place uses, as it writes them: those of declarations and
/// types, too, which are no node.
pub(super) fn names(text: &str, at: usize) -> Vec<String> {
    let modules = modules(text).unwrap_or_default();
    let is_there = |(range, _): &&(Range<usize>, _)| range.start <= at && at <= range.end;
    let own = modules.iter().find(is_there);
    let mut found = Vec::new();
    for used in own.iter().flat_map(|(_, of)| of.uses()) {
        for (_, module) in used.of(&modules) {
            let names = module.names().into_iter();
            let names = names.filter(|name| used.shows(name));
            found.extend(names.map(|name| format!("{}{name}", used.prefix)));
        }
    }
    found
}

/// These nodes, with those or without that lead back to the operator around the place.
fn gathered(text: &str, at: usize, leads_nowhere: bool) -> Vec<Item> {
    let modules = modules(text).unwrap_or_default();
    let is_there = |(range, _): &(Range<usize>, _)| range.start <= at && at <= range.end;
    let Some(own) = modules.iter().position(is_there) else {
        return Vec::new();
    };
    let (range, here) = &modules[own];
    let around = here
        .operator_around(at - range.start)
        .filter(|_| leads_nowhere);
    let leads = leading_to(text, &modules, around.map(|name| (own, name)));
    let leads = |module: usize, name: &str| leads.iter().any(|&of| of == (module, name));
    let mut found = here.items("", |name| !leads(own, name));
    let mut names: HashSet<String> = found.iter().map(|of| of.name.clone()).collect();
    for used in here.uses() {
        for (k, module) in used.of(&modules) {
            let private = module.private();
            let is_one =
                |name: &str| used.shows(name) && !private.contains(name) && !leads(k, name);
            let items = module.items(&used.prefix, is_one);
            let items = items.into_iter();
            found.extend(items.filter(|of| names.insert(of.name.clone())));
        }
    }
    found
}

/// An operator by its name and the number of the module that defines it.
type Operator<'t> = (usize, &'t str);

/// The operators whose calls lead to this one, and it itself.
fn leading_to<'t>(
    text: &str,
    modules: &'t [(Range<usize>, Module<'t>)],
    around: Option<Operator<'t>>,
) -> HashSet<Operator<'t>> {
    let mut leads = HashSet::from_iter(around);
    if leads.is_empty() {
        return leads;
    }
    let mut operators = HashSet::new();
    for (k, (_, module)) in modules.iter().enumerate() {
        operators.extend(module.operators().map(|(name, _)| (k, name)));
    }
    let mut calls = Vec::new();
    let ranges: Vec<_> = modules.iter().map(|(range, _)| range.clone()).collect();
    let brought = brought_to(text, &ranges);
    for (k, ((_, module), brought)) in modules.iter().zip(&brought).enumerate() {
        let (meanings, uses) = (Meanings::among(&module.tree, brought), module.uses());
        for (name, top) in module.operators() {
            let inside = top + 1..module.tree.end(top);
            // A name that is bound in there means no operator.
            let is_free = |&node: &usize| match meanings.means(node) {
                Meaning::Bound(binder) => !(top..module.tree.end(top)).contains(&binder),
                Meaning::Free | Meaning::Doubt => true,
            };
            let mut called = HashSet::new();
            for word in inside.filter(is_free).filter_map(|at| module.tree.leaf(at)) {
                if operators.contains(&(k, word)) {
                    called.insert((k, word));
                    continue;
                }
                let of_these = uses
                    .iter()
                    .filter_map(|used| Some((used, used.name(word)?)));
                let of_these = of_these.flat_map(|(used, name)| {
                    let modules = used.of(modules);
                    modules.map(move |(k, _)| (k, name))
                });
                called.extend(of_these.filter(|of| operators.contains(of)));
            }
            calls.push(((k, name), called));
        }
    }
    loop {
        let before = leads.len();
        let more = calls.iter().filter(|of| !of.1.is_disjoint(&leads));
        let more: Vec<Operator<'_>> = more.map(|of| of.0).collect();
        leads.extend(more);
        if leads.len() == before {
            return leads;
        }
    }
}

/// A module that another one uses.
pub(super) struct Used<'t> {
    pub(super) module: &'t str,
    /// What stands before its names there.
    pub(super) prefix: String,
    /// The names that it is used for; none where it is for all.
    only: Option<Vec<&'t str>>,
}

impl<'t> Used<'t> {
    /// The modules of this name, with their numbers.
    fn of<'m>(
        &self,
        modules: &'m [(Range<usize>, Module<'t>)],
    ) -> impl Iterator<Item = (usize, &'m Module<'t>)> + use<'m, 't> {
        let name = self.module;
        let numbered = modules.iter().map(|of| &of.1).enumerate();
        numbered.filter(move |(_, of)| of.name == Some(name))
    }

    fn shows(&self, name: &str) -> bool {
        self.only.as_ref().is_none_or(|only| only.contains(&name))
    }

    /// What a word is called in there that means something of it.
    fn name<'w>(&self, word: &'w str) -> Option<&'w str> {
        let name = word.strip_prefix(&self.prefix)?;
        self.shows(name).then_some(name)
    }
}

impl<'t> Module<'t> {
    /// The operators that it defines, with their nodes.
    fn operators(&self) -> impl Iterator<Item = (&'t str, usize)> {
        self.tree.tops().iter().filter_map(|&top| {
            let is_one = matches!(self.tree.head(top), Some("defop" | "defnative"));
            let name = self.tree.leaf(*self.tree.children(top).get(1)?)?;
            is_one.then_some((name, top))
        })
    }

    fn operator_around(&self, at: usize) -> Option<&'t str> {
        let is_around = |&(_, top): &(&str, usize)| {
            let range = self.tree.nodes()[top].range();
            range.contains(&at)
        };
        self.operators().find(is_around).map(|(name, _)| name)
    }

    pub(super) fn uses(&self) -> Vec<Used<'t>> {
        let tree = &self.tree;
        let uses = tree
            .tops()
            .iter()
            .filter(|&&top| tree.head(top) == Some("use"));
        let mut found = Vec::new();
        for &top in uses {
            let parts = &tree.children(top)[1..];
            let options = parts.iter().position(|&part| tree.keyword(part).is_some());
            let (names, options) = parts.split_at(options.unwrap_or(parts.len()));
            let option = |word: &str| {
                let mut pairs = options.as_chunks().0.iter();
                let is_it = |[of, _]: &&[usize; 2]| tree.keyword(*of) == Some(word);
                pairs.find(is_it).map(|&[_, value]| value)
            };
            let prefix = option(":as").and_then(|of| tree.leaf(of));
            let prefix = prefix.map_or(String::new(), |of| format!("{of}/"));
            let leaves = |of: &[usize]| of.iter().filter_map(|&of| tree.leaf(of)).collect();
            let only: Option<Vec<&str>> = option(":only").map(|of| leaves(tree.children(of)));
            let names: Vec<&str> = leaves(names);
            found.extend(names.into_iter().map(|module| Used {
                module,
                prefix: prefix.clone(),
                only: only.clone(),
            }));
        }
        found
    }

    /// What it keeps from other modules: the names behind `:private`, and the cases of an enumeration among them (MOD-26,
    /// MOD-28).
    pub(super) fn private(&self) -> HashSet<&'t str> {
        let tree = &self.tree;
        let tops = |head: &'static str| {
            let tops = tree.tops().iter().copied();
            tops.filter(move |&top| tree.head(top) == Some(head))
        };
        let parts = tops("module").flat_map(|top| tree.children(top).windows(2));
        let named = parts.filter(|of| tree.keyword(of[0]) == Some(":private"));
        let named = named.flat_map(|of| tree.children(of[1]));
        let mut names: HashSet<&str> = named.filter_map(|&of| tree.leaf(of)).collect();
        for top in tops("defenum") {
            let parts = tree.children(top);
            let name = parts.get(1).and_then(|&of| tree.leaf(of));
            if name.is_some_and(|of| names.contains(of)) {
                let case = |&of: &usize| tree.leaf(of).or(tree.head(of));
                names.extend(parts[2..].iter().filter_map(case));
            }
        }
        names
    }

    /// The names of all that it defines and declares.
    pub(super) fn all_names(&self) -> Vec<&'t str> {
        let tops = self.tree.tops().iter();
        let named = tops.flat_map(|&top| carried(&self.tree, top));
        named.map(|(name, _)| name).collect()
    }

    /// The names that something in it binds: in a `let`, as a parameter or in a pattern.
    pub(super) fn bound_names(&self) -> Vec<&'t str> {
        let meanings = Meanings::of(&self.tree);
        let is_bound = |&node: &usize| meanings.means(node) == Meaning::Bound(node);
        let bound = (0..self.tree.size()).filter(is_bound);
        bound.filter_map(|node| self.tree.leaf(node)).collect()
    }

    /// The names of all that it defines and declares and that other modules can see, but for those of signs, which stand in
    /// no module. A case or a method is hidden with what it belongs to (MOD-28, MOD-29).
    pub(super) fn names(&self) -> Vec<&'t str> {
        let private = self.private();
        let tops = self.tree.tops().iter();
        let named = tops.flat_map(|&top| carried(&self.tree, top));
        let shown = named.filter(|(name, owner)| {
            let is_hidden = |of: &str| private.contains(of);
            name.starts_with(char::is_alphabetic)
                && !is_hidden(name)
                && !owner.is_some_and(is_hidden)
        });
        shown.map(|(name, _)| name).collect()
    }

    /// The nodes that it defines, as far as their names are among these.
    pub(super) fn items(&self, prefix: &str, is_one: impl Fn(&str) -> bool) -> Vec<Item> {
        let tree = &self.tree;
        let topic = self.name.unwrap_or(HERE);
        let mut found = Vec::new();
        for &top in tree.tops() {
            let (Some(head), Some(&named)) = (tree.head(top), tree.children(top).get(1)) else {
                continue;
            };
            let says = self.above(top);
            let of = |name: &str, inputs: Vec<Input>, gives: Option<String>| {
                let name = format!("{prefix}{name}");
                Item::of_a_call(topic, &name, inputs, gives, &says)
            };
            let name = tree.leaf(named).unwrap_or_default();
            if head != "defenum" && !is_one(name) {
                continue;
            }
            match head {
                "defop" | "defnative" => {
                    if initial(name) != Initial::Capital
                        && name.starts_with(|c: char| c.is_alphabetic())
                    {
                        let (inputs, gives) = self.signature(top);
                        found.push(of(name, inputs, gives));
                    }
                }
                "defrecord" => {
                    let fields = tree.children(top)[2..].iter();
                    let fields = fields.filter_map(|&field| self.parameter(field, true));
                    found.push(of(name, fields.collect(), Some(name.to_string())));
                }
                "defenum" => {
                    for &case in &tree.children(top)[2..] {
                        let parts = tree.children(case).iter().skip(1);
                        let parts = parts.filter_map(|&part| self.parameter(part, false));
                        let parts: Vec<Input> = parts.collect();
                        if let Some(case) = tree.head(case).filter(|of| is_one(of)) {
                            found.push(of(case, parts, Some(name.to_string())));
                        }
                    }
                }
                _ => {
                    let reads = READ_BY.iter().filter(|(of, _)| *of == head);
                    found.extend(reads.map(|(_, reads)| {
                        let name = format!("{reads} {prefix}{name}");
                        Item::of_a_node(topic, &name, format!("({name})"), &says)
                    }));
                }
            }
        }
        found
    }

    /// What a definition takes and what it gives, as its text says it.
    fn signature(&self, top: usize) -> (Vec<Input>, Option<String>) {
        let tree = &self.tree;
        let parts = tree.children(top);
        let arrow = parts.iter().position(|&part| tree.leaf(part) == Some("->"));
        let Some(arrow) = arrow else {
            return (Vec::new(), None);
        };
        let gives = parts.get(arrow + 1);
        let gives = gives.map(|&of| tree.nodes()[of].written().to_string());
        let mut inputs = Vec::new();
        let mut word = None;
        for &part in tree.children(parts[arrow - 1]) {
            if let Some(of) = tree.keyword(part) {
                word = Some(of.to_string());
                continue;
            }
            let word = word.take();
            inputs.extend(self.parameter(part, false).map(|of| Input { word, ..of }));
        }
        (inputs, gives)
    }

    /// A parameter `(x Float)`, or a field of a record, which a call names.
    fn parameter(&self, node: usize, is_a_field: bool) -> Option<Input> {
        let tree = &self.tree;
        let parts = tree.children(node);
        let name = tree.leaf(*parts.first()?)?;
        let of = parts.get(1)?;
        let has_one = |&part: &usize| tree.keyword(part) == Some(":default");
        Some(Input {
            word: is_a_field.then(|| format!(":{name}")),
            of: Some(tree.nodes()[*of].written().to_string()),
            can_be_left_out: parts.iter().any(has_one),
            ..Input::of(name)
        })
    }

    /// The comment in the lines directly above a definition.
    fn above(&self, top: usize) -> String {
        let before = &self.text[..self.tree.nodes()[top].range().start];
        let mut lines: Vec<&str> = Vec::new();
        for line in before.lines().rev() {
            let Some(says) = line.trim_matches(is_space).strip_prefix(';') else {
                break;
            };
            // A line of a script is none, and neither is one that only divides.
            let says = says.trim_start_matches(';').trim_matches(is_space);
            if says.starts_with('@') || !says.contains(char::is_alphanumeric) {
                break;
            }
            lines.push(says);
        }
        lines.reverse();
        lines.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MOD-11: an operator that another module brings binds nothing, also where the library has a form of its name that does.
    #[test]
    fn a_call_in_one_of_another_module_leads_there() {
        let leads = |name: &str| {
            let text = format!(
                "(use m)\n(defop a [(x Int)] -> Int ({name} x (b (b 1))))\n(defop b [(x Int)] -> Int x)\n\
                 ;; ---\n(module m)\n(defop {name} [(x Int) (y Int)] -> Int x)"
            );
            let modules = modules(&text).unwrap();
            leading_to(&text, &modules, Some((0, "b"))).contains(&(0, "a"))
        };
        assert!(leads("other"));
        assert!(leads("xfade"));
    }
}
