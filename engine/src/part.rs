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
//! `send`, `(nothing)`, `when`, `defisland`, `port`, Controls and triggers, `Stored` and `Save`, the
//! names of time, ids, `hash` and `random`, `Some`, `None`, `or-else`, the functions over lists
//! from `first` to `find-last`, and of rasters `rel`, `vox`, `pixels`, `size-of`, `generate`, `select`,
//! `texel`, `sample`, `fill`, `readback`, the aggregates over one, and the operators and `defop`s that get
//! one, vectors, and own signs.

/// A bracket without a name at its head, such as `()` or `(1 2)` (box `values` of
/// `20-expressions`).
pub(crate) const HEADLESS: &str = "call without a name";
/// A map (`85-data`, from DATA-08 on).
pub(crate) const MAPS: &str = "maps";
/// A field path with no name before its first point, such as `.5` (LET-07; box `values`).
pub(crate) const NAMELESS_PATH: &str = "field path without a name";
/// `_` where an expression stands (box `holes` of `20-expressions`).
pub(crate) const HOLES: &str = "holes";
/// `hold-when`, and `prev` with `:reset` (PREV-15, REWRITE-03).
pub(crate) const REWRITES: &str = "rewrites";
/// A device or an output for sound, light, messages or a picture, and what a program does with one (`86-devices`).
pub(crate) const DEVICES: &str = "device";
/// A source from a file, or a file that a program writes (`87-files`).
pub(crate) const FILES: &str = "file";
/// A time of day, a day or the wall clock (`74-time`, from TIME-21 on).
pub(crate) const CALENDAR: &str = "time of day";
/// A name that a vector of two gives to a part of a pair (DATA-04).
pub(crate) const TAKEN_APART: &str = "names in a vector";
/// The value of a line of a script that names something, where one stands in the text of a module that is
/// not the root (`72-sources`).
pub(crate) const SCRIPTS: &str = "script of a module";
/// What `derive` writes beside `Eq` for a record, and what `Eq`, `Ord` and `Hash` are at the other types
/// (IFACE-20 to IFACE-35, DATA-38).
pub(crate) const INTERFACES: &str = "interfaces of the library";
/// What the library brings and the engine lacks: a function of it, or what an operator does at
/// values that are no numbers.
pub(crate) const LIBRARY: &str = "library";
/// A name that nothing binds and that is no name of a part.
pub(crate) const UNKNOWN: &str = "unknown name";

/// The reason to stop where the model gives something that a rule excludes.
pub(crate) const FAULT: &str = "fault of the model";

/// The part that a declaration with this head needs and the engine lacks.
pub(crate) fn of_declaration(head: &str) -> Option<&'static str> {
    Some(match head {
        "Pen" | "OscIn" | "Serial" | "AudioIn" | "MidiIn" | "Gpio" | "Keyboard" | "Touch"
        | "Camera" | "AudioOut" | "DmxOut" | "OscOut" | "MidiOut" | "Venue" => DEVICES,
        "Image" | "Images" | "Video" | "Sound" | "File" | "CsvLog" | "Folder" => FILES,
        _ => return None,
    })
}

/// The part that a call with this head needs and the engine lacks; [`UNKNOWN`] for a name that names none.
pub(crate) fn of_head(head: &str) -> &'static str {
    match head {
        "sequence" | "wait" | "wait-for" | "stay" | "repeat" | "together" => "sequence",
        "anim" | "anim-at" | "fit-anim" | "fade" => "anim",
        "camera" | "project" => "camera",
        "curve" | "over" | "mesh" | "draw" | "draw-strokes" | "fit-curve" => "draw",
        "hold-when" => REWRITES,
        "wall-clock" | "Monday" | "Tuesday" | "Wednesday" | "Thursday" | "Friday" | "Saturday"
        | "Sunday" => CALENDAR,
        "output" | "ok?" | "ready?" | "age" | "osc" | "NoteOn" | "NoteOff" | "ControlChange"
        | "TouchPoint" => DEVICES,
        "texture" | "audio" | "duration" | "ended?" | "silence" | "file" | "WriteText"
        | "WriteImage" => FILES,
        ">" | ">=" | "<=" | "not=" | "and" | "or" | "abs" | "min" | "max" | "clamp" | "fract"
        | "round" | "ceil" | "floor" | "int" | "round-int" | "ceil-int" | "floor-int" | "float"
        | "mix" | "sqrt" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "atan2" | "exp"
        | "log" | "pow" | "step" | "smoothstep" | "fbm" | "noise2" | "noise3" | "pi" | "tau"
        | "dot" | "cross" | "length" | "distance" | "normalize" | "angle-of" | "limit-length"
        | "unit-circle" | "rgb" | "rgba" | "luma" | "shift-hue" | "gradient-map"
        | "paper-grain" | "pose" | "compose" | "invert" | "rotate" | "place" | "turn" | "Pose"
        | "Quat" | "Hit" | "Some" | "None" | "or-else" | "is" | "first" | "last" | "find"
        | "find-last" | "take" | "take-last" | "drop-last" | "remove-where" | "update-where"
        | "flatten" | "merge" | "event-id" | "random2" | "random3" | "pair" | "get" | "entries"
        | "keys" | "values" | "put" | "remove" | "from-entries" | "group-by" | "sort-by"
        | "sort" | "reverse" | "drop" | "set-at" | "contains?" | "distinct" | "points"
        | "length-of" | "is-none" | "at" | "at!" | "str" | "format" | "upper" | "lower"
        | "trim" | "join" | "split" | "chars" | "graphemes" | "drop-last-grapheme"
        | "parse-int" | "parse-float" | "starts-with?" | "pulse-rate" | "changed?" | "became?"
        | "first?" | "rising" | "falling" | "time-true" | "since-enter" | "added" | "removed"
        | "history" | "smooth" | "debounce" | "gather" | "ease-in" | "ease-out" | "ease-in-out" => {
            LIBRARY
        }
        "wall-time" | "format-time" | "parse-time" | "parse-date" | "parse-wall-time"
        | "days-between" | "time-between?" => CALENDAR,
        _ => UNKNOWN,
    }
}
