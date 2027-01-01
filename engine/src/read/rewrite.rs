//! What the heads of rewrites stand for that the reader writes out itself: `prev` with `:reset` (PREV-15),
//! `hold-when` (REWRITE-03), `cond` (COND-04) and `try` (FAIL-22, FAIL-23). Places and findings are then those of the
//! tree that is written out (REWRITE-02, COND-07).

use std::collections::{HashMap, HashSet};

use super::cond::Cond;
use super::write;
use super::{Bracket, Tree};

/// How many nodes the rewrites of a program may write. A start value stands twice in what `:reset` stands for, so
/// each one in the start value of another doubles it.
const MOST_WRITTEN: usize = 1 << 20;

/// A form that reads a track of a `Timeline` with clips that compute (LINE-40).
#[derive(Clone, Debug)]
pub(crate) struct Clips {
    /// The node of the track.
    pub(crate) track: usize,
    /// The number of each such clip and its `fn`.
    pub(crate) functions: Vec<(usize, usize)>,
}

/// What stands around a node of the tree that is written out.
#[derive(Clone, Copy, Default)]
struct Around {
    /// How many `hold-when`, and `try` with `:hold`.
    holds: usize,
    /// The place of the innermost track in whose `fn` it stands, among those met so far, counted from 1.
    track: usize,
}

type Part<'a> = write::Part<'a, Around>;

/// What the name of a cell of a `hold-when` ends with, and what those that a `try` binds end with. No text has such a
/// name, as a space is in it (READ-01).
const HELD: &str = " of hold-when";
const TRIED: &str = " of try";

/// The name that a `try` binds to the value of what it tries.
const VALUE: &str = "value of try";

/// The names of the cells of the `hold-when` and the `try` with `:hold` in a text.
#[derive(Debug, Default)]
pub(crate) struct Cells {
    held: String,
    tried: String,
}

impl Cells {
    /// Those of this text, each kind the ends of one word: `v of hold-when` for one that stands in no other, with one
    /// letter more in front for each `hold-when` and each `try` with `:hold` that it stands in, so that none hides
    /// another.
    pub(crate) fn of(text: &str) -> Cells {
        let count = text.matches("hold-when").count() + text.matches(":hold").count();
        let names = |end| match count {
            0 => String::new(),
            count => "v".repeat(count) + end,
        };
        Cells {
            held: names(HELD),
            tried: names(TRIED),
        }
    }

    /// The name of the cell of one that this depth says among those that stand in each other.
    fn name(&self, of_a_hold: bool, depth: usize) -> &str {
        let (names, end) = match of_a_hold {
            true => (&self.held, HELD),
            false => (&self.tried, TRIED),
        };
        &names[names.len() - end.len() - depth..]
    }
}

/// Whether this is a name that a `hold-when` or a `try` binds.
pub(crate) fn is_of_a_hold(name: &str) -> bool {
    name.ends_with(HELD) || name.ends_with(TRIED)
}

/// Whether this is a name that a `try` binds.
pub(crate) fn is_of_a_try(name: &str) -> bool {
    name.ends_with(TRIED)
}

impl<'a> Tree<'a> {
    /// The tree with what each of these rewrites stands for in its place, with these names for their cells, and with the
    /// `fn` of each clip beside the forms that read its track (LINE-41), but for one that reads the track in which it stands
    /// itself (LINE-53). None where they write more than [`MOST_WRITTEN`] nodes.
    pub(crate) fn rewritten(
        &self,
        rewrites: &HashSet<usize>,
        clips: &HashMap<usize, Clips>,
        names: &'a Cells,
    ) -> Option<Tree<'a>> {
        if self.size_rewritten(rewrites) > self.size().saturating_add(MOST_WRITTEN) {
            return None;
        }
        // The tracks in whose `fn` something is written out, each with the place of the one around it.
        let mut tracks: Vec<(usize, usize)> = Vec::new();
        let mut beside = 0_usize;
        let tree = self.written_out(Around::default(), |node, around| {
            if let Some(of) = clips.get(&node) {
                let mut inside = around.track;
                while inside > 0 && tracks[inside - 1].0 != of.track {
                    inside = tracks[inside - 1].1;
                }
                let sizes = of.functions.iter().map(|of| self.end(of.1) - of.1);
                beside = beside.saturating_add(sizes.sum());
                if inside > 0 || beside > MOST_WRITTEN {
                    return Some((Part::Reader(node, Vec::new()), around));
                }
                tracks.push((of.track, around.track));
                let there = Around {
                    track: tracks.len(),
                    ..around
                };
                let functions = of.functions.iter().map(|&(clip, of)| (clip, of, there));
                return Some((Part::Reader(node, functions.collect()), around));
            }
            rewrites.contains(&node).then(|| {
                let holds = usize::from(self.is_a_hold(node) || self.tries_and_holds(node));
                let around = Around {
                    holds: around.holds + holds,
                    ..around
                };
                (self.stands_for(node, names, around.holds), around)
            })
        });
        (beside <= MOST_WRITTEN).then_some(tree)
    }

    /// Whether it is written as what another tree stands for: `(hold-when c k :init start)`, `(prev x start :reset c)`,
    /// `(cond (c k) … :else k)`, `(try e :else y)` or `(try e :hold start)`.
    pub(crate) fn is_a_rewrite(&self, node: usize) -> bool {
        if self.head(node) == Some("cond") {
            return self.cond(node).is_some();
        }
        if let Some(&[head, _, word, _]) = self.call_of(node) {
            return self.leaf(head) == Some("try")
                && matches!(self.leaf(word), Some(":else" | ":hold"));
        }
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

    /// Whether it is a `(try e :hold start)`, once it is one of the rewrites.
    fn tries_and_holds(&self, node: usize) -> bool {
        let word = self.children(node).get(2);
        self.head(node) == Some("try") && word.and_then(|&word| self.leaf(word)) == Some(":hold")
    }

    /// What a rewrite stands for, one that holds as the one that this depth says among those that stand in each other.
    fn stands_for(&self, node: usize, names: &'a Cells, depth: usize) -> Part<'a> {
        if self.head(node) == Some("try") {
            let holds = self.tries_and_holds(node);
            return self.attempt(node, holds.then(|| names.name(false, depth)));
        }
        if let Some(cond) = self.cond(node) {
            return self.staircase(node, &cond);
        }
        let &[head, first, second, _, last] = self.children(node) else {
            unreachable!("only what is written as its rule says is written out")
        };
        let call = |parts| Part::New(Bracket::Round, node, parts);
        let (word, old) = (|word| Part::Word(word, node), Part::Old);
        match self.is_a_hold(node) {
            true => {
                let name = names.name(true, depth);
                let before = call(vec![word("prev"), word(name), old(last)]);
                let value = call(vec![word("if"), old(first), old(second), before]);
                let binding = Part::New(Bracket::Square, node, vec![word(name), value]);
                call(vec![word("let"), binding, word(name)])
            }
            false => {
                let before = call(vec![old(head), old(first), old(second)]);
                call(vec![word("if"), old(last), old(second), before])
            }
        }
    }

    /// `(match (catch e) ((Ok v) v) ((Err _) y))` for `(try e :else y)` (FAIL-22); for `(try e :hold start)` with the
    /// `prev` of its value in the place of `y`, in the `let` that binds this value to this name (FAIL-23).
    fn attempt(&self, node: usize, name: Option<&'a str>) -> Part<'a> {
        let &[_, tried, _, last] = self.children(node) else {
            unreachable!("only what is written as its rule says is written out")
        };
        let call = |parts| Part::New(Bracket::Round, node, parts);
        let (word, old) = (|word| Part::Word(word, node), Part::Old);
        let otherwise = match name {
            Some(name) => call(vec![word("prev"), word(name), old(last)]),
            None => old(last),
        };
        let caught = call(vec![word("catch"), old(tried)]);
        let is_there = call(vec![word("Ok"), word(VALUE)]);
        let fails = call(vec![word("Err"), word("_")]);
        let branches = [
            call(vec![is_there, word(VALUE)]),
            call(vec![fails, otherwise]),
        ];
        let chosen = call(
            [word("match"), caught]
                .into_iter()
                .chain(branches)
                .collect(),
        );
        let Some(name) = name else {
            return chosen;
        };
        let binding = Part::New(Bracket::Square, node, vec![word(name), chosen]);
        call(vec![word("let"), binding, word(name)])
    }

    /// The `if` that a `cond` stands for, with one for each later case in the last branch of the one before (COND-04).
    /// Each stands in the line of its case, the first one in that of the `cond`.
    fn staircase(&self, node: usize, cond: &Cond) -> Part<'a> {
        let mut otherwise = Part::Old(cond.last);
        for (k, &case) in cond.cases.iter().enumerate().rev() {
            let &[condition, value] = self.children(case) else {
                unreachable!("a case is a pair")
            };
            let at = if k == 0 { node } else { case };
            let (condition, value) = (Part::Old(condition), Part::Old(value));
            let parts = vec![Part::Word("if", at), condition, value, otherwise];
            otherwise = match k {
                0 => Part::New(Bracket::Round, node, parts),
                _ => Part::LaterCase(case, parts),
            };
        }
        otherwise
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
                let children = self.children(node);
                let more = match self.head(node) {
                    Some("cond") => children.len(),
                    Some("hold-when") => 10,
                    Some("try") => 20,
                    _ => sizes[children[2]].saturating_add(10),
                };
                sizes[node] = sizes[node].saturating_add(more);
            }
        }
        let tops = self.tops.iter().chain(&self.values);
        tops.map(|&top| sizes[top]).fold(0, usize::saturating_add)
    }
}
