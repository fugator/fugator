//! The nodes that a program defines itself: the calls of its operators, and its records and cases; and what reads what it
//! declares.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;

use super::{Input, Item};
use crate::edit::module_at;
use crate::leaf::{Initial, initial};
use crate::meaning::{Meaning, Meanings};
use crate::read::{self, Tree, is_space};

/// What reads a declaration with this head: the node with its name.
const READ_BY: [(&str, &str); 6] = [
    ("Control", "control"),
    ("Trigger", "fired?"),
    ("Image", "texture"),
    ("Video", "texture"),
    ("Sound", "audio"),
    ("Stored", "stored"),
];

/// The topic of what the module defines and declares in which the new node is to go, where that has no name.
const HERE: &str = "This program";

/// A module of a text.
struct Module<'t> {
    text: &'t str,
    tree: Tree<'t>,
    name: Option<&'t str>,
}

fn modules(text: &str) -> Option<Vec<(Range<usize>, Module<'_>)>> {
    let mut found = Vec::new();
    let mut at = 0;
    loop {
        let range = module_at(text, at).ok()?;
        let own = &text[range.clone()];
        let tree = read::read(own).ok()?;
        let names = tree.tops().iter().filter_map(|&top| match tree.head(top) {
            Some("module") => tree.name(*tree.children(top).get(1)?),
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
    let modules = modules(text).unwrap_or_default();
    let is_there = |(range, _): &(Range<usize>, _)| range.start <= at && at <= range.end;
    let Some((range, here)) = modules.iter().find(|of| is_there(of)) else {
        return Vec::new();
    };
    let around = here.operator_around(at - range.start);
    let leads = leading_to(&modules, around);
    let mut found = here.items("", &leads);
    let mut names: HashSet<String> = found.iter().map(|of| of.name.clone()).collect();
    for (used, prefix) in here.uses() {
        let of_this_name = modules.iter().filter(|(_, of)| of.name == Some(used));
        for (_, module) in of_this_name {
            let items = module.items(&prefix, &leads).into_iter();
            found.extend(items.filter(|of| names.insert(of.name.clone())));
        }
    }
    found
}

/// The operators whose calls lead to this one, by their names, and it itself.
fn leading_to<'t>(
    modules: &'t [(Range<usize>, Module<'t>)],
    around: Option<&'t str>,
) -> HashSet<&'t str> {
    let mut words: HashMap<&str, BTreeSet<&str>> = HashMap::new();
    for (_, module) in modules {
        let meanings = Meanings::of(&module.tree);
        for (name, top) in module.operators() {
            let inside = top + 1..module.tree.end(top);
            // A name that is bound in there means no operator.
            let is_free = |&node: &usize| match meanings.means(node) {
                Meaning::Bound(binder) => !(top..module.tree.end(top)).contains(&binder),
                Meaning::Free | Meaning::Doubt => true,
            };
            let leaves = inside.filter(is_free);
            let leaves = leaves.filter_map(|node| module.tree.leaf(node));
            let leaves = leaves.map(|word| word.rsplit('/').next().unwrap_or(word));
            words.entry(name).or_default().extend(leaves);
        }
    }
    let mut leads: HashSet<&str> = around.into_iter().collect();
    loop {
        let before = leads.len();
        let more = words
            .iter()
            .filter(|(_, words)| words.iter().any(|word| leads.contains(word)));
        let more: Vec<&str> = more.map(|(name, _)| *name).collect();
        leads.extend(more);
        if leads.len() == before {
            return leads;
        }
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

    /// The modules that it uses, and what stands before their names here.
    fn uses(&self) -> Vec<(&'t str, String)> {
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
            let is_as = |pair: &&[usize; 2]| tree.keyword(pair[0]) == Some(":as");
            let prefix = options.as_chunks().0.iter().find(is_as);
            let prefix = prefix.and_then(|pair| tree.leaf(pair[1]));
            let prefix = prefix.map_or(String::new(), |of| format!("{of}/"));
            let names = names.iter().filter_map(|&name| tree.leaf(name));
            found.extend(names.map(|name| (name, prefix.clone())));
        }
        found
    }

    fn items(&self, prefix: &str, leads: &HashSet<&str>) -> Vec<Item> {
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
            match head {
                "defop" | "defnative" => {
                    let is_one = initial(name) != Initial::Capital
                        && name.starts_with(|c: char| c.is_alphabetic());
                    if is_one && !leads.contains(name) {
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
                        if let Some(case) = tree.head(case) {
                            found.push(of(case, parts, Some(name.to_string())));
                        }
                    }
                }
                _ => {
                    let reads = READ_BY.iter().filter(|(of, _)| *of == head);
                    found.extend(reads.map(|(_, reads)| {
                        let node = format!("({reads} {name})");
                        Item::of_a_node(topic, &format!("{reads} {name}"), node, &says)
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
