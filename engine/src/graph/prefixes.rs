//! What the text calls by a prefix, as `m/Timeline` behind `(use media :as m)` (MOD-22): the graph knows the words of the
//! library as they are called without one.

use std::collections::HashSet;

use crate::block::is_stage;
use crate::meaning::{Meaning, Meanings};
use crate::module::{Marks, of_the_library_in};
use crate::read::{self, Tree};

/// Where in a block a word with a prefix means one of the library, in each version for itself.
pub(super) fn of(text: &str) -> HashSet<usize> {
    let mut out = HashSet::new();
    let mut version = |from: usize, to: usize| {
        let text = super::build::alone(text, from..to);
        // What cannot be read is no graph either.
        if let Ok(tree) = read::read(&text) {
            out.extend(of_the_library_in(&text, &tree));
        }
    };
    if !text.contains(":as") {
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

/// The same tree with the words at these places without their prefix. One stays as it is where a `let`, a parameter or a
/// pattern binds the same name, so that nobody takes it for that.
pub(super) fn without<'t>(tree: &Tree<'t>, places: &HashSet<usize>) -> Tree<'t> {
    let meanings = Meanings::of(tree);
    let bare = |node: usize| {
        let word = tree.leaf(node)?;
        let is_one = places.contains(&tree.nodes()[node].range().start);
        let (_, name) = word.split_once('/').filter(|_| is_one)?;
        let is_free = meanings.means(node) == Meaning::Free
            && meanings.seen_from(node, name, false) == Meaning::Free;
        is_free.then_some(name)
    };
    tree.of_these(tree.tops(), |node| (bare(node), Marks::default()))
}
