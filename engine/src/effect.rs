//! Effects (`62-effects`): what the scope, the checker and the tick share of `send`, `emit`,
//! `output`, `(nothing)` and `when`.
//!
//! The effects of a tick come in the order EFFECT-14 and EFFECT-15 name (`compute/effect.rs`).

use crate::medium::Fit;
use crate::read::{Bracket, Item, Tree};

/// The box of the model at a form of which no rule names the arguments (`20-expressions`).
pub(crate) const SIGNATURES: &str = "signatures";

/// The targets that the show brings (EFFECT-07, PORT-13).
pub(crate) const BUILT_IN: [&str; 2] = ["show", "system"];

/// The box of the model at what `show` and `system` take as a message.
pub(crate) const TARGETS: &str = "builtin-targets";

/// What the target of a `send`, an `output` or a `Save` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Goal {
    /// An output of `main` (PORT-32): this one of [`Outside::outputs`](crate::port::Outside).
    Main(usize),
    /// An output of the island in whose body the `send` stands (PORT-13).
    Own(usize),
    /// What an `output` gives something to (PORT-47, DEVICE-62): this one of
    /// [`Outside::sinks`](crate::port::Outside).
    Shown(usize),
    /// A device that takes messages (PORT-13, PORT-48): this one of the same.
    Told(usize),
    /// A `Stored` (STORE-01): this one of [`Declarations::all`](crate::stored::Declarations).
    Stored(usize),
    /// None that the program has, or one that the engine does not know.
    None,
}

/// The name at the head of a round bracket.
pub(crate) fn head_of<'a>(tree: &Tree<'a>, node: usize) -> Option<&'a str> {
    match &tree.nodes()[node].item {
        Item::Seq {
            bracket: Bracket::Round,
            children,
        } => match tree.nodes()[*children.first()?].item {
            Item::Leaf(text) => Some(text),
            Item::Seq { .. } => None,
        },
        _ => None,
    }
}

/// How a picture lies on its output, as it stands behind the value of an `output` (RASTER-27); none where nothing or
/// something else does.
pub(crate) fn fit_of(tree: &Tree<'_>, output: usize) -> Option<Fit> {
    match *tree.children(output) {
        [_, _, _, word, how] if tree.leaf(word) == Some(":fit") => Fit::of(tree.leaf(how)?),
        _ => None,
    }
}

/// The name of the target of a `send`, an `output` or a `Save`.
pub(crate) fn target_of<'a>(tree: &Tree<'a>, act: usize) -> Option<&'a str> {
    let place = match head_of(tree, act) {
        Some("Save" | "output") => 1,
        _ => 3,
    };
    tree.leaf(*tree.children(act).get(place)?)
}
