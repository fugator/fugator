//! Which word of a program means which name in it, for the tools that lead from the one to the other.
//!
//! [`read`](super::read) gives the names of a program that the engine computes. This part asks the same of the text as it
//! stands, module by module, and says of each word where the text gives the name that it means: a binding, a parameter, a
//! definition, a declaration, an entry of an island or a module. It finds nothing and stops at nothing: a word of which it
//! is not sure, as one that two names could mean or that its module does not see, has no link.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;

use super::{CORE_FORMS, OF_THE_ROOT, Prefix, marked, without_a_prefix, without_fields};
use super::{Carried, Module, Sort, View, Within, Words};
use super::{Sight, is_a_declaration, is_asking, is_prefixed};
use crate::desk::{Board, What};
use crate::leaf::{self, Kind};
use crate::meaning::{Meaning, Meanings, Slot, before_the_point, defines_an_operator};
use crate::native::DEFNATIVE;
use crate::read::{self, Tree};

/// The forms in a declaration that give a part of it a name.
const PARTS: [&str; 4] = ["Track", "Marker", "Preset", "Cue"];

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
    let signs = view.signs(&block.iter().collect::<Vec<_>>(), true);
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

/// Whether a definition of another module that this word means is one that a `use` brings, so also where one of a module that
/// is not there leaves it open what a word means (MOD-52).
fn sees(sight: &Sight<'_>, word: &str) -> bool {
    is_prefixed(word) || sight.brought.contains_key(without_fields(word))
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
        let tree = self.tree();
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
        let alone = tree.only(&m.forms.iter().copied().collect());
        let meanings = Meanings::of(&alone);
        // What a declaration and an input name themselves, also where a definition has the same name.
        let forms = m.forms.iter().copied();
        let own = forms
            .clone()
            .flat_map(|form| self.view.named_by_itself(form));
        let inputs = forms.flat_map(|form| self.entries(form, ":in"));
        let own: HashSet<usize> = own.chain(inputs).collect();
        let same = words.same.iter();
        let same = same.map(|&node| (node, tree.leaf(node).unwrap_or_default()));
        let written = words.written.iter().map(|(&node, name)| (node, &name[..]));
        for (node, name) in written.chain(same) {
            // What a prefix of the library stood before is no name of the program.
            let is_of_the_library = words.prefixes.get(&node) == Some(&Prefix::OfTheLibrary);
            let is_it = !words.unseen.contains_key(&node) && !own.contains(&node);
            let is_it = is_it && !is_of_the_library;
            if let Some((module, to)) = self.definition(name).filter(|_| is_it)
                && (module == number || sees(&sight, tree.leaf(node).unwrap_or_default()))
                && !self.is_a_word_alone(&meanings, node)
            {
                self.name(node, to);
            }
        }
        for node in m.forms.iter().flat_map(|&form| form..tree.end(form)) {
            // No form binds a name with a prefix (MOD-24).
            if !own.contains(&node) && !tree.leaf(node).is_some_and(is_prefixed) {
                self.bound(&meanings, node);
            }
        }
        let given = m.carried.iter().chain(&m.nested);
        given.for_each(|of| self.name(of.node, of.node));
        for node in self.asked(m, &meanings, words.named) {
            let word = tree.leaf(node).unwrap_or_default();
            let prefixed = word.split_once('/').filter(|_| is_prefixed(word));
            let name = without_fields(prefixed.map_or(word, |of| of.1));
            let module = match prefixed {
                Some((prefix, _)) => {
                    let module = sight.prefixed.get(prefix).copied().flatten();
                    module.filter(|&k| sight.chooses(prefix, name) && self.all[k].shows(name))
                }
                None if sight.unique.contains(name) => self.declaring(number, name),
                None => None,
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
            self.cues(number, form);
        }
        self.modules(m);
    }

    /// The definition that has this name in the program, `glow{light}`, and the module of it. A type of the root has none
    /// beside its name.
    fn definition(&self, name: &str) -> Option<(usize, usize)> {
        let (name, mark) = match marked(name) {
            Some((name, mark, _)) => (name, mark),
            None if CORE_FORMS.contains(&without_fields(name)) => return None,
            None => (without_fields(name), OF_THE_ROOT),
        };
        let module = self.all.iter().position(|m| m.mark == mark)?;
        Some((module, *self.given[module].definitions.get(name)?))
    }

    /// Whether a word is a name of its own where it stands, also if a definition has the same one: a type variable
    /// (TYPE-08), the parameter of a method or the name of a step.
    fn is_a_word_alone(&self, meanings: &Meanings<'_, 'a>, node: usize) -> bool {
        let tree = self.tree();
        let name = without_a_prefix(tree.leaf(node).unwrap_or_default());
        if meanings.slot(node) != Slot::Word || !leaf::begins_small(name) {
            return false;
        }
        let tops = tree.tops();
        let form = tops[tops.partition_point(|&top| top <= node) - 1];
        // An instance has the names of its methods from the interface.
        let is_a_method = tree.head(form) == Some("instance") && tree.number(node) == 0;
        // What stands in these nobody has read any further: the values that they give can be definitions.
        let is_unread = matches!(tree.head(form), Some("defrecord" | "defenum"));
        !is_a_method && !is_unread && !is_a_declaration(tree, form)
    }

    /// The module that declares an island or something else of this name, as this one sees it.
    fn declaring(&self, own: usize, name: &str) -> Option<usize> {
        let mut modules = std::iter::once(own).chain(0..self.given.len());
        modules.find(|&k| self.given[k].unique.contains_key(name))
    }

    /// The name that a form binds, if this word means one.
    fn bound(&mut self, meanings: &Meanings<'_, 'a>, node: usize) {
        match meanings.means(node) {
            Meaning::Bound(to) if !self.signs.contains(&to) => self.name(node, to),
            Meaning::Doubt => {
                self.found.remove(&self.name_in(node).start);
            }
            Meaning::Bound(_) | Meaning::Free => {}
        }
    }

    /// Those of these words that name an island or a declaration, and the ones that a chain puts there (DEFOP-31).
    fn asked(&self, m: &Module<'a>, meanings: &Meanings<'_, 'a>, named: Vec<usize>) -> Vec<usize> {
        let tree = self.tree();
        let (mut chained, mut instead) = (Vec::new(), HashSet::<usize>::new());
        let mut counted = Vec::new();
        for node in m.forms.iter().flat_map(|&form| form..tree.end(form)) {
            let Some(&[head, first, ref rest @ ..]) = tree.call_of(node) else {
                continue;
            };
            let head = tree.leaf(head);
            if head.map(without_a_prefix) == Some("count") {
                counted.push(first);
            }
            if let Some(&stage) = rest.first().filter(|_| head == Some("|>"))
                && let Some(asks) = tree.head(stage).or(tree.leaf(stage))
            {
                if is_asking(asks) {
                    chained.push(first);
                    instead.extend(tree.children(stage).get(1));
                } else if without_a_prefix(asks) == "count" {
                    counted.push(first);
                }
            }
        }
        // It takes any list, and the pictures of a folder by its name (FILE-30).
        counted.retain(|&node| meanings.means(node) == Meaning::Free);
        // `texture` and `audio` read what a form binds there (LINE-38).
        let is_bound = |node: &usize| {
            let head = tree.parent(*node).and_then(|form| tree.head(form));
            matches!(head.map(without_a_prefix), Some("texture" | "audio"))
                && matches!(meanings.means(*node), Meaning::Bound(to)
                    if !self.given[m.index].definitions.values().any(|of| *of == to))
        };
        let named = named.into_iter().filter(|node| !instead.contains(node));
        named
            .chain(chained)
            .filter(|node| !is_bound(node))
            .chain(counted)
            .collect()
    }

    /// Where the name stands in a word: behind its prefix, and before the fields of it. The name of a cue can be a number.
    fn name_in(&self, node: usize) -> Range<usize> {
        let word = self.tree().leaf(node).unwrap_or_default();
        let prefixed = word.split_once('/').filter(|_| is_prefixed(word));
        let begin = prefixed.map_or(0, |(prefix, _)| prefix.len() + 1);
        let name = match leaf::kind(word) {
            Kind::Number => word,
            _ => before_the_point(&word[begin..]),
        };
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
        let Some(form) = tree.parent(to) else {
            return;
        };
        // One writes to an entry in this way, and reads one with `port`.
        let entries = [":in", ":out"].map(|word| self.entries(form, word));
        let mut parts = self.parts(form).into_iter().chain(entries.concat());
        if let Some(part) = parts.find(|&part| tree.leaf(part) == Some(field)) {
            let begin = own.end + 1;
            self.link(node, begin..begin + field.len(), part);
        }
    }

    /// The names that a declaration gives to what stands in it.
    fn parts(&self, form: usize) -> Vec<usize> {
        let tree = self.tree();
        let is_a_part = |part: &&usize| tree.head(**part).is_some_and(|head| PARTS.contains(&head));
        let parts = tree.children(form).iter().filter(is_a_part);
        let names = parts.filter_map(|&part| tree.children(part).get(1).copied());
        let is_one = |&name: &usize| {
            let kind = tree.leaf(name).map(leaf::kind);
            matches!(kind, Some(Kind::Name | Kind::Number))
        };
        names.filter(is_one).collect()
    }

    /// The names in the vector behind this word, `:in` or `:out`, of an island or a declaration.
    fn entries(&self, form: usize, word: &str) -> Vec<usize> {
        let tree = self.tree();
        if tree.head(form) != Some("defisland") && !is_a_declaration(tree, form) {
            return Vec::new();
        }
        let pairs = tree.children(form).windows(2);
        let vectors = pairs.filter(|pair| tree.leaf(pair[0]) == Some(word));
        let entries = vectors.flat_map(|pair| tree.square(pair[1]).unwrap_or(&[]));
        let names = entries.filter_map(|&entry| tree.children(entry).first().copied());
        names.filter(|&name| tree.name(name).is_some()).collect()
    }

    /// Where the name of an island or a device stands in front of one of its entries, an output that is read (PORT-18) or an
    /// input to which something goes (CUE-33), or behind an input that reads from it: that one has the name of the output
    /// (PORT-19).
    fn port(&mut self, node: usize, to: usize) {
        let tree = self.tree();
        let Some((form, around)) = tree.parent(to).zip(tree.parent(node)) else {
            return;
        };
        let (mut call, mut k) = (tree.children(around).to_vec(), tree.number(node));
        if let &[head, first, stage, ..] = &call[..]
            && tree.leaf(head) == Some("|>")
            && node == first
        {
            call = tree.children(stage).to_vec();
            call.insert(call.len().min(1), first);
            k = 1;
        }
        let before = k.checked_sub(1).and_then(|before| tree.leaf(call[before]));
        let (of_it, word) = match before.map(without_a_prefix) {
            Some("port") => (call.get(2), ":out"),
            // To a device goes the message alone.
            Some("Send") if call.len() == 4 => (call.get(2), ":in"),
            Some(":from") => (call.first(), ":out"),
            _ => return,
        };
        let Some((of_it, name)) = of_it.and_then(|&of| Some((of, tree.name(of)?))) else {
            return;
        };
        let entries = self.entries(form, word).into_iter();
        if let Some(entry) = entries.rev().find(|&of| tree.leaf(of) == Some(name)) {
            self.name(of_it, entry);
        }
    }

    /// The outputs of an island in front of what is sent to them in it (PORT-13, PORT-36), and the parts of a declaration.
    fn outputs(&mut self, form: usize) {
        let tree = self.tree();
        if tree.head(form) == Some("defisland") {
            let outputs = self.entries(form, ":out");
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
        let entries = [":in", ":out"].map(|word| self.entries(form, word));
        for name in self.parts(form).into_iter().chain(entries.concat()) {
            let at = self.name_in(name).start;
            if !self.found.contains_key(&at) {
                self.name(name, name);
            }
        }
    }

    /// What a list of cues and what stands in it name by itself: a preset, which holds in the whole program (CUE-07), and a cue
    /// of a list (CUE-08).
    fn cues(&mut self, number: usize, form: usize) {
        let tree = self.tree();
        let mut board = Board::default();
        board.add(tree, form);
        let mut named = Vec::new();
        for word in board.cues().filter_map(|cue| cue.recall) {
            let modules = std::iter::once(self.all[number]).chain(self.all.iter().copied());
            let forms = modules.flat_map(|m| m.forms.iter().copied());
            let presets = forms.filter(|&form| tree.head(form) == Some("Presets"));
            named.push((word, presets.flat_map(|form| self.parts(form)).collect()));
        }
        for action in board.actions() {
            if let What::Go {
                list,
                cue: Some(cue),
            } = action.what
                && let Some(&(_, to)) = self.found.get(&self.name_in(list).start)
                && let Some(list) = tree.parent(to)
            {
                named.push((cue, self.parts(list)));
            }
        }
        for (word, parts) in named {
            let mut parts = parts.into_iter();
            if let Some(part) = parts.find(|&part| tree.leaf(part) == tree.leaf(word)) {
                self.name(word, part);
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
            .map(|m| {
                let name = tree.children(m.head?).get(1).copied();
                name.filter(|&name| tree.leaf(name).is_some())
            })
            .collect();
        let own = heads[m.index].into_iter().map(|name| (name, name));
        let uses = m
            .uses
            .iter()
            .flat_map(|used| &tree.children(used.node)[1..1 + used.modules.len()]);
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
        // A module names there what it has itself, and others only what they can see of it (MOD-26).
        names.extend(private.map(|(_, vector)| (vector, m, true)));
        for used in &m.uses {
            let of_these = self
                .all
                .iter()
                .filter(|of| of.name.is_some_and(|name| used.modules.contains(&name)));
            let only = used.option(":only");
            names.extend(
                only.into_iter()
                    .flat_map(|vector| of_these.clone().map(move |of| (vector, *of, false))),
            );
        }
        for (vector, module, is_own) in names {
            for &node in tree.children(vector) {
                let given = &self.given[module.index];
                let name = tree.leaf(node).unwrap_or_default();
                let definition = given.definitions.get(name);
                let definition = definition.filter(|_| is_own || module.public(name).is_some());
                let unique = given.unique.get(name);
                let unique = unique.filter(|_| is_own || module.shows(name));
                if let Some(&to) = definition.or(unique) {
                    self.name(node, to);
                }
            }
        }
    }
}
