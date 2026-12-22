//! The parts of Fuga that the engine cannot compute yet, as reasons to stop: one for each issue
//! that is cut, and beyond those one for each chapter of `docs/spec/`.
//!
//! The engine meets parts in the order of reading: the first node of the tree whose part it lacks
//! names the reason. The parts it has are the leaves that are values and the calls of the eight
//! operators.

use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::read::{Bracket, Item, Node, Tree};

/// A bracket without a name at its head, such as `()` or `(1 2)` (box `values` of
/// `20-expressions`).
const HEADLESS: &str = "call without a name";
pub(crate) const NAMES: &str = "names and let";
pub(crate) const TICK: &str = "tick, prev and if";
const RESETS: &str = "reset-when, every-when and entered?";
const DEFINITIONS: &str = "fn and defop";
const COLLECTIONS: &str = "collections";
const STORED: &str = "stored";
/// A block with lines `;; ===`: versions of a program and their runs (ADR-0076).
pub(crate) const VERSIONS: &str = "versions";
pub(crate) const MODULES: &str = "modules";
pub(crate) const SOURCES: &str = "sources";
/// What only the library knows.
pub(crate) const LIBRARY: &str = "library";

/// The part a name brings at the head of a call.
fn of_head(head: &str) -> &'static str {
    match head {
        "if" | "prev" => TICK,
        "reset-when" | "every-when" | "every" | "pulse-every" | "entered?" => RESETS,
        "fn" | "defop" | "|>" => DEFINITIONS,
        "for-each" => "for-each",
        "defrecord" | "defenum" | "with" => "records",
        "match" => "match",
        "definterface" | "instance" | "derive" => "interfaces",
        "defisland" | "tick-rate" => "islands",
        "port" | "control" | "Control" => "ports",
        "send" | "emit" | "nothing" | "when" | "output" => "effects",
        "xfade" | "lerp" | "retain" => "transitions",
        "list" | "range" | "bounded" | "pool" | "count" | "append" | "filter" | "iterate"
        | "fold" | "iterate-until" | "iterate-all" | "any" | "all" | "sum" | "mean" | "min-of"
        | "max-of" => COLLECTIONS,
        "Stored" | "stored" | "Save" => STORED,
        "readback" => "gpu",
        "generate" | "size-of" | "rel" | "vox" | "select" | "texel" | "sample" => "rasters",
        "Keep" | "Moved" => "swap",
        "module" | "use" => MODULES,
        "Pen" | "Trigger" | "fired?" => SOURCES,
        "or" | "and" | ">" | ">=" | "<=" | "min" | "max" | "clamp" | "abs" | "fract" | "round"
        | "ceil" | "floor" | "sqrt" | "int" | "round-int" | "ceil-int" | "floor-int" | "float"
        | "mix" | "rgb" | "rgba" | "vec2" | "vec3" | "ivec2" | "ivec3" | "dot" | "length"
        | "distance" | "normalize" | "Some" | "None" | "or-else" | "first" | "last"
        | "remove-where" | "update-where" | "flatten" | "take" | "take-last" | "drop-last"
        | "find" | "find-last" | "is" | "merge" => LIBRARY,
        "seconds" | "cycle" | "now" | "tick-dt" => "time",
        "new-id" | "id-of" | "event-id" | "hash" | "hash-float" | "random" | "random2"
        | "random3" => "identity",
        "camera" => "camera",
        "curve" | "over" | "mesh" | "draw" | "draw-strokes" | "fit-curve" => "draw",
        // `let`, `do` and every other name: what it means is a matter of names first.
        _ => NAMES,
    }
}

/// The part the engine lacks to compute one node; none for a node it has.
fn of_node(node: &Node<'_>, tree: &Tree<'_>) -> Option<&'static str> {
    match &node.item {
        Item::Leaf(text) => match leaf::kind(text) {
            Kind::Name | Kind::FieldPath | Kind::Blank => Some(NAMES),
            _ => None,
        },
        Item::Seq {
            bracket: Bracket::Square,
            ..
        } => Some(COLLECTIONS),
        Item::Seq {
            bracket: Bracket::Curly,
            ..
        } => Some("maps"),
        Item::Seq {
            bracket: Bracket::Round,
            children,
        } => match children.first().map(|&k| &tree.nodes()[k].item) {
            Some(Item::Leaf(head)) => match leaf::kind(head) {
                Kind::Name if Op::of(head).is_some() => None,
                Kind::Name => Some(of_head(head)),
                Kind::FieldPath => Some(NAMES),
                _ => Some(HEADLESS),
            },
            _ => Some(HEADLESS),
        },
    }
}

/// The reason to stop at a program the engine has read: the part of the first node, in reading
/// order, that it lacks; none where it has them all. A program with no node has an empty `main`
/// (TICK-04), which only the tick brings.
pub(crate) fn lacked(tree: &Tree<'_>) -> Option<&'static str> {
    if tree.nodes().is_empty() {
        return Some(TICK);
    }
    // The names at the heads of the calls the engine has are no expressions of their own.
    let mut heads = vec![false; tree.nodes().len()];
    for (id, node) in tree.nodes().iter().enumerate() {
        if heads[id] {
            continue;
        }
        if let Some(part) = of_node(node, tree) {
            return Some(part);
        }
        if let Item::Seq { children, .. } = &node.item
            && let Some(&head) = children.first()
        {
            heads[head] = true;
        }
    }
    None
}
