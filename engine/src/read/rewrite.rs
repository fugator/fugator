//! What the heads of rewrites stand for that the reader writes out itself: `prev` with `:reset` (PREV-15) and
//! `hold-when` (REWRITE-03). Places and findings are then those of the tree that is written out (REWRITE-02).

use std::collections::HashSet;

use super::{Bracket, Item, Tree};

/// How many nodes the rewrites of a program may write. A start value stands twice in what `:reset` stands for, so
/// each one in the start value of another doubles it.
const MOST_WRITTEN: usize = 1 << 20;

/// What the name of a cell of a `hold-when` ends with. No text has such a name, as a space is in it (READ-01).
const HELD: &str = " of hold-when";

/// A node of the tree that is written out.
enum Part<'a> {
    /// One of the text, with what stands in it.
    Old(usize),
    /// A word that a rewrite brings.
    Word(&'a str),
    /// A bracket that a rewrite brings.
    New(Bracket, Vec<Part<'a>>),
}

/// The names of the cells of the `hold-when` in this text, each the end of the same word: `v of hold-when` for one
/// that stands in no other, with one letter more in front for one that stands in it, so that none hides another.
pub(crate) fn names_of_cells(text: &str) -> String {
    match text.matches("hold-when").count() {
        0 => String::new(),
        count => "v".repeat(count) + HELD,
    }
}

/// Whether this is the name of a cell of a `hold-when`.
pub(crate) fn is_of_a_hold(name: &str) -> bool {
    name.ends_with(HELD)
}

impl<'a> Tree<'a> {
    /// The tree with what each of these rewrites stands for in its place, with the names of
    /// [`names_of_cells`]; none where they write more than [`MOST_WRITTEN`] nodes.
    pub(crate) fn rewritten(&self, rewrites: &HashSet<usize>, names: &'a str) -> Option<Tree<'a>> {
        if self.size_rewritten(rewrites) > self.size().saturating_add(MOST_WRITTEN) {
            return None;
        }
        let mut out = Tree::default();
        let mut open = Vec::new();
        // The parts still to write, the next on top, each with the node whose line it has and the number of
        // `hold-when` around it; none closes the bracket that is open.
        let tops = self.tops.iter().chain(&self.values).rev();
        let mut todo: Vec<Option<(Part<'a>, usize, usize)>> =
            tops.map(|&top| Some((Part::Old(top), top, 0))).collect();
        while let Some(next) = todo.pop() {
            let Some((mut part, mut from, mut depth)) = next else {
                open.pop();
                continue;
            };
            if let Part::Old(node) = part {
                from = node;
                if rewrites.contains(&node) {
                    depth += usize::from(self.is_a_hold(node));
                    part = self.stands_for(node, names, depth);
                }
            }
            let line = self.nodes[from].line;
            let from_text = self.nodes[from].from;
            let (new, parts) = match part {
                Part::Word(text) => {
                    out.add(&open, line, from_text, Item::Leaf(text));
                    continue;
                }
                Part::New(bracket, parts) => {
                    let children = Vec::new();
                    let item = Item::Seq { bracket, children };
                    (out.add(&open, line, from_text, item), parts)
                }
                Part::Old(node) => {
                    let old = &self.nodes[node];
                    let (item, parts) = match &old.item {
                        Item::Leaf(text) => (Item::Leaf(text), Vec::new()),
                        Item::Seq { bracket, children } => {
                            let parts = children.iter().map(|&k| Part::Old(k)).collect();
                            let (bracket, children) = (*bracket, Vec::new());
                            (Item::Seq { bracket, children }, parts)
                        }
                    };
                    let is_a_leaf = matches!(item, Item::Leaf(_));
                    let new = out.add(&open, line, from_text, item);
                    let of = &mut out.nodes[new];
                    (of.written, of.chain) = (old.written, old.chain);
                    (of.unseen, of.whole) = (old.unseen, old.whole);
                    if is_a_leaf {
                        continue;
                    }
                    (new, parts)
                }
            };
            open.push(new);
            todo.push(None);
            let parts = parts.into_iter().rev();
            todo.extend(parts.map(|part| Some((part, from, depth))));
        }
        out.bindable = self.bindable;
        Some(out.with_values_behind(self.tops.len()))
    }

    /// Whether it is written as what another tree stands for: `(hold-when c k :init start)` or `(prev x start :reset c)`.
    pub(crate) fn is_a_rewrite(&self, node: usize) -> bool {
        let Some(&[head, _, _, word, _]) = self.call_of(node) else {
            return false;
        };
        let words = [head, word].map(|leaf| self.leaf(leaf));
        matches!(
            words,
            [Some("hold-when"), Some(":init")] | [Some("prev"), Some(":reset")]
        )
    }

    fn is_a_hold(&self, node: usize) -> bool {
        self.head(node) == Some("hold-when")
    }

    /// What a rewrite with its five parts stands for, a `hold-when` as the one that this depth says among those
    /// that stand in each other.
    fn stands_for(&self, node: usize, names: &'a str, depth: usize) -> Part<'a> {
        let &[head, first, second, _, last] = self.children(node) else {
            unreachable!("only what is written as its rule says is written out")
        };
        let call = |parts| Part::New(Bracket::Round, parts);
        let (word, old) = (Part::Word, Part::Old);
        match self.is_a_hold(node) {
            true => {
                let name = &names[names.len() - HELD.len() - depth..];
                let before = call(vec![word("prev"), word(name), old(last)]);
                let value = call(vec![word("if"), old(first), old(second), before]);
                let binding = Part::New(Bracket::Square, vec![word(name), value]);
                call(vec![word("let"), binding, word(name)])
            }
            false => {
                let before = call(vec![old(head), old(first), old(second)]);
                call(vec![word("if"), old(last), old(second), before])
            }
        }
    }

    /// How many nodes the tree has with these rewrites written out, up to the most that can be counted.
    fn size_rewritten(&self, rewrites: &HashSet<usize>) -> usize {
        let mut sizes = vec![1_usize; self.nodes.len()];
        // What stands in a bracket comes after it.
        for node in (0..self.nodes.len()).rev() {
            let inside = self.children(node).iter().map(|&k| sizes[k]);
            sizes[node] = inside.fold(1, usize::saturating_add);
            if rewrites.contains(&node) {
                // More than the words and brackets that each brings, and the start value of a `prev` once more.
                let start = match self.is_a_hold(node) {
                    true => 0,
                    false => sizes[self.children(node)[2]],
                };
                sizes[node] = sizes[node].saturating_add(10).saturating_add(start);
            }
        }
        let tops = self.tops.iter().chain(&self.values);
        tops.map(|&top| sizes[top]).fold(0, usize::saturating_add)
    }
}
