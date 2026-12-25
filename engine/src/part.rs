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
//! `send`, `output`, `(nothing)`, `when`, `sequence` and its steps, `defisland`, `port`, Controls, triggers
//! and the devices `Pen`, `OscIn` and `DmxOut` with `ok?`, `ready?` and `age`, `Stored` and `Save`, the names
//! of time, with days and times of day, ids, `hash` and `random`, `Some`, `None`, `or-else`, the functions over
//! lists from `first` to `find-last`, pairs, maps and the functions from `get` to `group-by`, the operators with
//! state, the functions of `78-math`, and of rasters `rel`, `vox`, `pixels`, `size-of`, `generate`, `select`,
//! `texel`, `sample`, `fill`, `readback`, the aggregates over one, and the operators and `defop`s that get one,
//! vectors, own signs, the functions over text, `format` among them, and of drawing `camera`, `curve`, `mesh`,
//! `fit-curve`, `draw` and `draw-strokes`.

/// A bracket without a name at its head, such as `()` or `(1 2)` (box `values` of
/// `20-expressions`).
pub(crate) const HEADLESS: &str = "call without a name";
/// A field path with no name before its first point, such as `.5` (LET-07; box `values`).
pub(crate) const NAMELESS_PATH: &str = "field path without a name";
/// `_` where an expression stands (HOLE-01). What does not need it, the model computes, and the engine does not yet.
pub(crate) const HOLES: &str = "holes";
/// `cond` (`36-cond`).
pub(crate) const COND: &str = "cond";
/// What fails and what catches it (`88-failure`): `raise`, `try`, `catch`, `Result` and the names of the library that
/// end with `!`.
pub(crate) const FAILURE: &str = "failure";
/// The operators that are written in another language, `delay` among them (`89-native`).
pub(crate) const NATIVE: &str = "native operator";
/// A device whose kind the engine lacks, and what the library brings for the messages of one (`86-devices`).
pub(crate) const DEVICES: &str = "device";
/// A source from a file, or a file that a program writes (`87-files`).
pub(crate) const FILES: &str = "file";
/// What the library brings and the engine lacks: a function of it, or what an operator does at
/// values that are no numbers.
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
        "Serial" | "AudioIn" | "MidiIn" | "Gpio" | "Keyboard" | "Touch" | "Camera" | "AudioOut"
        | "OscOut" | "MidiOut" => DEVICES,
        "Image" | "Images" | "Video" | "Sound" | "File" | "CsvLog" | "Folder" => FILES,
        _ => return None,
    })
}

/// The part that a call with this head needs and the engine lacks; [`UNKNOWN`] for a name that names none.
pub(crate) fn of_head(head: &str) -> &'static str {
    match head {
        "anim" | "anim-at" | "fit-anim" => "anim",
        "cond" => COND,
        "raise" | "try" | "catch" | "Ok" | "Err" | "Error" | "oks" | "and-then" | "first!"
        | "last!" | "get!" => FAILURE,
        "defnative" | "delay" => NATIVE,
        "osc" | "NoteOn" | "NoteOff" | "ControlChange" | "TouchPoint" => DEVICES,
        "texture" | "audio" | "duration" | "ended?" | "silence" | "file" | "WriteText"
        | "WriteImage" => FILES,
        ">" | ">=" | "<=" | "not=" | "and" | "or" | "abs" | "min" | "max" | "clamp" | "fract"
        | "round" | "ceil" | "floor" | "int" | "round-int" | "ceil-int" | "floor-int" | "float"
        | "mix" | "sqrt" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "atan2" | "exp"
        | "log" | "pow" | "step" | "smoothstep" | "fbm" | "noise2" | "noise3" | "pi" | "tau"
        | "dot" | "cross" | "length" | "distance" | "normalize" | "angle-of" | "limit-length"
        | "unit-circle" | "rgb" | "rgba" | "luma" | "fade" | "shift-hue" | "gradient-map"
        | "paper-grain" | "project" | "pose" | "compose" | "invert" | "rotate" | "place"
        | "turn" | "Pose" | "Quat" | "Hit" | "Some" | "None" | "or-else" | "is" | "first"
        | "last" | "find" | "find-last" | "take" | "take-last" | "drop-last" | "remove-where"
        | "update-where" | "flatten" | "merge" | "event-id" | "random2" | "random3" | "pair"
        | "get" | "entries" | "keys" | "values" | "put" | "remove" | "from-entries"
        | "group-by" | "sort-by" | "sort" | "reverse" | "drop" | "set-at" | "contains?"
        | "distinct" | "points" | "length-of" | "is-none" | "at" | "at!" => LIBRARY,
        _ => UNKNOWN,
    }
}
