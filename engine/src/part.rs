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
//! `defenum`, `with`, `match`, `lerp`, `xfade` and `retain`, `definterface`, `instance` and `derive`,
//! `send`, `(nothing)`, `when`, `defisland`, `port`, Controls and triggers, `Stored` and `Save`, the
//! names of time, ids, `hash` and `random`, and of rasters `rel`, `vox`, `size-of`, `generate`,
//! `select`, `texel`, `sample`, `readback`, the aggregates over one, and the operators and `defop`s
//! that get one, with the vectors that are places in one.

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
/// What a program says to a swap (box `hints` of `69-swap`).
pub(crate) const HINTS: &str = "hints";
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

/// The part that a call with this head needs and the engine lacks; [`UNKNOWN`] for a name that names none.
pub(crate) fn of_head(head: &str) -> &'static str {
    match head {
        "sequence" | "wait" | "wait-for" | "stay" | "repeat" | "together" => "sequence",
        "anim" | "anim-at" | "fit-anim" | "fade" => "anim",
        "camera" | "pixels" | "project" => "camera",
        "curve" | "over" | "mesh" | "draw" | "draw-strokes" | "fit-curve" => "draw",
        "Pen" => SOURCES,
        ">" | ">=" | "<=" | "not=" | "and" | "or" | "abs" | "min" | "max" | "clamp" | "fract"
        | "round" | "ceil" | "floor" | "int" | "round-int" | "ceil-int" | "floor-int" | "float"
        | "mix" | "sqrt" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "atan2" | "exp"
        | "log" | "pow" | "step" | "smoothstep" | "fbm" | "noise2" | "noise3" | "pi" | "tau"
        | "dot" | "cross" | "length" | "distance" | "normalize" | "angle-of" | "limit-length"
        | "unit-circle" | "rgb" | "rgba" | "luma" | "shift-hue" | "gradient-map" | "paper-grain"
        | "pose" | "compose" | "invert" | "rotate" | "place" | "turn" | "Pose" | "Quat" | "Hit"
        | "Some" | "None" | "or-else" | "is" | "first" | "last" | "find" | "find-last" | "take"
        | "take-last" | "drop-last" | "remove-where" | "update-where" | "flatten" | "merge"
        | "event-id" | "random2" | "random3" => LIBRARY,
        _ => UNKNOWN,
    }
}
