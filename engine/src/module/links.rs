//! Which word of a program means which name in it, for the tools that lead from the one to the other.
//!
//! [`read`](super::read) gives the names of a program that the engine computes. This part asks the same of the text as it
//! stands, module by module, and says of each word where the text gives the name that it means: a binding, a parameter, a
//! definition, a declaration, an entry of an island or a module. It finds nothing and stops at nothing: a word of which it
//! is not sure, as one that two names could mean or that its module does not see, has no link.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;

use super::{Carried, Module, Sort, View, Within, Words};
use super::{entries, is_a_declaration, is_prefixed, without_fields, written};
use crate::meaning::{Meaning, Meanings, before_the_point, defines_an_operator};
use crate::native::DEFNATIVE;
use crate::read::{self, Tree};

/// The forms in a declaration that give a part of it a name.
const PARTS: [&str; 3] = ["Track", "Marker", "Preset"];

/// A name in a word of a text, and where the text gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// The word, with the prefix of a module and with what stands behind a point in it.
    pub word: Range<usize>,
    /// The name in it that means something.
    pub at: Range<usize>,
    /// The name at the place where the text gives it; the word there means itself.
    pub to: Range<usize>,
}

/// The links of a text, in its order; none where nobody can read it or say which modules it has.
pub fn links(text: &str) -> Option<Vec<Link>> {
    let tree = read::read(text).ok()?;
    let view = View { tree: &tree };
    let mut block = view.pieces(text, tree.tops()).ok()?;
    for m in &mut block {
        // One is written out as a `defop` before anything else reads it (NATIVE-23).
        let natives = m.forms.iter().copied();
        let natives = natives.filter(|&form| tree.head(form) == Some(DEFNATIVE));
        let natives = natives.filter_map(|form| {
            let node = *tree.children(form).get(1)?;
            Some(Carried {
                node,
                name: tree.name(node)?,
                sort: Sort::Defop,
                owner: None,
            })
        });
        m.carried.extend(natives);
    }
    let signs = view.signs(&block.iter().collect::<Vec<_>>());
    for m in &mut block {
        m.carried.retain(|of| !signs.contains(&of.node));
        m.nested.retain(|of| !signs.contains(&of.node));
    }
    let all: Vec<&Module<'_>> = block.iter().collect();
    let mut links = Links {
        view: &view,
        signs: &signs,
        given: all.iter().map(|m| Given::of(&view, m)).collect(),
        all,
        found: BTreeMap::new(),
    };
    for number in 0..block.len() {
        links.of_a_module(number);
    }
    Some(links.found.into_values().map(|of| of.0).collect())
}

/// The link of the word at this place of a text, between two signs of it: of the name there, where the word has several.
pub fn link_at(links: &[Link], at: usize) -> Option<&Link> {
    let is_there = |of: &Range<usize>| of.start <= at && at <= of.end;
    let mut of_the_word = links.iter().filter(|of| is_there(&of.word)).peekable();
    let first = of_the_word.peek().copied();
    of_the_word.find(|of| is_there(&of.at)).or(first)
}

/// The names that a module gives on its top level, with their nodes, the first of each name.
#[derive(Default)]
struct Given<'a> {
    definitions: HashMap<&'a str, usize>,
    /// Its islands and declarations.
    unique: HashMap<&'a str, usize>,
}

impl<'a> Given<'a> {
    fn of(view: &View<'_, 'a>, m: &Module<'a>) -> Given<'a> {
        let mut given = Given::default();
        for of in m.carried.iter().chain(&m.nested) {
            let names = match of.sort.is_unique() {
                true => &mut given.unique,
                false => &mut given.definitions,
            };
            if view.tree.leaf(of.node).is_some() {
                names.entry(of.name).or_insert(of.node);
            }
        }
        given
    }
}

struct Links<'v, 't, 'a> {
    view: &'v View<'t, 'a>,
    /// The names of the own signs, whose calls only types tell from those of the library (SIGN-02).
    signs: &'v HashSet<usize>,
    all: Vec<&'v Module<'a>>,
    given: Vec<Given<'a>>,
    /// Each by the place where its name begins, with the node that it leads to.
    found: BTreeMap<usize, (Link, usize)>,
}

impl<'t, 'a> Links<'_, 't, 'a> {
    fn tree(&self) -> &'t Tree<'a> {
        self.view.tree
    }

    /// The links in the words of a module. Where two ways give one for the same word the later one counts: a name that a
    /// form binds goes before a definition, and what a form reads is no name of them.
    fn of_a_module(&mut self, number: usize) {
        let m = self.all[number];
        let sight = self.view.sight(m, &self.all, true);
        let within = Within {
            view: self.view,
            module: m,
            sight: &sight,
            program: &self.all,
            many: true,
        };
        let unique = self.given.iter().flat_map(|of| of.unique.keys().copied());
        let unique: HashSet<&str> = unique.collect();
        let mut words = Words::default();
        for &form in &m.forms {
            within.write(form, Some(&unique), &mut words);
        }
        let is_seen = |node: &usize| !words.unseen.contains_key(node);
        for (&node, name) in words.written.iter().filter(|(node, _)| is_seen(node)) {
            if let Some(to) = self.definition(name) {
                self.name(node, to);
            }
        }
        self.bound(m);
        let own = m.carried.iter().chain(&m.nested);
        own.for_each(|of| self.name(of.node, of.node));
        for &node in words.named.iter().filter(|node| is_seen(node)) {
            let word = self.tree().leaf(node).unwrap_or_default();
            let prefixed = word.split_once('/').filter(|_| is_prefixed(word));
            let name = without_fields(prefixed.map_or(word, |of| of.1));
            let module = match prefixed {
                Some((prefix, _)) => sight.prefixed.get(prefix).copied().flatten(),
                None => self.declaring(number, name),
            };
            let to = module.and_then(|k| self.given[k].unique.get(name).copied());
            if let Some(to) = to {
                self.name(node, to);
                self.part(node, to);
                self.port(node, to);
            }
        }
        for &form in &m.forms {
            self.outputs(form);
            self.keywords(form);
        }
        self.modules(m);
    }

    /// The definition that has this name in the program, `glow{1}`.
    fn definition(&self, name: &str) -> Option<usize> {
        let (_, behind) = name.split_once('{')?;
        let number: usize = behind.split_once('}')?.0.parse().ok()?;
        self.given
            .get(number)?
            .definitions
            .get(written(name))
            .copied()
    }

    /// The module that declares an island or something else of this name, as this one sees it.
    fn declaring(&self, own: usize, name: &str) -> Option<usize> {
        let mut modules = std::iter::once(own).chain(0..self.given.len());
        modules.find(|&k| self.given[k].unique.contains_key(name))
    }

    /// The names that the forms of a module bind themselves.
    fn bound(&mut self, m: &Module<'a>) {
        let own = self.tree().only(&m.forms.iter().copied().collect());
        let meanings = Meanings::of(&own);
        let nodes = m.forms.iter().flat_map(|&form| form..own.end(form));
        for node in nodes {
            match meanings.means(node) {
                Meaning::Bound(to) if !self.signs.contains(&to) => self.name(node, to),
                Meaning::Doubt => {
                    self.found.remove(&self.name_in(node).start);
                }
                Meaning::Bound(_) | Meaning::Free => {}
            }
        }
    }

    /// Where the name stands in a word: behind its prefix, and before the fields of it.
    fn name_in(&self, node: usize) -> Range<usize> {
        let word = self.tree().leaf(node).unwrap_or_default();
        let prefixed = word.split_once('/').filter(|_| is_prefixed(word));
        let begin = prefixed.map_or(0, |(prefix, _)| prefix.len() + 1);
        let name = before_the_point(&word[begin..]);
        let begin = self.tree().nodes()[node].range().start + begin;
        begin..begin + name.len()
    }

    /// The name in this word is the one that the text gives there.
    fn name(&mut self, node: usize, to: usize) {
        self.link(node, self.name_in(node), to);
    }

    fn link(&mut self, node: usize, at: Range<usize>, to: usize) {
        let given = self.name_in(to);
        if at.is_empty() || given.is_empty() {
            return;
        }
        let word = |of: usize| self.tree().nodes()[of].range();
        let [own, itself] = [(node, at), (to, given.clone())].map(|(node, at)| Link {
            word: word(node),
            at,
            to: given.clone(),
        });
        self.found.insert(own.at.start, (own, to));
        // What the text gives there can be the name of something else again, as that of an input that reads from an output.
        self.found.entry(given.start).or_insert((itself, to));
    }

    /// What stands behind the point in the name of a declaration, `piece.moon`: a part of it, or an entry.
    fn part(&mut self, node: usize, to: usize) {
        let tree = self.tree();
        let (own, name) = (self.name_in(node), tree.leaf(node).unwrap_or_default());
        let behind = &name[own.end - tree.nodes()[node].range().start..];
        let Some(field) = behind.strip_prefix('.').map(before_the_point) else {
            return;
        };
        let parts = tree.parent(to).map_or(Vec::new(), |form| self.parts(form));
        if let Some(&part) = parts.iter().find(|&&part| tree.leaf(part) == Some(field)) {
            let begin = own.end + 1;
            self.link(node, begin..begin + field.len(), part);
        }
    }

    /// The names that a declaration or an island gives to what stands in it.
    fn parts(&self, form: usize) -> Vec<usize> {
        let tree = self.tree();
        let children = tree.children(form);
        let is_a_part = |part: &&usize| tree.head(**part).is_some_and(|head| PARTS.contains(&head));
        let parts = children.iter().filter(is_a_part);
        let parts = parts.filter_map(|&part| tree.children(part).get(1));
        let entries = match tree.head(form) == Some("defisland") || is_a_declaration(tree, form) {
            true => entries(tree, children),
            false => Vec::new(),
        };
        let entries = entries
            .iter()
            .filter_map(|&entry| tree.children(entry).first());
        let names = parts.chain(entries).copied();
        names.filter(|&name| tree.name(name).is_some()).collect()
    }

    /// Where the name of an island or a device stands in front of one of its entries, or behind an input that reads from it:
    /// that one has the name of the output (PORT-01).
    fn port(&mut self, node: usize, to: usize) {
        let tree = self.tree();
        let Some((form, around)) = tree.parent(to).zip(tree.parent(node)) else {
            return;
        };
        let (beside, k) = (tree.children(around), tree.number(node));
        let of_it = match k
            .checked_sub(1)
            .and_then(|before| tree.leaf(beside[before]))
        {
            Some("port") => beside.get(2),
            // To a device goes the message alone.
            Some("Send") if beside.len() == 4 => beside.get(2),
            Some(":from") => beside.first(),
            _ => None,
        };
        let Some((&of_it, name)) = of_it.and_then(|of| Some((of, tree.name(*of)?))) else {
            return;
        };
        let parts = self.parts(form).into_iter();
        if let Some(part) = parts.rev().find(|&of| tree.leaf(of) == Some(name)) {
            self.name(of_it, part);
        }
    }

    /// The outputs of an island in front of what is sent to them in it (PORT-13, PORT-36), and the parts of a declaration.
    fn outputs(&mut self, form: usize) {
        let tree = self.tree();
        if tree.head(form) == Some("defisland") {
            let pairs = tree.children(form).windows(2);
            let outputs = pairs.filter(|pair| tree.leaf(pair[0]) == Some(":out"));
            let outputs = outputs.flat_map(|pair| tree.square(pair[1]).unwrap_or(&[]));
            let outputs = outputs.filter_map(|&entry| tree.children(entry).first());
            let outputs: Vec<usize> = outputs.copied().collect();
            for call in (form..tree.end(form)).filter_map(|node| tree.call_of(node)) {
                for goal in self.view.goals(call) {
                    let name = tree.name(goal);
                    let to = outputs
                        .iter()
                        .find(|&&of| name.is_some() && tree.name(of) == name);
                    to.into_iter().for_each(|&to| self.name(goal, to));
                }
            }
        }
        for name in self.parts(form) {
            let at = self.name_in(name).start;
            if !self.found.contains_key(&at) {
                self.name(name, name);
            }
        }
    }

    /// The keywords that name a parameter or a field: in front of it, and in the calls of an operator and of a record.
    fn keywords(&mut self, form: usize) {
        let tree = self.tree();
        for node in form..tree.end(form) {
            let Some(&[head, ref behind @ ..]) = tree.call_of(node) else {
                continue;
            };
            let definition = self.found.get(&self.name_in(head).start);
            let of = definition.and_then(|(_, name)| tree.parent(*name));
            let named = of.map(|of| self.named_in(of)).unwrap_or_default();
            // They stand in pairs behind all that has no name (DEFOP-24).
            for pair in behind.rchunks_exact(2) {
                if !self.keyword(pair[0], &named) {
                    break;
                }
            }
        }
        let named = self.named_in(form);
        let in_the_vector = named.iter().filter_map(|&name| {
            let entry = tree.parent(name)?;
            let before = tree.number(entry).checked_sub(1)?;
            tree.children(tree.parent(entry)?).get(before).copied()
        });
        for word in in_the_vector {
            self.keyword(word, &named);
        }
        named.iter().for_each(|&name| self.name(name, name));
    }

    /// The parameters of a definition that a call names, and the fields of a record.
    fn named_in(&self, form: usize) -> Vec<usize> {
        let tree = self.tree();
        let children = tree.children(form);
        match tree.head(form) {
            Some("defrecord") => {
                let written = tree.record_parts(children);
                let parts = written.into_iter().flat_map(|of| of.parts);
                parts.map(|(field, _)| field).collect()
            }
            Some(head) if defines_an_operator(head) => {
                let vector = children.get(2).and_then(|&of| tree.square(of));
                let pairs = vector.unwrap_or(&[]).windows(2);
                let named = pairs.filter(|pair| tree.keyword(pair[0]).is_some());
                named
                    .filter_map(|pair| tree.children(pair[1]).first().copied())
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    /// Whether this is a keyword with the name of one of these.
    fn keyword(&mut self, node: usize, named: &[usize]) -> bool {
        let tree = self.tree();
        let Some(word) = tree.keyword(node).and_then(|word| word.strip_prefix(':')) else {
            return false;
        };
        let to = named.iter().find(|&&of| tree.leaf(of) == Some(word));
        if let Some(&to) = to.filter(|_| !is_prefixed(word)) {
            let begin = tree.nodes()[node].range().start + 1;
            self.link(node, begin..begin + word.len(), to);
        }
        to.is_some()
    }

    /// The names in the `module` and the `use` of a module.
    fn modules(&mut self, m: &Module<'a>) {
        let tree = self.tree();
        let heads: Vec<Option<usize>> = (self.all.iter())
            .map(|m| tree.children(m.head?).get(1).copied())
            .collect();
        let own = heads[m.index].into_iter().map(|name| (name, name));
        let uses = m
            .uses
            .iter()
            .flat_map(|used| tree.children(used.node).iter().skip(1));
        let used = uses.filter_map(|&word| {
            let name = tree.leaf(word)?;
            let is_it = |of: &&&Module<'_>| of.name == Some(name);
            Some((word, heads[self.all.iter().find(is_it)?.index]?))
        });
        for (word, to) in own.chain(used).collect::<Vec<_>>() {
            let [at, to_there] = [word, to].map(|of| tree.nodes()[of].range());
            self.found.insert(
                at.start,
                (
                    Link {
                        word: at.clone(),
                        at,
                        to: to_there,
                    },
                    to,
                ),
            );
        }
        let mut names = Vec::new();
        let private = m
            .head
            .and_then(|head| self.view.options(tree.children(head), 2));
        let private = private
            .into_iter()
            .flatten()
            .filter(|of| of.0 == ":private");
        names.extend(private.map(|(_, vector)| (vector, m.index)));
        for used in &m.uses {
            let of_these = self
                .all
                .iter()
                .filter(|of| of.name.is_some_and(|name| used.modules.contains(&name)));
            let only = used.option(":only");
            names.extend(
                only.into_iter()
                    .flat_map(|vector| of_these.clone().map(move |of| (vector, of.index))),
            );
        }
        for (vector, module) in names {
            for &node in tree.children(vector) {
                let given = &self.given[module];
                let name = tree.leaf(node).unwrap_or_default();
                let to = given.definitions.get(name).or(given.unique.get(name));
                if let Some(&to) = to {
                    self.name(node, to);
                }
            }
        }
    }
}
