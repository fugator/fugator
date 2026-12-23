//! The parts of Fuga that the engine cannot compute yet, as reasons to stop: one for each issue
//! that is cut, and beyond those one for each chapter of `docs/spec/`.
//!
//! The engine meets parts in the order of reading (`scope/`): the first node of the tree whose part
//! it lacks names the reason. Over what nobody knows ([`HEADLESS`], [`MAPS`], [`NAMELESS_PATH`],
//! [`HOLES`], [`UNKNOWN`]) it passes (`scope/unknown.rs`); that is a reason only for a program
//! without an error, which has no value (ADR-0010). The parts it has are the leaves that are
//! values, the calls of the eight operators, `let`, `do`, the names they bind, `if`, `prev`,
//! `reset-when`, `every-when`, `every`, `pulse-every`, `(entered?)`, `fn`, `defop` and their calls,
//! `|>`, lists, pools on the CPU, the operations over collections and `for-each`, `defrecord`,
//! `defenum`, `with`, `match`, `definterface`, `instance` and `derive`, `send`, `(nothing)`, `when`,
//! `defisland`, `port`, Controls and triggers, the names of time, ids, `hash` and `random`, and of
//! rasters `rel`, `vox`, `size-of`, `generate`, `select`, `texel`, `sample`, `readback`, the aggregates
//! over one, and the operators and `defop`s that get one, with the vectors that are places in one.

/// A bracket without a name at its head, such as `()` or `(1 2)` (box `values` of
/// `20-expressions`).
pub(crate) const HEADLESS: &str = "call without a name";
/// A map (box `values` of `20-expressions`).
pub(crate) const MAPS: &str = "maps";
/// A field path with no name before its first point, such as `.5` (LET-07; box `values`).
pub(crate) const NAMELESS_PATH: &str = "field path without a name";
/// `_` where an expression stands (box `holes` of `20-expressions`).
pub(crate) const HOLES: &str = "holes";
/// `prev` with more than its expression and start value: a rewrite (box `rewrites` of
/// `40-state`).
pub(crate) const REWRITES: &str = "rewrites";
/// A pool without `:domain :cpu` (GPU-03).
pub(crate) const POOLS_ON_THE_GPU: &str = "pools on the GPU";
const STORED: &str = "stored";
/// A block with lines `;; ===`: versions of a program and their runs (ADR-0076).
pub(crate) const VERSIONS: &str = "versions";
pub(crate) const MODULES: &str = "modules";
/// What the packages of the devices and the outputs bring (box `sources` of `61-ports`).
pub(crate) const SOURCES: &str = "sources";
/// What `n` of `(pulse-every n)` may be other than an `Int` of at least 1 in the text: the
/// question NR-88 asks it (`44-every-when`).
pub(crate) const PULSE_COUNT: &str = "NR-88";
/// What the library brings and the engine lacks: a function of it, or what an operator does at
/// values that are no numbers.
pub(crate) const LIBRARY: &str = "library";
/// A name that nothing binds and that is no name of a part.
pub(crate) const UNKNOWN: &str = "unknown name";

/// The reason to stop where the model gives something that a rule excludes.
pub(crate) const FAULT: &str = "fault of the model";

/// The part a name brings that no `let` binds, at the head of a call or as a value.
pub(crate) fn of_head(head: &str) -> &'static str {
    match head {
        "xfade" | "lerp" | "retain" => "transitions",
        "Stored" | "stored" | "Save" => STORED,
        "Keep" | "Moved" => "swap",
        "module" | "use" => MODULES,
        // A core form, or a name of the library, without a call: no value the rules give.
        "for-each" | "reset-when" | "every-when" | "every" | "pulse-every" | "entered?" | "fn"
        | "defop" | "|>" | "list" | "range" | "bounded" | "pool" | "count" | "append"
        | "filter" | "iterate" | "fold" | "iterate-until" | "iterate-all" | "any" | "all"
        | "sum" | "mean" | "min-of" | "max-of" | "definterface" | "instance" | "derive"
        | "with" | "match" | "send" | "emit" | "nothing" | "when" | "output" | "defisland"
        | "port" | "control" | "fired?" | "generate" | "select" | "size-of" | "rel" | "vox"
        | "texel" | "sample" | "readback" => LIBRARY,
        // A declaration that does not stand on the top level.
        "Control" | "Trigger" | "Pen" => LIBRARY,
        "or" | "and" | ">" | ">=" | "<=" | "min" | "max" | "clamp" | "abs" | "fract" | "round"
        | "ceil" | "floor" | "sqrt" | "int" | "round-int" | "ceil-int" | "floor-int" | "float"
        | "mix" | "rgb" | "rgba" | "vec2" | "vec3" | "ivec2" | "ivec3" | "dot" | "length"
        | "distance" | "normalize" | "Some" | "None" | "or-else" | "first" | "last"
        | "remove-where" | "update-where" | "flatten" | "take" | "take-last" | "drop-last"
        | "find" | "find-last" | "is" | "merge" => LIBRARY,
        // Called where it is a value, or a function named as one; and what gives a vector.
        "seconds" | "cycle" | "now" | "tick-dt" | "tick-rate" | "new-id" | "id-of" | "event-id"
        | "hash" | "hash-float" | "random" | "random2" | "random3" => LIBRARY,
        "camera" => "camera",
        "curve" | "over" | "mesh" | "draw" | "draw-strokes" | "fit-curve" => "draw",
        _ => UNKNOWN,
    }
}
