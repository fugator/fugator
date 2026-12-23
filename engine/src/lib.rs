//! The engine of Fugator: it reads a program, checks it and computes it tick by tick on the CPU.
//!
//! What a program gives is not written here; it comes from the rules in `docs/spec/`, and the
//! comparison in `conformance/` measures the engine against the model of those rules. Where the
//! engine cannot go on, it stops and names its reason; the list `conformance/stops.txt` says which
//! issue brings each reason away.
//!
//! So far the engine reads every program and computes those of values, calls of the eight
//! operators and of the names of the library over single numbers and `Bool`, `let`, `do`, names,
//! `if`, `prev`, `reset-when`, `every-when`, `every`, `pulse-every`, `(entered?)`, in part `defop`,
//! `fn` and calls, also recursive ones, and `|>`, lists, pools on the CPU and `for-each`, and islands
//! with their ports, effects, Controls and triggers, times, ids and `random`: it checks them and
//! computes `main` for each tick, beside it every island. A program that cannot be read gets
//! `E-READ-01` where its line is sure, and every other stops at the first part of it that the engine
//! cannot compute yet (`README.md` says in which order).

mod arithmetic;
mod block;
mod calls;
mod check;
mod collection;
mod column;
mod compute;
mod effect;
mod hints;
mod identity;
mod island;
pub mod kernel;
pub mod leaf;
mod library;
mod op;
mod part;
mod port;
pub mod read;
pub mod reading;
mod scope;
mod source;
mod time;
mod unicode;

pub use identity::Id;
pub use library::Head;
pub use op::Op;

/// The code of a text that cannot be read (READ-04, READ-05, READ-10, READ-17, READ-19).
const UNREADABLE: &str = "E-READ-01";

/// The reason to stop at a leaf that begins with a character of which the model does not know
/// whether it is a digit (box `unicode` of `10-reading`): there it is not determined.
const UNICODE: &str = "unicode";

/// The reason to stop where the first error of reading touches two lines and no rule says in which
/// of them `E-READ-01` stands (`read::Failure::Unplaced`): only the model's code says it, so the
/// engine does not (ADR-0054 sentence 5, `AGENTS.md` rule 26). Issue #330 asks it as a question.
const UNPLACED: &str = "line of a reading error";

/// The reason to stop at a text with more lines than a line of a finding counts.
const LINES: &str = "more lines than the engine counts";

/// A program as the tools give it: its text, and what the run says about the size of its picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Program<'a> {
    /// The text of the program, every module of it in one block.
    pub text: &'a str,
    /// What the run says about the size of the device `main` writes to (RASTER-16, RASTER-17).
    pub size: Size,
}

impl<'a> Program<'a> {
    /// A program of a run that names no size.
    pub fn new(text: &'a str) -> Self {
        Program {
            text,
            size: Size::Unknown,
        }
    }
}

/// What a run says about the size of the device `main` writes to. The rules tell three cases apart
/// (RASTER-16, RASTER-17): a run that names the size, a run that says `main` has none, and a run in
/// which no one names a size, where `main` has the size of the device it writes to with `output`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// The run names the size: width and height.
    Of(u32, u32),
    /// The run says `main` has no size of reference.
    Without,
    /// No one names a size.
    Unknown,
}

/// One thing that comes in from outside, in the order it came.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    /// The clock of the program has ticked: the engine computes one tick.
    Tick,
    /// A line `;; @ k …` of a script (ADR-0091): what happens outside in tick `k` of the island
    /// `show`. It names its tick itself, so where in a recording it stands says nothing; the
    /// lines of one stand in the order of their ticks.
    Script(String),
}

/// Everything that came in during a run, in its order. Every tick the engine computes comes through
/// a recording, so a run can be computed again from it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recording {
    inputs: Vec<Input>,
}

impl Recording {
    /// A recording of this many ticks and nothing else.
    pub fn ticks(count: usize) -> Self {
        Recording {
            inputs: vec![Input::Tick; count],
        }
    }

    /// A recording of the script that a block writes in its comments, and of this many ticks.
    /// Without it the engine reads such a line as Fuga does: as a comment.
    pub fn of_block(text: &str, count: usize) -> Self {
        let lines = block::script(text);
        let mut inputs: Vec<Input> = lines.map(|line| Input::Script(line.to_string())).collect();
        inputs.resize(inputs.len() + count, Input::Tick);
        Recording { inputs }
    }

    /// Records one more input at the end.
    pub fn push(&mut self, input: Input) {
        self.inputs.push(input);
    }

    /// The inputs in the order they came.
    pub fn inputs(&self) -> &[Input] {
        &self.inputs
    }
}

/// What the checker reports about a place of the program: its code and its line.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Finding {
    /// The code, such as a code beginning with `E-` for an error or `W-` for a warning.
    pub code: String,
    /// The line of the program, counted from 1.
    pub line: u32,
}

impl Finding {
    /// Whether the finding is an error: then the program has no meaning and nothing is computed.
    pub fn is_error(&self) -> bool {
        self.code.starts_with("E-")
    }
}

/// A value the engine computes. Two `Float` are equal here as IEEE 754 says, so that the values
/// 0.0 and -0.0 are equal although their bits differ.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// An `Int` (NUM-01).
    Int(i32),
    /// A `Float` (NUM-02).
    Float(f32),
    /// A `Bool`.
    Bool(bool),
    /// The characters of a string (READ-05, READ-10).
    String(String),
    /// A keyword as it is written, with its `:` (READ-03).
    Keyword(String),
    /// The elements of a list in their order (COLL-05).
    List(Vec<Value>),
    /// The places of a pool, each with its value or empty (COLL-14).
    Pool(Vec<Option<Value>>),
    /// A value of a record of the program (REC-01).
    Record {
        /// The name of the record.
        name: String,
        /// Each field with its value, in the order of the definition.
        fields: Vec<(String, Value)>,
    },
    /// A vector: its components, in the order of their names (LIB-30, LIB-32).
    Vector(Vec<Value>),
    /// A value of an enum of the program.
    Case {
        /// The name of the case.
        name: String,
        /// The values of its payload (ENUM-05).
        payload: Vec<Value>,
    },
    /// The one value of the type `Unit` (EFFECT-03).
    Unit,
    /// A point of show time, in units of 1/254016000000 second (TIME-02, ISLAND-01).
    ShowTime(i128),
    /// A span of show time, in the same units (TIME-02).
    Duration(i64),
    /// What tells one thing from another (ID-01).
    Id(Id),
    /// The events that a tick reads from a port, in their order (PORT-05).
    Events(Vec<Value>),
    /// A size: how many texels it has in each direction (RASTER-04).
    Size(Vec<u32>),
    /// A raster (RASTER-01).
    Raster {
        /// How many texels it has in each direction.
        size: Vec<u32>,
        /// Its texels, those of the first row first, and in a volume those of the first layer
        /// (RASTER-10).
        texels: Texels,
    },
}

/// The texels of a raster, all of one type (RASTER-09).
#[derive(Clone, Debug, PartialEq)]
pub enum Texels {
    /// `Int`.
    Int(Vec<i32>),
    /// `Float`.
    Float(Vec<f32>),
    /// `Bool`.
    Bool(Vec<bool>),
}

/// An effect of a tick: a message that `main` sends to one of its outputs (EFFECT-01, PORT-32).
#[derive(Clone, Debug, PartialEq)]
pub struct Effect {
    /// The name of the output.
    pub target: String,
    /// The value it sends.
    pub value: Value,
}

/// What one tick gives: the value of the program and its effects in their order.
#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    /// The value of the program in this tick; none where `main` has no expression (TICK-04).
    pub value: Option<Value>,
    /// The effects of this tick, in their order.
    pub effects: Vec<Effect>,
}

/// What the engine says to a program.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// The checker reports an error; the program is not computed.
    Error {
        /// Every finding, the errors among them.
        findings: Vec<Finding>,
    },
    /// The program is computed: one tick for each tick of the recording.
    Values {
        /// The findings of the checker; none of them is an error.
        findings: Vec<Finding>,
        /// What each tick gives, in order.
        ticks: Vec<Tick>,
    },
    /// The engine cannot go on, for a reason it names.
    Stop {
        /// What the engine lacks to go on.
        reason: String,
        /// The findings the engine has given before it stopped.
        findings: Vec<Finding>,
    },
}

/// Reads, checks and computes a program for each tick of the recording.
pub fn run(program: &Program<'_>, recording: &Recording) -> Outcome {
    run_with(program, recording, None)
}

/// The same, where the device computes the texels of every raster: of a `generate`, and of what is
/// lifted. What it cannot compute stops the program with a reason; nothing goes back to the CPU by
/// itself (GPU-09).
pub fn run_on(
    program: &Program<'_>,
    recording: &Recording,
    device: &mut (dyn kernel::Device + 'static),
) -> Outcome {
    run_with(program, recording, Some(device))
}

fn run_with(
    program: &Program<'_>,
    recording: &Recording,
    device: Option<&mut (dyn kernel::Device + 'static)>,
) -> Outcome {
    let text = program.text;
    if block::has_versions(text) {
        // Each version of the block is a program of its own (ADR-0076); what is checked between
        // them and which of them are read comes with the part that brings `;; ===`.
        return stop(part::VERSIONS, Vec::new());
    }
    match read::read(text) {
        Err(read::Failure::Error { line }) => Outcome::Error {
            findings: vec![unreadable(line)],
        },
        Err(read::Failure::Unplaced) => stop(UNPLACED, Vec::new()),
        Err(read::Failure::Lines) => stop(LINES, Vec::new()),
        Ok(_) if block::has_modules(text) => stop(part::MODULES, Vec::new()),
        Ok(tree) => {
            let tree = tree.pipes_written_out(&scope::KERN_FORMS, &scope::CORE_FORMS);
            let scoped = resolved(&tree, program.size);
            let script = |scoped| Ok((source::Script::of(&tree, &scoped, recording)?, scoped));
            match scoped.and_then(script) {
                Err(reason) => stop(reason, Vec::new()),
                Ok((script, scoped)) => {
                    checked_and_computed(text, &tree, &scoped, &script, recording, device)
                }
            }
        }
    }
}

/// Resolves a program, or names the reason to stop: a part of it that the engine lacks.
fn resolved(tree: &read::Tree<'_>, size: Size) -> Result<scope::Scoped, &'static str> {
    let leaves = || {
        tree.nodes().iter().filter_map(|node| match node.item {
            read::Item::Leaf(leaf) => Some(leaf),
            read::Item::Seq { .. } => None,
        })
    };
    if leaves().any(has_prefix) {
        Err(part::MODULES)
    } else if leaves().any(|leaf| leaf::kind(leaf) == leaf::Kind::Unsure) {
        Err(UNICODE)
    } else {
        scope::resolve(tree, size)
    }
}

/// Whether a leaf is a name or a field path with a `/` in it, other than the operator `/`: such a
/// name may carry the prefix of a module (`70-modules`).
fn has_prefix(text: &str) -> bool {
    matches!(leaf::kind(text), leaf::Kind::Name | leaf::Kind::FieldPath)
        && text != "/"
        && text.contains('/')
}

/// Checks a program of which the engine lacks no part and, without an error, computes it.
fn checked_and_computed(
    text: &str,
    tree: &read::Tree<'_>,
    scoped: &scope::Scoped,
    script: &source::Script<'_>,
    recording: &Recording,
    device: Option<&mut (dyn kernel::Device + 'static)>,
) -> Outcome {
    let checked = check::check(tree, scoped);
    if let Some(reason) = checked.unstated {
        return stop(reason, Vec::new());
    }
    let findings = checked.findings.clone();
    if findings.iter().any(Finding::is_error) {
        return Outcome::Error { findings };
    }
    if let Some(reason) = checked.open {
        return stop(reason, findings);
    }
    let ticks = if script.is_empty() {
        island::run(tree, scoped, &checked, recording, script, device)
    } else {
        with_script(
            (text, scoped.size),
            tree.tops().len(),
            script,
            recording,
            device,
        )
    };
    match ticks {
        Ok(ticks) => Outcome::Values { findings, ticks },
        Err(reason) => stop(reason, findings),
    }
}

/// Computes a program without an error, of this many forms, with its script: the values of the
/// script are checked and computed with its definitions, as expressions behind it.
fn with_script(
    (text, size): (&str, Size),
    forms: usize,
    script: &source::Script<'_>,
    recording: &Recording,
    device: Option<&mut (dyn kernel::Device + 'static)>,
) -> Result<Vec<Tick>, &'static str> {
    let behind = script.behind(text);
    let tree = read::read(&behind).map_err(|_| source::NO_LINE)?;
    let tree = tree.pipes_written_out(&scope::KERN_FORMS, &scope::CORE_FORMS);
    let tree = tree.with_values_behind(forms);
    let scoped = resolved(&tree, size)?;
    let checked = check::check(&tree, &scoped);
    // What has a finding, reads, acts or has state is no value of a script.
    let first = tree.values().first().map(|&value| tree.nodes()[value].line);
    if (checked.findings.iter()).any(|f| first.is_some_and(|first| f.line >= first)) {
        return Err(source::NO_LINE);
    }
    if let Some(reason) = checked.unstated.or(checked.open) {
        return Err(reason);
    }
    match scope::values_compute(&tree, &scoped, &checked.typed.floats) {
        Some(true) => island::run(&tree, &scoped, &checked, recording, script, device),
        Some(false) => Err(source::NO_LINE),
        None => Err(effect::SIGNATURES),
    }
}

fn unreadable(line: u32) -> Finding {
    Finding {
        code: UNREADABLE.to_string(),
        line,
    }
}

fn stop(reason: &str, findings: Vec<Finding>) -> Outcome {
    Outcome::Stop {
        reason: reason.to_string(),
        findings,
    }
}
