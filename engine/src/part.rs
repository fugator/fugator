//! The parts of Fuga that the engine cannot compute yet, as reasons to stop: one for each issue
//! that is cut, and beyond those one for each chapter of `docs/spec/`.
//!
//! The engine meets parts in the order of reading (`scope/`): the first node of the tree whose part it lacks names
//! the reason. Over what nobody knows ([`HEADLESS`], [`NAMELESS_PATH`], [`HOLES`], [`UNKNOWN`]) it passes
//! (`scope/unknown.rs`); that is a reason only for a program without an error (ADR-0010), and a `_` in an expression
//! is none: it has no value (HOLE-01). The parts it has are the leaves that are values, the calls of the eight
//! operators, `let`, `do`, the names they bind, `if`, `prev`, `reset-when`, `every-when`, `every`, `pulse-every`,
//! `(entered?)`, `fn`, `defop` and their calls, `|>`, lists, pools on the CPU, the operations over collections and
//! `for-each`, `defrecord`, `defenum`, `with`, `match`, `lerp`, `xfade` and `retain`, `definterface`, `instance` and
//! `derive`, `send`, `output`, `(nothing)`, `when`, `sequence` and its steps, `defisland`, `port`, `merge`,
//! Controls, triggers and the devices with `NoteOn`, `NoteOff`, `ControlChange`, `TouchPoint`, `Body`, `osc`, `ok?`,
//! `ready?` and `age`, `Presets`, `Cues` and `Bindings` with what sends for them, the pictures, films, sounds and
//! files that a program reads and writes, `Stored` and `Save`, the names of time, with days and times of day, `raise`, `catch`, `try`, `Result` and what gives or takes one, ids, `hash`
//! and `random`, `Some`, `None`, `or-else`, the functions over lists from `first` to `find-last` and those of
//! `85-data`, `is-none`, pairs, maps and the functions from `get` to `group-by`, the operators with state, the
//! functions of `78-math`, `Quat`, `Pose`, `Hit` and those over them, and of rasters `rel`, `vox`, `pixels`,
//! `size-of`, `generate`, `select`, `texel`, `sample`, `fill`, `readback`, the aggregates over one, and the
//! operators and `defop`s that get one, vectors, own signs, the functions over text, `format` among them, and of
//! drawing `camera`, `curve`, `mesh`, `fit-curve`, `draw` and `draw-strokes`; and `delay`, and of a `defnative` all but its
//! foreign code.

/// A bracket without a name at its head, such as `()` or `(1 2)` (box `values` of
/// `20-expressions`).
pub(crate) const HEADLESS: &str = "call without a name";
/// A field path with no name before its first point, such as `.5` (LET-07; box `values`).
pub(crate) const NAMELESS_PATH: &str = "field path without a name";
/// A `_` in a declaration, or one that leaves open which instance has the method: there the model stops for its box.
pub(crate) const HOLES: &str = "holes";
/// The foreign code of an operator that a `defnative` declares, which nobody knows (`89-native`).
pub(crate) const NATIVE: &str = "native operator";
/// What a `Keep` tells a swap, or two `Moved` that lead one expression of two elements to one name (`69-swap`, SWAP-72).
pub(crate) const HINTS: &str = "hint for a swap";
/// A `Moved` out of one element, where a name in every element of the new version holds the same value (`69-swap`, SWAP-51).
pub(crate) const HINT_OUT: &str = "hint out of an element";
/// Whether a hint of the new version keeps the engine from going on.
pub(crate) fn is_of_a_hint(reason: &str) -> bool {
    [HINTS, HINT_OUT].contains(&reason)
}

/// What a name of the library is where no rule says it, though the engine has the name: one that stands where a
/// value does, a declaration of it, or what an operator does at values that are no numbers.
pub(crate) const LIBRARY: &str = "library";
/// A name that nothing binds and that is no name of a part.
pub const UNKNOWN: &str = "unknown name";

/// The box of the model for rasters in another island than `main`, for the size that the head of one names, and for
/// rasters in the `:default` of a Control.
pub(crate) const ISLAND_RASTERS: &str = "island-rasters";

/// The reason to stop where the model gives something that a rule excludes.
pub(crate) const FAULT: &str = "fault of the model";

/// The reason to stop at a `repeat` that can go round without a waiting step on its way, which only the model takes for one
/// that waits: once the sequence goes there, its tick has no end (STEP-25).
pub(crate) const NEVER_WAITS: &str = "a repeat that never waits";

/// The part that a call with this head needs and the engine lacks; [`LIBRARY`] for a name of the library, which the
/// engine has, and [`UNKNOWN`] for one that names none.
pub(crate) fn of_head(head: &str) -> &'static str {
    match head {
        "Keep" => HINTS,
        ">" | ">=" | "<=" | "not=" | "and" | "or" | "abs" | "min" | "max" | "clamp" | "fract"
        | "round" | "ceil" | "floor" | "int" | "round-int" | "ceil-int" | "floor-int" | "float"
        | "mix" | "sqrt" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "atan2" | "exp"
        | "log" | "pow" | "step" | "smoothstep" | "fbm" | "noise2" | "noise3" | "pi" | "tau"
        | "dot" | "cross" | "length" | "distance" | "normalize" | "angle-of" | "limit-length"
        | "unit-circle" | "rgb" | "rgba" | "luma" | "fade" | "shift-hue" | "gradient-map"
        | "paper-grain" | "project" | "pose" | "compose" | "invert" | "rotate" | "place"
        | "turn" | "Pose" | "Quat" | "Hit" | "Body" | "NoteOn" | "NoteOff" | "ControlChange"
        | "TouchPoint" | "Some" | "None" | "or-else" | "is" | "first" | "last" | "find"
        | "find-last" | "take" | "take-last" | "drop-last" | "remove-where" | "update-where"
        | "flatten" | "merge" | "event-id" | "random2" | "random3" | "pair" | "get" | "entries"
        | "keys" | "values" | "put" | "remove" | "is-nan" | "finite?" | "finite"
        | "from-entries" | "group-by" | "sort-by" | "sort" | "reverse" | "drop" | "set-at"
        | "contains?" | "distinct" | "points" | "length-of" | "is-none" | "at" | "at!"
        | "raise" | "Ok" | "Err" | "Error" | "oks" | "and-then" | "first!" | "last!" | "get!"
        | "Moved" | "Layout" | "layout" | "text" | "extent" | "draw-text" | "hud" | "Stereo"
        | "stereo" | "pan" => LIBRARY,
        // The model takes each on the top level for a declaration, which gives no value (TICK-01, TICK-05).
        "WriteText" | "WriteImage" => FAULT,
        _ => UNKNOWN,
    }
}

/// Too much has a name that two definitions have to look at each repair (TYPE-36).
pub(crate) const LARGE_REPAIRS: &str = "names with two definitions in a large program";
