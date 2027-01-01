//! What each node of a text is and what each name in it means, for the tools that show a program as
//! a graph and write into its text.
//!
//! `scope/` answers the same for a program the engine computes. It stops at the first part the
//! engine does not know, and works on the tree with its chains written out and its modules joined.
//! A tool needs the answer for the text as it stands, also with a hole in it, a name that nobody
//! knows or a form that is not written as its rule says. So this part reads the tree as `read::read`
//! gives it, never stops, and finds nothing: a form that is not written as its rule says is taken as
//! far as it is, and every head it does not know is a call.
//!
//! It reads one module: what `use` brings is free here, like a name of the library, and hides one only where someone who has
//! read the others says so ([`Meanings::beside`]).

use std::collections::{HashMap, HashSet};

use crate::leaf::{self, Kind};
use crate::module::{self, Brings, Brought, behind_a_prefix, without_a_prefix};
use crate::read::{Bracket, Item, Tree};
use crate::scope::{CORE_FORMS, TOP_LEVEL_FORMS};
use crate::stateful::Stateful;

/// What a node is in the form it stands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    /// An expression on the top level.
    Top,
    /// A form on the top level that is no expression: a definition or a declaration.
    Form,
    /// The head of a call.
    Head,
    /// An expression that is computed with the form around it, such as an argument.
    Value,
    /// The expression of a binding in a `let`.
    Bound,
    /// An expression of the body of a `let`.
    Result,
    /// An expression of a body with a context of its own, such as a branch, a `for-each` or a
    /// definition. The body goes from the first to the last of these numbers in its bracket.
    Body {
        /// The number of its first expression.
        first: usize,
        /// The number of its last.
        last: usize,
    },
    /// An expression in a signature or a declaration, where nothing is computed with a program.
    Fixed,
    /// The name that a `prev` or a `readback` looks back at (LET-03).
    Back,
    /// A name that is bound here, or the name of a `defop`.
    Binder,
    /// A pattern of a branch.
    Pattern,
    /// A bracket that belongs to its form, such as the vector of a `let` or a branch.
    Part,
    /// A word that is no expression and binds nothing: a type, a keyword, a `_` in the place of a
    /// binder, the name of a declaration.
    Word,
}

/// What a name means at its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Meaning {
    /// The name that this node binds: in a `let`, as a parameter, in a pattern, as an element or as
    /// the name of a `defop`.
    Bound(usize),
    /// None of them: a name of the library or of another module, or one that nobody knows.
    Free,
    /// Two of them could be meant, and no rule chooses (LET-04).
    Doubt,
}

/// In which body an expression stands, and where in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Home {
    /// In a `let`: in its binding of this number, or in its body where the number is that of all its
    /// bindings.
    Let {
        /// The `let`.
        form: usize,
        /// The number of the binding.
        binding: usize,
    },
    /// In a body that binds nothing itself: from this node to that one.
    Body {
        /// The first expression of the body.
        first: usize,
        /// The last.
        last: usize,
    },
}

/// A form that binds names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Binds {
    Nothing,
    /// A `let`: the names of its vector.
    Let,
    /// A `for-each`: the names of its vector.
    Each,
    /// Names that the whole body sees, and nothing else in the form.
    Body,
    /// The names of a group of a `states`, which each of its lines sees (STATES-09).
    Group,
}

/// What each node of a tree is.
pub(crate) struct Meanings<'t, 'a> {
    tree: &'t Tree<'a>,
    slots: Vec<Slot>,
    binds: Vec<Binds>,
    /// The binders of a form whose whole body sees them, the innermost first.
    binders: HashMap<usize, Vec<usize>>,
    definitions: HashMap<&'a str, usize>,
    /// Every name that something but a `defop` binds: a head that is none of them need not be looked
    /// for.
    bound: HashSet<&'a str>,
    /// The types of the program, the cases of its enums and the methods of its interfaces, and what a `use` brings from its
    /// other modules, where that is known.
    given: HashSet<&'a str>,
    /// The nodes that mean something of the library whatever the program calls so, as one says it with a prefix.
    of_the_library: HashSet<usize>,
}

/// The form that reads whether its context begins (ENTER-01).
pub(crate) const ENTERED: &str = "entered?";

/// The forms and the operators of the library at which a cell arises wherever they stand (PURE-01 to
/// PURE-03, PURE-13, LINE-21, LINE-26, NATIVE-15, STATES-05, STEP-04, FADE-43).
pub(crate) const KEEPERS: [&str; 12] = [
    "readback",
    "every-when",
    "every",
    "pulse-every",
    "hold-when",
    "retain",
    "sequence",
    "smooth",
    "delay",
    "states",
    "playhead",
    "passed?",
];

/// Whether what a form of this name gives hangs on when its context begins, or on what was there before.
pub(crate) fn keeps_or_begins(name: &str) -> bool {
    let keeps = KEEPERS.contains(&name) || Stateful::of(name).is_some();
    keeps || matches!(name, ENTERED | "prev" | "reset-when")
}

/// Whether a form with this head defines an operator.
pub(crate) fn defines_an_operator(head: &str) -> bool {
    matches!(head, "defop" | "defnative")
}

/// Whether a form with this head stands on the top level alone (DEFOP-06, NATIVE-22), beside the declarations.
pub(crate) fn defines(head: &str) -> bool {
    head == "defnative" || TOP_LEVEL_FORMS.contains(&head)
}

/// The part of a name before its first point: a field path refers to it (LET-07).
pub(crate) fn before_the_point(text: &str) -> &str {
    text.split_once('.').map_or(text, |(name, _)| name)
}

/// The words of a tree that mean with their prefix something of the library, where the tree does not bind one, which it may
/// not (MOD-24): then it stands for what it is bound to, as in the drawing.
fn of_the_library(tree: &Tree<'_>, brought: &Brings) -> HashSet<usize> {
    let nodes = (0..tree.size()).filter(|_| !brought.is_empty());
    let is_one = |&node: &usize| {
        let word = tree.leaf(node);
        word.is_some_and(|word| brought.has_of_the_library(word))
    };
    let mut out: HashSet<usize> = nodes.filter(is_one).collect();
    if !out.is_empty() {
        let bare = Meanings::of(tree);
        out.retain(|&node| bare.means(node) == Meaning::Free);
    }
    out
}

impl<'t, 'a> Meanings<'t, 'a> {
    /// What each node of a tree is that `read::read` gave.
    pub(crate) fn of(tree: &'t Tree<'a>) -> Self {
        Meanings::beside(tree, &Brought::default())
    }

    /// The same, where these places of the text mean what a `use` brings.
    pub(crate) fn beside(tree: &'t Tree<'a>, brought: &Brought) -> Self {
        let named_at = |places: &HashSet<usize>| -> HashSet<usize> {
            let nodes = (0..tree.size()).filter(|&node| tree.leaf(node).is_some());
            let is_there = |&node: &usize| places.contains(&tree.nodes()[node].range().start);
            nodes
                .filter(|_| !places.is_empty())
                .filter(is_there)
                .collect()
        };
        let of_the_program = named_at(&brought.of_the_program);
        let given = of_the_program.iter().filter_map(|&of| tree.leaf(of));
        let given = given.map(before_the_point);
        Meanings::new(tree, given.collect(), named_at(&brought.of_the_library))
    }

    /// The same, where a `use` brings these words from other modules of the program.
    pub(crate) fn among(tree: &'t Tree<'a>, brought: &Brings) -> Self {
        let words = (0..tree.size()).filter(|_| !brought.is_empty());
        let words = words.filter_map(|node| Some(before_the_point(tree.leaf(node)?)));
        let given = words.filter(|word| brought.has_of_the_program(word));
        Meanings::new(tree, given.collect(), of_the_library(tree, brought))
    }

    /// Those of a text that comes into the module that these are of, seen from this node, or on the top level: what a word means
    /// there it means in that text, too, but where that binds it itself.
    pub(crate) fn coming_in<'n, 'b>(
        &self,
        tree: &'n Tree<'b>,
        brought: &Brings,
        from: Option<usize>,
    ) -> Meanings<'n, 'b> {
        let words = (0..tree.size()).filter_map(|node| tree.leaf(node));
        let is_bound = |word: &str| match from {
            Some(node) => self.seen_from(node, word, false) != Meaning::Free,
            None => self.definitions.contains_key(word),
        };
        let is_given = |word: &&str| {
            brought.has_of_the_program(word) || self.given.contains(word) || is_bound(word)
        };
        let given: HashSet<_> = words.map(before_the_point).filter(is_given).collect();
        let mut of_the_library = of_the_library(tree, brought);
        let is_given = |node| {
            tree.leaf(node)
                .is_some_and(|word| given.contains(before_the_point(word)))
        };
        of_the_library.retain(|&node| !is_given(node));
        Meanings::new(tree, given, of_the_library)
    }

    fn new(tree: &'t Tree<'a>, given: HashSet<&'a str>, of_the_library: HashSet<usize>) -> Self {
        let mut out = Meanings {
            tree,
            slots: vec![Slot::Value; tree.size()],
            binds: vec![Binds::Nothing; tree.size()],
            binders: HashMap::new(),
            definitions: HashMap::new(),
            bound: HashSet::new(),
            // MOD-11
            given,
            of_the_library,
        };
        let names_derive = out.given.contains("derive") || module::names_derive(tree, tree.tops());
        for &top in tree.tops() {
            let head = tree.head(top);
            // DEFOP-07: the name of a `defop` holds in the whole program, and so does that of a `defnative`
            // (NATIVE-23). DEFOP-37: `_` is none.
            if head.is_some_and(defines_an_operator)
                && let Some(&name) = tree.children(top).get(1)
                && let Some(text) = tree.name(name)
            {
                out.definitions.entry(text).or_insert(name);
            }
            if let Some("defrecord" | "defenum" | "definterface") = head {
                let children = tree.children(top);
                let name = children.get(1).and_then(|&name| tree.name(name));
                let parts = children.iter().skip(2).filter_map(|&part| tree.head(part));
                out.given.extend(name);
                out.given
                    .extend(parts.filter(|_| head != Some("defrecord")));
            }
            // LET-11, MOD-11: where a `defop` has the name `derive`, also one that a `use` brings, that is its call.
            let is_a_call = head == Some("derive") && names_derive;
            // MOD-22
            let declares = |head: &str| defines(head) || module::declares(head);
            out.slots[top] = match !is_a_call && head.is_some_and(declares) {
                true => Slot::Form,
                false => Slot::Top,
            };
        }
        // The nodes are numbered in reading order: what a form says of a node stands before it.
        for node in 0..tree.size() {
            out.within(node);
        }
        out
    }

    /// The tree these are the meanings of.
    pub(crate) fn tree(&self) -> &'t Tree<'a> {
        self.tree
    }

    /// What a node is in the form it stands in.
    pub(crate) fn slot(&self, node: usize) -> Slot {
        self.slots[node]
    }

    /// Whether a node is an expression.
    pub(crate) fn is_an_expression(&self, node: usize) -> bool {
        matches!(
            self.slots[node],
            Slot::Top | Slot::Value | Slot::Bound | Slot::Result | Slot::Body { .. } | Slot::Fixed
        )
    }

    /// The head of a call or a form, if the text means the form by it: a binding or a `defop` hides
    /// the head of a rewrite, never a core form (LET-10, LET-11, DEFOP-08), and a type, a case or a
    /// method of the program hides it and a name of the library (MOD-30), and so does what a `use` brings
    /// (MOD-11), but not at the head of a declaration (TICK-05). A name of the library stands without the prefix of its module.
    pub(crate) fn form(&self, node: usize) -> Option<&'a str> {
        let head = self.tree.head(node)?;
        let head_node = self.tree.children(node)[0];
        let is_bound = || {
            let any = self.bound.contains(head) || self.definitions.contains_key(head);
            any && self.means(head_node) != Meaning::Free
        };
        let is_hidden = || self.is_hidden(head_node, head) || is_bound();
        let stays = self.slots[node] == Slot::Form || CORE_FORMS.contains(&head);
        let name = match self.of_the_library.contains(&head_node) {
            true => behind_a_prefix(head).unwrap_or(head),
            false => head,
        };
        (stays || !is_hidden()).then_some(name)
    }

    /// Whether the name at a node is that of a type, a case or a method of the program, or of something that a `use` brings
    /// from it, and so none of the library (MOD-11, MOD-30).
    pub(crate) fn is_hidden(&self, node: usize, name: &str) -> bool {
        self.given.contains(name) && !self.of_the_library.contains(&node)
    }

    /// What a name stands for that the program does not define: that of the library without the prefix of its module.
    pub(crate) fn of_the_library(&self, node: usize) -> Option<&'a str> {
        let name = self.tree.leaf(node)?;
        behind_a_prefix(name).filter(|_| self.of_the_library.contains(&node))
    }

    /// Whether a node is a `let` with a vector: not every bracket with this head is one.
    pub(crate) fn is_a_let(&self, node: usize) -> bool {
        self.binds[node] == Binds::Let
    }

    /// Says of what stands in a bracket what it is there. A keyword and a type are no expressions;
    /// that is asked here, where all that can bind the name of the type has been read.
    fn within(&mut self, node: usize) {
        let tree = self.tree;
        if matches!(self.slots[node], Slot::Value | Slot::Result | Slot::Fixed)
            && (tree.keyword(node).is_some() || self.is_a_type(node))
        {
            self.unread(&[node]);
        }
        let Item::Seq { bracket, children } = &tree.nodes()[node].item else {
            return;
        };
        match self.slots[node] {
            Slot::Part => {}
            // What stands in it is no expression either, but for a name that it binds.
            Slot::Word => {
                for &child in children {
                    if self.slots[child] == Slot::Value {
                        self.slots[child] = Slot::Word;
                    }
                }
            }
            Slot::Pattern => {
                // MATCH-01, MATCH-02: a case with a pattern for each field, a name or `_`.
                for (k, &child) in children.iter().enumerate() {
                    self.slots[child] = match k {
                        0 => Slot::Word,
                        _ => self.pattern(child),
                    };
                }
            }
            _ if *bracket == Bracket::Round && !children.is_empty() => self.call(node, children),
            Slot::Fixed => self.all(children, Slot::Fixed),
            _ => self.all(children, Slot::Value),
        }
    }

    /// These are expressions of this kind.
    fn all(&mut self, nodes: &[usize], slot: Slot) {
        for &node in nodes {
            self.slots[node] = slot;
        }
    }

    /// Whether a node is a type, as in `(pool Int :capacity 4)` or `(list (List Int))`: a bare name
    /// that a capital leads (TICK-05) and that nothing binds, or a type over others.
    fn is_a_type(&self, node: usize) -> bool {
        if let Some("List" | "Fn" | "Events" | "Seq" | "Option" | "Pair" | "Map") = self.form(node)
        {
            return true;
        }
        let name = self.tree.name(node);
        name.is_some_and(|name| {
            // MOD-22
            let is_one = leaf::begins_with_a_capital(without_a_prefix(name));
            is_one && self.seen_from(node, name, false) == Meaning::Free
        })
    }

    /// The expressions of a body of its own, from this number on.
    fn body(&mut self, children: &[usize], first: usize) {
        let last = children.len().saturating_sub(1);
        for &child in children.get(first..).unwrap_or(&[]) {
            self.slots[child] = Slot::Body { first, last };
        }
    }

    /// Expressions that are each a body of their own.
    fn branches(&mut self, children: &[usize], from: usize) {
        for (k, &child) in children.iter().enumerate().skip(from) {
            self.slots[child] = match self.tree.keyword(child) {
                Some(_) => Slot::Word,
                None => Slot::Body { first: k, last: k },
            };
        }
    }

    /// A name that is bound here; `_` binds nothing (LET-09, DEFOP-36, EACH, MATCH-01).
    fn binder(&mut self, node: usize) -> Slot {
        match self.tree.name(node) {
            Some(name) => {
                self.bound.insert(name);
                Slot::Binder
            }
            None => Slot::Word,
        }
    }

    /// What stands in place of a name in a `let`, a `fn` or a `for-each`: one, or a vector of two
    /// that takes a pair apart (DATA-04 to DATA-06).
    fn binder_or_pair(&mut self, node: usize) -> Slot {
        let tree = self.tree;
        if !tree.takes_apart(node) {
            return self.binder(node);
        }
        for &name in tree.children(node) {
            self.slots[name] = self.binder(name);
        }
        Slot::Part
    }

    /// The names that these give, where each is one or a vector that takes a pair apart, the
    /// innermost first: those of a vector stand in a `let` around the body, so they hide a name
    /// beside it, and the last one hides the others.
    fn innermost_first(&self, binders: &[usize]) -> Vec<usize> {
        let tree = self.tree;
        let (vectors, names): (Vec<usize>, Vec<usize>) =
            binders.iter().partition(|&&of| tree.takes_apart(of));
        let of_vectors = vectors.iter().rev().flat_map(|&of| tree.children(of));
        of_vectors.copied().chain(names).collect()
    }

    fn pattern(&mut self, node: usize) -> Slot {
        match self.tree.nodes()[node].item {
            Item::Leaf(_) => self.binder(node),
            Item::Seq { .. } => Slot::Pattern,
        }
    }

    /// Says what stands in a call or a form.
    fn call(&mut self, node: usize, children: &[usize]) {
        let tree = self.tree;
        self.slots[children[0]] = Slot::Head;
        let fixed = matches!(self.slots[node], Slot::Fixed | Slot::Form);
        let Some(head) = self.form(node) else {
            self.all(
                &children[1..],
                if fixed { Slot::Fixed } else { Slot::Value },
            );
            return;
        };
        let value = if fixed { Slot::Fixed } else { Slot::Value };
        self.all(&children[1..], value);
        match head {
            "let" => {
                if let Some(&vector) = children.get(1)
                    && let Some(items) = tree.square(vector)
                {
                    self.slots[vector] = Slot::Part;
                    self.binds[node] = Binds::Let;
                    for (k, &item) in items.iter().enumerate() {
                        self.slots[item] = match k % 2 {
                            0 => self.binder_or_pair(item),
                            _ => Slot::Bound,
                        };
                    }
                    self.all(&children[2..], Slot::Result);
                }
            }
            "if" => self.branches(children, 2),
            "catch" | "try" => self.branches(children, 1),
            "cond" => {
                // COND-01: a case is a pair of a condition and a value, and the last one stands behind `:else`.
                self.branches(children, 1);
                for part in tree.parts_of_cond(node) {
                    if tree.is_a_case(part) {
                        self.slots[part[0]] = Slot::Part;
                        self.body(tree.children(part[0]), 1);
                    } else if let &[one] = part {
                        self.slots[one] = value;
                    }
                }
            }
            "match" | "xfade" => {
                // MATCH-09, FADE-22: a branch is a pair of a pattern and an expression.
                let mut k = 2;
                while k < children.len() {
                    if tree.keyword(children[k]).is_some() {
                        k += 2;
                        continue;
                    }
                    if let Some(&[pattern, ..]) = tree.call_of(children[k]) {
                        self.slots[children[k]] = Slot::Part;
                        self.slots[pattern] = self.pattern(pattern);
                        self.body(tree.children(children[k]), 1);
                        self.binds[children[k]] = Binds::Body;
                        let binders = self.of_a_pattern(pattern);
                        self.binders.insert(children[k], binders);
                    }
                    k += 1;
                }
            }
            "states" => {
                // STATES-01: behind `:events` stands an expression, everything else is a group.
                let is_word = |k: usize| tree.keyword(children[k]).is_some();
                for k in (2..children.len()).filter(|&k| !is_word(k) && !is_word(k - 1)) {
                    self.group(children[k]);
                }
            }
            "fn" => self.parameters(node, children, 1, true),
            "for-each" => {
                self.body(children, 2);
                if let Some(&vector) = children.get(1)
                    && let Some(items) = tree.square(vector)
                {
                    self.slots[vector] = Slot::Part;
                    self.binds[node] = Binds::Each;
                    self.elements(items, value);
                }
            }
            // REWRITE-03: the value and the one behind `:init` are the branches of an `if`.
            "hold-when" => self.branches(children, 2),
            "prev" | "readback" => {
                self.branches(children, 2);
                if let Some(&back) = children.get(1)
                    && matches!(
                        tree.leaf(back).map(leaf::kind),
                        Some(Kind::Name | Kind::FieldPath)
                    )
                {
                    self.slots[back] = Slot::Back;
                }
            }
            "reset-when" | "every-when" | "when" | "every" => self.body(children, 2),
            "frame" => self.body(children, 1),
            "control" | "fired?" | "stored" | "Save" | "file" | "model" | "audio" | "ended?"
            | "duration" | "ok?" | "ready?" | "age" | "position" | "track" | "playhead"
            | "passed?" => {
                self.words(&children[1..], 1);
            }
            "port" => self.words(&children[1..], 2),
            "layout" | "text" => {
                // LETTER-06: `:font name`.
                let font = children
                    .iter()
                    .position(|&k| tree.keyword(k) == Some(":font"));
                self.words(&children[font.unwrap_or(children.len())..], 2);
            }
            "output" if children.len() > 2 => self.words(&children[1..], 1),
            "send" => {
                // PORT-13: `(send value -> target)`.
                let arrow = children.iter().position(|&k| tree.leaf(k) == Some("->"));
                self.words(&children[arrow.unwrap_or(children.len())..], usize::MAX);
            }
            // STEP-06, STEP-37: what an action needs is computed once, when a `sequence` arrives at it, and in a context of
            // its own.
            "sequence" | "repeat" | "together" => {
                for (k, &child) in children.iter().enumerate().skip(1) {
                    if matches!(self.form(child), Some("send" | "emit" | "output" | "Save")) {
                        self.slots[child] = Slot::Body { first: k, last: k };
                    }
                }
            }
            // STEP-11, STEP-12: what a step waits for is computed in each tick.
            "wait" | "wait-for" | "stay" => {
                self.branches(children, 1);
                // STEP-33: `:step name`.
                let step = children
                    .iter()
                    .position(|&k| tree.keyword(k) == Some(":step"));
                self.words(&children[step.unwrap_or(children.len())..], 2);
            }
            "defop" | "defnative" => self.definition(node, children),
            "defisland" => self.island(node, children),
            "instance" => {
                self.words(&children[1..], 2);
                for &method in children.get(3..).unwrap_or(&[]) {
                    self.slots[method] = Slot::Part;
                    if let Some(parts) = tree.call_of(method) {
                        self.slots[parts[0]] = Slot::Word;
                        self.parameters(method, parts, 1, false);
                    }
                }
            }
            "Timeline" if self.slots[node] == Slot::Form => self.timeline(children),
            _ if self.slots[node] == Slot::Form && defines(head) => {
                self.unread(&children[1..]);
            }
            // The name of a declaration.
            _ if self.slots[node] == Slot::Form => self.words(&children[1..], 1),
            _ => {}
        }
    }

    /// A group of a `states`, a pattern with its lines (STATES-02).
    fn group(&mut self, node: usize) {
        let tree = self.tree;
        let Some(&[pattern, ref lines @ ..]) = tree.call_of(node) else {
            return;
        };
        self.slots[node] = Slot::Part;
        self.slots[pattern] = self.pattern(pattern);
        self.binds[node] = Binds::Group;
        self.binders.insert(node, self.of_a_pattern(pattern));
        for &line in lines {
            let Some(parts) = tree.call_of(line) else {
                continue;
            };
            self.slots[line] = Slot::Part;
            self.branches(parts, 1);
            self.slots[parts[0]] = Slot::Word;
            // STATES-19: `back-to` has a pattern for its aim. STATES-09: the names of the one behind `:on` hold in
            // the line.
            let goes_back = tree.leaf(parts[0]) == Some("back-to");
            let on = parts.iter().position(|&k| tree.keyword(k) == Some(":on"));
            let [aim, on] = [goes_back.then_some(1), on.map(|on| on + 1)]
                .map(|at| at.and_then(|at| parts.get(at).copied()));
            for pattern in [aim, on].into_iter().flatten() {
                self.slots[pattern] = self.pattern(pattern);
            }
            self.binds[line] = Binds::Body;
            let binders = on.map_or(Vec::new(), |on| self.of_a_pattern(on));
            self.binders.insert(line, binders);
        }
    }

    /// A `Timeline`, in which only the values of the Keys are expressions (LINE-01, LINE-05).
    fn timeline(&mut self, children: &[usize]) {
        let tree = self.tree;
        self.unread(&children[1..]);
        let with = |head: &'static str| move |&of: &usize| tree.head(of) == Some(head);
        for &track in children.iter().skip(2).filter(|of| with("Track")(of)) {
            self.slots[track] = Slot::Part;
            for &key in tree
                .children(track)
                .iter()
                .skip(1)
                .filter(|of| with("Key")(of))
            {
                self.slots[key] = Slot::Part;
                if let Some(&value) = tree.children(key).get(2) {
                    self.slots[value] = Slot::Fixed;
                }
            }
        }
    }

    /// The first of these are names of something outside, where they are leaves at all.
    fn words(&mut self, nodes: &[usize], count: usize) {
        for &node in nodes.iter().take(count) {
            if self.tree.leaf(node).is_some() {
                self.slots[node] = Slot::Word;
            }
        }
    }

    /// These and all that stands in them are no expressions.
    fn unread(&mut self, nodes: &[usize]) {
        for &node in nodes {
            for within in node..self.tree.end(node) {
                self.slots[within] = Slot::Word;
            }
        }
    }

    /// The names a pattern binds.
    fn of_a_pattern(&self, pattern: usize) -> Vec<usize> {
        let tree = self.tree;
        let is_bound = |&node: &usize| {
            let case = tree.number(node) == 0 && node != pattern;
            tree.name(node).is_some() && !case
        };
        (pattern..tree.end(pattern)).filter(is_bound).collect()
    }

    /// The names in the vector at this number, and the body behind it (FN-01). Only a `fn` takes a pair apart
    /// there (DATA-04).
    fn parameters(&mut self, form: usize, children: &[usize], at: usize, is_a_fn: bool) {
        self.body(children, at + 1);
        if let Some(&vector) = children.get(at)
            && let Some(items) = self.tree.square(vector)
        {
            // A parameter with its type is none of a method of an instance (IFACE-09), whose body is read all the
            // same. In a `fn` with one nothing else is read, so its body may know the name.
            let names = items.iter().map(|&item| match self.tree.call_of(item) {
                Some(&[name, ..]) if is_a_fn => name,
                _ => item,
            });
            let mut names: Vec<usize> = names.collect();
            self.unread(&[vector]);
            for &name in &names {
                self.slots[name] = match is_a_fn {
                    true => self.binder_or_pair(name),
                    false => self.binder(name),
                };
            }
            self.slots[vector] = Slot::Part;
            self.binds[form] = Binds::Body;
            if is_a_fn {
                names = self.innermost_first(&names);
            }
            self.binders.insert(form, names);
        }
    }

    /// The vector of a `for-each`: names, each with its collection where it has one, `:index i`,
    /// `:key` and an expression for each element, and `:wrap` (EACH-04, EACH-06, DEFOP-31).
    fn elements(&mut self, items: &[usize], value: Slot) {
        let mut k = 0;
        while k < items.len() {
            let next = items.get(k + 1);
            match self.tree.keyword(items[k]) {
                Some(word) => {
                    self.slots[items[k]] = Slot::Word;
                    if let Some(&next) = next {
                        self.slots[next] = match word {
                            ":index" => self.binder(next),
                            ":key" => Slot::Body {
                                first: k + 1,
                                last: k + 1,
                            },
                            // EACH-04 knows only `:wrap true`.
                            _ => Slot::Word,
                        };
                    }
                    k += 2;
                }
                None => {
                    self.slots[items[k]] = self.binder_or_pair(items[k]);
                    k += 1;
                    if let Some(&next) = next
                        && self.tree.keyword(next).is_none()
                    {
                        self.slots[next] = value;
                        k += 1;
                    }
                }
            }
        }
    }

    /// The entries `(p T :default d)` of a signature, some behind a keyword (DEFOP-22, DEFOP-23).
    fn signature(&mut self, vector: usize, bound: bool) -> Vec<usize> {
        let tree = self.tree;
        let mut names = Vec::new();
        self.slots[vector] = Slot::Part;
        for &entry in tree.square(vector).unwrap_or(&[]) {
            self.slots[entry] = Slot::Word;
            let Some(parts) = tree.call_of(entry) else {
                continue;
            };
            self.slots[entry] = Slot::Part;
            self.unread(&parts[1..]);
            self.slots[parts[0]] = Slot::Word;
            if bound {
                self.slots[parts[0]] = self.binder(parts[0]);
                names.push(parts[0]);
            }
            for pair in parts[1..].windows(2) {
                if matches!(tree.keyword(pair[0]), Some(":default" | ":init" | ":from")) {
                    self.slots[pair[1]] = Slot::Fixed;
                }
            }
        }
        names
    }

    /// `(defop name [(p T) …] -> T body)` (DEFOP-01), or `(defnative name [(p T) …] -> T options)`, which has no body
    /// (NATIVE-23).
    fn definition(&mut self, node: usize, children: &[usize]) {
        let tree = self.tree;
        if let Some(&name) = children.get(1) {
            self.slots[name] = match self.definitions.get(tree.leaf(name).unwrap_or("")) {
                Some(&first) if first == name => Slot::Binder,
                _ => Slot::Word,
            };
        }
        let arrow = children.iter().position(|&k| tree.leaf(k) == Some("->"));
        let mut body = arrow.map_or(3, |arrow| arrow + 2);
        // Behind the type of the result may stand more about the definition: `:pure`, `:gpu` and
        // `:where` with its bounds.
        while let Some(word) = children.get(body).and_then(|&k| tree.keyword(k)) {
            body += 1 + usize::from(word == ":where");
        }
        if tree.head(node) == Some("defnative") {
            body = children.len();
        }
        self.unread(children.get(2..body.min(children.len())).unwrap_or(&[]));
        if let Some(&vector) = children.get(2)
            && tree.square(vector).is_some()
        {
            let names = self.signature(vector, true);
            self.binds[node] = Binds::Body;
            self.binders.insert(node, names);
        }
        self.body(children, body);
    }

    /// `(defisland name :in [(p T …) …] :out […] … body)` (ISLAND, PORT-01).
    fn island(&mut self, node: usize, children: &[usize]) {
        let tree = self.tree;
        let mut names = Vec::new();
        let mut k = 2;
        self.words(&children[1..], 1);
        while let Some(&word) = children.get(k)
            && let Some(text) = tree.keyword(word)
        {
            if let Some(&given) = children.get(k + 1) {
                self.slots[given] = Slot::Fixed;
                if matches!(text, ":in" | ":out") && tree.square(given).is_some() {
                    self.unread(&[given]);
                    names.extend(self.signature(given, text == ":in"));
                }
            }
            k += 2;
        }
        self.body(children, k);
        self.binds[node] = Binds::Body;
        self.binders.insert(node, names);
    }

    /// What a name or the name before the point of a field path means (LET-07). A binder means
    /// itself. Of a leaf that is no name nothing is asked: it is `Free`.
    pub(crate) fn means(&self, node: usize) -> Meaning {
        let Some(text) = self.tree.leaf(node) else {
            return Meaning::Free;
        };
        let is_a_name = matches!(leaf::kind(text), Kind::Name | Kind::FieldPath);
        if !is_a_name || self.of_the_library.contains(&node) {
            return Meaning::Free;
        }
        match self.slots[node] {
            Slot::Binder => Meaning::Bound(node),
            Slot::Word | Slot::Part | Slot::Pattern | Slot::Form => Meaning::Free,
            slot => self.seen_from(node, before_the_point(text), slot == Slot::Back),
        }
    }

    /// The names that this binder gives: itself, or those of the pair that it takes apart.
    pub(crate) fn names_in(&self, binder: usize) -> impl Iterator<Item = usize> + '_ {
        let parts = match self.tree.takes_apart(binder) {
            true => self.tree.children(binder),
            false => &[],
        };
        let alone = parts.is_empty().then_some(binder);
        alone.into_iter().chain(parts.iter().copied())
    }

    /// Whether every module of a program can read the name that is bound here, as that of a definition.
    pub(crate) fn gives_to_all(&self, binder: usize) -> bool {
        self.definitions.values().any(|&of| of == binder)
    }

    /// The number among the binders of a `let` and their values of the one that gives this name.
    fn number_beside(&self, form: usize, name: usize) -> usize {
        let vector = self.tree.children(form)[1];
        match self.tree.around(name) {
            Some(around) if around != vector => self.tree.number(around),
            _ => self.tree.number(name),
        }
    }

    /// What a name would mean at the place of a node, there as what a `prev` looks back at or not.
    pub(crate) fn seen_from(&self, node: usize, name: &str, back: bool) -> Meaning {
        let tree = self.tree;
        let is_it = |&k: &usize| self.slots[k] == Slot::Binder && tree.leaf(k) == Some(name);
        // The binding in the innermost `let` that binds the name only at this place or behind it.
        // LET-04: what a `prev` looks back at is in doubt then where one further out binds it, too,
        // seen from here or not.
        let mut later = None;
        let mut doubt = false;
        let mut child = node;
        let mut below = 0;
        while let Some(form) = tree.around(child) {
            let at = tree.number(child);
            let seen = match self.binds[form] {
                Binds::Nothing => None,
                Binds::Let => {
                    let items = tree.children(tree.children(form)[1]);
                    // LET-18: of two bindings of one name the first counts.
                    let mut names = items.iter().step_by(2).flat_map(|&of| self.names_in(of));
                    let first = names.find(is_it);
                    // LET-06: a name is seen from its binding on.
                    first.filter(|&k| {
                        let seen = at > 1 || self.number_beside(form, k) + 1 < below;
                        if !seen {
                            doubt |= later.is_some();
                            later = later.or(first);
                        }
                        seen
                    })
                }
                Binds::Each => {
                    let items = tree.children(tree.children(form)[1]);
                    let key = |k: usize| matches!(self.slots[items[k]], Slot::Body { .. });
                    let sees = at > 1 || at == 1 && key(below);
                    let names = self.innermost_first(items);
                    names.into_iter().find(is_it).filter(|_| sees)
                }
                Binds::Body | Binds::Group => {
                    let sees = match self.slots[child] {
                        Slot::Body { .. } => true,
                        Slot::Part => self.binds[form] == Binds::Group,
                        _ => false,
                    };
                    let mut names = self.binders[&form].iter().copied();
                    names.find(is_it).filter(|_| sees)
                }
            };
            if back && (doubt || seen.is_some() && later.is_some()) {
                return Meaning::Doubt;
            }
            if let Some(binder) = seen {
                return Meaning::Bound(binder);
            }
            below = at;
            child = form;
        }
        // LET-17, and LET-03 for a `prev`: the innermost `let` that binds it at all.
        let defined = || self.definitions.get(name).copied();
        later.or_else(defined).map_or(Meaning::Free, Meaning::Bound)
    }

    /// The body an expression stands in; none in a signature or a declaration, and for what is no
    /// expression.
    pub(crate) fn home(&self, node: usize) -> Option<Home> {
        let tree = self.tree;
        let mut at = node;
        loop {
            let parent = tree.around(at);
            match self.slots[at] {
                Slot::Bound => {
                    let form = tree.around(parent?)?;
                    let binding = tree.number(at) / 2;
                    return Some(Home::Let { form, binding });
                }
                Slot::Result => {
                    let form = parent?;
                    let binding = tree.children(tree.children(form)[1]).len() / 2;
                    return Some(Home::Let { form, binding });
                }
                Slot::Body { first, last } => {
                    let around = tree.children(parent?);
                    return Some(Home::Body {
                        first: around[first],
                        last: around[last],
                    });
                }
                Slot::Top => {
                    return Some(Home::Body {
                        first: at,
                        last: at,
                    });
                }
                Slot::Value | Slot::Head | Slot::Back | Slot::Part => at = parent?,
                Slot::Form | Slot::Fixed | Slot::Binder | Slot::Pattern | Slot::Word => {
                    return None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Size;
    use crate::read::apart;
    use crate::{module, read, scope};

    /// Compares what each name means here with what `scope` says of it, and gives how many names it
    /// compared: none where the engine stops at a part it lacks.
    fn compared(text: &str) -> usize {
        let Ok(tree) = read::read(text) else { return 0 };
        let meanings = Meanings::of(&tree);
        // The engine writes out what takes a pair apart. A name stands where it stood.
        let pairs = apart::Names::of(&tree);
        let written = tree.clone().with_pairs_apart(&pairs);
        let Ok(program) = module::read(text, &written, None) else {
            return 0;
        };
        let scoped = scope::resolve(&program.tree(&written), &program.modules, Size::Unknown);
        if scoped.unstated.is_some() || !scoped.rewrites.is_empty() {
            return 0;
        }
        let leaves = (0..tree.size()).filter(|&node| tree.leaf(node).is_some());
        let at: HashMap<usize, usize> = leaves
            .map(|node| (tree.nodes()[node].range().start, node))
            .collect();
        let old = |node: usize| at[&written.nodes()[node].range().start];
        let is_a_pair = |node: usize| written.leaf(node).is_some_and(apart::is_a_pair);
        let (mut doubts, mut has_two) = (0, false);
        for of in &scoped.uses {
            let binding = &scoped.bindings[of.binding];
            if is_a_pair(binding.name) {
                continue;
            }
            let binder = old(binding.name);
            // A name bound twice in one form is an error, and `scope` counts its uses for that.
            let of_one_form = scoped
                .bindings
                .iter()
                .filter(|b| b.form() == binding.form());
            let is_it = |b: &&scope::Binding| written.leaf(b.name) == tree.leaf(binder);
            if of_one_form.filter(is_it).count() > 1 {
                has_two = true;
                continue;
            }
            let used = old(of.node);
            let means = meanings.means(used);
            let agrees = match means {
                Meaning::Bound(node) => node == binder,
                Meaning::Doubt => of.in_prev,
                Meaning::Free => false,
            };
            doubts += usize::from(means == Meaning::Doubt);
            assert!(
                agrees,
                "{:?} of line {} means {means:?} and not {binder} in\n{text}",
                tree.leaf(used),
                tree.nodes()[used].line
            );
        }
        // Where two could be meant is an error of its own (LET-04).
        let ambiguous = scoped.findings.iter().filter(|of| of.code == "E-NAME-03");
        let ambiguous = ambiguous.count();
        assert!(has_two || ambiguous == doubts, "{ambiguous} in\n{text}");
        scoped.uses.len()
    }

    struct Chance(u64);

    impl Chance {
        fn of<'s>(&mut self, list: &[&'s str]) -> &'s str {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            list[(self.0 >> 33) as usize % list.len()]
        }
    }

    /// An expression over the names `a`, `b` and `c`, with every form that binds one.
    fn expression(chance: &mut Chance, depth: usize) -> String {
        let forms = [
            "(let [N E N E] E)",
            "(let [N E] E)",
            "(let [[N M] (pair E E)] E)",
            "(let [N E [N N] (pair E E) M E] E)",
            "(fn [N [N M]] E)",
            "(for-each [[N _] [(pair E E)] [N M] [(pair E E)] :key N] E)",
            "(fold E [E] (fn [N M] E))",
            "(map [E] (fn [N] E))",
            "(for-each [N [E]] E)",
            "(for-each [N [E] M [E] :index i :key N] E)",
            "(match E ((Some N) E) (_ E))",
            "(match (Some E) ((Some (Some N)) E) (N E))",
            "(xfade (Some E) :time E ((Some N) E) (_ E))",
            "(states E ((Some N) (to E :after E) (back-to (Some M) :when E)) (N (to E :when E)))",
            "(states E :events E ((Some N) (to E :on (Some M) :when E)) (_ (back-to N :on M :when E)))",
            "(prev N E)",
            "(+ E E)",
            "(if E E E)",
            "(every-when E E)",
            "(reset-when E E)",
            "(own E)",
            "(a E)",
        ];
        let form = match depth {
            0 => chance.of(&["a", "b", "c", "a.x", "1.0", "true"]),
            _ => chance.of(&forms),
        };
        let mut out = String::new();
        for c in form.chars() {
            match c {
                'E' => {
                    let deeper = chance.of(&["0", "1"]) == "1";
                    let depth = if deeper { depth - 1 } else { 0 };
                    out.push_str(&expression(chance, depth));
                }
                'N' => out.push_str(chance.of(&["a", "b"])),
                'M' => out.push('c'),
                c => out.push(c),
            }
        }
        out
    }

    /// LET-03, LET-04, LET-06 to LET-09, LET-17, LET-18, FN-01, DEFOP-07 to DEFOP-14, EACH-06,
    /// MATCH-01, MATCH-02: a name means here what it means where the engine computes the program.
    #[test]
    fn a_name_means_what_it_means_in_a_program() {
        let mut chance = Chance(7);
        let mut names = 0;
        for _ in 0..12_000 {
            let body = expression(&mut chance, 3);
            let main = expression(&mut chance, 4);
            names += compared(&format!(
                "(defop own [(a Float) :b (b Float :default 1.0)] -> Float {body})\n{main}"
            ));
        }
        assert!(names > 8_000, "{names}");
    }

    /// LET-11, MOD-30: what a parameter, a pattern or a `let` binds and what the program calls a case
    /// hides a rewrite, a type and a name of the library, also where the name stands only at heads.
    /// TICK-05: a declaration stays one.
    #[test]
    fn what_the_program_names_hides_a_form() {
        let texts = [
            "(defop ap [(every (Fn [Int Int] Int))] -> Int (let [q 3] (every q 1)))\n1",
            "(let [q 3] (match (fn [a b] (+ a b)) (every (every q 1))))",
            "(let [q 3 List (fn [x] x)] (List q))",
            "(let [q 3] (for-each [List [(fn [x] x)]] (+ (List q) 1)))",
            "(defenum Cmd (Save Int) (Load Int))\n(let [q 3] (Save q))",
        ];
        for text in texts {
            let tree = read::read(text).expect("a text that can be read");
            let meanings = Meanings::of(&tree);
            let is_q = |&node: &usize| tree.leaf(node) == Some("q");
            let read = (0..tree.size()).rfind(is_q).expect("a name");
            let call = tree.around(read).expect("a call");
            assert_eq!(meanings.form(call), None, "{text}");
            assert_eq!(meanings.slot(read), Slot::Value, "{text}");
            assert!(matches!(meanings.means(read), Meaning::Bound(_)), "{text}");
        }
        let text = "(defenum Cmd (Save Int) (Load Int))\n(Stored n :type Int :else 0)\n(Save n 1)";
        let tree = read::read(text).expect("a text that can be read");
        let top = *tree.tops().last().expect("a form");
        assert_eq!(Meanings::of(&tree).form(top), Some("Save"));
    }

    /// Every node has a home or a reason to have none, and no text makes the walk fail.
    #[test]
    fn a_broken_program_is_read_too() {
        let mut chance = Chance(3);
        let pieces = [
            "(",
            ")",
            "[",
            "]",
            "(let [",
            "(let",
            "(fn [",
            "(for-each [",
            "(match a (",
            "(xfade",
            "(defop f [(",
            "(defop",
            "(defisland i :in [(",
            "(defisland",
            "(instance A B (",
            "(prev",
            "(send a ->",
            "(port",
            "(|> a",
            ":index",
            ":key",
            ":default",
            "->",
            "a",
            "b",
            "_",
            "1",
            "a.b",
            "(Control c",
            "(do",
            "{",
            "}",
            "(if",
            "(module m)",
            "(every",
        ];
        let mut read_too = 0;
        for _ in 0..20_000 {
            let mut text = String::new();
            let mut open = Vec::new();
            for _ in 0..12 {
                let piece = chance.of(&pieces);
                text.push_str(piece);
                text.push(' ');
                for c in piece.chars() {
                    match c {
                        '(' => open.push(')'),
                        '[' => open.push(']'),
                        '{' => open.push('}'),
                        ')' | ']' | '}' => drop(open.pop()),
                        _ => {}
                    }
                }
            }
            text.extend(open.into_iter().rev());
            let Ok(tree) = read::read(&text) else {
                continue;
            };
            read_too += 1;
            let meanings = Meanings::of(&tree);
            for node in 0..tree.size() {
                if let Meaning::Bound(binder) = meanings.means(node) {
                    assert_eq!(meanings.slot(binder), Slot::Binder, "{text}");
                    let same = tree.leaf(node).map(before_the_point);
                    assert_eq!(same, tree.leaf(binder), "{text}");
                }
                if let Some(Home::Let { form, binding }) = meanings.home(node) {
                    let bindings = tree.children(tree.children(form)[1]).len().div_ceil(2);
                    assert!(binding <= bindings, "{text}");
                }
            }
        }
        assert!(read_too > 3_000, "{read_too}");
    }

    /// No depth of a text makes the walk abort.
    #[test]
    fn no_depth_aborts() {
        let deep = 3_000;
        let text = format!("{}1{}", "(let [a ".repeat(deep), "] a)".repeat(deep));
        let tree = read::read(&text).expect("a text that can be read");
        let meanings = Meanings::of(&tree);
        assert!((0..tree.size()).all(|node| meanings.means(node) != Meaning::Doubt));
    }
}
