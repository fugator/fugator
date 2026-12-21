//! The engine of Fugator: it reads a program, checks it and computes it tick by tick on the CPU.
//!
//! What a program gives is not written here; it comes from the rules in `docs/spec/`, and the
//! comparison in `conformance/` measures the engine against the model of those rules. Where the
//! engine cannot go on, it stops and names its reason; the list `conformance/stops.txt` says which
//! issue brings each reason away.
//!
//! This first piece reads nothing yet: every program stops at the reason [`READING`].

/// The reason to stop while the engine cannot read a program.
pub const READING: &str = "reading";

/// A program as the tools give it: its text, and the size of its picture where the run names one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Program<'a> {
    /// The text of the program, every module of it in one block.
    pub text: &'a str,
    /// Width and height of the picture, where the run names them.
    pub size: Option<(u32, u32)>,
}

impl<'a> Program<'a> {
    /// A program without a size.
    pub fn new(text: &'a str) -> Self {
        Program { text, size: None }
    }
}

/// One thing that comes in from outside, in the order it came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// The clock of the program has ticked: the engine computes one tick.
    Tick,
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

/// A value the engine computes. There is none yet.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {}

/// An effect of a tick. There is none yet.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {}

/// What one tick gives: the value of the program and its effects in their order.
#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    /// The value of the program in this tick.
    pub value: Value,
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
    let _ = (program, recording);
    Outcome::Stop {
        reason: READING.to_string(),
        findings: Vec::new(),
    }
}
