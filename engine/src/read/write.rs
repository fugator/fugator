//! A tree written out anew, where some of its brackets stand for others: a pair that is taken apart ([`super::apart`])
//! and the rewrites ([`super::rewrite`]).

use super::{Bracket, Item, Tree};

/// A node of the tree that is written out.
pub(super) enum Part<'a> {
    /// One of the text, with what stands in it.
    Old(usize),
    /// A bracket of the text, with this in it.
    Within(usize, Vec<Part<'a>>),
    /// A leaf that comes in for this node.
    Word(&'a str, usize),
    /// A bracket that comes in for this node.
    New(Bracket, usize, Vec<Part<'a>>),
    /// The `if` with these parts that comes in for this case of a `cond`, a later one.
    LaterCase(usize, Vec<Part<'a>>),
}

impl<'a> Tree<'a> {
    /// The tree in which each node of the text is what `stands_for` says, or itself where that is nothing. What it
    /// gets and gives beside the node holds for all that stands in it.
    pub(super) fn written_out<'b, S: Copy>(
        &self,
        around: S,
        mut stands_for: impl FnMut(usize, S) -> Option<(Part<'b>, S)>,
    ) -> Tree<'b>
    where
        'a: 'b,
    {
        let mut out = Tree {
            misreads: self.misreads,
            ..Tree::default()
        };
        let mut open = Vec::new();
        // The parts still to write, the next on top; none closes the bracket that is open.
        let tops = self.tops.iter().chain(&self.values).rev();
        let mut todo: Vec<Option<(Part<'b>, S)>> =
            tops.map(|&top| Some((Part::Old(top), around))).collect();
        while let Some(next) = todo.pop() {
            let Some((mut part, mut around)) = next else {
                open.pop();
                continue;
            };
            if let Part::Old(node) = part
                && let Some(other) = stands_for(node, around)
            {
                (part, around) = other;
            }
            let is_old = matches!(part, Part::Old(_) | Part::Within(..));
            let is_a_later_case = matches!(part, Part::LaterCase(..));
            let empty = |bracket| Item::Seq {
                bracket,
                children: Vec::new(),
            };
            let old = |node: usize| match self.nodes[node].item {
                Item::Leaf(text) => Item::Leaf(text),
                Item::Seq { bracket, .. } => empty(bracket),
            };
            let (node, item, parts) = match part {
                Part::Word(word, node) => (node, Item::Leaf(word), Vec::new()),
                Part::New(bracket, node, parts) => (node, empty(bracket), parts),
                Part::LaterCase(node, parts) => (node, empty(Bracket::Round), parts),
                Part::Within(node, parts) => (node, old(node), parts),
                Part::Old(node) => {
                    let parts = self.children(node).iter().map(|&k| Part::Old(k));
                    (node, old(node), parts.collect())
                }
            };
            let is_a_bracket = matches!(item, Item::Seq { .. });
            let of = &self.nodes[node];
            let new = out.add(&open, of.line, of.from, item);
            out.nodes[new].is_a_later_case = is_a_later_case;
            if is_old {
                let new = &mut out.nodes[new];
                (new.written, new.unseen) = (of.written, of.unseen);
                new.is_a_later_case = of.is_a_later_case;
            }
            if is_a_bracket {
                open.push(new);
                todo.push(None);
                let parts = parts.into_iter().rev();
                todo.extend(parts.map(|part| Some((part, around))));
            }
        }
        out.with_values_behind(self.tops.len())
    }
}
