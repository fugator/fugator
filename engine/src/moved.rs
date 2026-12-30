//! How a hint for a swap is written (`69-swap`): `(Moved [old] [new])` names a place of the version before and one of
//! the version it stands in (SWAP-35). Such a place begins with the name of an island or of a `defop` (SWAP-38), and
//! its segments follow: names, branches and keys of elements (SWAP-39 to SWAP-42).

use crate::leaf::{self, Kind};
use crate::read::Tree;

/// A branch around a place: an argument of an `if` or a `when` by its number, or a case of a `match` or an `xfade`, or a
/// group of a `states`, which is named like one (STATES-28); where its pattern does not name one case alone, the whole
/// pattern (SWAP-21).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Branch {
    Argument(usize),
    Case(String),
}

/// The key of an element as a place writes it (SWAP-42).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Key {
    Text(String),
    /// An `Int` or a `Float`, each of which it holds exactly.
    Number(f64),
}

/// A segment of a place behind its first name.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Segment<'t> {
    /// A name, of a binding or at the head of a call or a form (SWAP-39), and a number behind it where it is written
    /// (SWAP-40).
    Name(&'t str, Option<usize>),
    /// SWAP-41.
    Branch(Branch),
    /// The element of a `for-each` with one key (SWAP-42).
    Key(Key),
}

/// A place as a hint names it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Named<'t> {
    pub(crate) start: &'t str,
    pub(crate) segments: Vec<Segment<'t>>,
}

/// The head of a hint.
pub(crate) const MOVED: &str = "Moved";

/// Whether a form on the top level is a hint.
pub(crate) fn is_one(tree: &Tree<'_>, top: usize) -> bool {
    tree.head(top) == Some(MOVED)
}

/// The hint at which a swap stops, where that is clear: the first that names a whole island, or the only one.
pub(crate) fn at_which_it_stops(tree: &Tree<'_>) -> Option<usize> {
    let tops = tree.tops();
    let hints: Vec<usize> = (tops.iter().copied())
        .filter(|&top| is_one(tree, top))
        .collect();
    let is_an_island = |name: &str| {
        let mut islands = (tops.iter()).filter(|&&top| tree.head(top) == Some("defisland"));
        name == "main" || islands.any(|&top| tree.name(tree.children(top)[1]) == Some(name))
    };
    let names_a_whole_one = |&place: &usize| {
        named(tree, place).is_some_and(|of| of.segments.is_empty() && is_an_island(of.start))
    };
    let of_an_island = hints
        .iter()
        .find(|&&hint| tree.children(hint)[1..].iter().any(names_a_whole_one));
    match (of_an_island, &hints[..]) {
        (Some(&hint), _) | (None, &[hint]) => Some(hint),
        _ => None,
    }
}

/// What a place names; none where it is not written as one.
pub(crate) fn named<'t>(tree: &Tree<'t>, node: usize) -> Option<Named<'t>> {
    let (&start, segments) = tree.square(node)?.split_first()?;
    let segments = segments.iter().map(|&node| segment(tree, node));
    Some(Named {
        start: tree.name(start)?,
        segments: segments.collect::<Option<_>>()?,
    })
}

fn segment<'t>(tree: &Tree<'t>, node: usize) -> Option<Segment<'t>> {
    if let Some(name) = tree.name(node) {
        return Some(Segment::Name(name, None));
    }
    if tree.is_blank(node) {
        return Some(Segment::Branch(Branch::Case("_".to_string())));
    }
    let (&head, rest) = tree.call_of(node)?.split_first()?;
    let head = tree.name(head)?;
    match (head, rest) {
        ("then", []) => return Some(Segment::Branch(Branch::Argument(2))),
        ("else", []) => return Some(Segment::Branch(Branch::Argument(3))),
        ("key", &[key]) => return self::key(tree.leaf(key)?).map(Segment::Key),
        ("key", _) => return None,
        _ => {}
    }
    if leaf::begins_with_a_capital(head) && !holds_a_literal(tree, rest) {
        // A case, as the swap names its branch (SWAP-21).
        let case = match rest {
            [] => head.to_string(),
            _ => tree.text(node),
        };
        return Some(Segment::Branch(Branch::Case(case)));
    }
    match *rest {
        [number] => Some(Segment::Name(head, Some(count(tree.leaf(number)?)?))),
        _ => None,
    }
}

fn key(text: &str) -> Option<Key> {
    match leaf::kind(text) {
        Kind::String => Some(Key::Text(leaf::string_of(text))),
        Kind::Number if text.contains('.') => {
            let number: f32 = text.parse().ok()?;
            Some(Key::Number(number.into()))
        }
        Kind::Number => text.parse().ok().map(Key::Number),
        _ => None,
    }
}

/// Whether something among these parts of a pattern is neither a case nor a name nor `_`: no pattern holds one
/// (MATCH-01).
fn holds_a_literal(tree: &Tree<'_>, parts: &[usize]) -> bool {
    let mut todo = parts.to_vec();
    while let Some(node) = todo.pop() {
        match tree.call_of(node) {
            Some([head, inner @ ..]) if tree.leaf(*head).is_some() => todo.extend(inner),
            _ if tree.name(node).is_some() || tree.is_blank(node) => {}
            _ => return true,
        }
    }
    false
}

/// The number in a segment, an `Int` from 1 on; one that is larger than any count names nothing.
fn count(text: &str) -> Option<usize> {
    let is_whole = leaf::kind(text) == Kind::Number && !text.contains(['-', '.']);
    let number = is_whole.then(|| text.parse().unwrap_or(usize::MAX))?;
    (number > 0).then_some(number)
}
