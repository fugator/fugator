//! The two ends of a line read the same (READ-16, READ-19). The programs the comparison with the
//! model reads hardly ever end a line with U+000D and U+000A, so the relation is checked here
//! (AGENTS.md rule 30).

use fugator::read::{Item, Tree, read};

/// Texts of several lines, with leaves, brackets, strings and comments at their ends.
const TEXTS: &[&str] = &[
    "\n",
    "a\nb",
    "(a\n b)\n",
    "; one\n(a ; two\n [b\n\n c])\n; three",
    "\"a\" \"b\"\n\"c\"\n",
    "{\n}\n\n(\n)",
];

/// What stands in a tree: the line, the place and the text or the bracket of each node.
fn nodes(tree: &Tree<'_>) -> Vec<(u32, Vec<usize>, String)> {
    tree.nodes()
        .iter()
        .enumerate()
        .map(|(k, node)| {
            let item = match &node.item {
                Item::Leaf(text) => text.to_string(),
                Item::Seq { bracket, .. } => format!("{bracket:?}"),
            };
            (node.line, tree.place(k), item)
        })
        .collect()
}

/// READ-16, READ-19: a text whose lines end in U+000D and U+000A reads to the same nodes in the same
/// lines as with U+000A alone.
#[test]
fn both_ends_of_a_line_read_the_same() {
    for text in TEXTS {
        let windows = text.replace('\n', "\r\n");
        let (one, other) = (read(text).unwrap(), read(&windows).unwrap());
        assert_eq!(nodes(&one), nodes(&other), "{text:?}");
    }
}
