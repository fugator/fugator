//! The parts of Fuga that the engine cannot compute yet, as reasons to stop: one for each issue
//! that is cut, and beyond those one for each chapter of `docs/spec/`.
//!
//! The engine meets parts in the order of reading. Since it computes nothing yet, the first node of
//! the tree is the first whose part it lacks.

use crate::leaf::{self, Kind};
use crate::read::{Bracket, Item, Tree};

pub(crate) const VALUES: &str = "values and operators";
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

/// The part a name brings at the head of a call.
fn of_head(head: &str) -> &'static str {
    match head {
        "+" | "-" | "*" | "/" | "mod" | "<" | "=" | "not" => VALUES,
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
        | "find" | "find-last" | "is" | "merge" => "library",
        "seconds" | "cycle" | "now" | "tick-dt" => "time",
        "new-id" | "id-of" | "event-id" | "hash" | "hash-float" | "random" | "random2"
        | "random3" => "identity",
        "camera" => "camera",
        "curve" | "over" | "mesh" | "draw" | "draw-strokes" | "fit-curve" => "draw",
        // `let`, `do` and every other name: what it means is a matter of names first.
        _ => NAMES,
    }
}

/// The reason to stop at a program the engine has read: the part of its first node. A program with
/// no node has an empty `main` (TICK-04), which only the tick brings.
pub(crate) fn first(tree: &Tree<'_>) -> &'static str {
    let Some(node) = tree.nodes().first() else {
        return TICK;
    };
    match &node.item {
        Item::Leaf(text) => match leaf::kind(text) {
            Kind::Name | Kind::FieldPath | Kind::Blank => NAMES,
            _ => VALUES,
        },
        Item::Seq {
            bracket: Bracket::Square,
            ..
        } => COLLECTIONS,
        Item::Seq {
            bracket: Bracket::Curly,
            ..
        } => "maps",
        Item::Seq {
            bracket: Bracket::Round,
            children,
        } => match children.first().map(|&k| &tree.nodes()[k].item) {
            Some(Item::Leaf(head)) if matches!(leaf::kind(head), Kind::Name) => of_head(head),
            _ => VALUES,
        },
    }
}
