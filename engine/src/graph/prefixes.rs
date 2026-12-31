//! What a `use` brings into a module. What the text calls by a prefix, as `m/Timeline` behind `(use media :as m)` (MOD-22),
//! the graph knows as it is called without one. And what comes from another module of the program is nothing of the library,
//! also where it is called so (MOD-11).

use std::collections::HashSet;

use crate::block::is_stage;
use crate::meaning::{Meaning, Meanings};
use crate::module::{Brought, Marks, brought_in};
use crate::read::{self, Tree};

/// Where in a block a word means what a `use` brings, in each version for itself.
pub(super) fn of(text: &str) -> Brought {
    let mut out = Brought::default();
    let mut version = |from: usize, to: usize| {
        let text = super::build::alone(text, from..to);
        // What cannot be read is no graph either.
        if let Ok(tree) = read::read(&text) {
            brought_in(&text, &tree, &mut out);
        }
    };
    if !text.contains("use") {
        return out;
    }
    let (mut from, mut at) = (0, 0);
    for line in text.split_inclusive('\n') {
        if is_stage(line) {
            version(from, at);
            from = at + line.len();
        }
        at += line.len();
    }
    version(from, at);
    out
}

/// The same tree with the words at these places without their prefix. Where a `let`, a parameter or a pattern binds one with
/// it, which none may (MOD-24), it stays as it is and stands for nothing of the library.
pub(super) fn without<'t>(tree: &Tree<'t>, places: &mut HashSet<usize>) -> Tree<'t> {
    let meanings = Meanings::of(tree);
    for node in (0..tree.size()).filter(|&node| tree.leaf(node).is_some()) {
        let place = tree.nodes()[node].range().start;
        if places.contains(&place) && meanings.means(node) != Meaning::Free {
            places.remove(&place);
        }
    }
    let bare = |node: usize| {
        let word = tree.leaf(node)?;
        let is_one = places.contains(&tree.nodes()[node].range().start);
        let (_, name) = word.split_once('/').filter(|_| is_one)?;
        Some(name)
    };
    tree.of_these(tree.tops(), |node| (bare(node), Marks::default()))
}
