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
//! `fn` and calls, also recursive ones, and `|>`, lists, pools on the CPU and `for-each`, `lerp`,
//! `xfade` and `retain`, `sequence`, and islands with their ports, effects, Controls and triggers, `Stored`,
//! times, the days and times of day of the calendar, ids and `random`, in one or several modules: it checks
//! them and computes `main` for each tick, beside it every island, also through the restarts and swaps of a
//! block of versions. A program that cannot be read gets `E-READ-01` where its line is sure, and every other
//! stops at the first part of it that the engine cannot compute yet (`README.md` says in which order).

// Programs that the tests of the library share with those in `tests/` name it so.
#[cfg(test)]
extern crate self as fugator;

mod arithmetic;
mod asleep;
mod audio;
mod bare;
pub mod behind;
mod beside;
mod block;
pub mod blocks;
mod bytes;
mod calls;
mod came;
mod camera;
mod carried;
mod check;
mod civil;
mod collection;
mod column;
pub mod command;
mod compute;
mod content;
pub mod cost;
mod desk;
mod device;
mod disk;
pub mod dmx;
mod draw;
pub mod drawing;
mod earlier;
pub mod edit;
mod effect;
mod exact;
mod fallback;
pub mod figure;
pub mod files;
mod finite;
pub mod glance;
pub mod graph;
mod half;
mod healed;
mod heard;
mod hints;
mod identity;
mod inlet;
mod island;
mod journal;
pub mod json;
pub mod kept;
pub mod kernel;
pub mod keys;
mod last;
mod late;
pub mod leaf;
pub mod learn;
pub mod lettering;
mod level;
pub mod lexed;
mod library;
mod light;
pub mod lighting;
pub mod line;
pub mod mapping;
mod mask;
pub mod mcp;
mod meaning;
mod meant;
pub mod media;
pub mod medium;
mod message;
mod midi;
pub mod mode;
mod module;
pub mod movable;
mod moved;
pub mod named;
mod native;
mod ndi;
mod network;
mod nodes;
mod noise;
mod op;
pub mod osc;
mod pace;
mod pan;
mod part;
pub mod pen;
pub mod picture;
pub mod play;
mod port;
pub mod project;
pub mod read;
pub mod reading;
pub mod refresh;
mod row;
mod sampled;
mod scope;
mod score;
mod serial;
mod session;
mod shelf;
pub mod shown;
pub mod sight;
mod sign;
mod sound;
mod source;
mod stateful;
mod stored;
mod text;
mod time;
mod timecode;
mod timeline;
pub mod together;
pub mod touch;
pub mod typeface;
pub mod unfinished;
mod unicode;
pub mod versions;
pub mod wall;
mod zone;

pub use civil::{Civil, WallClock};
pub use identity::Id;
pub use library::Head;
pub use module::links;
pub use op::Op;
pub use zone::Clocks;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;
use std::iter;
use std::ops::{ControlFlow, Range};
use std::sync::Arc;

use block::Versions;
use check::TypeAt;
use civil::Setting;
use healed::Said;
use kernel::{Blocks, By};
use lettering::Layout;
use medium::Medium;
use port::{Position, Post};
use read::{Item, Tree, apart};
use scope::OfAValue;
use session::{Anew, Block, Version};
use shelf::Shelf;
use source::{Halt, Script};
use typeface::Faces;

/// The code of a text that cannot be read (READ-04, READ-05, READ-10, READ-17, READ-19).
const UNREADABLE: &str = "E-READ-01";

/// The reason to stop at a leaf that begins with a character of which the model does not know
/// whether it is a digit (box `unicode` of `10-reading`): there it is not determined.
const UNICODE: &str = "unicode";

/// The reason to stop at a text with more lines than a line of a finding counts.
const LINES: &str = "more lines than the engine counts";

/// The reason to stop at a program whose rewrites stand for too much text, as start values that stand in each other
/// do behind `:reset` (PREV-15).
const LARGE_REWRITES: &str = "rewrites that write too much";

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

impl Size {
    /// The size that is written as `640x360`; none where that is none, or where a side is 0.
    pub fn read(text: &str) -> Option<Size> {
        let side = |text: &str| text.parse().ok().filter(|&side| side > 0);
        let (width, height) = text.split_once('x')?;
        Some(Size::Of(side(width)?, side(height)?))
    }
}

/// One thing that comes in from outside, in the order it came.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    /// The clock of the program has ticked: the engine computes one tick.
    Tick,
    /// A line `;; @ k …` of a script (ADR-0091): what happens outside in tick `k` of the island
    /// `show`. It names its tick itself, so where in a recording it stands says nothing; the
    /// lines of one stand in the order of their ticks.
    Script {
        /// The line as it is written.
        line: String,
        /// The module in whose text it stands, by its number in the block, counted from 0: that one reads the names in its
        /// value, and those that it does not see the module of what the line names (ADR-0186). A line that comes in while a
        /// program plays stands behind the text, where the recording of the run holds it, and so in the last module.
        module: usize,
    },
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
        let cuts = block::separators(text);
        let lines = block::script(text).map(|(number, line)| Input::Script {
            line: line.to_string(),
            module: block::module(&cuts, number),
        });
        let mut inputs: Vec<Input> = lines.collect();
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
    /// The two parts of a pair (DATA-02).
    Pair(Box<[Value; 2]>),
    /// The entries of a map in their order, each a key with its value (DATA-14).
    Map(Vec<(Value, Value)>),
    /// A pool.
    Pool {
        /// Its places, each with its value or empty (COLL-14).
        places: Vec<Option<Value>>,
        /// Whether it lies on the GPU (GPU-03).
        on_the_gpu: bool,
    },
    /// A value of a record of the program (REC-01).
    Record {
        /// The name of the record.
        name: String,
        /// Each field with its value, in the order of the definition.
        fields: Vec<(String, Value)>,
    },
    /// A vector: its components, in the order of their names (LIB-30, LIB-32). Four are the channels of a
    /// `Color`, multiplied with its opacity (LIB-42, RASTER-53).
    Vector(Vec<Value>),
    /// A `Stereo`, a sample for two loudspeakers: its `left` and its `right` (STEREO-56).
    Stereo(Vec<Value>),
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
    /// A point of the wall clock, a day or a time of day, as this type counts it (TIME-21).
    Civil(Civil, i64),
    /// What tells one thing from another (ID-01).
    Id(Id),
    /// The events that a tick reads from a port, in their order (PORT-05).
    Events(Events),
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
    /// What `draw` gives with more than one raster: each field with its raster, in their order (DRAW-38).
    Layers(Vec<(String, Value)>),
    /// A curve: its vertices in their order (DRAW-03).
    Curve(Vec<Value>),
    /// A mesh: its vertices in their order, three for each triangle (DRAW-19).
    Mesh(Vec<Value>),
    /// An animation: its keys in their order (ANIM-05).
    Anim(Vec<Value>),
    /// Sound that is played as a whole (FILE-19): the voices that sound together, none for silence.
    Audio(Vec<Voice>),
    /// A text that is set (LETTER-08).
    Layout(Layout),
    /// A message to a `Folder` (FILE-88).
    ToWrite {
        /// The name of the file.
        name: String,
        /// What is to stand in it: a string of a `WriteText`, or the raster of a `WriteImage`.
        content: Box<Value>,
    },
    /// A message for the network (DEVICE-91): its address and its arguments, each a number, a `Bool` or a string.
    OscMessage {
        /// The address, such as `/cue/3/go`.
        address: String,
        /// What stands behind it.
        arguments: Vec<Value>,
    },
    /// A score (SCORE-01).
    Score {
        /// Its clips in their order, each a record `Clip` (SCORE-03, SCORE-08).
        clips: Vec<Value>,
        /// The number that no clip of it has ever had (SCORE-34).
        free: i32,
        /// How far `record` has written, in the units of a `Duration`; none where it never has (SCORE-17).
        reach: Option<i64>,
    },
    /// What stands in the file of a source. No expression of a program gives it.
    Medium(Arc<Medium>),
}

/// One sound that the host plays (FILE-07).
#[derive(Clone, Debug, PartialEq)]
pub struct Voice {
    /// The name of the film or the sound.
    pub name: String,
    /// From which time in it, in the units of a `Duration`.
    pub time: i128,
    /// How loud (FILE-20).
    pub factor: f32,
    /// Where each `pan` has put it, from -1.0 on the left to 1.0 on the right, the inner one first (STEREO-47, STEREO-51).
    pub places: Vec<f32>,
    /// Which `audio` gives it (FILE-12): the way there from outside, and before it that to the element for which a function
    /// from outside of that gives it. Voices of one tick with the same way are the
    /// same `audio` several times, in this order (FILE-96). It holds for one version of the program: in the next one
    /// the nodes have other numbers.
    pub call: Vec<Step>,
}

/// A step on the way to an `audio` in a program.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// The node of the `audio` itself, or before it that of a call of an operator or of a `for-each` in which it stands.
    /// The call of a `fn` is none: all its calls in an element give the `audio` in it (FILE-96).
    At(usize),
    /// Which element of the `for-each` before it: its key, and how many before it have the same (EACH-12). So a voice
    /// goes with its element where that moves in its list.
    Element(Value, usize),
    /// Which clip of the track of a `Timeline` that the `audio` before it reads (LINE-36).
    Clip(usize),
}

/// Events, in the order in which a tick reads them (PORT-05). Two are equal where their values are, whatever messages
/// these come from.
#[derive(Clone, Debug, Default)]
pub struct Events {
    /// The value of each.
    pub values: Vec<Value>,
    /// Where each stands among the messages that a tick reads, by which `merge` orders them (EACH-33).
    pub(crate) at: Vec<Position>,
}

impl PartialEq for Events {
    fn eq(&self, other: &Self) -> bool {
        self.values == other.values
    }
}

/// The texels of a raster, all of one type (RASTER-09).
#[derive(Clone, PartialEq)]
pub enum Texels {
    /// `Int`.
    Int(Vec<i32>),
    /// `Float`.
    Float(Vec<f32>),
    /// `Bool`.
    Bool(Vec<bool>),
    /// Vectors and colours: for each component what all texels have there, the first component first.
    /// So a picture in colour is four long rows of numbers and no value for each texel.
    Vector(Vec<Texels>),
    /// Values of any other type (RASTER-08).
    Others(Vec<Value>),
}

/// Texel by texel, also where the components lie apart: `fugator run` prints a value like this.
impl fmt::Debug for Texels {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Texels::Int(of) => f.debug_tuple("Int").field(of).finish(),
            Texels::Float(of) => f.debug_tuple("Float").field(of).finish(),
            Texels::Bool(of) => f.debug_tuple("Bool").field(of).finish(),
            Texels::Vector(_) => {
                let each: Vec<Value> = self.values().collect();
                f.debug_tuple("Vector").field(&each).finish()
            }
            Texels::Others(of) => f.debug_tuple("Others").field(of).finish(),
        }
    }
}

impl Texels {
    /// How many there are.
    pub fn len(&self) -> usize {
        match self {
            Texels::Int(of) => of.len(),
            Texels::Float(of) => of.len(),
            Texels::Bool(of) => of.len(),
            Texels::Vector(components) => components.first().map_or(0, Texels::len),
            Texels::Others(of) => of.len(),
        }
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The value of one of them.
    pub fn value(&self, texel: usize) -> Value {
        match self {
            Texels::Int(of) => Value::Int(of[texel]),
            Texels::Float(of) => Value::Float(of[texel]),
            Texels::Bool(of) => Value::Bool(of[texel]),
            Texels::Vector(components) => {
                Value::Vector(components.iter().map(|of| of.value(texel)).collect())
            }
            Texels::Others(of) => of[texel].clone(),
        }
    }

    /// All of them, the first one first.
    pub fn values(&self) -> impl Iterator<Item = Value> + '_ {
        (0..self.len()).map(|texel| self.value(texel))
    }

    /// The one texel of a value on the GPU (RASTER-33).
    pub(crate) fn one(of: Value) -> Texels {
        match of {
            Value::Int(of) => Texels::Int(vec![of]),
            Value::Float(of) => Texels::Float(vec![of]),
            Value::Bool(of) => Texels::Bool(vec![of]),
            Value::Vector(of) => Texels::Vector(of.into_iter().map(Texels::one).collect()),
            other => Texels::Others(vec![other]),
        }
    }
}

/// An effect of a tick: a message that `main` sends to one of its outputs (EFFECT-01, PORT-32).
#[derive(Clone, Debug, PartialEq)]
pub struct Effect {
    /// The name of the output.
    pub target: String,
    /// The value it sends.
    pub value: Value,
    /// It is a picture that an output shows from now on (DEVICE-62), and no message.
    pub is_shown: bool,
    /// How that lies on an output of another size (RASTER-27, DEVICE-71).
    pub fit: medium::Fit,
    /// Such a picture goes out to other programs, and no screen of this computer is there for it (NDI-09).
    pub is_sent_out: bool,
}

/// Why an expression has no value in a tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lack {
    /// The text of its `Error` (FAIL-17), `_` at a hole (FAIL-18).
    pub text: Arc<str>,
    /// Whether that began at a hole.
    pub unfinished: bool,
    /// Whether the limit of the depth lies in what it stands in (PURE-26): nothing there holds state or has an effect, so
    /// what stands behind it need not be computed.
    pub(crate) is_too_deep: bool,
}

/// What one tick gives: the value of the program and its effects in their order.
#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    /// The value of the program in this tick; none where `main` has no expression (TICK-04), and where the last one
    /// lacks a value.
    pub value: Option<Value>,
    /// Why that lacks one (FAIL-01).
    pub lack: Option<Lack>,
    /// The effects of this tick, in their order.
    pub effects: Vec<Effect>,
    /// Whether `Panic` is on when this tick ends: what an output for a picture shows is black, whatever the program gives it
    /// (CUE-49, CUE-50).
    pub is_dark: bool,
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
        /// Where the program gives that reason, if it is one place that the engine knows.
        at: Option<Place>,
    },
}

/// A place of the program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The word that stands there: a name, or a line of a script.
    pub word: Option<String>,
    /// The line, counted from 1.
    pub line: u32,
}

/// A program as a run is given it.
#[derive(Clone, Copy)]
struct Given<'a> {
    program: Program<'a>,
    /// The fonts that one has for it, if one says that.
    faces: Option<&'a Faces>,
}

impl<'a> Given<'a> {
    fn new(program: Program<'a>) -> Given<'a> {
        Given {
            program,
            faces: None,
        }
    }

    /// The same with another text.
    fn with(self, text: &'a str) -> Given<'a> {
        let size = self.program.size;
        Given {
            program: Program { text, size },
            ..self
        }
    }
}

/// Why the engine stops, and where the program gives the reason.
struct Stopped {
    reason: &'static str,
    at: Option<Place>,
    /// What is found all the same, where it does not know the rest.
    sure: Vec<Finding>,
    /// How many versions had come, in a run over several ones.
    came: Option<usize>,
}

impl Stopped {
    /// The reason, and the word at the place that gives it.
    fn said(&self) -> String {
        match self.at.as_ref().and_then(|at| at.word.as_ref()) {
            Some(word) => format!("{}: {word}", self.reason),
            None => self.reason.to_string(),
        }
    }
}

impl From<&'static str> for Stopped {
    fn from(reason: &'static str) -> Stopped {
        Stopped {
            reason,
            at: None,
            sure: Vec::new(),
            came: None,
        }
    }
}

/// Reads, checks and computes a program for each tick of the recording.
pub fn run(program: &Program<'_>, recording: &Recording) -> Outcome {
    run_with(program, recording, By::of(None))
}

/// The same, where the CPU computes these rasters in blocks.
pub fn run_in_blocks(program: &Program<'_>, recording: &Recording, blocks: Blocks) -> Outcome {
    run_with(program, recording, By::Cpu(blocks))
}

/// The same, where the device computes the texels of every raster: of a `generate`, and of what is
/// lifted; and the body of a `for-each` over a pool on the GPU for its elements. What it cannot
/// compute stops the program with a reason; nothing goes back to the CPU by itself (GPU-09).
pub fn run_on(
    program: &Program<'_>,
    recording: &Recording,
    device: &mut (dyn kernel::Device + 'static),
) -> Outcome {
    run_with(program, recording, By::of(Some(device)))
}

fn run_with(program: &Program<'_>, recording: &Recording, by: By<'_>) -> Outcome {
    let mut computed = Vec::new();
    let mut outcome = run_by(Given::new(*program), recording, by, &mut |tick| {
        computed.push(tick);
        ControlFlow::Continue(())
    });
    if let Outcome::Values { ticks, .. } = &mut outcome {
        *ticks = computed;
    }
    outcome
}

/// The same, where `each` gets every tick as soon as it is computed and nothing keeps it, so that a
/// long run takes no more memory than a short one; the list of ticks in the outcome stays empty. Its texts are
/// set in these fonts. The run ends early where `each` breaks it off. Where the engine cannot go on in a
/// later tick, `each` has got those before it.
pub fn run_each(
    program: &Program<'_>,
    faces: &Faces,
    recording: &Recording,
    device: Option<&mut (dyn kernel::Device + 'static)>,
    each: &mut dyn FnMut(Tick) -> ControlFlow<()>,
) -> Outcome {
    let given = Given {
        faces: Some(faces),
        ..Given::new(*program)
    };
    run_by(given, recording, By::of(device), each)
}

fn run_by(
    given: Given<'_>,
    recording: &Recording,
    by: By<'_>,
    each: &mut dyn FnMut(Tick) -> ControlFlow<()>,
) -> Outcome {
    let each = &mut |tick| each(as_written(tick));
    let program = given.program;
    // Beside other versions a line stands for what lay there before the first one.
    let happens = |version: &Version<'_>, script: &Script<'_>| {
        let last = block::last_module(version.text);
        let happens = script.happens(version, None, |value, of, clock| {
            value_beside(version, program.size, &value.up_to(last), of, clock)
        });
        happens.map(|happens| (happens, script.computer.clone()))
    };
    let result = match block::versions(program.text) {
        Err((line, reason)) => Err(stop(at_a_line(program.text, line, reason), Vec::new())),
        Ok(None) => {
            let text = program.text;
            of_versions(&[text], &[], given, recording, |block, script, _| {
                let ran = happens(&block.versions[0], script).and_then(|script| {
                    let (inputs, came) = (&mut recording.inputs().iter(), &mut Vec::new());
                    session::run(block, inputs, script, by, came, each)
                });
                ran.map_err(|halt| in_a_script(text, recording, halt))
            })
        }
        Ok(Some(Versions { texts, stages })) => {
            let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
            of_versions(&texts, &stages, given, recording, |block, script, _| {
                let versions = block.versions;
                let mut came = Vec::new();
                let ran = happens(&versions[0], script).and_then(|script| {
                    let inputs = &mut recording.inputs().iter();
                    session::run(block, inputs, script, by, &mut came, each)
                });
                ran.map_err(|halt| match halt.line {
                    Some(_) => in_a_script(program.text, recording, halt),
                    None => at_a_stage(versions, &stages, came.len(), halt.reason),
                })
            })
        }
    };
    result.unwrap_or_else(|outcome| outcome)
}

/// A tick with the names as the program writes them.
fn as_written(mut tick: Tick) -> Tick {
    let effects = tick.effects.iter_mut().map(|of| &mut of.value);
    let values = tick.value.iter_mut().chain(effects);
    values.for_each(module::as_written);
    tick
}

/// Reads and checks each version of a program on its own (ADR-0076) and, where none has an error,
/// computes them in this way, with the script of the recording and the findings. What it cannot
/// compute comes back as the error. The stages say which version comes when.
fn of_versions(
    texts: &[&str],
    stages: &[block::Stage],
    given: Given<'_>,
    recording: &Recording,
    computed: impl FnOnce(Block<'_, '_>, &Script<'_>, &[Finding]) -> Result<(), Stopped>,
) -> Result<Outcome, Outcome> {
    let nothing = |reason: &'static str| stop(reason, Vec::new());
    let mut findings = Vec::new();
    let mut trees = Vec::new();
    for (k, text) in texts.iter().enumerate() {
        match read_as_far(text).map_err(nothing)? {
            Ok(tree) => trees.push((k, tree)),
            Err(finding) => findings.push(finding),
        }
    }
    let pairs: Vec<apart::Names> = trees
        .iter()
        .map(|(_, tree)| apart::Names::of(tree))
        .collect();
    let trees = trees.into_iter().zip(&pairs);
    let trees = trees.map(|((k, tree), pairs)| (k, tree.with_pairs_apart(pairs)));
    let trees: Vec<_> = trees.collect();
    let programs = trees
        .iter()
        .map(|(k, tree)| module::read(texts[*k], tree, None));
    let mut programs = programs.collect::<Result<Vec<_>, _>>().map_err(nothing)?;
    let mut script = Script::default();
    let mut versions: Vec<Version<'_>> = Vec::new();
    // Why its script cannot be read, which matters only beside no error.
    let mut unread = None;
    let are_many = texts.len() > 1;
    for ((k, read), program) in trees.iter().zip(&mut programs) {
        if let Some(before) = versions.last() {
            before.calls(read, program);
        }
        let version = version(given.with(texts[*k]), read, program, are_many);
        let version = version.map_err(|of| stop(of, Vec::new()))?;
        if *k == 0 {
            // Beside other versions a script stands only for what it says of the computer and of what was stored.
            let read = match stages {
                [] => Ok(()),
                _ => source::fits_several_versions(recording),
            };
            let program = (&version.tree, version.modules);
            let lines = read.and_then(|()| Script::of(program, &version.scoped, recording));
            match lines {
                Ok(lines) => script = lines,
                Err(of) => unread = Some(in_a_script(given.program.text, recording, of)),
            }
        }
        findings.extend(version.checked.findings.iter().cloned());
        versions.push(version);
    }
    let read_again = Shelf::new();
    let mut anew = |k: usize, before: &Version<'_>| {
        let (at, read) = &trees[k];
        let mut program = module::read(texts[*at], read, None)?;
        before.calls(read, &mut program);
        let program = read_again.keep(program);
        let version = version(given.with(texts[*at]), read, program, true);
        version.map_err(|of| of.reason)
    };
    for (pair, places) in versions.windows(2).zip(trees.windows(2)) {
        // Between them no version is left out that cannot be read.
        if places[0].0 + 1 == places[1].0 {
            findings.extend(renamed([&pair[0], &pair[1]]));
        }
    }
    let are_readable = trees.iter().zip(0..).take_while(|((k, _), at)| k == at);
    let readable = &versions[..are_readable.count()];
    let of_hints =
        hinted(readable, stages, &mut anew, &script.computer).map_err(|of| stop(of, Vec::new()))?;
    findings.extend(of_hints.iter().map(|(_, of)| of.clone()));
    let mut findings = passed(&versions, findings)?;
    if let Some(of) = versions.iter().find(|of| of.scoped.leaves_a_lamp_open) {
        return Err(stop(of.stopped(part::HOLES), findings));
    }
    if let Some(of) = unread {
        return Err(stop(of, findings));
    }
    let block = Block {
        versions: &versions,
        stages,
        anew: &mut anew,
    };
    let computed = computed(block, &script, &findings);
    if let Err(Stopped {
        came: Some(came), ..
    }) = &computed
    {
        // What a run finds at the hints of a version it finds when that comes.
        findings.retain(|of| !of_hints.iter().any(|(k, later)| k >= came && later == of));
    }
    match computed {
        Ok(()) => Ok(Outcome::Values {
            findings,
            ticks: Vec::new(),
        }),
        Err(of) if of.at.is_some() || of.reason == part::HINTS => Err(stop(of, findings)),
        // In a tick: of several versions the first that has such a place.
        Err(of) => {
            let mut stopped = versions.iter().map(|version| version.stopped(of.reason));
            let of = stopped.find(|of| of.at.is_some()).unwrap_or(of);
            Err(stop(of, findings))
        }
    }
}

/// Why a run over versions stops after so many stages have come. Only the version that came last has the hint at which its
/// swap stops, whatever hints stand in others.
fn at_a_stage(
    versions: &[Version<'_>],
    stages: &[block::Stage],
    came: usize,
    reason: &'static str,
) -> Stopped {
    let of = match stages[..came].last() {
        Some(stage) if reason == part::HINTS => versions[stage.version].stopped(reason),
        _ => reason.into(),
    };
    Stopped {
        came: Some(came),
        ..of
    }
}

/// Why the engine stops, and the line of the script that stops it, where one does and the script is that of
/// the text.
fn in_a_script(text: &str, recording: &Recording, halt: Halt) -> Stopped {
    let Halt {
        reason,
        line: Some(k),
    } = halt
    else {
        return halt.reason.into();
    };
    let of_recording = recording.inputs().iter().filter_map(|input| match input {
        Input::Script { line, .. } => Some(line.as_str()),
        Input::Tick => None,
    });
    let line = block::script(text).nth(k);
    match line.filter(|of| of_recording.clone().nth(k) == Some(of.1)) {
        Some((line, _)) => at_a_line(text, line, reason),
        None => reason.into(),
    }
}

/// Why the engine stops at this line of a text, counted from 1.
fn at_a_line(text: &str, line: u32, reason: &'static str) -> Stopped {
    let word = text.split('\n').nth(line as usize - 1);
    let word = word.map(|word| word.trim_matches(read::is_space).to_string());
    Stopped {
        at: Some(Place { word, line }),
        ..reason.into()
    }
}

/// The tree of a text with the calls in the place of its chains, or the finding of one that cannot be read; or the
/// reason to stop.
fn read_as_far(text: &str) -> Result<Result<read::Tree<'_>, Finding>, &'static str> {
    match read::read(text) {
        Ok(tree) => module::written_out(text, tree, None).map(Ok),
        Err(read::Failure::Error { line }) => Ok(Err(unreadable(line))),
        Err(read::Failure::Lines) => Err(LINES),
    }
}

/// The codes of the errors in such a program, which can be read; none where nobody knows them all. Or the reason to stop.
fn errors_of(text: &str) -> Result<Option<HashSet<String>>, &'static str> {
    let Ok(tree) = read_as_far(text)? else {
        return Ok(None);
    };
    let written = module::read(text, &tree, None)?;
    let program = Program {
        text,
        size: Size::Without,
    };
    let version = version(Given::new(program), &tree, &written, false).map_err(|of| of.reason)?;
    let errors = version
        .checked
        .findings
        .into_iter()
        .filter(Finding::is_error);
    let errors = errors.map(|of| of.code).collect();
    let is_open = version.checked.open.is_some() || version.scoped.leaves_a_lamp_open;
    Ok((!is_open).then_some(errors))
}

/// What the checker finds in a program of one version, without computing anything; none where the engine
/// cannot say all of it.
fn findings_of(program: &Program<'_>) -> Option<Vec<Finding>> {
    let mut found = Vec::new();
    let mut types = Vec::new();
    findings_and_types(program, |findings| {
        found = findings;
        (Vec::new(), &mut types)
    })?;
    Some(found)
}

/// What hangs on the names of a program, beside what the checker finds in it.
#[derive(Default)]
struct Named {
    findings: Vec<Finding>,
    /// Why the engine does not compute the program, nor know whether there is an error that it does not name.
    open: Option<Stopped>,
    /// Where the numbers of `random` come from ([`scope::identity::of_random`]).
    places: Vec<String>,
    /// What it does in a tick, in its order ([`scope::identity::of_effects`]).
    deeds: Vec<scope::identity::Deed>,
    /// In which order a tick reads what comes at once ([`scope::identity::of_senders`]).
    senders: Vec<usize>,
    /// For each step of a call that an own sign computes, where in the text the call and the sign begin (SIGN-05).
    signs: Vec<(usize, usize)>,
}

impl Named {
    fn errors(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|of| of.is_error())
    }
}

/// Says this of a program of one version, without computing anything; none where the engine cannot say all of it.
fn named(program: &Program<'_>) -> Option<Named> {
    named_or_stops(program).ok()
}

/// The same, or the reason to stop.
fn named_or_stops(program: &Program<'_>) -> Result<Named, Stopped> {
    let tree = match read_as_far(program.text)? {
        Ok(tree) => tree,
        Err(finding) => {
            let findings = vec![finding];
            return Ok(Named {
                findings,
                ..Named::default()
            });
        }
    };
    let pairs = apart::Names::of(&tree);
    let tree = tree.with_pairs_apart(&pairs);
    let written = module::read(program.text, &tree, None)?;
    let version = version(Given::new(*program), &tree, &written, false)?;
    let places = scope::identity::of_random(&version.tree, &version.scoped);
    let lamp = version.scoped.leaves_a_lamp_open.then_some(part::HOLES);
    let nodes = version.tree.nodes();
    let start = |of: &read::Node<'_>| of.range().start;
    let signs = nodes.iter();
    let signs = signs.filter_map(|of| Some((start(of), start(&nodes[of.sign()?]))));
    Ok(Named {
        open: version.checked.open.or(lamp).map(|of| version.stopped(of)),
        signs: signs.collect(),
        places,
        deeds: scope::identity::of_effects(&version.tree, &version.scoped),
        senders: scope::identity::of_senders(&version.tree, &version.scoped),
        findings: version.checked.findings,
    })
}

/// Gives what the checker finds in such a program, and then writes what it knows of the expressions that stand at these
/// bytes of the text, a hole or any other; none where the engine cannot say all of it.
fn findings_and_types<'o>(
    program: &Program<'_>,
    wants: impl FnOnce(Vec<Finding>) -> (Vec<Range<usize>>, &'o mut Vec<Option<TypeAt>>),
) -> Option<()> {
    let Program { text, size } = *program;
    let tree = match read_as_far(text).ok()? {
        Ok(tree) => tree,
        Err(finding) => {
            wants(vec![finding]);
            return Some(());
        }
    };
    let pairs = apart::Names::of(&tree);
    let tree = tree.with_pairs_apart(&pairs);
    let written = module::read(text, &tree, None).ok()?;
    let version = version(Given::new(Program { text, size }), &tree, &written, false).ok()?;
    let (at, types) = wants(version.checked.findings);
    if !at.is_empty() {
        let (tree, scoped) = (&version.tree, &version.scoped);
        // Of what a rewrite writes out the first node holds the others that stand at the same bytes.
        let nodes = tree.nodes().iter().enumerate().rev();
        let nodes = nodes.map(|(node, of)| (of.range(), node));
        let nodes: HashMap<Range<usize>, usize> = nodes.collect();
        let known: Vec<usize> = at.iter().filter_map(|of| nodes.get(of).copied()).collect();
        let mut known = check::types_at(tree, scoped, &known).into_iter();
        types.extend(at.iter().map(|of| nodes.get(of).and_then(|_| known.next())));
    }
    Some(())
}

/// The tree of a program with its rewrites written out, what its names mean and what is found in it, or the reason to
/// stop. It may be a version among others.
fn checked<'a>(
    tree: read::Tree<'a>,
    modules: &'a module::Modules,
    given: Given<'_>,
    are_many: bool,
) -> Result<(read::Tree<'a>, scope::Scoped, check::Checked), &'static str> {
    let (tree, mut scoped) = resolved(tree, modules, given.program.size)?;
    scoped.versions = are_many;
    scoped.faces = given.faces.cloned().unwrap_or_default();
    let (scoped, mut checked) = check::check(&tree, modules, scoped);
    if tree.has_clips_beside() {
        counted_once(&tree, &scoped, modules, &mut checked.findings);
    }
    Ok((tree, scoped, checked))
}

/// What is found in the `fn` of a clip counts where it stands in its `Timeline`, and not once more beside each form that reads
/// its track (LINE-41): as often as in the program in which none stands there, but once at least. What is dear in every tick
/// has been counted by its place.
fn counted_once(
    tree: &read::Tree<'_>,
    scoped: &scope::Scoped,
    modules: &module::Modules,
    findings: &mut Vec<Finding>,
) {
    let timelines = scoped.outside.timelines.iter();
    let functions = timelines.flat_map(|of| &of.tracks);
    let functions = functions.flat_map(|track| track.functions());
    let lines = functions.flat_map(|(_, function)| function..tree.end(function));
    let lines: HashSet<u32> = lines.map(|node| tree.nodes()[node].line).collect();
    let mut seen = HashSet::new();
    let is_there = |of: &Finding| of.code != "W-KOSTEN-02" && lines.contains(&of.line);
    if findings
        .iter()
        .filter(|of| is_there(of))
        .all(|of| seen.insert(of.clone()))
    {
        return;
    }
    let tree = tree.without_clips();
    let mut alone = scope::resolve(&tree, modules, scoped.size);
    alone.versions = scoped.versions;
    alone.faces.clone_from(&scoped.faces);
    let (_, alone) = check::check(&tree, modules, alone);
    let mut most: HashMap<Finding, usize> = HashMap::new();
    for of in alone.findings {
        *most.entry(of).or_default() += 1;
    }
    let mut seen: HashMap<Finding, usize> = HashMap::new();
    findings.retain(|of| {
        let seen = seen.entry(of.clone()).or_default();
        *seen += 1;
        !is_there(of) || *seen <= most.get(of).copied().unwrap_or(1)
    });
}

/// The names of a program that can be repaired, by where they stand in what is written.
fn names_to_repair(
    written: &read::Tree<'_>,
    tree: &read::Tree<'_>,
    scoped: &scope::Scoped,
    modules: &module::Modules,
) -> healed::Names {
    let names = module::declarations(written).into_iter();
    let names = names.filter_map(|of| written.children(of).get(1).copied());
    let unnamed: Vec<usize> = names
        .filter(|&name| written.leaf(name) == Some("_"))
        .collect();
    if scoped.doubled.is_empty() && scoped.brought_twice.is_empty() && unnamed.is_empty() {
        return healed::Names::default();
    }
    // What the rewrites wrote out stands no more where a name was given.
    let places = written.nodes().iter().enumerate();
    let places: HashMap<Range<usize>, usize> =
        places.map(|(node, of)| (of.range(), node)).collect();
    let there = |node: usize| places.get(&tree.nodes()[node].range()).copied();
    let doubled = scoped.doubled.iter().map(|places_of| {
        let of = places_of.iter().filter_map(|of| {
            Some(healed::Named {
                name: there(of.name)?,
                form: of.form.and_then(there),
            })
        });
        of.collect()
    });
    let mut brought: BTreeMap<(usize, String), Vec<HashMap<usize, String>>> = BTreeMap::new();
    for &node in &scoped.brought_twice {
        let (first, fields) = module::before_its_fields(tree.leaf(node).expect("a word"));
        let of = (modules.in_the_block(tree, node), first.to_string());
        let Some((others, node)) = modules.brought_twice.get(&of).zip(there(node)) else {
            continue;
        };
        let names = brought.entry(of);
        let names = names.or_insert_with(|| vec![HashMap::new(); others.len()]);
        for (names, other) in names.iter_mut().zip(others) {
            names.insert(node, format!("{other}{fields}"));
        }
    }
    healed::Names {
        doubled: doubled.collect(),
        brought: brought.into_values().flatten().collect(),
        words: match unnamed.is_empty() {
            true => Vec::new(),
            false => words_for_a_declaration(tree, scoped),
        },
        unnamed,
    }
}

/// The words of the program that a declaration can have for a name so that a form means it by them, and one of the others.
fn words_for_a_declaration(tree: &read::Tree<'_>, scoped: &scope::Scoped) -> Vec<String> {
    let used = scoped.uses.iter().map(|of| of.node);
    let of_values: HashSet<usize> = used
        .chain(scoped.bindings.iter().map(|of| of.name))
        .collect();
    let (mut words, mut others) = (BTreeSet::new(), BTreeSet::new());
    for node in 0..tree.size() {
        let Some(word) = tree.leaf(node) else {
            continue;
        };
        if matches!(leaf::kind(word), leaf::Kind::Name | leaf::Kind::FieldPath) {
            let is_no_name = tree.headed_by(node).is_some() || of_values.contains(&node);
            let of = if is_no_name { &mut others } else { &mut words };
            of.insert(module::before_its_fields(word).0.to_string());
        }
    }
    let other = others.into_iter().rfind(|word| !words.contains(word));
    words.into_iter().chain(other).collect()
}

/// A program resolved and checked, or the reason to stop. It may be a version among others.
fn version<'b>(
    given: Given<'b>,
    read: &read::Tree<'b>,
    program: &'b module::Written,
    are_many: bool,
) -> Result<Version<'b>, Stopped> {
    let text = given.program.text;
    let written = program.tree(read);
    let (tree, scoped, mut found) =
        looked_at(program.tree(read), &program.modules, given, are_many)?;
    let mut sure = Vec::new();
    let repairs = names_to_repair(&written, &tree, &scoped, &program.modules);
    if found.unstated.is_none() && !repairs.are_none() {
        let said = |tree: &read::Tree<'_>, found: &check::Checked| {
            let at = |&(reason, node): &(&'static str, usize)| {
                let mut text = tree
                    .leaf(node)
                    .or_else(|| tree.head(node))
                    .unwrap_or_default()
                    .to_string();
                // One at a definition is that of its name, but the size of an island has none.
                if text.starts_with("def")
                    && reason != part::ISLAND_RASTERS
                    && let Some(name) = tree.children(node).get(1)
                {
                    text.extend(tree.leaf(*name));
                }
                (reason, tree.nodes()[node].line, text)
            };
            let mut stops: HashSet<(&str, u32, String)> =
                found.unknown.stops.iter().map(at).collect();
            let anywhere = found.open.filter(|_| stops.is_empty());
            let anywhere = found.unknown.placeless.or(anywhere);
            stops.extend(anywhere.map(|reason| (reason, 0, String::new())));
            let findings = found.findings.iter();
            Said {
                found: findings.map(|of| (of.code.clone(), of.line)).collect(),
                stops,
                unstated: found.unstated,
            }
        };
        let told = said(&tree, &found);
        let healed = repairs.healed(&written, &told, &mut |repaired| {
            let (tree, _, found) = looked_at(repaired, &program.modules, given, are_many)?;
            Ok(said(&tree, &found))
        });
        match healed {
            Ok(healed) => {
                let findings = &mut found.findings;
                findings.retain(|of| !healed.contains(&(of.code.clone(), of.line)));
            }
            Err(reason) => {
                found.unstated = Some(reason);
                // No repair takes away what is found on a name.
                let of_names = found
                    .findings
                    .iter()
                    .filter(|of| healed::is_of_a_name(&of.code));
                sure.extend(of_names.cloned());
            }
        }
    }
    let checked = found;
    match checked.unstated {
        Some(reason) => Err(Stopped {
            sure,
            ..at_its_place(&tree, &scoped, &checked, reason)
        }),
        None => Ok(Version {
            text,
            size: given.program.size,
            written,
            modules: &program.modules,
            same: tree.same_as_the_first(),
            tree,
            scoped,
            checked,
        }),
    }
}

/// The same as [`checked`], but it stops where the model reads a `cond` in another way than the rules say and that matters.
fn looked_at<'a>(
    of_the_program: read::Tree<'a>,
    modules: &'a module::Modules,
    given: Given<'_>,
    are_many: bool,
) -> Result<(read::Tree<'a>, scope::Scoped, check::Checked), &'static str> {
    let (tree, mut scoped, mut found) = checked(of_the_program.clone(), modules, given, are_many)?;
    if let Some(node) = found.misread.filter(|_| found.unstated.is_none()) {
        // It matters only where the model finds something else.
        let as_the_model = of_the_program.misread();
        let (.., misread) = checked(as_the_model, modules, given, are_many)?;
        let differs = misread.unstated.is_some() || misread.findings != found.findings;
        if differs || misread.typed != found.typed {
            scoped.stops_at(node, part::FAULT);
            match differs {
                true => found.unstated = Some(part::FAULT),
                false => _ = found.open.get_or_insert(part::FAULT),
            }
        }
    }
    Ok((tree, scoped, found))
}

/// What is found between a version and the next one (STORE-19).
fn renamed(versions: [&Version<'_>; 2]) -> Vec<Finding> {
    stored::renamed(versions.map(|of| (&of.written, of.modules)))
}

/// What is found at the hints of each version that a stage brings, seen from the version that runs when it comes: where a
/// swap was refused that is the one before (SWAP-48). Behind a version that does not run nothing is found, and nothing
/// where the engine does not know what a hint names, as the swap itself stops there. Each stands with the number of its
/// stage.
fn hinted<'v>(
    versions: &[Version<'v>],
    stages: &[block::Stage],
    anew: Anew<'_, 'v>,
    says: &[pace::Host],
) -> Result<Vec<(usize, Finding)>, Stopped> {
    let runs = |of: &Version<'_>| {
        let is_open = of.checked.open.is_some() || of.scoped.leaves_a_lamp_open;
        !is_open && !of.checked.findings.iter().any(Finding::is_error)
    };
    if !versions.first().is_some_and(runs) {
        return Ok(Vec::new());
    }
    let stages = stages.iter();
    let stages = stages.take_while(|stage| versions.get(stage.version).is_some_and(runs));
    let stages: Vec<block::Stage> = stages.cloned().collect();
    let has_a_hint = |of: &Version<'_>| {
        let mut tops = of.tree.tops().iter();
        tops.any(|&top| moved::is_one(&of.tree, top))
    };
    let of = |running: usize, k: usize| {
        let (before, to) = (&versions[running], &versions[stages[k].version]);
        hinted_between([before, to])
    };
    // Which version runs takes a run to that tick to say. Mostly it is all the same for what is found.
    let is_open = |k: usize| {
        let before = iter::once(0).chain(stages[..k].iter().map(|stage| stage.version));
        let mut before: Vec<usize> = before.collect();
        before.sort_unstable();
        before.dedup();
        before.len() > MOST_BEFORE || {
            let mut found = before.into_iter().map(|running| of(running, k));
            let first = found.next();
            !found.all(|of| Some(of) == first)
        }
    };
    let with_hints = (0..stages.len()).filter(|&k| has_a_hint(&versions[stages[k].version]));
    let with_hints: Vec<(usize, bool)> = with_hints.map(|k| (k, is_open(k))).collect();
    let (mut running, mut ran) = (Vec::new(), Ok(()));
    if let Some(&(last, _)) = with_hints.iter().rev().find(|(_, is_open)| *is_open) {
        let stages = &stages[..=last];
        let inputs = &mut iter::repeat_n(&Input::Tick, stages[last].after.saturating_add(1));
        let go_on = &mut |_| ControlFlow::Continue(());
        let by = By::of(None);
        let block = Block {
            versions,
            stages,
            anew,
        };
        let script = (Vec::new(), says.to_vec());
        ran = session::run(block, inputs, script, by, &mut running, go_on);
    }
    let mut out: Vec<(usize, Finding)> = Vec::new();
    for (k, is_open) in with_hints {
        let running = match (is_open, running.get(k)) {
            (true, Some(&running)) => running,
            (true, None) => {
                let halt = ran.expect_err("the run did not come so far");
                return Err(at_a_stage(versions, &stages, running.len(), halt.reason));
            }
            (false, _) => 0,
        };
        let Some(found) = of(running, k) else {
            break;
        };
        for of in found {
            if !out.iter().any(|(_, known)| *known == of) {
                out.push((k, of));
            }
        }
    }
    Ok(out)
}

/// With so many versions of which one can run a run says it sooner than what is found from each.
const MOST_BEFORE: usize = 8;

/// What is found at the hints of a version that comes after the first one: one that this has taken already can go
/// (W-HINWEIS-28, SWAP-48), and one that has no effect says so (W-SWAP-01, SWAP-45). None where the engine does not know
/// what a hint names.
fn hinted_between(versions: [&Version<'_>; 2]) -> Option<Vec<Finding>> {
    let said = compute::said(versions.map(Version::side)).ok()?;
    let tree = &versions[1].tree;
    let finding = |code: &str, node: usize| Finding {
        code: code.to_string(),
        line: tree.nodes()[node].line,
    };
    let old = said.old.iter().map(|&node| finding("W-HINWEIS-28", node));
    let idle = said.idle.iter().map(|&node| finding("W-SWAP-01", node));
    Some(old.chain(idle).collect())
}

fn in_order(findings: &mut [Finding]) {
    findings.sort_by(|a, b| (a.line, &a.code).cmp(&(b.line, &b.code)));
}

/// The findings in their order, where none is an error and the engine can compute these versions; else
/// the outcome.
fn passed(versions: &[Version<'_>], mut findings: Vec<Finding>) -> Result<Vec<Finding>, Outcome> {
    in_order(&mut findings);
    if findings.iter().any(Finding::is_error) {
        return Err(Outcome::Error { findings });
    }
    let mut open = versions.iter().filter_map(|of| {
        let reason = of.checked.open?;
        Some(of.stopped(reason))
    });
    match open.next() {
        Some(of) => Err(stop(of, findings)),
        None => Ok(findings),
    }
}

impl Version<'_> {
    /// Gives what wandered between the modules of a program that comes after this one the names that a run has for it.
    fn calls(&self, read: &read::Tree<'_>, program: &mut module::Written) {
        let new = program.tree(read);
        let both = [(&self.written, self.modules), (&new, &program.modules)];
        let called = compute::called(both);
        program.call(read, called);
    }

    /// Whether something in it stands in another module of this version, which does not call it so yet.
    fn has_what_wanders_to(&self, version: &Version<'_>) -> bool {
        let both = [self, version].map(|of| (&of.written, of.modules));
        compute::called(both) != version.modules.called
    }

    /// Why it stops, before a tick or in one, and the first place that gives this reason, if one does.
    fn stopped(&self, reason: &'static str) -> Stopped {
        at_its_place(&self.tree, &self.scoped, &self.checked, reason)
    }
}

/// Why the engine stops at a program, and the first place that gives this reason, if one does.
fn at_its_place(
    tree: &read::Tree<'_>,
    scoped: &scope::Scoped,
    checked: &check::Checked,
    reason: &'static str,
) -> Stopped {
    let of_a_type = checked.place.filter(|of| of.0 == reason);
    let of_a_hint = || match reason {
        part::HINTS => moved::at_which_it_stops(tree),
        _ => None,
    };
    let node = scoped.place(reason).or(of_a_type.map(|of| of.1));
    let node = node.or_else(of_a_hint);
    let at = node.map(|node| place_of(tree, node));
    Stopped {
        at,
        ..reason.into()
    }
}

/// Where this stands.
fn place_of(tree: &read::Tree<'_>, node: usize) -> Place {
    Place {
        // A text in quotes is no word, and it can hold more than one line.
        word: tree
            .leaf(node)
            .or_else(|| tree.head(node))
            .filter(|word| !word.starts_with('"'))
            .map(|word| module::without_a_mark(word).into_owned()),
        line: tree.nodes()[node].line,
    }
}

/// Resolves a program, or names the reason to stop: a part of it that the engine lacks. Which names a program binds says
/// where the head of a rewrite is one and where a name is that of an operator of the library, and the types say which
/// calls of `+`, `-`, `*` and `/` are ones of an own sign (SIGN-05), of which the type that such a call gives can tell what
/// the next one means: the tree that comes back has every rewrite written out (REWRITE-02), has the `fn` that calls an
/// operator in the place of its bare name (LIB-63) and names all these calls.
fn resolved<'a>(
    mut tree: read::Tree<'a>,
    modules: &'a module::Modules,
    size: Size,
) -> Result<(read::Tree<'a>, scope::Scoped), &'static str> {
    let mut leaves = (0..tree.size()).filter_map(|node| tree.leaf(node));
    if leaves.any(|leaf| leaf::kind(leaf) == leaf::Kind::Unsure) {
        return Err(UNICODE);
    }
    let mut are_called = false;
    loop {
        let scoped = scope::resolve(&tree, modules, size);
        if !scoped.rewrites.is_empty() || !scoped.clips.is_empty() {
            let (rewrites, clips) = (&scoped.rewrites, &scoped.clips);
            let written = tree.rewritten(rewrites, clips, &modules.names_of_cells);
            tree = written.ok_or(LARGE_REWRITES)?;
            continue;
        }
        // Once: a name whose uses want different numbers of arguments stays as it is (LIB-63).
        if !scoped.bare.is_empty() && !are_called {
            let names = check::numbers_of_names(&tree, &scoped);
            if names.values().any(|&count| count > read::MOST_PARAMETERS) {
                return Err(LARGE_REWRITES);
            }
            tree = tree.with_names_called(&names);
            are_called = true;
            continue;
        }
        if scoped.defops.iter().all(|defop| defop.sign.is_none()) {
            return Ok((tree, scoped));
        }
        let calls = check::own_calls(&tree, &scoped);
        if calls.is_empty() {
            return Ok((tree, scoped));
        }
        tree = tree.with_signs(&calls);
    }
}

/// The value of an expression that a script writes, or one of this type that stands in a definition, while the wall clock
/// stands like this. It is checked and computed with the definitions of the program, which has this text and no error, as
/// one more expression behind it, whose names these modules read (MOD-01, ADR-0186).
fn value_beside(
    version: &Version<'_>,
    size: Size,
    value: &source::Written<'_>,
    of: Option<OfAValue>,
    clock: Option<&Setting>,
) -> Result<Value, &'static str> {
    let (value, by) = (value.text.as_ref(), value.by);
    // To read a large program again can take longer than a tick.
    let hides = (by.line == block::last_module(version.text)).then_some(&version.modules.hides);
    let needs_a_definition = match &of {
        Some(OfAValue::Is(of) | OfAValue::Says(of)) => of.names_a_definition(),
        None => false,
    };
    let (text, forms, by) = match !needs_a_definition && is_the_same_anywhere(value, hides) {
        true => ("", 0, module::Readers::alone(0)),
        false => (version.text, version.tree.tops().len(), by),
    };
    let behind = format!("{text}\n{value}\n");
    let read = read::read(&behind).map_err(|_| source::NO_LINE)?;
    let read = module::written_out(&behind, read, Some(by))?;
    let pairs = apart::Names::of(&read);
    let read = read.with_pairs_apart(&pairs);
    let mut program = module::read(&behind, &read, Some(by))?;
    program.call(&read, version.modules.called.clone());
    let tree = program.tree(&read);
    let tree = tree.with_values_behind(forms);
    let (tree, mut scoped) = resolved(tree, &program.modules, size)?;
    scoped.faces = version.scoped.faces.clone();
    // The same definitions have the same numbers beside the value.
    scoped.of_a_value = of;
    let (scoped, checked) = check::check(&tree, &program.modules, scoped);
    let node = tree.values()[0];
    // What has a finding, reads, acts or has state is no value of a script. That nothing fixes the type of a `Result`
    // is none: the output that delivers it says it (FILE-89).
    let first = tree.nodes()[node].line;
    let is_a_result = matches!(tree.head(node), Some("Ok" | "Err"));
    let is_fixed = |of: &Finding| is_a_result && of.code == "E-TYP-01";
    let mut findings = checked.findings.iter().filter(|of| of.line >= first);
    if findings.any(|of| !is_fixed(of)) {
        return Err(source::NO_LINE);
    }
    if let Some(reason) = checked.unstated.or(checked.open) {
        return Err(reason);
    }
    // A name of a module that does not belong to the program is left as it is written.
    let mut names = (node..tree.end(node)).filter_map(|part| tree.name(part));
    if scoped.binds_values || names.any(module::is_prefixed) {
        return Err(source::NO_LINE);
    }
    let mut post = Post::new(&tree, &scoped, 0)?;
    post.clock = clock.cloned();
    let value = compute::alone(&tree, &scoped, &checked.typed, node, &mut post)?;
    value.map_err(|_| source::NO_LINE)
}

/// Whether no word of a value means something of the program, so that it is the same beside every other: each is a
/// literal or a name with which a message is written, unless the program `hides` it where the value is read, so far
/// as that is known.
fn is_the_same_anywhere(value: &str, hides: Option<&HashSet<String>>) -> bool {
    let of_the_library = |word: &str| {
        let is_hidden = || hides.is_none_or(|hides| hides.contains(word));
        // No definition hides the cases of a `Result` and its `Error` (MOD-31, FAIL-42).
        matches!(word, "+" | "-" | "Ok" | "Err" | "Error")
            || message::WORDS.contains(&word) && !is_hidden()
    };
    let is_one = |tree: Tree<'_>| {
        let mut leaves = tree.nodes().iter().filter_map(|node| match node.item {
            Item::Leaf(word) => Some(word),
            _ => None,
        });
        leaves.all(|word| leaf::is_value(word) || of_the_library(word))
    };
    leaf::is_value(value) || read::read(value).is_ok_and(is_one)
}

fn unreadable(line: u32) -> Finding {
    Finding {
        code: UNREADABLE.to_string(),
        line,
    }
}

fn stop(of: impl Into<Stopped>, mut findings: Vec<Finding>) -> Outcome {
    let Stopped {
        reason, at, sure, ..
    } = of.into();
    findings.extend(sure);
    Outcome::Stop {
        reason: reason.to_string(),
        findings,
        at,
    }
}
