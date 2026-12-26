//! What the text calls by a prefix, as `m/Timeline` behind `(use media :as m)` (MOD-22): the graph knows the words of the
//! library as they are called without one.

use std::collections::{HashMap, HashSet};

use crate::meaning::{Meanings, Slot};
use crate::module::lies_in_the_library;
use crate::read::Tree;

/// The same tree with the words of the library without their prefix, each at its place in the text. One stays as it is where
/// the text gives the same name to something of its own, so that nobody takes it for that.
pub(super) fn without<'t>(tree: &Tree<'t>) -> Tree<'t> {
    let mut modules: HashMap<&str, (&str, Option<HashSet<&str>>)> = HashMap::new();
    for &top in tree
        .tops()
        .iter()
        .filter(|&&top| tree.head(top) == Some("use"))
    {
        let words = tree.call_of(top).unwrap_or(&[]);
        let behind = |keyword: &str| {
            let at = words
                .iter()
                .position(|&of| tree.leaf(of) == Some(keyword))?;
            words.get(at + 1).copied()
        };
        let module = words.get(1).and_then(|&of| tree.leaf(of));
        let prefix = behind(":as").and_then(|of| tree.leaf(of));
        if let (Some(module), Some(prefix)) = (module, prefix) {
            // MOD-53: behind `:only` stand all that it brings.
            let only = behind(":only").map(|of| {
                let names = tree.children(of).iter();
                names.filter_map(|&name| tree.leaf(name)).collect()
            });
            modules.insert(prefix, (module, only));
        }
    }
    let bare = |node: usize| {
        let (prefix, name) = tree.leaf(node)?.split_once('/')?;
        let (module, only) = modules.get(prefix)?;
        let is_there = only.as_ref().is_none_or(|only| only.contains(name));
        (is_there && lies_in_the_library(module, name)).then_some(name)
    };
    let own = match modules.is_empty() {
        true => HashSet::new(),
        false => own(tree),
    };
    tree.of_these(tree.tops(), |node| {
        (bare(node).filter(|name| !own.contains(name)), None)
    })
}

/// The names that the text gives itself: in a `let`, as a parameter, in a pattern, and in its definitions and declarations
/// with their cases.
fn own<'t>(tree: &Tree<'t>) -> HashSet<&'t str> {
    let meanings = Meanings::of(tree);
    let nodes = 0..tree.nodes().len();
    let binders = nodes.filter(|&node| meanings.slot(node) == Slot::Binder);
    let forms = tree.tops().iter();
    let forms =
        forms.filter(|&&top| meanings.slot(top) == Slot::Form && tree.head(top) != Some("use"));
    let named = forms.flat_map(|&top| tree.children(top).get(1..).unwrap_or(&[]));
    let named = named.filter(|&&of| tree.bracket(of).is_none());
    let cases = tree.tops().iter();
    let cases = cases.filter(|&&top| tree.head(top) == Some("defenum"));
    let cases = cases.flat_map(|&top| tree.children(top));
    let cases = cases.filter_map(|&case| tree.call_of(case)?.first());
    let all = binders.chain(named.copied()).chain(cases.copied());
    all.filter_map(|node| tree.leaf(node)).collect()
}
