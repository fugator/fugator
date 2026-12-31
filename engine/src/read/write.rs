//! A tree written out anew, where some of its brackets stand for others: a pair that is taken apart ([`super::apart`])
//! and the rewrites ([`super::rewrite`]), and where the `fn` of a clip stands beside each form that reads its track.

use super::{Bracket, Item, Tree};

/// A node of the tree that is written out.
pub(super) enum Part<'a, S = ()> {
    /// One of the text, with what stands in it.
    Old(usize),
    /// A bracket of the text, with this in it.
    Within(usize, Vec<Part<'a, S>>),
    /// A leaf that comes in for this node.
    Word(&'a str, usize),
    /// A bracket that comes in for this node.
    New(Bracket, usize, Vec<Part<'a, S>>),
    /// The `if` with these parts that comes in for this case of a `cond`, a later one.
    LaterCase(usize, Vec<Part<'a, S>>),
    /// A form of the text that reads a track, and the number and the `fn` of each of its clips, with what is beside that.
    Reader(usize, Vec<(usize, usize, S)>),
    /// The `fn` of the clip of this number.
    Clip(usize, usize, S),
}

impl<'a> Tree<'a> {
    /// The tree in which each node of the text is what `stands_for` says, or itself where that is nothing. What it
    /// gets and gives beside the node holds for all that stands in it.
    pub(super) fn written_out<'b, S: Copy>(
        &self,
        around: S,
        mut stands_for: impl FnMut(usize, S) -> Option<(Part<'b, S>, S)>,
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
        let mut todo: Vec<Option<(Part<'b, S>, S)>> =
            tops.map(|&top| Some((Part::Old(top), around))).collect();
        while let Some(next) = todo.pop() {
            let Some((mut part, mut around)) = next else {
                open.pop();
                continue;
            };
            let mut number = None;
            if let Part::Clip(clip, node, beside) = part {
                (part, around, number) = (Part::Old(node), beside, Some(clip));
            }
            if let Part::Old(node) = part
                && let Some(other) = stands_for(node, around)
            {
                (part, around) = other;
            }
            let is_old = matches!(part, Part::Old(_) | Part::Within(..) | Part::Reader(..));
            let is_a_later_case = matches!(part, Part::LaterCase(..));
            let empty = |bracket| Item::Seq {
                bracket,
                children: Vec::new(),
            };
            let old = |node: usize| match self.nodes[node].item {
                Item::Leaf(text) => Item::Leaf(text),
                Item::Seq { bracket, .. } => empty(bracket),
            };
            let parts_of = |node: usize| self.children(node).iter().map(|&k| Part::Old(k));
            let mut clips = None;
            let (node, item, parts) = match part {
                Part::Word(word, node) => (node, Item::Leaf(word), Vec::new()),
                Part::New(bracket, node, parts) => (node, empty(bracket), parts),
                Part::LaterCase(node, parts) => (node, empty(Bracket::Round), parts),
                Part::Within(node, parts) => (node, old(node), parts),
                Part::Reader(node, of) => {
                    clips = Some(of);
                    (node, old(node), parts_of(node).collect())
                }
                Part::Old(node) => {
                    let of = self.clips(node).map(|of| of.iter());
                    clips = of.map(|of| {
                        of.map(|&(clip, function)| (clip, function, around))
                            .collect()
                    });
                    (node, old(node), parts_of(node).collect::<Vec<_>>())
                }
                Part::Clip(..) => unreachable!("it is one of the text by now"),
            };
            let is_a_bracket = matches!(item, Item::Seq { .. });
            let of = &self.nodes[node];
            let new = out.add_either(&open, number, (of.line, of.from), item);
            out.nodes[new].is_a_later_case = is_a_later_case;
            if is_old {
                let new = &mut out.nodes[new];
                (new.written, new.marks) = (of.written, of.marks);
                new.is_a_later_case = of.is_a_later_case;
            }
            if is_a_bracket {
                open.push(new);
                todo.push(None);
                if let Some(clips) = clips {
                    out.clips.insert(new, Vec::new());
                    let clips = clips.into_iter().rev();
                    todo.extend(
                        clips.map(|(clip, node, of)| Some((Part::Clip(clip, node, of), of))),
                    );
                }
                let parts = parts.into_iter().rev();
                todo.extend(parts.map(|part| Some((part, around))));
            }
        }
        out.with_values_behind(self.tops.len())
    }
}
