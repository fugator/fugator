//! Reading: from the text a tree of leaves and nodes, each with its line and its place
//! (`docs/spec/10-reading.md`, READ-01 to READ-21).
//!
//! The reader knows no form and no name. It keeps the whole tree in one list, in reading order, so
//! that no text, however deeply its brackets nest, makes it recurse.

pub(crate) mod apart;
mod bare;
mod cond;
mod native;
mod rewrite;
mod write;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

use crate::leaf::{self, Kind};
use crate::module::{Marks, Prefix, Unseen};
use crate::sign::Calls;

pub(crate) use bare::MOST_PARAMETERS;
pub(crate) use rewrite::{Cells, Clips, is_of_a_hold, is_of_a_try};

/// The three kinds of brackets (READ-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bracket {
    /// `( … )`, a call.
    Round,
    /// `[ … ]`, a vector.
    Square,
    /// `{ … }`, a map.
    Curly,
}

impl Bracket {
    fn opening(c: char) -> Option<Self> {
        match c {
            '(' => Some(Bracket::Round),
            '[' => Some(Bracket::Square),
            '{' => Some(Bracket::Curly),
            _ => None,
        }
    }

    fn closing(c: char) -> Option<Self> {
        match c {
            ')' => Some(Bracket::Round),
            ']' => Some(Bracket::Square),
            '}' => Some(Bracket::Curly),
            _ => None,
        }
    }

    /// How it opens and closes.
    fn signs(self) -> (char, char) {
        match self {
            Bracket::Round => ('(', ')'),
            Bracket::Square => ('[', ']'),
            Bracket::Curly => ('{', '}'),
        }
    }
}

/// What a node of the tree is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item<'a> {
    /// A leaf: a piece of the text. `leaf::Kind` says what it is.
    Leaf(&'a str),
    /// A bracket with what stands in it.
    Seq {
        /// Which bracket.
        bracket: Bracket,
        /// The nodes in it, in their order, as numbers of nodes of the tree.
        children: Vec<usize>,
    },
}

/// A leaf or a bracket of the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node<'a> {
    /// The line the node begins in, counted from 1.
    pub line: u32,
    /// The node it stands in; none for a node on the top level.
    parent: Option<usize>,
    /// Its number among the nodes of its parent, or among those on the top level.
    number: usize,
    /// Where its text begins.
    from: usize,
    /// Its text, from its first character to its last.
    written: &'a str,
    /// What its module says about the name that the word means.
    marks: Marks,
    /// It is a call of an own sign: that of this node on the top level (SIGN-05).
    sign: Option<usize>,
    /// It is the `if` that a later case of a `cond` stands for (COND-04), not the first one.
    is_a_later_case: bool,
    /// What it is.
    pub item: Item<'a>,
}

impl<'a> Node<'a> {
    /// The node as it is written, from its first character to its last.
    pub fn written(&self) -> &'a str {
        self.written
    }

    /// Where the node stands in the text, in bytes. What lies between two nodes, such as a comment,
    /// belongs to neither.
    pub fn range(&self) -> Range<usize> {
        self.from..self.from + self.written.len()
    }

    /// The own sign that this is a call of: its node on the top level.
    pub(crate) fn sign(&self) -> Option<usize> {
        self.sign
    }

    /// Whether the word means a name that its module does not see, and why.
    pub(crate) fn unseen(&self) -> Option<Unseen> {
        self.marks.unseen
    }

    /// The module behind whose prefix the name here stood.
    pub(crate) fn prefix(&self) -> Option<Prefix> {
        self.marks.prefix
    }
}

/// The tree of a text. Its nodes are numbered in reading order: a bracket before what stands in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tree<'a> {
    nodes: Vec<Node<'a>>,
    tops: Vec<usize>,
    /// The expressions behind the program that a script gives (`source.rs`).
    values: Vec<usize>,
    depth: usize,
    /// Each `cond` is read as the model does it, also where that breaks a rule ([`Tree::misread`]).
    misreads: bool,
    /// The `fn` of the clips of a `Timeline`, each written out behind the form that reads its track, with the number of the
    /// clip (LINE-41): for each such form, once that has been done.
    clips: HashMap<usize, Vec<(usize, usize)>>,
}

impl<'a> Tree<'a> {
    /// Every node, in reading order.
    pub fn nodes(&self) -> &[Node<'a>] {
        &self.nodes
    }

    /// The nodes on the top level, in their order.
    pub fn tops(&self) -> &[usize] {
        &self.tops
    }

    /// Takes what stands on the top level behind the first `count` forms as the values of a script,
    /// which are no part of the program.
    pub(crate) fn with_values_behind(mut self, count: usize) -> Self {
        self.values = self.tops.split_off(count);
        self
    }

    /// Whether this node stands in one of the values of a script.
    pub(crate) fn is_in_a_value(&self, node: usize) -> bool {
        self.values.first().is_some_and(|&first| node >= first)
    }

    /// The values of a script.
    pub(crate) fn values(&self) -> &[usize] {
        &self.values
    }

    /// The place of a node: the way from the root, the numbers of the children through which one
    /// comes to it. Within one version of a program it is the identity of the node.
    pub fn place(&self, node: usize) -> Vec<usize> {
        let mut way = Vec::new();
        let mut at = Some(node);
        while let Some(k) = at {
            way.push(self.nodes[k].number);
            at = self.nodes[k].parent;
        }
        way.reverse();
        way
    }

    /// Whether a `cond` goes on in this node: it is the `if` that a later case stands for. It is no branch of the
    /// `if` it stands in, for the cases lie side by side (COND-03).
    pub(crate) fn goes_on(&self, node: usize) -> bool {
        self.nodes[node].is_a_later_case
    }

    /// The node that this one stands in; none for one on the top level.
    pub(crate) fn around(&self, node: usize) -> Option<usize> {
        self.nodes[node].parent
    }

    /// The number of a node among those in its bracket, or among those on the top level.
    pub(crate) fn number(&self, node: usize) -> usize {
        self.nodes[node].number
    }

    /// The node at a place, if there is one.
    pub(crate) fn at(&self, place: &[usize]) -> Option<usize> {
        let (&top, way) = place.split_first()?;
        let top = self.tops.get(top).copied()?;
        way.iter().try_fold(top, |node, &number| {
            self.children(node).get(number).copied()
        })
    }

    /// The counter of the size of the tree: how many leaves and brackets it has (ADR-0053
    /// sentence 5). Nothing is bounded by it.
    pub fn size(&self) -> usize {
        self.nodes.len()
    }

    /// The counter of the depth of the tree: the length of its longest place (ADR-0053
    /// sentence 5). Nothing is bounded by it.
    pub fn depth(&self) -> usize {
        self.depth
    }

    /// Adds a node after all others, as the next one in the innermost open bracket.
    fn add(&mut self, open: &[usize], line: u32, from: usize, item: Item<'a>) -> usize {
        let id = self.nodes.len();
        let parent = open.last().copied();
        let siblings = match parent {
            Some(p) => match &mut self.nodes[p].item {
                Item::Seq { children, .. } => children,
                Item::Leaf(_) => unreachable!("only a bracket is open"),
            },
            None => &mut self.tops,
        };
        let number = siblings.len();
        siblings.push(id);
        self.push(open, number, line, from, item)
    }

    /// Adds the `fn` of the clip of this number beside what stands in the innermost open bracket, a form that reads its
    /// track.
    fn add_a_clip(
        &mut self,
        open: &[usize],
        clip: usize,
        line: u32,
        from: usize,
        item: Item<'a>,
    ) -> usize {
        let id = self.nodes.len();
        let reader = *open.last().expect("a form that reads a track");
        let clips = self.clips.entry(reader).or_default();
        clips.push((clip, id));
        let number = self.children(reader).len() + self.clips[&reader].len() - 1;
        self.push(open, number, line, from, item)
    }

    /// Adds a node with this item, one of those that stand in the innermost open bracket or the `fn` of the clip of this number
    /// beside them.
    fn add_either(
        &mut self,
        open: &[usize],
        clip: Option<usize>,
        (line, from): (u32, usize),
        item: Item<'a>,
    ) -> usize {
        match clip {
            Some(clip) => self.add_a_clip(open, clip, line, from, item),
            None => self.add(open, line, from, item),
        }
    }

    /// The node behind all others, with this number in the innermost open bracket.
    fn push(
        &mut self,
        open: &[usize],
        number: usize,
        line: u32,
        from: usize,
        item: Item<'a>,
    ) -> usize {
        let id = self.nodes.len();
        let parent = open.last().copied();
        self.depth = self.depth.max(open.len() + 1);
        self.nodes.push(Node {
            line,
            parent,
            number,
            from,
            written: match item {
                Item::Leaf(text) => text,
                Item::Seq { .. } => "",
            },
            marks: Marks::default(),
            sign: None,
            is_a_later_case: false,
            item,
        });
        id
    }
}

/// What the tree with its chains written out holds at one place.
#[derive(Clone, Copy)]
enum Source {
    /// A node of the tree as read.
    Old(usize),
    /// A stage of a chain, with this value written into it.
    Stage(usize),
    /// The vector of binders of a `for-each` in a chain, with the value after the binder at
    /// this place.
    Binders(usize, usize, usize),
}

/// The stages of a chain, each a node, with the place for the value among the binders where it
/// is a `for-each`.
type Stages = Vec<(usize, Option<usize>)>;

impl<'a> Tree<'a> {
    /// The text of a leaf.
    pub(crate) fn leaf(&self, node: usize) -> Option<&'a str> {
        match self.nodes[node].item {
            Item::Leaf(text) => Some(text),
            Item::Seq { .. } => None,
        }
    }

    /// The leaf at the head of a call.
    pub(crate) fn head(&self, node: usize) -> Option<&'a str> {
        let children = self.entries(node, Bracket::Round)?;
        self.leaf(*children.first()?)
    }

    /// The bracket that opens at a node; none at a leaf.
    pub(crate) fn bracket(&self, node: usize) -> Option<&'static str> {
        match self.nodes[node].item {
            Item::Leaf(_) => None,
            Item::Seq { bracket, .. } => Some(match bracket {
                Bracket::Round => "(",
                Bracket::Square => "[",
                Bracket::Curly => "{",
            }),
        }
    }

    /// The bracket a node stands in; none on the top level.
    pub(crate) fn parent(&self, node: usize) -> Option<usize> {
        self.nodes[node].parent
    }

    /// What stands in a round bracket.
    pub(crate) fn call_of(&self, node: usize) -> Option<&[usize]> {
        self.entries(node, Bracket::Round)
            .filter(|items| !items.is_empty())
    }

    /// What stands in a vector.
    pub(crate) fn square(&self, node: usize) -> Option<&[usize]> {
        self.entries(node, Bracket::Square)
    }

    /// What stands in a bracket; nothing in a leaf.
    pub(crate) fn children(&self, node: usize) -> &[usize] {
        match &self.nodes[node].item {
            Item::Seq { children, .. } => children,
            Item::Leaf(_) => &[],
        }
    }

    /// Whether a `fn` of a clip stands beside a form that reads its track.
    pub(crate) fn has_clips_beside(&self) -> bool {
        self.clips.values().any(|clips| !clips.is_empty())
    }

    /// The tree without them.
    pub(crate) fn without_clips(&self) -> Tree<'a> {
        self.written_out((), |node, _| {
            let clips = self.clips(node);
            clips.map(|_| (write::Part::Reader(node, Vec::new()), ()))
        })
    }

    /// The `fn` of the clips of the track that a form reads: the number of each clip and the node of its `fn`, which is none
    /// of [`Tree::children`] but stands behind them; none before they are written out.
    pub(crate) fn clips(&self, node: usize) -> Option<&[(usize, usize)]> {
        self.clips.get(&node).map(Vec::as_slice)
    }

    /// Whether this stands in the `fn` of a clip beside a form that reads its track.
    pub(crate) fn is_beside(&self, node: usize) -> bool {
        let mut around = Some(node);
        while let Some(node) = around {
            around = self.parent(node);
            let clips = around.and_then(|around| self.clips(around));
            if clips.is_some_and(|clips| clips.iter().any(|&(_, function)| function == node)) {
                return true;
            }
        }
        false
    }

    /// For each node of these copies but the first of each `fn` the node of that one: at one place of the text they are the
    /// same expression, which several forms run.
    pub(crate) fn same_as_the_first(&self) -> HashMap<usize, usize> {
        let mut functions: Vec<usize> = self.clips.values().flatten().map(|of| of.1).collect();
        functions.sort_unstable();
        let mut first: HashMap<Range<usize>, usize> = HashMap::new();
        let mut same = HashMap::new();
        for function in functions {
            let of = *first
                .entry(self.nodes[function].range())
                .or_insert(function);
            if of != function {
                let nodes = function..self.end(function);
                let pairs = nodes.zip(of..self.end(of));
                same.extend(
                    pairs.filter(|&(k, of)| self.nodes[k].range() == self.nodes[of].range()),
                );
            }
        }
        same
    }

    /// All that computes in a node and stands in it or beside it: its children and the `fn` of the clips that it runs
    /// ([`Tree::clips`]).
    pub(crate) fn inside(&self, node: usize) -> impl Iterator<Item = usize> + '_ {
        let clips = self.clips(node).unwrap_or_default().iter();
        let clips = clips.map(|&(_, function)| function);
        self.children(node).iter().copied().chain(clips)
    }

    /// The text of a leaf that is a name.
    pub(crate) fn name(&self, node: usize) -> Option<&'a str> {
        self.leaf(node)
            .filter(|text| leaf::kind(text) == Kind::Name)
    }

    /// The fields that a field path names behind its first name (LET-07); empty where the node is none.
    pub(crate) fn fields(&self, node: usize) -> &'a str {
        let path = self.leaf(node);
        let path = path.filter(|text| leaf::kind(text) == Kind::FieldPath);
        path.and_then(|text| text.split_once('.'))
            .map_or("", |(_, fields)| fields)
    }

    /// The call that has this node as its head.
    pub(crate) fn headed_by(&self, node: usize) -> Option<usize> {
        let form = self.parent(node)?;
        (self.call_of(form)?.first() == Some(&node)).then_some(form)
    }

    /// Whether it is a branch of a `match` or an `xfade`, a pattern and an expression (MATCH-09, FADE-22), and so no
    /// call.
    pub(crate) fn is_a_branch(&self, node: usize) -> bool {
        let number = self.nodes[node].number;
        let form = self.parent(node).filter(|&form| {
            matches!(self.head(form), Some("match" | "xfade")) && self.call_of(form).is_some()
        });
        let is_behind_the_options = |form| {
            let parts = self.children(form);
            let is_a_word = |&k: &usize| self.keyword(parts[k]).is_some();
            let options = (2..number).step_by(2).take_while(is_a_word).count();
            number == 2 + 2 * options || !is_a_word(&(number - 1))
        };
        number > 1
            && self.call_of(node).is_some_and(|pair| pair.len() == 2)
            && form.is_some_and(is_behind_the_options)
    }

    /// The text of a leaf that is a keyword.
    pub(crate) fn keyword(&self, node: usize) -> Option<&'a str> {
        self.leaf(node)
            .filter(|text| leaf::kind(text) == Kind::Keyword)
    }

    /// Pairs of a keyword and what stands behind it.
    pub(crate) fn pairs(&self, rest: &[usize]) -> Option<Vec<(&'a str, usize)>> {
        rest.chunks(2)
            .map(|pair| match *pair {
                [word, value] => Some((self.keyword(word)?, value)),
                _ => None,
            })
            .collect()
    }

    /// The word of a leaf as code: a name behind the prefix of its module is not the same as one without (MOD-21), so a `;`
    /// stands before it, which no name of a program holds.
    pub(crate) fn word_as_code(&self, node: usize, word: Cow<'a, str>) -> Cow<'a, str> {
        match self.nodes[node].prefix() {
            Some(_) => format!(";{word}").into(),
            None => word,
        }
    }

    /// The leaves of the program with this word, and whether each stands behind the prefix of its module.
    pub(crate) fn named<'w>(&'w self, word: &'w str) -> impl Iterator<Item = (usize, bool)> + 'w {
        let nodes = self.nodes.iter().enumerate();
        let named = nodes.filter(move |&(node, _)| self.leaf(node) == Some(word));
        named.map(|(node, of)| (node, of.prefix().is_some()))
    }

    /// The name in such a word that stood behind a prefix.
    pub(crate) fn name_in_code(word: &str) -> Option<&str> {
        word.strip_prefix(';')
    }

    /// The text of a node as code: two that mean the same everywhere have the same.
    pub(crate) fn code(&self, node: usize) -> String {
        self.text_as(node, |leaf, word| self.word_as_code(leaf, word.into()))
    }

    /// The text of a node however it is laid out: what stands in a bracket with one space between.
    pub(crate) fn text(&self, node: usize) -> String {
        self.text_as(node, |_, leaf| leaf.into())
    }

    /// The same, with this for each leaf.
    pub(crate) fn text_as(
        &self,
        node: usize,
        told: impl Fn(usize, &'a str) -> Cow<'a, str>,
    ) -> String {
        let (mut out, mut open) = (String::new(), Vec::new());
        let within = self.nodes.iter().enumerate();
        let mut behind_a_clip = node;
        for (id, inner) in within.take(self.end(node)).skip(node) {
            // What is written out beside a form is no part of its text.
            let around = inner.parent.filter(|_| id > node);
            let clips = around.and_then(|around| self.clips(around));
            if clips.is_some_and(|clips| clips.iter().any(|of| of.1 == id)) {
                behind_a_clip = behind_a_clip.max(self.end(id));
            }
            if id < behind_a_clip {
                continue;
            }
            while let Some(&(around, bracket)) = open.last()
                && inner.parent != Some(around)
            {
                out.push(bracket);
                open.pop();
            }
            if !out.is_empty() && !out.ends_with(['(', '[', '{']) {
                out.push(' ');
            }
            match &inner.item {
                Item::Leaf(text) => out.push_str(&told(id, text)),
                Item::Seq { bracket, .. } => {
                    let (opening, closing) = bracket.signs();
                    out.push(opening);
                    open.push((id, closing));
                }
            }
        }
        out.extend(open.into_iter().rev().map(|(_, bracket)| bracket));
        out
    }

    /// The place after the last node in this one: the nodes are numbered in reading order.
    pub(crate) fn end(&self, node: usize) -> usize {
        let mut last = node;
        loop {
            let clip = self.clips(last).and_then(|clips| Some(clips.last()?.1));
            let Some(next) = clip.or_else(|| self.children(last).last().copied()) else {
                return last + 1;
            };
            last = next;
        }
    }

    /// The tree of these forms on the top level alone, with some words for others, and with these marks.
    pub(crate) fn of_these<'b>(
        &self,
        tops: &[usize],
        told: impl Fn(usize) -> (Option<&'b str>, Marks),
    ) -> Tree<'b>
    where
        'a: 'b,
    {
        let mut out = Tree::default();
        self.copy_to(&mut out, tops, told);
        out
    }

    /// The tree with these names in the place of what stands at these leaves. Of one that is a whole form its module sees
    /// what it means.
    pub(crate) fn with_other_names<'b>(&'b self, names: &'b HashMap<usize, String>) -> Tree<'b> {
        self.of_these(&self.tops, |node| {
            let name = names.get(&node).map(String::as_str);
            let mut marks = self.nodes[node].marks;
            if name.is_some() && self.tops.binary_search(&node).is_ok() {
                marks.unseen = None;
            }
            (name, marks)
        })
    }

    /// The tree with an operator in the place of each of these forms on the top level, which has this name.
    pub(crate) fn with_nothing_in<'b>(&'b self, forms: &HashMap<usize, &'b str>) -> Tree<'b> {
        let mut out = Tree::default();
        for &top in &self.tops {
            let Some(name) = forms.get(&top) else {
                self.copy_to(&mut out, &[top], |node| (None, self.nodes[node].marks));
                continue;
            };
            let (line, from) = (self.nodes[top].line, self.nodes[top].from);
            let of = |bracket: Bracket| Item::Seq {
                bracket,
                children: Vec::new(),
            };
            let form = out.add(&[], line, from, of(Bracket::Round));
            out.add(&[form], line, from, Item::Leaf("defop"));
            out.add(&[form], line, from, Item::Leaf(name));
            out.add(&[form], line, from, of(Bracket::Square));
            for word in ["->", "Int", "1"] {
                out.add(&[form], line, from, Item::Leaf(word));
            }
        }
        out
    }

    /// Writes these nodes behind what this tree has on its top level.
    fn copy_to<'b>(
        &self,
        out: &mut Tree<'b>,
        tops: &[usize],
        told: impl Fn(usize) -> (Option<&'b str>, Marks),
    ) where
        'a: 'b,
    {
        let mut open = Vec::new();
        // The nodes still to copy, the next on top, the `fn` of a clip with its number; none closes the bracket that is open.
        let mut todo: Vec<Option<(usize, Option<usize>)>> =
            tops.iter().rev().map(|&top| Some((top, None))).collect();
        while let Some(next) = todo.pop() {
            let Some((id, clip)) = next else {
                open.pop();
                continue;
            };
            let old = &self.nodes[id];
            let (word, marks) = told(id);
            let (item, children) = match &old.item {
                Item::Leaf(text) => (Item::Leaf(word.unwrap_or(text)), None),
                Item::Seq { bracket, children } => {
                    let (bracket, none) = (*bracket, Vec::new());
                    (
                        Item::Seq {
                            bracket,
                            children: none,
                        },
                        Some(children),
                    )
                }
            };
            let new = out.add_either(&open, clip, (old.line, old.from), item);
            out.nodes[new].written = old.written;
            out.nodes[new].marks = marks;
            if let Some(children) = children {
                open.push(new);
                todo.push(None);
                let clips = self.clips(id).map(|clips| clips.iter().rev());
                if let Some(clips) = clips {
                    out.clips.insert(new, Vec::new());
                    todo.extend(clips.map(|&(clip, function)| Some((function, Some(clip)))));
                }
                todo.extend(children.iter().rev().map(|&k| Some((k, None))));
            }
        }
    }

    /// The tree with a call of its own for each step of a call that has one of an own sign (SIGN-05), so that
    /// `(+ a b c)` stands as `(+ (+ a b) c)`.
    pub(crate) fn with_signs(self, calls: &Calls) -> Tree<'a> {
        let with: HashSet<usize> = calls.keys().map(|&(node, _)| node).collect();
        let mut out = Tree::default();
        let mut open = Vec::new();
        // The number on the top level of the sign that a new node is a call of.
        let mut signs = Vec::new();
        // The nodes still to write, the next on top, or this step of a call, or the `fn` of the clip of this number; none
        // closes the bracket that is open.
        let tops = self.tops.iter().chain(&self.values).rev();
        type Next = (usize, Option<usize>, Option<usize>);
        let mut todo: Vec<Option<Next>> = tops.map(|&top| Some((top, None, None))).collect();
        while let Some(next) = todo.pop() {
            let Some((id, step, clip)) = next else {
                open.pop();
                continue;
            };
            let old = &self.nodes[id];
            let Item::Seq { bracket, children } = &old.item else {
                let new = out.add(&open, old.line, old.from, old.item.clone());
                out.nodes[new].marks = old.marks;
                continue;
            };
            // The last step stands around the others.
            let step = step.or(with.contains(&id).then(|| children.len().saturating_sub(3)));
            let whole = |&k: &usize| (k, None, None);
            let mut parts: Vec<Next> = match step {
                None => children.iter().map(whole).collect(),
                Some(0) => children.iter().take(3).map(whole).collect(),
                Some(k) => vec![
                    whole(&children[0]),
                    (id, Some(k - 1), None),
                    whole(&children[k + 2]),
                ],
            };
            let item = Item::Seq {
                bracket: *bracket,
                children: Vec::new(),
            };
            let new = out.add_either(&open, clip, (old.line, old.from), item);
            if let Some(clips) = self.clips(id) {
                out.clips.insert(new, Vec::new());
                parts.extend(clips.iter().map(|&(clip, of)| (of, None, Some(clip))));
            }
            let known = old.sign.and_then(|top| self.tops.binary_search(&top).ok());
            let sign = step.map_or(known, |step| calls.get(&(id, step)).copied());
            signs.extend(sign.map(|sign| (new, sign)));
            // A step that stands for itself has no text of its own.
            if step.is_none() {
                out.nodes[new].written = old.written;
                out.nodes[new].is_a_later_case = old.is_a_later_case;
            }
            open.push(new);
            todo.push(None);
            todo.extend(parts.into_iter().rev().map(Some));
        }
        for (node, sign) in signs {
            out.nodes[node].sign = Some(out.tops[sign]);
        }
        out.misreads = self.misreads;
        out.with_values_behind(self.tops.len())
    }

    /// The program of these forms on the top level alone.
    pub(crate) fn only(&self, kept: &HashSet<usize>) -> Tree<'a> {
        let mut out = self.clone();
        // What stands in the others is still counted, but as nothing that a program could mean.
        let mut is_kept = false;
        for (k, node) in out.nodes.iter_mut().enumerate() {
            if node.parent.is_none() {
                is_kept = kept.contains(&k);
            }
            if !is_kept {
                node.item = Item::Seq {
                    bracket: Bracket::Square,
                    children: Vec::new(),
                };
                (node.marks, node.sign) = (Marks::default(), None);
            }
        }
        out.tops.retain(|top| kept.contains(top));
        out.values.clear();
        out
    }

    /// Each node on a line of its own, that of its number, so that a finding names the one where it is.
    pub(crate) fn on_own_lines(mut self) -> Self {
        for (k, node) in self.nodes.iter_mut().enumerate() {
            node.line = u32::try_from(k).expect("a program is not that long");
        }
        self
    }

    /// The tree of these definitions with a declaration for each of these: the Control at this node, under this name and
    /// with `(if true value default)` as its `:default`, so that the value has the type of the one it is for. Each
    /// stands on a line of its own; its new nodes come back in their order. Every own sign in them must be among the
    /// definitions.
    pub(crate) fn with_starts<'b>(
        &self,
        definitions: &[usize],
        controls: impl Iterator<Item = (usize, &'b str, usize)>,
    ) -> (Tree<'b>, Vec<usize>)
    where
        'a: 'b,
    {
        let mut out: Tree<'b> = Tree {
            misreads: self.misreads,
            ..Tree::default()
        };
        for &top in definitions {
            out.copy(self, top, &[], None);
        }
        let last = out.nodes.iter().map(|node| node.line).max().unwrap_or(0);
        let mut added = Vec::new();
        for (line, (control, name, value)) in (last + 1..).zip(controls) {
            let bracket = Bracket::Round;
            let call = || Item::Seq {
                bracket,
                children: Vec::new(),
            };
            let top = out.add(&[], line, 0, call());
            added.push(top);
            for word in ["Control", name] {
                out.add(&[top], line, 0, Item::Leaf(word));
            }
            for (word, option) in self.pairs(&self.children(control)[2..]).unwrap_or_default() {
                match word {
                    ":default" => {
                        out.add(&[top], line, 0, Item::Leaf(word));
                        let either = out.add(&[top], line, 0, call());
                        for word in ["if", "true"] {
                            out.add(&[top, either], line, 0, Item::Leaf(word));
                        }
                        for part in [value, option] {
                            out.copy(self, part, &[top, either], Some(line));
                        }
                    }
                    ":range" => {
                        out.add(&[top], line, 0, Item::Leaf(word));
                        out.copy(self, option, &[top], Some(line));
                    }
                    _ => {}
                }
            }
        }
        // The copies still name the definition of their sign as this tree does.
        let (nodes, tops) = (&mut out.nodes, &out.tops);
        for sign in nodes.iter_mut().filter_map(|node| node.sign.as_mut()) {
            let definition = definitions.iter().position(|of| of == sign);
            *sign = tops[definition.expect("a value brings along what it names")];
        }
        (out, added)
    }

    /// Adds a node of another tree with all that stands in it, on this line or each on its own.
    fn copy(&mut self, from: &Tree<'a>, node: usize, open: &[usize], line: Option<u32>) {
        let mut open = open.to_vec();
        // The nodes still to copy, the next on top, the `fn` of a clip with its number; none closes the bracket that is open.
        let mut todo = vec![Some((node, None))];
        while let Some(next) = todo.pop() {
            let Some((id, clip)) = next else {
                open.pop();
                continue;
            };
            let old = &from.nodes[id];
            let (item, children) = match &old.item {
                Item::Leaf(text) => (Item::Leaf(text), None),
                Item::Seq { bracket, children } => {
                    let (bracket, none) = (*bracket, Vec::new());
                    let item = Item::Seq {
                        bracket,
                        children: none,
                    };
                    (item, Some(children))
                }
            };
            let line = line.unwrap_or(old.line);
            let new = self.add_either(&open, clip, (line, old.from), item);
            let new_node = &mut self.nodes[new];
            (new_node.written, new_node.marks) = (old.written, old.marks);
            (new_node.sign, new_node.is_a_later_case) = (old.sign, old.is_a_later_case);
            if let Some(children) = children {
                open.push(new);
                todo.push(None);
                let clips = from.clips(id).map(|clips| clips.iter().rev());
                if let Some(clips) = clips {
                    self.clips.insert(new, Vec::new());
                    todo.extend(clips.map(|&(clip, function)| Some((function, Some(clip)))));
                }
                todo.extend(children.iter().rev().map(|&k| Some((k, None))));
            }
        }
    }

    fn entries(&self, node: usize, of: Bracket) -> Option<&[usize]> {
        match &self.nodes[node].item {
            Item::Seq { bracket, children } if *bracket == of => Some(children),
            _ => None,
        }
    }

    /// Where the value of a chain goes among the binders of a `for-each`: after the first binder
    /// that has no collection (DEFOP-31).
    fn free_binder(&self, vector: usize) -> Option<usize> {
        let items = self.entries(vector, Bracket::Square)?;
        let keyword = |k: usize| self.leaf(items[k]).is_some_and(|t| t.starts_with(':'));
        let mut k = 0;
        while k < items.len() {
            if keyword(k) || k + 1 < items.len() && !keyword(k + 1) {
                k += 2;
            } else {
                return Some(k);
            }
        }
        None
    }

    /// The value, the stages and, of a `for-each`, the place for the value, of a chain
    /// `(|> a (f b) …)` that is written as DEFOP-31 shows it. No other form may be a stage (DEFOP-32).
    fn chain(&self, node: usize, is_a_form: impl Fn(&str) -> bool) -> Option<(usize, Stages)> {
        let items = self.entries(node, Bracket::Round)?;
        let &[head, value, ref stages @ ..] = items else {
            return None;
        };
        if self.leaf(head) != Some("|>") || stages.is_empty() {
            return None;
        }
        let stages = stages.iter().map(|&stage| {
            // A step that is not written yet is a call without its operator (HOLE-03).
            let parts = self.entries(stage, Bracket::Round);
            let parts = parts.unwrap_or(std::slice::from_ref(&stage));
            let name = self.leaf(*parts.first()?)?;
            match leaf::kind(name) {
                Kind::Blank => return Some((stage, None)),
                Kind::Name if parts[0] != stage => {}
                _ => return None,
            }
            if name == "for-each" {
                let at = self.free_binder(*parts.get(1)?)?;
                return Some((stage, Some(at)));
            }
            (!is_a_form(name)).then_some((stage, None))
        });
        Some((value, stages.collect::<Option<Vec<_>>>()?))
    }

    /// Whether it is a chain that is written as one, where these words are heads of forms.
    pub(crate) fn is_a_chain(&self, node: usize, is_a_form: impl Fn(&str) -> bool) -> bool {
        self.chain(node, is_a_form).is_some()
    }

    /// The tree with each of these chains written out as the calls it stands for (DEFOP-31), so
    /// that reading order, lines and places are those of the calls.
    pub(crate) fn chains_written_out(&self, chains: &HashSet<usize>) -> Tree<'a> {
        let mut out = Tree::default();
        // The stages met so far, each with the value written into it.
        let mut stages: Vec<(usize, Option<usize>, Source)> = Vec::new();
        // What is still to write, the next on top; none closes the bracket that is open.
        let mut todo: Vec<Option<Source>> = self
            .tops
            .iter()
            .rev()
            .copied()
            .map(|id| Some(Source::Old(id)))
            .collect();
        let mut open = Vec::new();
        while let Some(next) = todo.pop() {
            let Some(mut source) = next else {
                open.pop();
                continue;
            };
            if let Source::Old(id) = source
                && chains.contains(&id)
                && let Some((value, chain)) = self.chain(id, |_| false)
            {
                let mut written = Source::Old(value);
                for (stage, at) in chain {
                    stages.push((stage, at, written));
                    written = Source::Stage(stages.len() - 1);
                }
                source = written;
            }
            let (node, parts) = match source {
                Source::Old(id) => {
                    let parts: Vec<Source> = match &self.nodes[id].item {
                        Item::Leaf(_) => Vec::new(),
                        Item::Seq { children, .. } => {
                            children.iter().map(|&k| Source::Old(k)).collect()
                        }
                    };
                    (id, parts)
                }
                Source::Stage(k) => {
                    let (stage, at, value) = stages[k];
                    let old = self.entries(stage, Bracket::Round);
                    let old = old.unwrap_or(std::slice::from_ref(&stage));
                    let mut parts = vec![Source::Old(old[0])];
                    match at {
                        Some(at) => parts.push(Source::Binders(old[1], at, k)),
                        None => parts.push(value),
                    }
                    let rest = 1 + usize::from(at.is_some());
                    parts.extend(old[rest..].iter().map(|&k| Source::Old(k)));
                    (stage, parts)
                }
                Source::Binders(vector, at, k) => {
                    let old = self.entries(vector, Bracket::Square).expect("binders");
                    let mut parts: Vec<Source> = old.iter().map(|&k| Source::Old(k)).collect();
                    parts.insert(at + 1, stages[k].2);
                    (vector, parts)
                }
            };
            let old = &self.nodes[node];
            let bracket = match (&old.item, source) {
                (Item::Seq { bracket, .. }, _) => Some(*bracket),
                (Item::Leaf(_), Source::Stage(_)) => Some(Bracket::Round),
                (Item::Leaf(_), _) => None,
            };
            let children = Vec::new();
            let item = match (bracket, &old.item) {
                (None, item) => item.clone(),
                (Some(bracket), _) => Item::Seq { bracket, children },
            };
            let id = out.add(&open, old.line, old.from, item);
            // A bracket that a chain writes has no text of its own.
            if let Source::Old(_) = source {
                out.nodes[id].written = old.written;
            }
            if bracket.is_some() {
                open.push(id);
                todo.push(None);
                todo.extend(parts.into_iter().rev().map(Some));
            }
        }
        out
    }
}

/// Why a text has no tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The text cannot be read, for the first time in this line: `E-READ-01`.
    Error {
        /// The line of the character at which the reading finds the error (READ-24), or of the innermost bracket
        /// or the string that is still open at the end of the text (READ-25).
        line: u32,
    },
    /// The text has more lines than the engine counts (ADR-0053 sentence 5, "Grenzen als Zähler").
    Lines,
}

/// Whether a character is white space: the four that separate leaves (READ-16) and the 25 others
/// that READ-17 makes an error, as NR-53 lists them.
pub(crate) fn is_space(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t'
            | '\n'
            | '\r'
            | '\u{B}'
            | '\u{C}'
            | '\u{1C}'..='\u{1F}'
            | '\u{85}'
            | '\u{A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
    )
}

/// Where the reader stands in the text.
struct Cursor<'a> {
    text: &'a str,
    at: usize,
    line: u32,
    /// Whether the text had more lines than `line` counts.
    beyond: bool,
}

impl Cursor<'_> {
    fn peek(&self) -> Option<char> {
        self.text[self.at..].chars().next()
    }

    /// Goes over one character; a U+000A begins the next line.
    fn step(&mut self, c: char) {
        self.at += c.len_utf8();
        if c == '\n' {
            match self.line.checked_add(1) {
                Some(next) => self.line = next,
                None => self.beyond = true,
            }
        }
    }

    fn error(&self) -> Failure {
        Failure::Error { line: self.line }
    }

    /// Goes over one character that stands in a comment, a string or between leaves, where a
    /// U+000D without U+000A after it is an error (READ-19).
    fn pass(&mut self, c: char) -> Result<(), Failure> {
        if c == '\r' && !self.text[self.at + 1..].starts_with('\n') {
            return Err(self.error());
        }
        self.step(c);
        Ok(())
    }

    /// A comment reaches to the end of its line (READ-02).
    fn comment(&mut self) -> Result<(), Failure> {
        while let Some(c) = self.peek().filter(|&c| c != '\n') {
            self.pass(c)?;
        }
        Ok(())
    }

    /// Goes over a string that begins here (READ-05, READ-10). One that is never closed is an error where it
    /// begins (READ-25), also where a backslash is the last character.
    fn string(&mut self) -> Result<(), Failure> {
        let begun = self.line;
        self.step('"');
        while let Some(c) = self.peek() {
            match c {
                '"' => {
                    self.step(c);
                    return Ok(());
                }
                '\\' => {
                    self.step(c);
                    match self.peek() {
                        Some(next @ ('"' | '\\' | 'n' | 'r' | 't')) => self.step(next),
                        Some(_) => return Err(self.error()),
                        None => break,
                    }
                }
                _ => self.pass(c)?,
            }
        }
        Err(Failure::Error { line: begun })
    }

    /// Goes over a leaf that is no string: up to white space, a bracket, a quote or a comment.
    fn atom(&mut self) {
        while let Some(c) = self.peek() {
            if !is_in_an_atom(c) {
                break;
            }
            self.step(c);
        }
    }
}

/// Whether a leaf that is no string goes on over this character.
pub(crate) fn is_in_an_atom(c: char) -> bool {
    !is_space(c) && !matches!(c, '(' | ')' | '[' | ']' | '{' | '}' | '"' | ';')
}

/// Whether two texts have the same leaves, or neither can be read.
pub(crate) fn has_the_same_leaves(a: &str, b: &str) -> bool {
    let leaves = |text: &str| -> Option<Vec<String>> {
        let tree = read(text).ok()?;
        let leaves = (0..tree.size()).filter_map(|node| tree.leaf(node));
        Some(leaves.map(str::to_string).collect())
    };
    leaves(a) == leaves(b)
}

/// Where the comments of a text stand (READ-02).
pub(crate) fn comments(text: &str, tree: &Tree<'_>) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let leaves = (0..tree.size()).filter(|&node| tree.leaf(node).is_some());
    let mut leaves = leaves.map(|node| tree.nodes()[node].range()).peekable();
    let mut at = 0;
    while let Some(next) = text[at..].find([';', '"']).map(|k| at + k) {
        while leaves.next_if(|leaf| leaf.end <= next).is_some() {}
        if let Some(leaf) = leaves.peek().filter(|leaf| leaf.contains(&next)) {
            at = leaf.end;
            continue;
        }
        let end = text[next..].find('\n').map_or(text.len(), |k| next + k);
        let end = next + text[next..end].trim_end_matches('\r').len();
        out.push(next..end);
        at = end;
    }
    out
}

/// A piece of a text in one line and without its comments, such as a node has it.
pub fn in_a_line(text: &str) -> String {
    let comments = read(text).map(|tree| comments(text, &tree));
    let mut without = String::new();
    let mut at = 0;
    for comment in comments.unwrap_or_default() {
        without += &text[at..comment.start];
        at = comment.end;
    }
    without += &text[at..];
    without.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Reads a text into its tree, or says why it has none. The first error the reading meets counts.
pub fn read(text: &str) -> Result<Tree<'_>, Failure> {
    let mut cursor = Cursor {
        text,
        at: 0,
        line: 1,
        beyond: false,
    };
    let tree = walk(&mut cursor);
    if cursor.beyond {
        return Err(Failure::Lines);
    }
    tree
}

fn walk<'a>(cursor: &mut Cursor<'a>) -> Result<Tree<'a>, Failure> {
    let text = cursor.text;
    let mut tree = Tree::default();
    let mut open: Vec<usize> = Vec::new();
    while let Some(c) = cursor.peek() {
        if is_space(c) {
            // READ-16, READ-17: only these separate, every other white space is an error.
            if !matches!(c, ' ' | '\t' | '\n' | '\r') {
                return Err(cursor.error());
            }
            cursor.pass(c)?;
        } else if c == ';' {
            cursor.comment()?;
        } else if let Some(bracket) = Bracket::opening(c) {
            let item = Item::Seq {
                bracket,
                children: Vec::new(),
            };
            let id = tree.add(&open, cursor.line, cursor.at, item);
            open.push(id);
            cursor.step(c);
        } else if let Some(closed) = Bracket::closing(c) {
            // READ-04: every bracket is closed by its own kind.
            match open.pop().map(|k| &mut tree.nodes[k]) {
                Some(node) if matches!(node.item, Item::Seq { bracket, .. } if bracket == closed) =>
                {
                    cursor.step(c);
                    node.written = &text[node.from..cursor.at];
                }
                _ => return Err(cursor.error()),
            }
        } else {
            let (from, line) = (cursor.at, cursor.line);
            if c == '"' {
                cursor.string()?;
            } else {
                cursor.atom();
            }
            tree.add(&open, line, from, Item::Leaf(&text[from..cursor.at]));
        }
    }
    // READ-25: of brackets that never close, the innermost.
    match open.last() {
        Some(&k) => Err(Failure::Error {
            line: tree.nodes[k].line,
        }),
        None => Ok(tree),
    }
}
