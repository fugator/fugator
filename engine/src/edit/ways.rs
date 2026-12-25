//! Which expression of the old text is which of the new one, where its place does not say it.

use std::collections::HashMap;
use std::ops::Range;

use super::Moved;
use super::draft::{Draft, Drawn};
use crate::meaning::{Meaning, Meanings, Slot};

/// The tree of a text with what its nodes are, by where they stand.
struct Side<'m, 't, 'a> {
    of: &'m Meanings<'t, 'a>,
    /// The brackets, by where they begin.
    at: HashMap<usize, usize>,
}

impl<'m, 't, 'a> Side<'m, 't, 'a> {
    fn new(of: &'m Meanings<'t, 'a>) -> Self {
        let tree = of.tree();
        let brackets = (0..tree.size()).filter(|&node| tree.leaf(node).is_none());
        let at = brackets.map(|node| (tree.nodes()[node].range().start, node));
        Side {
            of,
            at: at.collect(),
        }
    }

    fn range(&self, node: usize) -> Range<usize> {
        self.of.tree().nodes()[node].range()
    }

    fn text(&self, node: usize) -> String {
        self.of.tree().text(node)
    }

    /// The calls and forms in a node, itself among them, in reading order.
    fn calls(&self, node: usize) -> Vec<usize> {
        let tree = self.of.tree();
        let is_one = |&k: &usize| tree.call_of(k).is_some() && self.of.is_an_expression(k);
        (node..tree.end(node)).filter(is_one).collect()
    }

    /// The names that are bound in a node, in reading order.
    fn binders(&self, node: usize) -> Vec<&'a str> {
        let tree = self.of.tree();
        let within = (node..tree.end(node)).filter(|&k| self.of.slot(k) == Slot::Binder);
        within.filter_map(|k| tree.leaf(k)).collect()
    }

    /// The form on the top level a node stands in.
    fn top(&self, mut node: usize) -> usize {
        while let Some(around) = self.of.tree().around(node) {
            node = around;
        }
        node
    }
}

/// The pairs of a change. An expression is left out where all around it stands as before, and
/// nothing beside it in its binding could be taken for it.
pub(super) fn moved(draft: &Draft<'_, '_>, drawn: &Drawn, now: &Meanings<'_, '_>) -> Vec<Moved> {
    let walk = Walk {
        draft,
        drawn,
        old: Side::new(draft.meanings),
        new: Side::new(now),
    };
    // What stood on the top level can stand in a `let` now.
    let stays = |top: usize| {
        let image = walk.image(top, false);
        image.is_none_or(|image| now.tree().around(image).is_none())
    };
    let tops = draft.tree.tops().iter();
    let tops = tops.map(|&top| (top, stays(top))).collect();
    let mut out = walk.pairs(tops, None);
    if let Some(call) = draft.dissolved
        && let Meaning::Bound(name) = draft.meanings.means(draft.tree.children(call)[0])
        && let Some(definition) = draft.tree.around(name)
    {
        out.extend(walk.pairs(vec![(definition, false)], Some(call)));
    }
    out
}

struct Walk<'w, 't, 'a, 'n> {
    draft: &'w Draft<'t, 'a>,
    drawn: &'w Drawn,
    old: Side<'w, 't, 'a>,
    new: Side<'w, 'n, 'n>,
}

impl Walk<'_, '_, '_, '_> {
    /// The bracket of the new text that is this one of the old: both of its signs are those of it.
    fn image(&self, node: usize, copied: bool) -> Option<usize> {
        let range = self.old.range(node);
        let start = self.drawn.image(range.start, copied)?;
        let end = self.drawn.image(range.end - 1, copied)? + 1;
        let image = *self.new.at.get(&start)?;
        (self.new.range(image).end == end).then_some(image)
    }

    /// The pairs in these nodes of the old text, of each whether all around it stands as before.
    /// In what a call copies out of its definition, the way in the old text begins with the call.
    fn pairs(&self, mut todo: Vec<(usize, bool)>, call: Option<usize>) -> Vec<Moved> {
        let tree = self.draft.tree;
        let mut out = Vec::new();
        todo.reverse();
        while let Some((node, home)) = todo.pop() {
            if tree.leaf(node).is_some() {
                continue;
            }
            let children = tree.children(node);
            let image = self.image(node, call.is_some());
            let stays = match image {
                Some(image) if home => match self.stay(node, image) {
                    Some(stays) => stays,
                    None => continue,
                },
                Some(image)
                    if self.old.of.is_an_expression(node) && tree.call_of(node).is_some() =>
                {
                    out.push(self.pair(node, image, call));
                    if self.old.text(node) == self.new.text(image) {
                        continue;
                    }
                    Vec::new()
                }
                _ => Vec::new(),
            };
            let children = children.iter().rev();
            todo.extend(children.map(|&child| (child, stays.contains(&child))));
        }
        out
    }

    /// Of a node around which all stands as before, the children of which the same can be said;
    /// none where nothing in it is to be named.
    fn stay(&self, node: usize, image: usize) -> Option<Vec<usize>> {
        let (tree, new) = (self.draft.tree, self.new.of.tree());
        if self.old.text(node) == self.new.text(image) {
            return None;
        }
        let (children, images) = (tree.children(node), new.children(image));
        let same = |a: usize, b: usize| match tree.leaf(a) {
            Some(text) => new.leaf(b) == Some(text),
            None => self.image(a, false) == Some(b),
        };
        let slot = self.old.of.slot(node);
        let names = matches!(
            self.old.of.form(node),
            Some("let" | "do" | "for-each" | "fn" | "defop" | "defisland" | "instance")
        );
        let in_a_vector = slot == Slot::Part
            && tree
                .around(node)
                .is_some_and(|form| self.old.of.form(form) == Some("let"));
        if in_a_vector {
            // The place of a binding is its name, or both where they take a pair apart.
            let ((pairs, _), (others, _)) = (children.as_chunks(), images.as_chunks());
            let stays = pairs.iter().filter(|&&[name, value]| {
                let mut others = others.iter();
                let other = others.find(|&&[other, _]| self.new.text(other) == self.old.text(name));
                other.is_some_and(|&[_, other]| same(value, other))
            });
            return Some(stays.map(|&[_, value]| value).collect());
        }
        if names || slot == Slot::Part || slot == Slot::Form {
            // The expressions of a body are counted from its end: what is new stands before.
            let bodies = |&&child: &&usize| {
                let from_the_end = children.len() - tree.number(child);
                let other = images.len().checked_sub(from_the_end).map(|k| images[k]);
                let same_number = images.get(tree.number(child)).copied();
                [other, same_number]
                    .into_iter()
                    .flatten()
                    .any(|b| same(child, b))
            };
            return Some(children.iter().filter(bodies).copied().collect());
        }
        let (calls, others) = (self.old.calls(node), self.new.calls(image));
        // A definition with another name gives its calls another place.
        let called_anew = |b: usize| self.drawn.is_new(self.new.range(new.children(b)[0]).start);
        let each = |(&a, &b): (&usize, &usize)| self.image(a, false) == Some(b) && !called_anew(b);
        let same_calls = calls.len() == others.len() && calls.iter().zip(&others).all(each);
        if same_calls && self.old.binders(node) == self.new.binders(image) {
            return None;
        }
        Some(Vec::new())
    }

    fn pair(&self, node: usize, image: usize, call: Option<usize>) -> Moved {
        let mut from: Vec<_> = call.iter().map(|&call| self.old.range(call)).collect();
        from.push(self.old.range(node));
        let mut to = Vec::new();
        // What was put into a definition of its own is reached through the one call of it.
        let top = self.new.top(image);
        let tree = self.new.of.tree();
        if let Some(&name) = tree.children(top).get(1)
            && tree.head(top) == Some("defop")
            && self.drawn.is_new(self.new.range(name).start)
            && self.image(self.old.top(node), false) != Some(top)
        {
            let reads = |&k: &usize| {
                self.new.of.slot(k) == Slot::Head && self.new.of.means(k) == Meaning::Bound(name)
            };
            let reader = (0..tree.size()).find(reads);
            to.extend(
                reader
                    .and_then(|k| tree.around(k))
                    .map(|k| self.new.range(k)),
            );
        }
        to.push(self.new.range(image));
        Moved { from, to }
    }
}
