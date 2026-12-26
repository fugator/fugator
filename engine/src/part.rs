//! The parts of Fuga that the engine cannot compute yet, as reasons to stop: one for each issue
//! that is cut, and beyond those one for each chapter of `docs/spec/`.
//!
//! The engine meets parts in the order of reading (`scope/`): the first node of the tree whose part
//! it lacks names the reason. Over what nobody knows ([`HEADLESS`], [`NAMELESS_PATH`], [`HOLES`],
//! [`UNKNOWN`]) it passes (`scope/unknown.rs`); that is a reason only for a program
//! without an error, which has no value (ADR-0010). The parts it has are the leaves that are
//! values, the calls of the eight operators, `let`, `do`, the names they bind, `if`, `prev`,
//! `reset-when`, `every-when`, `every`, `pulse-every`, `(entered?)`, `fn`, `defop` and their calls,
//! `|>`, lists, pools on the CPU, the operations over collections and `for-each`, `defrecord`,
//! `defenum`, `with`, `match`, `lerp`, `xfade` and `retain`, `definterface`, `instance` and `derive`,
//! `send`, `output`, `(nothing)`, `when`, `sequence` and its steps, `defisland`, `port`, `merge`, Controls,
//! triggers and the devices but for `MidiIn`, `MidiOut`, `Touch` and `Camera`, with `Body`, `ok?`, `ready?`, `age`
//! and `osc`, the pictures, films, sounds and files that a program reads and writes, `Stored` and `Save`, the names
//! of time, with days and times of day, ids, `hash` and `random`, `Some`, `None`, `or-else`, the functions over
//! lists from `first` to `find-last` and those of `85-data`, `is-none`, pairs, maps and the functions from `get` to
//! `group-by`, the operators with state, the functions of `78-math`, `Quat`, `Pose`, `Hit` and those over them, and
//! of rasters `rel`, `vox`, `pixels`, `size-of`, `generate`, `select`, `texel`, `sample`, `fill`, `readback`, the
//! aggregates over one, and the operators and `defop`s that get one, vectors, own signs, the functions over text,
//! `format` among them, and of drawing `camera`, `curve`, `mesh`, `fit-curve`, `draw` and `draw-strokes`.

/// A bracket without a name at its head, such as `()` or `(1 2)` (box `values` of
/// `20-expressions`).
pub(crate) const HEADLESS: &str = "call without a name";
/// A field path with no name before its first point, such as `.5` (LET-07; box `values`).
pub(crate) const NAMELESS_PATH: &str = "field path without a name";
/// `_` where an expression stands (HOLE-01). What does not need it, the model computes, and the engine does not yet.
pub(crate) const HOLES: &str = "holes";
/// What fails and what catches it (`88-failure`): `raise`, `try`, `catch`, `Result` and the names of the library that
/// end with `!`.
pub(crate) const FAILURE: &str = "failure";
/// The operators that are written in another language, `delay` among them (`89-native`).
pub(crate) const NATIVE: &str = "native operator";
/// A device whose kind the engine lacks, and what the library brings for the messages of one (`86-devices`).
pub(crate) const DEVICES: &str = "device";
/// Text in a picture (`96-lettering`).
pub(crate) const LETTERING: &str = "lettering";
/// Pictures for two eyes, and `pan` (`97-stereo`).
pub(crate) const STEREO: &str = "stereo";
/// What tells a swap what a place of the version before is now (`69-swap`, SWAP-35 on).
pub(crate) const HINTS: &str = "hint for a swap";
/// Cues, presets, the keys at the desk and Panic (`99-cues`).
pub(crate) const CUES: &str = "cues";
/// A number that is not finite, and what asks for one or guards against it (`98-finite`).
pub(crate) const NON_FINITE: &str = "non-finite";
/// What a name of the library is where no rule says it, though the engine has the name: one that stands where a
/// value does, a declaration of it, or what an operator does at values that are no numbers.
pub(crate) const LIBRARY: &str = "library";
/// A name that nothing binds and that is no name of a part.
pub(crate) const UNKNOWN: &str = "unknown name";

/// The box of the model for rasters in another island than `main`, for the size that the head of one names, and for
/// rasters in the `:default` of a Control.
pub(crate) const ISLAND_RASTERS: &str = "island-rasters";

/// The reason to stop where the model gives something that a rule excludes.
pub(crate) const FAULT: &str = "fault of the model";

/// The part that a declaration with this head needs and the engine lacks.
pub(crate) fn of_declaration(head: &str) -> Option<&'static str> {
    Some(match head {
        "MidiIn" | "Touch" | "Camera" | "MidiOut" => DEVICES,
        "Font" => LETTERING,
        "Cues" | "Presets" | "Bindings" => CUES,
        _ => return None,
    })
}

/// The part that a call with this head needs and the engine lacks; [`LIBRARY`] for a name of the library, which the
/// engine has, and [`UNKNOWN`] for one that names none.
pub(crate) fn of_head(head: &str) -> &'static str {
    match head {
        "raise" | "try" | "catch" | "Ok" | "Err" | "Error" | "oks" | "and-then" | "first!"
        | "last!" | "get!" => FAILURE,
        "defnative" | "delay" => NATIVE,
        "Layout" | "layout" | "text" | "extent" | "draw-text" | "hud" => LETTERING,
        "Stereo" | "stereo" | "pan" => STEREO,
        "Moved" | "Keep" => HINTS,
        "NoteOn" | "NoteOff" | "ControlChange" | "TouchPoint" => DEVICES,
        "Cue" | "Preset" | "Bind" | "Panic" => CUES,
        "is-nan" | "finite?" | "finite" => NON_FINITE,
        ">" | ">=" | "<=" | "not=" | "and" | "or" | "abs" | "min" | "max" | "clamp" | "fract"
        | "round" | "ceil" | "floor" | "int" | "round-int" | "ceil-int" | "floor-int" | "float"
        | "mix" | "sqrt" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "atan2" | "exp"
        | "log" | "pow" | "step" | "smoothstep" | "fbm" | "noise2" | "noise3" | "pi" | "tau"
        | "dot" | "cross" | "length" | "distance" | "normalize" | "angle-of" | "limit-length"
        | "unit-circle" | "rgb" | "rgba" | "luma" | "fade" | "shift-hue" | "gradient-map"
        | "paper-grain" | "project" | "pose" | "compose" | "invert" | "rotate" | "place"
        | "turn" | "Pose" | "Quat" | "Hit" | "Body" | "Some" | "None" | "or-else" | "is"
        | "first" | "last" | "find" | "find-last" | "take" | "take-last" | "drop-last"
        | "remove-where" | "update-where" | "flatten" | "merge" | "event-id" | "random2"
        | "random3" | "pair" | "get" | "entries" | "keys" | "values" | "put" | "remove"
        | "from-entries" | "group-by" | "sort-by" | "sort" | "reverse" | "drop" | "set-at"
        | "contains?" | "distinct" | "points" | "length-of" | "is-none" | "at" | "at!" => LIBRARY,
        // The model takes each on the top level for a declaration, which gives no value (TICK-01, TICK-05).
        "WriteText" | "WriteImage" => FAULT,
        _ => UNKNOWN,
    }
}
