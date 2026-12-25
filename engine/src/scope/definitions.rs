//! The definitions of a program before the walk begins (`52-defop`, `56-records`, `59-interfaces`): what
//! the name of a `defop`, of a record, of a case, of an interface or of a method means wherever it stands
//! (DEFOP-07, REC-14, IFACE-10), and the findings on these names.
//!
//! A definition takes its name also where it is not written as its chapter says, or stands where none may
//! (FIND-11): what the name means is then like a hole (FIND-12), and so is what a name means that two
//! definitions define (TYPE-33).

use std::collections::{HashMap, HashSet};

use super::effect::top_of;
use super::record::Builder;
use super::{CORE_FORMS, LETTERS, Role, Walk};
use crate::leaf::{self, Initial};
use crate::module;
use crate::part::FAULT;
use crate::read::Tree;
use crate::sign::Sign;

/// What the name of a definition means at the head of a call or as a value.
#[derive(Clone, Copy, Debug)]
pub(super) enum Meaning {
    /// This operator of [`super::Scoped::defops`]: a `defop`, or a method as its interface declares it.
    Operator(usize),
    /// It builds a value.
    Builder(Builder),
    /// The checker cannot say what it means. The state and the effects of this `defop` count all the same,
    /// the first of the name, where it is written as one.
    Hole(Option<usize>),
    /// The same of a method.
    HoleOfAMethod,
    /// A record or a case that is like a hole: what it gives, the checker cannot say, but no function runs
    /// in it (INCR-20).
    Unbuilt,
    /// A case of the second of two enums that have one name: only the first is built.
    OfASecond,
    /// A `defop` that is not written as it must be: each use of the name has some type, which nothing says.
    Unread,
}

/// What a form defines.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Sort {
    Operator,
    Record,
    Enum,
    Interface,
}

impl Sort {
    pub(super) fn of(head: &str) -> Option<Sort> {
        Some(match head {
            "defop" => Sort::Operator,
            "defrecord" => Sort::Record,
            "defenum" => Sort::Enum,
            "definterface" => Sort::Interface,
            _ => return None,
        })
    }
}

/// A form that defines a name, wherever it stands and however it is written.
struct Definition {
    node: usize,
    name: usize,
    sort: Sort,
    /// The form on the top level it stands in, or is.
    top: usize,
}

impl Definition {
    /// Whether the model finds this definition where a value or a call has its name.
    fn is_named(&self, name: &str) -> bool {
        match self.sort {
            Sort::Operator => true,
            Sort::Record => module::without_a_prefix(name).starts_with(char::is_uppercase),
            Sort::Enum | Sort::Interface => false,
        }
    }
}

/// A name of a type, a case or an interface, for the findings on it.
struct TypeName<'a> {
    text: &'a str,
    /// The enum of a case, by its name.
    case_of: Option<&'a str>,
    line: u32,
}

/// The definitions of a program, by the names they define.
#[derive(Default)]
pub(super) struct Definitions<'a> {
    /// What a name means as a value or at the head of a call.
    pub(super) meanings: HashMap<&'a str, Meaning>,
    /// The records and enums that are read, each with its place among [`super::Scoped::types`].
    pub(super) types: HashMap<&'a str, usize>,
    /// The cases, each with its enum and its number: of two enums that have one name, the first counts.
    pub(super) cases: HashMap<&'a str, (usize, usize)>,
    /// The interfaces in the same way.
    pub(super) interfaces: HashMap<&'a str, usize>,
    /// Every name that is like a hole.
    pub(super) holes: HashSet<&'a str>,
    /// The names that a `defop` or a `defrecord` where the checker does not look gives a value or a call, and the
    /// words that mean one (FIND-12).
    unmet: HashSet<&'a str>,
    pub(super) of_the_unmet: Vec<usize>,
    /// Whether one of these names is `derive`, which then is no form (LET-11).
    pub(super) names_derive: bool,
    /// Every form that defines a name, in the order of the text.
    all: Vec<Definition>,
    /// The patterns that are written like a definition. They are none.
    pub(super) in_patterns: HashSet<usize>,
    /// Each `defop` that is an own sign, which is no name (SIGN-02); none for one that is not written as its
    /// chapter says.
    pub(super) signs: HashMap<usize, Option<Sign>>,
}

impl<'a> Tree<'a> {
    /// Whether the node stands in the definition of a type or an interface.
    pub(crate) fn is_in_a_type(&self, node: usize) -> bool {
        let top = self.head(top_of(self, node));
        matches!(top, Some("defrecord" | "defenum" | "definterface"))
    }

    /// The leaves with the names of the cases of an enum or of the methods of an interface; none where it is not
    /// written as one.
    fn leaves_in(&self, node: usize, sort: Sort) -> Option<Vec<usize>> {
        let children = self.children(node);
        Some(match sort {
            Sort::Operator | Sort::Record => return None,
            Sort::Enum => {
                let parts = self.enum_parts(children)?.parts;
                parts.iter().map(|&(case, _)| case).collect()
            }
            Sort::Interface => {
                let parts = self.interface_parts(node, &children[1..])?;
                parts.parameter?;
                parts.methods.iter().map(|method| method.name).collect()
            }
        })
    }

    /// The names that the definitions of a program give to a value or a call: that of every operator and record,
    /// wherever and however it is written, and those of the cases and the methods on the top level, but none of what
    /// is written like a rewrite, which stands for something else (REWRITE-03).
    pub(crate) fn names_given_to_calls(&self) -> HashSet<&'a str> {
        let mut names = HashSet::new();
        for node in 0..self.size() {
            let Some(&[head, name, ..]) = self.call_of(node).filter(|_| !self.is_a_branch(node))
            else {
                continue;
            };
            let Some((sort, name)) = self.leaf(head).and_then(Sort::of).zip(self.name(name)) else {
                continue;
            };
            match sort {
                Sort::Operator | Sort::Record => _ = names.insert(name),
                Sort::Enum | Sort::Interface if self.parent(node).is_none() => {
                    let leaves = self.leaves_in(node, sort).unwrap_or_default().into_iter();
                    let leaves = leaves
                        .filter(|&leaf| !self.parent(leaf).is_some_and(|of| self.is_a_rewrite(of)));
                    names.extend(leaves.filter_map(|leaf| self.leaf(leaf)));
                }
                Sort::Enum | Sort::Interface => {}
            }
        }
        names
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    /// The forms that define a name, also those that define none because of how they are written.
    pub(super) fn gather_definitions(&mut self, unmet: &HashSet<usize>) {
        let tree = self.tree;
        let tops = tree.tops();
        if (0..tree.size()).any(|node| self.is_a_branch_like_a_definition(node)) {
            self.unstated(FAULT);
        }
        let named = (0..tree.size()).filter_map(|node| {
            let &[head, name, ..] = tree.call_of(node)? else {
                return None;
            };
            if tree.is_a_branch(node) {
                return None;
            }
            Some((
                node,
                tree.leaf(head).and_then(Sort::of)?,
                name,
                tree.name(name)?,
            ))
        });
        let types = named
            .clone()
            .filter(|of| matches!(of.1, Sort::Record | Sort::Enum));
        let types: HashSet<&str> = types.map(|of| of.3).collect();
        for (node, sort, name, _) in named {
            if let Some(written) = tree.sign(node, |of| {
                tree.leaf(of).is_some_and(|of| types.contains(of))
            }) {
                let written = written.ok();
                // The model takes what the types of an own sign are written with for a part of its name.
                let breaks = |of: &str| of.contains('.') || module::is_prefixed(of);
                if written
                    .iter()
                    .flat_map(|sign| &sign.types)
                    .any(|of| breaks(of))
                {
                    self.unstated_at(node, FAULT);
                }
                self.definitions.signs.insert(node, written);
                continue;
            }
            let after = tops.partition_point(|&top| top <= node);
            let Some(top) = after.checked_sub(1) else {
                continue;
            };
            self.definitions.all.push(Definition {
                node,
                name,
                sort,
                top: tops[top],
            });
        }
        self.definitions.names_derive = self.has_the_name("derive");
        self.definitions.holes = self.names_like_holes(unmet);
        self.definitions.unmet = self.names_of_the_unmet(unmet);
    }

    /// Whether the model takes this branch, whose pattern is one of these words, for the definition of the name behind
    /// it, against MATCH-02. At a `defop` it breaks off; at a `defrecord` it says something else only where the name
    /// has a prefix, is a word of the language, or can be that of another record or a case. The name of the pattern then
    /// is a record or a case without brackets wherever the branch uses it.
    fn is_a_branch_like_a_definition(&self, node: usize) -> bool {
        let tree = self.tree;
        let &[pattern, leaf, ..] = tree.children(node) else {
            return false;
        };
        if !tree.is_a_branch(node) {
            return false;
        }
        let is_it = |of: usize| tree.leaf(of).map(module::without_fields) == tree.leaf(pattern);
        if matches!(tree.leaf(pattern), Some("defrecord" | "defenum"))
            && (leaf..tree.end(node)).any(is_it)
        {
            return true;
        }
        let Some(name) = tree.name(leaf) else {
            return false;
        };
        let is_of_another = || {
            let mut leaves = (0..tree.size()).filter(|&other| other != leaf);
            module::is_given(name)
                || name.starts_with(char::is_uppercase)
                    && leaves.any(|other| tree.name(other) == Some(name))
        };
        match tree.head(node) {
            Some("defop") => true,
            Some("defrecord") => {
                module::is_prefixed(name) || CORE_FORMS.contains(&name) || is_of_another()
            }
            _ => false,
        }
    }

    /// Whether a definition gives this name to a value or a call.
    pub(super) fn has_the_name(&self, name: &str) -> bool {
        self.definitions.all.iter().any(|of| match of.sort {
            Sort::Operator | Sort::Record => self.leaf(of.name) == Some(name),
            Sort::Enum | Sort::Interface => {
                of.node == of.top && self.is_well_written(of) && self.names_in(of).contains(&name)
            }
        })
    }

    /// The names of which the first `defop`, or where there is none the first `defrecord`, is one of these.
    fn names_of_the_unmet(&self, unmet: &HashSet<usize>) -> HashSet<&'a str> {
        let mut seen = HashSet::new();
        let mut names = HashSet::new();
        for sort in [Sort::Operator, Sort::Record] {
            for of in self.definitions.all.iter().filter(|of| of.sort == sort) {
                let name = self.leaf(of.name).expect("a name");
                if seen.insert(name) && unmet.contains(&of.node) {
                    names.insert(name);
                }
            }
        }
        names
    }

    /// Whether this name, which nothing in sight binds, is one of a definition where the checker does not look.
    pub(super) fn is_of_the_unmet(&self, name: &str) -> bool {
        self.definitions.unmet.contains(name)
    }

    /// Each use of a name is like a hole that somewhere means a definition where the checker does not look (FIND-12).
    pub(super) fn holes_of_the_unmet(&mut self) {
        let words = std::mem::take(&mut self.definitions.of_the_unmet);
        let name_at = |node: usize| self.leaf(node).map(module::without_fields);
        let names: HashSet<&str> = words.iter().filter_map(|&word| name_at(word)).collect();
        let used = self.out.uses.iter().map(|used| used.node);
        let used = used.filter(|&node| name_at(node).is_some_and(|name| names.contains(name)));
        let used: Vec<usize> = used.collect();
        self.out.holes.extend(used.into_iter().chain(words));
    }

    /// The names that are like holes: of a definition that is not written as one or does not stand on the
    /// top level, and of two definitions (TYPE-33). None of a definition where the checker does not look: a
    /// value or a call that names it has no type ([`Walk::give_meanings`]), and that is all.
    fn names_like_holes(&self, unmet: &HashSet<usize>) -> HashSet<&'a str> {
        let mut holes = HashSet::new();
        let mut places: HashMap<&'a str, usize> = HashMap::new();
        for of in &self.definitions.all {
            let text = self.leaf(of.name).expect("a name");
            if unmet.contains(&of.node) {
                continue;
            }
            let is_read = of.node == of.top && self.is_well_written(of);
            if !is_read && self.is_a_hole_unread(of) {
                holes.insert(text);
            }
            let mut names = vec![text];
            if is_read {
                names.extend(self.names_in(of));
            }
            for name in names {
                if *places.entry(name).or_insert(of.top) != of.top {
                    holes.insert(name);
                }
            }
        }
        holes
    }

    fn is_well_written(&self, of: &Definition) -> bool {
        let children = self.tree.children(of.node);
        match of.sort {
            Sort::Operator => self.wrong_lines(of.node, children).is_empty(),
            Sort::Record => self.tree.record_parts(children).is_some(),
            Sort::Enum | Sort::Interface => self.tree.leaves_in(of.node, of.sort).is_some(),
        }
    }

    /// An interface with another number of type parameters than one is no hole: its name is one that the
    /// program does not define (IFACE-34).
    fn is_a_hole_unread(&self, of: &Definition) -> bool {
        let children = self.tree.children(of.node);
        of.sort != Sort::Interface
            || of.node != of.top
            || self.tree.interface_parts(of.node, &children[1..]).is_none()
    }

    /// The names that a definition brings beside its own: of the cases or of the methods.
    fn names_in(&self, of: &Definition) -> Vec<&'a str> {
        let leaves = self.tree.leaves_in(of.node, of.sort).unwrap_or_default();
        leaves.into_iter().filter_map(|k| self.leaf(k)).collect()
    }

    /// What each name means, once every definition is read: a `defop` comes before a record, a record
    /// before a case, and a case before a method; of two of one sort the first in the text counts.
    pub(super) fn give_meanings(&mut self) {
        let holes = std::mem::take(&mut self.definitions.holes);
        let mut meanings: HashMap<&'a str, Meaning> = HashMap::new();
        for of in &self.definitions.all {
            if of.sort != Sort::Operator {
                continue;
            }
            let name = self.leaf(of.name).expect("a name");
            let meaning = match self.out.roles[of.node] {
                Role::Defop(k) if holes.contains(name) => Meaning::Hole(Some(k)),
                // With `:gpu` it is like one that is not written as it must be (box `options`).
                Role::Defop(k) if self.out.defops[k].is_typed => Meaning::Operator(k),
                // Where no expression stands the checker does not look at it.
                _ if self.tree.is_in_a_type(of.node) && !self.tree.has_faults() => {
                    Meaning::Hole(None)
                }
                _ => Meaning::Unread,
            };
            meanings.entry(name).or_insert(meaning);
        }
        let built = |name, builder| match holes.contains(name) {
            true => Meaning::Unbuilt,
            false => Meaning::Builder(builder),
        };
        let types = self.out.types.iter().enumerate();
        let types: HashMap<usize, usize> =
            types.filter_map(|(k, of)| Some((of.node?, k))).collect();
        let mut of_a_second = Vec::new();
        for of in &self.definitions.all {
            let is_on_the_top = of.node == of.top;
            if of.sort == Sort::Enum && is_on_the_top && !types.contains_key(&of.node) {
                let parts = self.tree.enum_parts(self.tree.children(of.node));
                for (case, _) in parts.into_iter().flat_map(|parts| parts.parts) {
                    of_a_second.extend(self.leaf(case));
                }
            }
            if of.sort != Sort::Record {
                continue;
            }
            let name = self.leaf(of.name).expect("a name");
            let meaning = match types.get(&of.node) {
                Some(&of) => built(name, Builder { of, case: None }),
                None => Meaning::Unbuilt,
            };
            meanings.entry(name).or_insert(meaning);
        }
        for (&name, &(of, number)) in &self.definitions.cases {
            let case = Some(number);
            let meaning = built(name, Builder { of, case });
            meanings.entry(name).or_insert(meaning);
        }
        for name in of_a_second {
            let meaning = match holes.contains(name) {
                true => Meaning::Unbuilt,
                false => Meaning::OfASecond,
            };
            meanings.entry(name).or_insert(meaning);
        }
        for (k, defop) in self.out.defops.iter().enumerate() {
            let Some((interface, number)) = defop.method else {
                continue;
            };
            let name = self.out.interfaces[interface].name_of(number);
            let name = self.leaf(name).expect("a name");
            let meaning = match holes.contains(name) {
                true => Meaning::HoleOfAMethod,
                false => Meaning::Operator(k),
            };
            meanings.entry(name).or_insert(meaning);
        }
        self.definitions.meanings = meanings;
        self.definitions.holes = holes;
    }

    /// Each form that defines an operator, or would.
    pub(super) fn operators(&self) -> impl Iterator<Item = usize> + '_ {
        let all = self.definitions.all.iter();
        all.filter(|of| of.sort == Sort::Operator).map(|of| of.node)
    }

    /// The definitions that the walk did not come to, because they stand where the checker does not look.
    pub(super) fn unmet_definitions(&self) -> HashSet<usize> {
        let all = self.definitions.all.iter();
        let unmet = all.map(|of| of.node).filter(|&node| !self.is_met(node));
        unmet.collect()
    }

    /// The forms below the top level that would be an instance or a `derive`, where the walk did not come to
    /// them for the same reason: which type they name says nothing (FIND-10).
    pub(super) fn unmet_instances(&self) -> HashSet<usize> {
        let all = 0..self.tree.size();
        let is_met = |node: usize| {
            // The head can be what a `let` binds (LET-11).
            self.is_met(node) && !matches!(self.out.roles[node], Role::Apply(_))
        };
        all.filter(|&node| self.is_for_an_instance(node) && !is_met(node))
            .collect()
    }

    /// Whether the checker looks at this definition: the walk came to it, and not as a pattern.
    fn is_met(&self, node: usize) -> bool {
        let is_there = !matches!(self.out.roles[node], Role::Other);
        is_there && !self.definitions.in_patterns.contains(&node)
    }

    /// Whether a form that defines a name has it at this node.
    pub(super) fn is_the_name_of_a_definition(&self, node: usize) -> bool {
        self.definitions.all.iter().any(|of| of.name == node)
    }

    /// Whether a definition that does not stand on the top level defines the name of this path; then what it
    /// names is like a hole (FIND-12), and whether the model follows that where a value or a call names it: not
    /// for an enum, an interface or a record with a small letter, nor for a name with a prefix where the checker
    /// does not look at the first definition of it.
    pub(super) fn is_defined_beside_the_top(&self, path: &str) -> Option<bool> {
        let name = module::without_fields(path);
        let all = self.definitions.all.iter();
        let mut of_the_name = all.filter(|of| self.leaf(of.name) == Some(name));
        // One on the top level that stands before it defines the name.
        of_the_name.clone().next().filter(|of| of.node != of.top)?;
        let named = of_the_name.find(|of| of.node != of.top && of.is_named(name));
        Some(named.is_some_and(|of| !module::is_prefixed(name) || self.is_met(of.node)))
    }

    /// Whether anything but this leaf and the definitions of the name has this name, or one of them stands in a chain.
    pub(super) fn is_named_beside(&self, name: &str, leaf: usize) -> bool {
        let tree = self.tree;
        let all = self.definitions.all.iter();
        let of_the_name: Vec<_> = all.filter(|of| self.leaf(of.name) == Some(name)).collect();
        let is_in_a_chain = |node: usize| {
            let mut around = std::iter::successors(Some(node), |&node| tree.parent(node));
            around.any(|node| tree.nodes()[node].chain().is_some() || tree.head(node) == Some("|>"))
        };
        let mut leaves = (0..tree.size()).filter(|&node| node != leaf);
        let is_a_use = |node: usize| {
            tree.leaf(node).map(module::without_fields) == Some(name)
                && of_the_name.iter().all(|of| of.name != node)
        };
        of_the_name.iter().any(|of| is_in_a_chain(of.node)) || leaves.any(is_a_use)
    }

    /// The names with a prefix that a definition has where the checker does not look. The model reports one all the
    /// same (MOD-24) once something names it, against FIND-02.
    pub(super) fn prefixed_where_nobody_looks(&self) -> HashSet<&'a str> {
        let all = self.definitions.all.iter();
        let unmet = all.filter(|of| of.node != of.top && !self.is_met(of.node));
        let names = unmet.filter_map(|of| self.leaf(of.name).map(|name| (of.node, name)));
        let is_first = |node: usize, name: &str| {
            let mut all = self.definitions.all.iter();
            let first = all.find(|of| self.leaf(of.name) == Some(name) && of.is_named(name));
            first.is_some_and(|of| of.node == node)
        };
        let named = names.filter(|&(node, name)| module::is_prefixed(name) && is_first(node, name));
        named.map(|(_, name)| name).collect()
    }

    /// Whether the same names are like holes where these definitions are not met.
    pub(super) fn has_the_holes_without(&self, unmet: &HashSet<usize>) -> bool {
        self.names_like_holes(unmet) == self.definitions.holes
    }

    /// The findings on the names of definitions: each begins as its rule says (DEFOP-12, REC-13, IFACE-10),
    /// none is defined twice (DEFOP-11, REC-14, MOD-17, MOD-18, IFACE-10, IFACE-13), and none is that of a
    /// core form (LET-10), one with a prefix (MOD-24) or a built-in one (MOD-31). A finding stands at the
    /// definition (FIND-07).
    pub(super) fn names_of_definitions(&mut self) {
        let mut operators: Vec<(&'a str, u32)> = Vec::new();
        let mut methods: Vec<(&'a str, u32)> = Vec::new();
        let (mut types, mut interfaces) = (Vec::new(), Vec::new());
        // The names that are bound, each with its line.
        let mut bound: Vec<(&'a str, u32)> = Vec::new();
        for of in &self.definitions.all {
            if !self.is_met(of.node) {
                continue;
            }
            let text = self.leaf(of.name).expect("a name");
            let line = self.line(of.node);
            let own = TypeName {
                text,
                case_of: None,
                line,
            };
            let is_read = matches!(self.out.roles[of.node], Role::Definition);
            let children = self.tree.children(of.node);
            match of.sort {
                Sort::Operator => {
                    operators.push((text, line));
                    bound.push((text, self.line(of.name)));
                }
                Sort::Record => {
                    types.push(own);
                    bound.push((text, self.line(of.name)));
                }
                Sort::Enum => {
                    types.push(own);
                    let cases = self.tree.enum_parts(children).filter(|_| is_read);
                    for (case, _) in cases.into_iter().flat_map(|parts| parts.parts) {
                        let name = self.leaf(case).expect("a leaf");
                        let line = self.line(self.tree.parent(case).expect("its bracket"));
                        types.push(TypeName {
                            text: name,
                            case_of: Some(text),
                            line,
                        });
                        bound.push((name, self.line(case)));
                    }
                }
                Sort::Interface => {
                    interfaces.push(own);
                    let parts = self.tree.interface_parts(of.node, &children[1..]);
                    let parts = parts.filter(|parts| is_read && parts.parameter.is_some());
                    for method in parts.into_iter().flat_map(|parts| parts.methods) {
                        let name = self.leaf(method.name).expect("a name");
                        methods.push((name, self.line(method.node)));
                        bound.push((name, self.line(method.node)));
                    }
                }
            }
        }
        types.append(&mut interfaces);
        for (names, others) in [(&operators, &methods), (&methods, &Vec::new())] {
            let mut seen = HashSet::new();
            for &(name, line) in names {
                match leaf::initial(name) {
                    Initial::Unsaid => self.unstated(LETTERS),
                    Initial::Small if !name.starts_with("def") => {}
                    _ => self.found("E-NAME-04", line),
                }
                if !seen.insert(name) {
                    self.found("E-NAME-02", line);
                }
                let same = others.iter().filter(|&&(other, _)| other == name);
                let lines: Vec<u32> = same.map(|&(_, other)| line.max(other)).collect();
                for line in lines {
                    self.found("E-NAME-02", line);
                }
            }
        }
        self.names_of_types(&types);
        for (name, line) in bound {
            if CORE_FORMS.contains(&name) {
                self.found("E-NAME-04", line);
            }
            if module::is_prefixed(name) {
                self.found("E-NAME-04", line);
            }
        }
    }

    fn names_of_types(&mut self, types: &[TypeName<'a>]) {
        // For each name the types and the cases that had it before.
        let mut before: HashMap<&str, (bool, HashSet<&str>)> = HashMap::new();
        for of in types {
            match leaf::initial(of.text) {
                Initial::Unsaid => self.unstated(LETTERS),
                Initial::Capital => {}
                _ => {
                    self.found("E-NAME-04", of.line);
                    let mut variables = self.out.variables.iter();
                    if variables
                        .any(|of_one| of_one.name == of.text && of_one.definition != usize::MAX)
                    {
                        // In a signature the model takes a type variable of this name for the type, against TYPE-08.
                        self.unstated(FAULT);
                    }
                }
            }
            let (has_type, cases) = before.entry(of.text).or_default();
            let found = match of.case_of {
                None => [*has_type, !cases.is_empty(), false],
                Some(own) => {
                    let elsewhere = cases.iter().any(|&other| other != own);
                    [cases.contains(own), elsewhere, *has_type]
                }
            };
            match of.case_of {
                None => *has_type = true,
                Some(own) => _ = cases.insert(own),
            }
            for _ in found.into_iter().filter(|&is| is) {
                self.found("E-NAME-02", of.line);
            }
            if module::is_built_in(module::written(of.text)) {
                self.found("E-NAME-02", of.line);
            }
        }
    }

    /// What the first definition of this sort says that has the name and is written as one. Beside a record an enum
    /// may have the name as well (E-NAME-02): then an entry with one value means the record, and one with events the
    /// enum.
    pub(super) fn first_of<T>(
        &self,
        name: &str,
        sort: Sort,
        read: impl Fn(usize) -> Option<T>,
    ) -> Option<T> {
        if !self.definitions.types.contains_key(name) {
            return None;
        }
        let mut all = self.definitions.all.iter();
        all.find_map(|of| {
            let is_it = of.sort == sort && of.node == of.top && self.leaf(of.name) == Some(name);
            is_it.then(|| read(of.node)).flatten()
        })
    }

    /// Whether the program defines no value and no function of this name but a record: then it stands as a
    /// type (COLL-60).
    pub(super) fn is_no_value(&self, name: &str) -> bool {
        match self.definitions.meanings.get(name) {
            None => true,
            Some(Meaning::Operator(_) | Meaning::Unread) => false,
            Some(Meaning::Builder(builder)) => builder.case.is_none(),
            Some(
                Meaning::Hole(_) | Meaning::HoleOfAMethod | Meaning::Unbuilt | Meaning::OfASecond,
            ) => {
                let mut all = self.definitions.all.iter();
                let is_of = |of: &&Definition| {
                    self.leaf(of.name) == Some(name)
                        && matches!(of.sort, Sort::Operator | Sort::Record)
                };
                all.find(is_of).is_some_and(|of| of.sort == Sort::Record)
            }
        }
    }
}
