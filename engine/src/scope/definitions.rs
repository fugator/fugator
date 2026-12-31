//! The definitions of a program before the walk begins (`52-defop`, `56-records`, `59-interfaces`): what
//! the name of a `defop`, of a record, of a case, of an interface or of a method means wherever it stands
//! (DEFOP-07, REC-14, IFACE-10), and the findings on these names.
//!
//! A definition takes its name also where it is not written as its chapter says, or stands where none may
//! (FIND-11): what the name means is then like a hole (FIND-12), and so is what a name means that two
//! definitions define (TYPE-33).

use std::collections::{BTreeMap, HashMap, HashSet};

use super::record::Builder;
use super::{CORE_FORMS, Role, Walk};
use crate::healed::Named;
use crate::leaf::{self, Kind};
use crate::module;
use crate::part;
use crate::sign::Sign;

/// What the name of a definition means at the head of a call or as a value.
#[derive(Clone, Copy, Debug)]
pub(super) enum Meaning {
    /// This operator of [`super::Scoped::defops`]: a `defop`, or a method as its interface declares it.
    Operator(usize),
    /// It builds a value.
    Builder(Builder),
    /// The checker cannot say what it means, so it means no operator (FIND-12).
    Hole,
    /// The same of a method.
    HoleOfAMethod,
    /// A record that is like a hole: what it gives, the checker cannot say, but no function runs in it (INCR-20).
    Unbuilt,
    /// The same of a case.
    UnbuiltCase,
    /// A `defop` with an option that no rule explains: each use of the name has some type, which nothing says.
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

/// A name of a type, a case or an interface, for the findings on it.
struct TypeName<'a> {
    text: &'a str,
    /// The enum of a case, by its name.
    case_of: Option<&'a str>,
    /// The leaf of the name.
    node: usize,
    line: u32,
}

/// The definitions of a program, by the names they define.
#[derive(Default)]
pub(super) struct Definitions<'a> {
    /// What a name means as a value or at the head of a call.
    pub(super) meanings: HashMap<&'a str, Meaning>,
    /// The records and enums that are read, each with its place among [`super::Scoped::types`].
    pub(super) types: HashMap<&'a str, usize>,
    /// The cases that one definition alone names, each with its enum and its number.
    pub(super) cases: HashMap<&'a str, (usize, usize)>,
    /// The interfaces in the same way.
    pub(super) interfaces: HashMap<&'a str, usize>,
    /// Every name that is like a hole, and whether that is so because two definitions have it (TYPE-33).
    pub(super) holes: HashMap<&'a str, bool>,
    /// Those of them whose definition is not in this part of the program, and whether an expression can mean them.
    pub(super) missing: HashMap<&'a str, bool>,
    /// Whether one of these names is `derive`, which then is no form (LET-11).
    pub(super) names_derive: bool,
    /// Whether a `defop` anywhere has it.
    pub(super) hides_derive: bool,
    /// Every form that defines a name, in the order of the text.
    all: Vec<Definition>,
    /// The patterns that are written like an instance. The checker does not look at one as such.
    pub(super) in_patterns: HashSet<usize>,
    /// The brackets that are no call, whatever their first word is.
    no_calls: HashSet<usize>,
    /// The names of the native operators below the top level.
    nested_natives: Vec<&'a str>,
    /// Those that define nothing.
    pub(super) no_definitions: HashSet<usize>,
    /// Each `defop` that is an own sign, which is no name (SIGN-02); none for one that is not written as its
    /// chapter says.
    pub(super) signs: HashMap<usize, Option<Sign>>,
    /// Those of them that another `defop` is, too, wherever it stands.
    pub(super) signs_of_two: HashSet<usize>,
}

impl<'t, 'a> Walk<'t, 'a> {
    /// The forms that define a name, also those that define none because of how they are written.
    pub(super) fn gather_definitions(&mut self, unmet: &HashSet<usize>) {
        let tree = self.tree;
        let tops = tree.tops();
        self.definitions.no_calls = module::no_calls_in(tree, 0..tree.size());
        self.definitions.no_definitions = module::no_definitions_in(tree, 0..tree.size());
        let named = (0..tree.size()).filter_map(|node| {
            let &[head, name, ..] = tree.call_of(node)? else {
                return None;
            };
            if self.is_no_call(node) {
                return None;
            }
            Some((
                node,
                tree.leaf(head).and_then(Sort::of)?,
                name,
                tree.name(name)?,
            ))
        });
        let named: Vec<_> = named.collect();
        let none = &self.definitions.no_definitions;
        let types = named.iter().filter(|(node, sort, ..)| {
            matches!(sort, Sort::Record | Sort::Enum) && !none.contains(node)
        });
        let types: HashSet<&str> = types.map(|of| of.3).collect();
        // Whether a `defop` with a type that is a path or has a prefix that no module has is an own sign, and for which
        // types, shows only the repair (FIND-12).
        let is_unread = |of: usize| {
            let mut words = (of..tree.end(of)).filter_map(|k| tree.leaf(k));
            words.any(|word| leaf::kind(word) == Kind::FieldPath || module::is_prefixed(word))
        };
        let is_own =
            |of: usize| is_unread(of) || tree.leaf(of).is_some_and(|word| types.contains(word));
        for (node, sort, name, _) in named {
            if let Some(written) = tree.sign(node, is_own) {
                let written = written.ok().filter(|_| {
                    let parameters = tree.parameters(tree.children(node)[2]);
                    let mut types = parameters.iter().flatten().map(|parameter| parameter.of);
                    !types.any(is_unread)
                });
                // The model takes a `/` in the name of a type for a prefix of the sign, which is no name (#1097).
                let mut types = written.iter().flat_map(|sign| &sign.types);
                if types.any(|of| of.contains('/')) {
                    self.unstated_at(node, part::FAULT);
                }
                self.definitions.signs.insert(node, written);
                continue;
            }
            if self.definitions.no_definitions.contains(&node) {
                continue;
            }
            let after = tops.partition_point(|&top| top <= node);
            let Some(top) = after.checked_sub(1) else {
                continue;
            };
            // It defines something on the top level alone (NATIVE-23). Elsewhere what the name means is like a hole (FIND-12).
            if tops[top] != node && tree.was_a_native(node) {
                self.definitions.nested_natives.extend(tree.name(name));
                continue;
            }
            self.definitions.all.push(Definition {
                node,
                name,
                sort,
                top: tops[top],
            });
        }
        let mut same: HashMap<&Sign, Vec<usize>> = HashMap::new();
        for (node, sign) in &self.definitions.signs {
            if let Some(sign) = sign
                && !self.definitions.no_definitions.contains(node)
            {
                same.entry(sign).or_default().push(*node);
            }
        }
        let of_two = same.into_values().filter(|nodes| nodes.len() > 1);
        self.definitions.signs_of_two = of_two.flatten().collect();
        self.definitions.names_derive = self.has_the_name("derive");
        self.definitions.hides_derive = module::names_derive(self.tree, self.tree.tops());
        let (holes, doubled) = self.names_like_holes(unmet);
        self.definitions.holes = holes;
        for name in self.definitions.missing.keys() {
            self.definitions.holes.entry(name).or_insert(false);
        }
        self.out.doubled = doubled;
        let mut firsts: HashMap<&str, usize> = HashMap::new();
        for of in &self.definitions.all {
            if let (Sort::Operator, Some(name)) = (of.sort, self.leaf(of.name)) {
                firsts.entry(name).or_insert(of.node);
            }
        }
        firsts.retain(|name, _| self.definitions.holes.contains_key(name));
        let firsts = firsts.into_iter().map(|(name, of)| (name.to_string(), of));
        self.out.first_operators = firsts.collect();
        if let Some(node) = self.shown_again() {
            self.unstated_at(node, part::FAULT);
        }
    }

    /// An interface with the name of one of the library, which it hides (MOD-30); but not for the model where an operator
    /// with that name stands behind it.
    fn shown_again(&self) -> Option<usize> {
        let all = self.definitions.all.iter();
        let tops = all.filter(|of| of.node == of.top);
        let mut last: HashMap<&str, (&Definition, bool)> = HashMap::new();
        for of in tops {
            let name = module::written(self.leaf(of.name)?);
            let is_one = matches!(of.sort, Sort::Interface);
            let is_there = last.get(name).is_some_and(|(_, is_there)| *is_there);
            last.insert(name, (of, is_one || is_there));
        }
        let shown = last.into_iter().filter(|(name, (of, is_there))| {
            *is_there && matches!(of.sort, Sort::Operator) && module::is_of_the_library(name)
        });
        shown.map(|(_, (of, _))| of.node).min()
    }

    /// Whether a definition gives this name to a value or a call.
    pub(super) fn has_the_name(&self, name: &str) -> bool {
        self.definitions.all.iter().any(|of| match of.sort {
            Sort::Operator | Sort::Record => self.leaf(of.name) == Some(name),
            Sort::Enum | Sort::Interface => {
                let mut names = match of.node == of.top && self.is_well_written(of) {
                    true => self.names_in(of).into_iter(),
                    false => Vec::new().into_iter(),
                };
                names.any(|leaf| self.leaf(leaf) == Some(name))
            }
        })
    }

    /// The names that are like holes: of a definition that is not written as one or does not stand on the
    /// top level, of two definitions, a case of an enum that shares its name with one (TYPE-33), and of a built-in type or
    /// case (MOD-31); also of an operator or a record where the checker does not look, and a word with a prefix that means
    /// nothing (MOD-23). Beside them for each name that two definitions have, or two islands, where they give it.
    fn names_like_holes(
        &self,
        unmet: &HashSet<usize>,
    ) -> (HashMap<&'a str, bool>, Vec<Vec<Named>>) {
        let (mut holes, mut twice) = (HashSet::new(), HashSet::new());
        let mut cases: Vec<(&'a str, Vec<&'a str>)> = Vec::new();
        let mut places: HashMap<&'a str, usize> = HashMap::new();
        let mut given: Vec<(&'a str, Named)> = Vec::new();
        for of in &self.definitions.all {
            let text = self.leaf(of.name).expect("a name");
            if unmet.contains(&of.node) {
                if matches!(of.sort, Sort::Operator | Sort::Record) {
                    holes.insert(text);
                }
                continue;
            }
            let is_read = of.node == of.top && self.is_well_written(of);
            if !is_read && self.is_a_hole_unread(of) {
                holes.insert(text);
            }
            let mut leaves = vec![of.name];
            if is_read {
                leaves.extend(self.names_in(of));
            }
            let is_whole = |k: usize| k == 0 && of.node == of.top;
            let all = leaves.iter().enumerate().map(|(k, &name)| Named {
                name,
                form: is_whole(k).then_some(of.top),
            });
            given.extend(all.filter_map(|of| Some((self.leaf(of.name)?, of))));
            let names: Vec<&'a str> = leaves.iter().filter_map(|&name| self.leaf(name)).collect();
            if matches!(of.sort, Sort::Enum) && is_read {
                cases.push((text, names[1..].to_vec()));
            }
            let types = match of.sort {
                Sort::Operator => 0,
                Sort::Interface => 1,
                Sort::Record | Sort::Enum => names.len(),
            };
            let types = names[..types].iter();
            holes.extend(types.filter(|name| module::is_built_in(module::written(name))));
            let mut methods = HashSet::new();
            for (k, name) in names.into_iter().enumerate() {
                let is_a_second_method =
                    matches!(of.sort, Sort::Interface) && k > 0 && !methods.insert(name);
                if *places.entry(name).or_insert(of.top) != of.top || is_a_second_method {
                    twice.insert(name);
                }
            }
        }
        let theirs = cases.into_iter().filter(|(of, _)| twice.contains(of));
        holes.extend(theirs.flat_map(|(_, cases)| cases));
        let natives = self.definitions.nested_natives.iter().copied();
        holes.extend(natives.filter(|name| places.contains_key(name)));
        let unseen = self.tree.nodes().iter().enumerate();
        let unseen = unseen.filter(|(_, of)| of.unseen().is_some_and(|unseen| unseen.prefixed));
        let words = unseen.filter_map(|(node, _)| self.leaf(node));
        holes.extend(words.map(module::without_fields));
        let islands = (0..self.tree.size())
            .filter(|&node| self.tree.head(node) == Some("defisland") && !self.is_no_call(node));
        let islands = islands.filter_map(|node| {
            let name = *self.tree.children(node).get(1)?;
            let is_whole = self.tree.parent(node).is_none();
            let of = Named {
                name,
                form: is_whole.then_some(node),
            };
            Some((self.tree.name(name)?, of))
        });
        let islands: Vec<(&'a str, Named)> = islands.collect();
        let mut once = HashSet::new();
        let islands_twice = islands.iter().filter(|(name, _)| !once.insert(*name));
        let islands_twice: HashSet<&str> = islands_twice.map(|(name, _)| *name).collect();
        let mut doubled: BTreeMap<&'a str, Vec<Named>> = BTreeMap::new();
        for (name, of) in given.into_iter().chain(islands) {
            if twice.contains(name) || islands_twice.contains(name) {
                doubled.entry(name).or_default().push(of);
            }
        }
        let only_once = holes.difference(&twice).map(|&name| (name, false));
        let twice = twice.iter().map(|&name| (name, true));
        let doubled = doubled.into_values().collect();
        (only_once.chain(twice).collect(), doubled)
    }

    fn is_well_written(&self, of: &Definition) -> bool {
        let children = self.tree.children(of.node);
        match of.sort {
            Sort::Operator => self.wrong_lines(of.node, children).is_empty(),
            Sort::Record => self.tree.record_parts(children).is_some(),
            Sort::Enum => self.tree.enum_parts(children).is_some(),
            Sort::Interface => {
                let parts = self.tree.interface_parts(of.node, &children[1..]);
                parts.is_some_and(|parts| parts.parameter.is_some())
            }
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

    /// The leaves of the names that a definition brings beside its own: of the cases or of the methods.
    fn names_in(&self, of: &Definition) -> Vec<usize> {
        let children = self.tree.children(of.node);
        match of.sort {
            Sort::Operator | Sort::Record => Vec::new(),
            Sort::Enum => {
                let parts = self.tree.enum_parts(children).expect("it is read");
                parts.parts.iter().map(|&(case, _)| case).collect()
            }
            Sort::Interface => {
                let parts = self.tree.interface_parts(of.node, &children[1..]);
                let methods = parts.expect("it is read").methods;
                methods.iter().map(|method| method.name).collect()
            }
        }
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
                _ if holes.contains_key(name) => Meaning::Hole,
                Role::Defop(k) if self.out.defops[k].is_typed => Meaning::Operator(k),
                // One with `:gpu` (box `options`).
                Role::Defop(_) => Meaning::Unread,
                // It is not written as it must be, or stands where the checker does not look at it (FIND-12).
                _ => Meaning::Hole,
            };
            meanings.entry(name).or_insert(meaning);
        }
        let built = |name, builder: Builder| match (holes.contains_key(name), builder.case) {
            (true, None) => Meaning::Unbuilt,
            (true, Some(_)) => Meaning::UnbuiltCase,
            (false, _) => Meaning::Builder(builder),
        };
        let types = self.out.types.iter().enumerate();
        let types: HashMap<usize, usize> =
            types.filter_map(|(k, of)| Some((of.node?, k))).collect();
        let mut doubled = Vec::new();
        for of in &self.definitions.all {
            if of.sort == Sort::Enum && of.node == of.top {
                let parts = self.tree.enum_parts(self.tree.children(of.node));
                let cases = parts.into_iter().flat_map(|parts| parts.parts);
                let cases = cases.filter_map(|(case, _)| self.leaf(case));
                doubled.extend(cases.filter(|case| !self.definitions.cases.contains_key(case)));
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
        for name in doubled {
            meanings.entry(name).or_insert(Meaning::UnbuiltCase);
        }
        for (k, defop) in self.out.defops.iter().enumerate() {
            let Some((interface, number)) = defop.method else {
                continue;
            };
            let name = self.out.interfaces[interface].name_of(number);
            let name = self.leaf(name).expect("a name");
            let meaning = match holes.contains_key(name) {
                true => Meaning::HoleOfAMethod,
                false => Meaning::Operator(k),
            };
            meanings.entry(name).or_insert(meaning);
        }
        let missing = self.definitions.missing.iter().filter(|of| *of.1);
        meanings.extend(missing.map(|(&name, _)| (name, Meaning::Hole)));
        self.definitions.meanings = meanings;
        self.definitions.holes = holes;
    }

    /// Whether only enums and interfaces have this name: no expression means one.
    pub(super) fn names_only_a_type(&self, name: &str) -> bool {
        !self.definitions.meanings.contains_key(name)
            && (self.names_one(Sort::Enum, name) || self.names_one(Sort::Interface, name))
    }

    /// Whether a form that defines a record, or would, has this name.
    pub(super) fn names_a_record(&self, name: &str) -> bool {
        self.names_one(Sort::Record, name)
    }

    /// The same for an operator.
    pub(super) fn names_an_operator(&self, name: &str) -> bool {
        self.names_one(Sort::Operator, name)
    }

    fn names_one(&self, sort: Sort, name: &str) -> bool {
        let mut all = self.definitions.all.iter();
        all.any(|of| of.sort == sort && self.leaf(of.name) == Some(name))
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

    /// Whether this definition stands where a form that the checker looks at, or a declaration, has something else than an
    /// expression, such as a type.
    fn stands_for_no_expression(&self, of: &Definition) -> bool {
        let around = std::iter::successors(self.tree.parent(of.node), |&of| self.tree.parent(of));
        let mut roles = around.map(|of| &self.out.roles[of]);
        match roles.find(|role| !matches!(role, Role::Other)) {
            Some(Role::Defop(_) | Role::Definition | Role::Island | Role::Source(_)) => true,
            Some(Role::Apart(_)) => module::is_a_declaration(self.tree, of.top),
            _ => false,
        }
    }

    /// Whether this bracket is no call, whatever its first word is: a branch, a field, a case, a payload, an entry.
    pub(super) fn is_no_call(&self, node: usize) -> bool {
        self.definitions.no_calls.contains(&node)
    }

    /// Whether the first definition of this name, as a value or a call finds it, stands below the top level: then what
    /// the name means is like a hole (FIND-12).
    pub(super) fn is_defined_below_the_top(&self, name: &str) -> bool {
        let first = |sort| {
            let mut all = self.definitions.all.iter();
            all.find(|of| of.sort == sort && self.leaf(of.name) == Some(name))
        };
        let first = first(Sort::Operator).or_else(|| first(Sort::Record));
        first.is_some_and(|of| of.node != of.top)
    }

    /// The names of which the first operator that is defined under them is not written as it must be; where there is none, the
    /// first record.
    pub(super) fn unread_names(&self) -> HashSet<&'a str> {
        let mut unread = HashMap::new();
        for sort in [Sort::Operator, Sort::Record] {
            for of in self.definitions.all.iter().filter(|of| of.sort == sort) {
                // Nor is one where the checker does not look.
                let is_apart =
                    matches!(self.out.roles[of.node], Role::Apart(_)) || !self.is_met(of.node);
                if let Some(name) = self.leaf(of.name) {
                    unread.entry(name).or_insert(is_apart);
                }
            }
        }
        let unread = unread.into_iter().filter(|of| of.1);
        unread.map(|(name, _)| name).collect()
    }

    /// Whether the same names are like holes where these definitions are not met.
    pub(super) fn has_the_holes_without(&self, unmet: &HashSet<usize>) -> bool {
        self.names_like_holes(unmet).0 == self.definitions.holes
    }

    /// The findings on the names of definitions: each begins as its rule says (DEFOP-12, REC-13, IFACE-10),
    /// none is defined twice (DEFOP-11, REC-14, MOD-17, MOD-18, IFACE-10, IFACE-13), and none is that of a
    /// core form (LET-10), one with a prefix (MOD-24) or a built-in one (MOD-31). A finding stands at the
    /// definition (FIND-07).
    pub(super) fn names_of_definitions(&mut self) {
        // The operators and the methods, each with its place, whether it is a method, and its line.
        let mut functions: Vec<(usize, bool, &'a str, u32)> = Vec::new();
        let mut types = Vec::new();
        // The names that are bound, each with its line.
        let mut bound: Vec<(&'a str, u32)> = Vec::new();
        // Those of the enums and interfaces, which no expression names.
        let mut named: Vec<(&'a str, u32)> = Vec::new();
        for of in &self.definitions.all {
            let text = self.leaf(of.name).expect("a name");
            if !self.is_met(of.node) {
                // The name is taken all the same (FIND-11), but that of an enum or an interface no expression uses.
                let is_a_value = matches!(of.sort, Sort::Operator | Sort::Record);
                if is_a_value && self.stands_for_no_expression(of) {
                    bound.push((text, self.line(of.name)));
                }
                continue;
            }
            let line = self.line(of.node);
            let own = TypeName {
                text,
                case_of: None,
                node: of.name,
                line,
            };
            let is_read = matches!(self.out.roles[of.node], Role::Definition);
            let children = self.tree.children(of.node);
            match of.sort {
                // Below the top level a `defnative` declares no name (NATIVE-01).
                Sort::Operator if of.node != of.top && self.tree.was_a_native(of.node) => {}
                Sort::Operator => {
                    functions.push((of.node, false, text, line));
                    bound.push((text, self.line(of.name)));
                }
                Sort::Record => {
                    types.push(own);
                    bound.push((text, self.line(of.name)));
                }
                Sort::Enum => {
                    types.push(own);
                    named.push((text, line));
                    let cases = self.tree.enum_parts(children).filter(|_| is_read);
                    for (case, _) in cases.into_iter().flat_map(|parts| parts.parts) {
                        let name = self.leaf(case).expect("a leaf");
                        let line = self.line(self.tree.parent(case).expect("its bracket"));
                        types.push(TypeName {
                            text: name,
                            case_of: Some(text),
                            node: case,
                            line,
                        });
                        bound.push((name, self.line(case)));
                    }
                }
                Sort::Interface => {
                    types.push(own);
                    let parts = self.tree.interface_parts(of.node, &children[1..]);
                    let parts = parts.filter(|parts| is_read && parts.parameter.is_some());
                    named.push((text, line));
                    for method in parts.into_iter().flat_map(|parts| parts.methods) {
                        let name = self.leaf(method.name).expect("a name");
                        functions.push((method.node, true, name, self.line(method.node)));
                        bound.push((name, self.line(method.node)));
                    }
                }
            }
        }
        types.sort_by_key(|of| of.node);
        self.what_is_no_case(&types);
        functions.sort_unstable();
        // For each name whether an operator, and whether a method had it before.
        let mut before: HashMap<&str, [bool; 2]> = HashMap::new();
        for (_, is_a_method, name, line) in functions {
            if !leaf::begins_small(name) || name.starts_with("def") {
                self.found("E-NAME-04", line);
            }
            // One finding at each, however many had it (IFACE-39).
            let before = before.entry(name).or_default();
            if before.contains(&true) {
                self.found("E-NAME-02", line);
            }
            before[usize::from(is_a_method)] = true;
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
        for (_, line) in named.into_iter().filter(|of| module::is_prefixed(of.0)) {
            self.found("E-NAME-04", line);
        }
    }

    /// The heads of patterns that name no case: a type or an interface of the program, or a field path (MATCH-12).
    /// Which of two cases of one name stands there, shows only the repair (TYPE-33). Beyond these it may be a case of the
    /// library: how many parts one has, the engine does not know (MATCH-04).
    fn what_is_no_case(&mut self, types: &[TypeName<'a>]) {
        for (node, case) in std::mem::take(&mut self.unknown_cases) {
            let mut named = types.iter().filter(|of| of.text == case).peekable();
            let is_a_type = named.peek().is_some();
            if named.any(|of| of.case_of.is_some()) && leaf::kind(case) != leaf::Kind::FieldPath {
                self.out.doubled_cases.insert(node);
            } else if leaf::kind(case) == leaf::Kind::FieldPath || is_a_type {
                self.out.no_cases.insert(node);
            } else {
                self.open_at(node, part::LIBRARY);
            }
        }
    }

    fn names_of_types(&mut self, types: &[TypeName<'a>]) {
        // For each name whether a type had it before, and the enums with a case that had it.
        let mut before: HashMap<&str, (bool, HashSet<&str>)> = HashMap::new();
        let mut small: HashMap<&str, &str> = HashMap::new();
        for of in types {
            if !leaf::begins_with_a_capital(of.text) {
                self.found("E-NAME-04", of.line);
                // To the model such a case belongs to no module, and so those of two modules are one (#1097).
                let is_one = of.case_of.is_some();
                let other = is_one.then(|| small.insert(module::written(of.text), of.text));
                if other.flatten().is_some_and(|other| other != of.text) {
                    self.unstated_at(of.node, part::FAULT);
                }
            }
            let (has_type, cases) = before.entry(of.text).or_default();
            let (of_one_sort, of_another) = match of.case_of {
                None => (*has_type, !cases.is_empty()),
                Some(own) => (cases.contains(own), *has_type),
            };
            let in_another_enum = (of.case_of).is_some_and(|own| cases.iter().any(|of| *of != own));
            match of.case_of {
                None => *has_type = true,
                Some(own) => _ = cases.insert(own),
            }
            let is_built_in = module::is_built_in(module::written(of.text));
            // REC-14, MOD-17, MOD-18, MOD-31.
            for _ in [of_one_sort, in_another_enum, of_another, is_built_in]
                .into_iter()
                .filter(|&is| is)
            {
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
                Meaning::Hole | Meaning::HoleOfAMethod | Meaning::Unbuilt | Meaning::UnbuiltCase,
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
