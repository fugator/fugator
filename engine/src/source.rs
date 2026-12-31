//! What a program reads from outside (`72-sources`): the Controls and triggers of the island
//! `show`, the devices, and the script that says what happens there (ADR-0091).
//!
//! A line of a script says in which tick of `show` a fader moves, a trigger fires or the show
//! sends something to an input. Its value is an expression of Fuga over the definitions of the
//! program. The engine reads it behind the program, as one more expression that belongs to no
//! island, checks both together and computes it before the run begins.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use crate::block;
use crate::carried;
use crate::check::Checked;
use crate::civil::Setting;
use crate::desk::{self, Around, Board, Desk, Does, Sent, Source, To};
use crate::device::{self, Before, Declaration, HELD, NOTES, PEN, RELEASED, SAMPLES};
use crate::earlier::Times;
use crate::effect::SIGNATURES;
use crate::figure;
use crate::finite;
use crate::island::{CATCHUP, Clock, Moment, Pulse};
use crate::kept::fitted;
use crate::late::Late;
use crate::leaf::{self, Kind};
use crate::medium::{Look, Medium};
use crate::module::{Modules, Readers, without_a_mark};
use crate::pace::{self, Host};
use crate::part::FAULT;
use crate::play::OnCue;
use crate::port::{Load, Post, TYPE_AT_A_PORT, to_input};
use crate::read::{self, Tree, is_space};
use crate::reading::mixed;
use crate::scope::{Declared, OfAValue, Scoped, declared_name};
use crate::session::Version;
use crate::stored::{Declarations, Held, SHAPES, Store, Stored};
use crate::time::LONG;
use crate::zone::follows;
use crate::{Input, Lack, Place, Recording, Value, compute};

/// The reason to stop at a line that ADR-0091 does not allow in a script.
pub(crate) const NO_LINE: &str = "no line of a script";

/// The word of a line that says what lay under a name when the run began (STORE-34).
pub(crate) const LAY: &str = ":stored";

/// The reason to refuse a script in which a value is not finite (SRC-33).
const ENDLESS: &str = "a number in a script that is not finite";

/// Why no one can type while the program plays which picture of a file is late: a line that said otherwise than it is would
/// stand in the recording, and that would show another picture than the evening did (ZS-10).
const READY: &str = "which of its pictures are late the file says itself";

/// With what stands in a file go two more messages: that the device delivered, and that this is there.
pub(crate) const BESIDE_CONTENT: usize = 2;

/// Why no one can type a picture while the program plays that is not as large as those of the camera (DEVICE-35).
const ANOTHER_SIZE: &str = "a picture of another size than the camera has";

/// The box of the model at what the show sends to an input that reads an output.
const SHOW_ENGINE: &str = "show-engine";

/// What a program declares outside of its islands.
#[derive(Debug, Default)]
pub(crate) struct Sources {
    pub(crate) controls: Vec<Control>,
    /// Each trigger with its output; of two with one name the first.
    pub(crate) triggers: HashMap<String, usize>,
    /// The devices in reading order; of two with one name the first is meant.
    pub(crate) devices: Vec<Declaration>,
    /// The declarations that are written as one, in reading order, and their names.
    pub(crate) declared: Vec<(usize, String)>,
    /// What it says for the desk.
    pub(crate) board: Board,
    /// The outputs of the Controls that a reader reads before anything gives them a value (E-PORT-02).
    pub(crate) without_start: HashSet<usize>,
}

impl Sources {
    /// The Control that has this output.
    pub(crate) fn control(&self, output: usize) -> Option<&Control> {
        self.controls
            .iter()
            .find(|control| control.output == output)
    }

    /// Whether this output brings the samples of a microphone.
    pub(crate) fn is_a_microphone(&self, output: usize) -> bool {
        let mut devices = self.devices.iter();
        devices.any(|of| of.brings(SAMPLES) == Some(output))
    }

    /// The device of this name.
    pub(crate) fn device(&self, name: &str) -> Option<&Declaration> {
        self.place(name).map(|place| &self.devices[place])
    }

    /// Its number among the devices.
    pub(crate) fn place(&self, name: &str) -> Option<usize> {
        self.devices.iter().position(|device| device.name == name)
    }
}

/// A declaration `(Control name words…)`.
#[derive(Debug)]
pub(crate) struct Control {
    pub(crate) node: usize,
    pub(crate) name: String,
    /// Its output of `show`.
    pub(crate) output: usize,
    pub(crate) default: Option<usize>,
    pub(crate) has_range: bool,
    /// The bounds of `:range [lo hi]`.
    pub(crate) bounds: Option<[usize; 2]>,
    /// A hole stands for them.
    pub(crate) has_bounds_to_come: bool,
    pub(crate) slew: Option<usize>,
    /// The model computes its numbers: it is determined in the declaration, and what stands there is free of
    /// its surroundings.
    pub(crate) known: bool,
}

impl Control {
    /// The expressions of the declaration that are computed.
    pub(crate) fn computed(&self) -> impl Iterator<Item = usize> {
        let bounds = self.bounds.into_iter().flatten();
        self.default.into_iter().chain(bounds).chain(self.slew)
    }
}

/// What a line of a script does.
#[derive(Clone, Debug)]
enum Moves {
    /// The fader of this one of [`Sources::controls`] stands on the value from this tick on.
    Fader(usize),
    /// The show sends the value to this output of `show`.
    Send(usize),
    /// This output fires.
    Fire(usize),
    /// This one of [`Sources::devices`] delivers something, goes or comes back.
    Device(usize, Says),
    /// The wall clock is set (`74-time`).
    Clock(Setting),
    /// The show sends to an input with `:from`.
    Elsewhere,
    /// The list of this number goes to its cue of this number, or to the next one (`99-cues`).
    Go(usize, Option<usize>),
    /// The key of this one of [`Board::binds`] is pressed.
    Press(usize),
    /// The control of the desk of this one goes to this value between 0 and 1.
    Turn(usize, f32),
    Panic,
    /// When the run began the value lay under this name, which this one of [`Declarations::all`] looks for (STORE-34).
    Lies(usize, String),
}

/// What a line says of a device.
#[derive(Clone, Debug)]
enum Says {
    /// It delivers the value at this output.
    Delivers(usize),
    /// The value stands from now on in its file, which this output says.
    Holds(usize),
    /// No one can read its new content.
    Unreadable,
    /// This picture is not there yet in this tick (MEDIA-05).
    Lacks(Late),
    Gone,
    Back,
}

/// The lines of a script, in their order.
#[derive(Debug, Default)]
pub(crate) struct Script<'r> {
    lines: Vec<Line<'r>>,
    /// What it says of the computer.
    pub(crate) computer: Vec<Host>,
}

#[derive(Debug)]
struct Line<'r> {
    /// Its number among those of the script, counted from 0.
    number: usize,
    /// The tick of `show`.
    k: u64,
    moves: Moves,
    /// What is written as its value; a trigger has none.
    value: Option<Written<'r>>,
    /// Or what it says of a picture, a film, a sound or a folder. A figure can have both, which say the same.
    medium: Option<Result<Medium, &'static str>>,
}

/// The value of a line, as it is written.
#[derive(Clone, Debug)]
pub(crate) struct Written<'r> {
    pub(crate) text: Cow<'r, str>,
    /// The modules that read it.
    pub(crate) by: Readers,
}

impl Written<'_> {
    /// The same, read by the modules up to this one: a block can have more, in versions to come.
    pub(crate) fn up_to(&self, last: usize) -> Self {
        let Readers { line, named } = self.by;
        Written {
            by: Readers {
                line: line.min(last),
                named: named.min(last),
            },
            text: self.text.clone(),
        }
    }
}

impl<'r> Script<'r> {
    /// The script in a recording, as ADR-0091 says it is written; or the first line that is none.
    pub(crate) fn of(
        (tree, modules): (&Tree<'_>, &Modules),
        scoped: &Scoped,
        recording: &'r Recording,
    ) -> Result<Self, Halt> {
        let (mut script, mut last) = (Script::default(), 0);
        let lines = recording.inputs().iter().filter_map(|input| match input {
            Input::Script { line, module } => Some((line, *module)),
            Input::Tick => None,
        });
        for (number, (line, module)) in lines.enumerate() {
            let halt = |reason| Halt {
                reason,
                line: Some(number),
            };
            let (k, rest) = tick_of(line).ok_or_else(|| halt(NO_LINE))?;
            if k < last {
                return Err(halt(NO_LINE));
            }
            last = k;
            if let Some(host) = Host::written(rest, Clock::SHOW.time(k), &scoped.outside) {
                script.computer.push(host.map_err(halt)?);
                continue;
            }
            let line = line_of((tree, modules), scoped, (number, k, rest), module);
            script.lines.push(line.ok_or_else(|| halt(NO_LINE))?);
        }
        Ok(script)
    }

    /// What the lines let happen, in their order, with the value of what each writes; or the first of them
    /// whose value is none. A value can rest on the time zone, which the last line before it says that sets the
    /// clock, or this is how the clock stands before the first line.
    pub(crate) fn happens<'c>(
        &'c self,
        version: &Version<'_>,
        mut clock: Option<&'c Setting>,
        value: impl Fn(&Written<'_>, Option<OfAValue>, Option<&Setting>) -> Result<Value, &'static str>,
    ) -> Result<Vec<Happens>, Halt> {
        let happens = self.lines.iter().map(|of| {
            let number = of.number;
            if let Moves::Clock(setting) = &of.moves {
                clock = Some(setting);
            }
            // Where the program means something of its own by a name of the library, so does the line.
            let means_another = |written: &Written<'_>| {
                let hides = &version.modules.hides;
                written.by.line != block::last_module(version.text)
                    || figure::IN_A_LINE.iter().any(|&name| hides.contains(name))
            };
            let is_read_otherwise = of.value.as_ref().is_some_and(means_another);
            let value = match of.medium.as_ref().filter(|_| !is_read_otherwise) {
                Some(medium) => medium.clone().map(|of| Value::Medium(Arc::new(of))),
                None => of.value.as_ref().map_or(Ok(Value::Unit), |written| {
                    let outside = &version.scoped.outside;
                    let elements = &version.checked.elements;
                    let place = match &of.moves {
                        Moves::Fader(control) => {
                            elements[outside.sources.controls[*control].output].as_ref()
                        }
                        Moves::Send(output)
                        | Moves::Device(_, Says::Delivers(output) | Says::Holds(output)) => {
                            elements[*output].as_ref()
                        }
                        Moves::Lies(stored, _) => Some(&outside.stored.all[*stored].of),
                        _ => None,
                    };
                    let stands_on_it = matches!(&of.moves, Moves::Fader(_) | Moves::Lies(..));
                    let float = stands_on_it && place == Some(&Declared::Float);
                    let number = float.then(|| as_a_float(&written.text)).flatten();
                    let value = number.map_or_else(
                        || match value(written, None, clock) {
                            // Its place may say what it leaves open of its type (PORT-17).
                            Err(NO_LINE) if place.is_some() => {
                                value(written, place.cloned().map(OfAValue::Says), clock)
                            }
                            of => of,
                        },
                        Ok,
                    )?;
                    // SRC-33.
                    match finite::is_finite(&value) {
                        true => Ok(value),
                        false => Err(ENDLESS),
                    }
                }),
            };
            let line = Some(number);
            Ok(Happens {
                line: number,
                k: of.k,
                moves: of.moves.clone(),
                value: value.map_err(|reason| Halt { reason, line })?,
            })
        });
        happens.collect()
    }
}

/// What a line of a script lets happen.
#[derive(Clone, Debug)]
pub(crate) struct Happens {
    /// The number of the line among those of the script, counted from 0.
    line: usize,
    /// The tick of `show`.
    k: u64,
    moves: Moves,
    /// A trigger has `Unit`.
    value: Value,
}

impl Happens {
    /// A device delivers this value at one of its outputs in this tick, as a line lets it that says so.
    pub(crate) fn delivered(k: u64, device: usize, output: usize, value: Value) -> Happens {
        Happens {
            line: 0,
            k,
            moves: Moves::Device(device, Says::Delivers(output)),
            value,
        }
    }

    /// From this tick on this value stands in the file of a source, whose content this output says; without one
    /// no one can read the file.
    pub(crate) fn stands(k: u64, device: usize, content: usize, value: Option<Value>) -> Happens {
        let says = match value {
            Some(_) => Says::Holds(content),
            None => Says::Unreadable,
        };
        Happens {
            line: 0,
            k,
            moves: Moves::Device(device, says),
            value: value.unwrap_or(Value::Unit),
        }
    }
}

/// Why a run stops, and the line of the script that stops it, by its number among them, counted from 0, if
/// it is known to be one of them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Halt {
    pub(crate) reason: &'static str,
    pub(crate) line: Option<usize>,
}

impl From<&'static str> for Halt {
    fn from(reason: &'static str) -> Halt {
        Halt { reason, line: None }
    }
}

/// The tick of a line `;; @ k word…`, and what stands behind it.
fn tick_of(line: &str) -> Option<(u64, &str)> {
    let (_, rest) = word_of(line);
    let (_, rest) = word_of(rest);
    let (tick, rest) = word_of(rest);
    let is_one = !tick.is_empty() && tick.bytes().all(|b| b.is_ascii_digit());
    // A tick beyond every run is one that never comes.
    is_one.then(|| {
        (
            tick.parse().unwrap_or(u64::MAX),
            rest.trim_matches(is_space),
        )
    })
}

/// One line in the text of the module of this number, with its number, its tick and what stands behind that: what it says
/// about the program.
fn line_of<'r>(
    (tree, modules): (&Tree<'_>, &Modules),
    scoped: &Scoped,
    (number, k, rest): (usize, u64, &'r str),
    module: usize,
) -> Option<Line<'r>> {
    let (word, rest) = rest.split_once(' ').unwrap_or((rest, ""));
    let rest = rest.trim_matches(is_space);
    let is_one = |value| read::read(value).is_ok_and(|tree| tree.tops().len() == 1);
    if let (LAY, value) = rest.split_once(' ').unwrap_or((rest, "")) {
        let stored = looks_for(&scoped.outside.stored, word).filter(|_| k == 0 && is_one(value))?;
        // No sentence says that the module of the `Stored` reads a name in it, too (ADR-0186).
        let by = Readers::alone(module);
        return Some(Line {
            number,
            k,
            moves: Moves::Lies(stored, word.to_string()),
            value: Some(Written {
                text: Cow::Borrowed(value),
                by,
            }),
            medium: None,
        });
    }
    if let Some(moves) = desk_line(tree, scoped, word, rest) {
        return Some(Line {
            number,
            k,
            moves,
            value: None,
            medium: None,
        });
    }
    // That it happened is all that such an event says.
    let is_without_a_value = |device: &Declaration, port: &str| match device.entry(port) {
        Some(entry) => entry.events && tree.text(entry.of) == "Unit",
        None => device.output(port).is_some_and(|output| {
            let output = &scoped.outside.outputs[output];
            output.events && output.declared == Some(Declared::Unit)
        }),
    };
    let tops = tree.tops().iter();
    let declared = tops
        .filter_map(|&top| declared_name(tree, top).map(|(head, name)| (top, head, name)))
        .filter(|&(_, head, _)| {
            matches!(head, "defisland" | "Control" | "Trigger") || device::Kind::of(head).is_some()
        })
        .find_map(|(top, head, name)| (name == word).then_some((top, head)));
    let Some((top, kind)) = declared else {
        if word != follows::WORD {
            return None;
        }
        let setting = Setting::written(rest, Clock::SHOW.time(k))?;
        return Some(Line {
            number,
            k,
            moves: Moves::Clock(setting),
            value: None,
            medium: None,
        });
    };
    let outside = &scoped.outside;
    let sources = &outside.sources;
    let mut medium = None;
    let mut out = None;
    let (moves, value, rest) = match kind {
        "Trigger" => {
            let output = sources.triggers.get(word).copied();
            // One that is not written as a declaration stops the program anyway.
            (output.map_or(Moves::Elsewhere, Moves::Fire), None, rest)
        }
        "Control" => {
            let control = sources.controls.iter().position(|c| c.node == top);
            (
                control.map_or(Moves::Elsewhere, Moves::Fader),
                Some(rest),
                rest,
            )
        }
        "defisland" => {
            let (port, rest) = rest.split_once(' ').unwrap_or((rest, ""));
            let island = &outside.islands[outside.island_at(top)?];
            let entry = island.inputs.iter().find(|entry| entry.word == port)?;
            let output = outside.output("show", &to_input(word, port));
            let output = output.filter(|_| entry.from.is_none());
            (
                output.map_or(Moves::Elsewhere, Moves::Send),
                Some(rest),
                rest,
            )
        }
        _ => {
            let said = rest;
            let (port, rest) = rest.split_once(' ').unwrap_or((rest, ""));
            let of = sources.devices.iter().position(|of| of.node == top)?;
            let device = &sources.devices[of];
            if let Some(content) = device.content {
                let rest = said.trim_matches(is_space);
                let tree = read::read(rest);
                let first = tree
                    .as_ref()
                    .ok()
                    .and_then(|tree| tree.leaf(*tree.tops().first()?));
                // One that names no file has none.
                let says = match rest {
                    _ if !device.is_set_up() => return None,
                    ":gone" => Says::Gone,
                    ":unreadable" => Says::Unreadable,
                    _ if first == Some(":late") => {
                        match Late::written(device.kind.name, tree.as_ref().ok()?)? {
                            Ok(late) => Says::Lacks(late),
                            Err(reason) => {
                                medium = Some(Err(reason));
                                Says::Unreadable
                            }
                        }
                    }
                    _ => Says::Holds(content),
                };
                let holds = matches!(says, Says::Holds(_));
                if holds && Look::File.is_given_by(kind) {
                    (Moves::Device(of, says), Some(rest), rest)
                } else {
                    if holds {
                        let tree = tree.ok()?;
                        let &[top] = tree.tops() else {
                            return None;
                        };
                        if Look::Model.is_given_by(kind) {
                            out = Some(figure::written_out(&tree, top)?);
                            let figure = figure::read_again(&tree, top);
                            medium = figure.map(|of| Ok(Medium::figure(Arc::new(of))));
                        } else {
                            medium = Medium::written(device.kind.name, &tree, top).transpose();
                            medium.as_ref()?;
                        }
                    }
                    (Moves::Device(of, says), None, "")
                }
            } else {
                let says = match port {
                    ":gone" => Says::Gone,
                    // One that is not set up does not (DEVICE-58).
                    ":back" if device.is_set_up() => Says::Back,
                    _ => Says::Delivers(device.output(port)?),
                };
                let value = match says {
                    Says::Delivers(_) if !is_without_a_value(device, port) => Some(rest),
                    _ => None,
                };
                (Moves::Device(of, says), value, rest)
            }
        }
    };
    match value {
        // Exactly one expression.
        Some(value) if is_one(value) => {}
        None if rest.is_empty() => {}
        _ => return None,
    }
    let by = Readers {
        line: module,
        named: modules.in_the_block(tree, top),
    };
    let value = value.map(Cow::Borrowed).or(out.map(Cow::Owned));
    let value = value.map(|text| Written { text, by });
    Some(Line {
        number,
        k,
        moves,
        value,
        medium,
    })
}

/// A line that says what happens at the desk: a `Go`, a `Panic`, or a source in a declaration `Bindings` by its name,
/// that of a control with a number between 0 and 1.
fn desk_line(tree: &Tree<'_>, scoped: &Scoped, word: &str, rest: &str) -> Option<Moves> {
    let board = &scoped.outside.sources.board;
    match word {
        "(Panic)" => return rest.is_empty().then_some(Moves::Panic),
        "(Go" => {
            let written = format!("(Go {rest}");
            let line = read::read(&written).ok()?;
            let &[go] = line.tops() else {
                return None;
            };
            let (list, cue) = board.named(&line, desk::go_of(&line, go)?)?;
            return Some(Moves::Go(list, cue));
        }
        _ => {}
    }
    let is_of_this_name = |&&top: &&usize| declared_name(tree, top) == Some(("Bindings", word));
    let bindings = *tree.tops().iter().find(is_of_this_name)?;
    let line = read::read(rest).ok()?;
    let (&source, at) = line.tops().split_first()?;
    let source = desk::source_of(&line, source)?;
    let is_this = |bind: &&desk::Bind| bind.source == source;
    let entries = tree.children(bindings);
    let mut here = board.binds.iter().filter(is_this);
    if !here.any(|bind| entries.contains(&bind.node)) {
        return None;
    }
    let bind = board.binds.iter().position(|bind| bind.source == source)?;
    match (source, at) {
        (Source::Key(_), []) => Some(Moves::Press(bind)),
        (Source::Turns(_), &[number]) => {
            let number = line.leaf(number)?;
            let is_one = leaf::kind(number) == Kind::Number;
            let number = is_one.then(|| number.parse().ok()).flatten()?;
            (0.0..=1.0)
                .contains(&number)
                .then_some(Moves::Turn(bind, number))
        }
        _ => None,
    }
}

/// Lays this value where this `Stored` of a version finds it that looks under this name (STORE-34).
fn lies(
    version: &Version<'_>,
    stored: usize,
    name: &str,
    value: &Value,
    store: &mut Store,
) -> Result<(), &'static str> {
    let stored = &version.scoped.outside.stored.all[stored];
    let value = fitted(value, &stored.of, &version.scoped).ok_or(SHAPES)?;
    let held = Held {
        of: Arc::clone(&stored.spelled),
        value: Arc::new(value),
    };
    store.begins_with(name, held);
    Ok(())
}

/// The `Stored` that finds what lies under this name: the one of the name, else the first that has it behind its `:was`
/// (STORE-18).
fn looks_for(stored: &Declarations, name: &str) -> Option<usize> {
    let was = |of: &Stored| of.was.iter().any(|was| was == name);
    let of_another = || stored.all.iter().position(was);
    stored.of(name).or_else(of_another)
}

/// What the fader of a Control of the type `Float`, or a `Stored`, gets of a number that is written without a point: a
/// `Float` (SRC-28, STORE-34). None at any other text.
fn as_a_float(written: &str) -> Option<Value> {
    let tree = read::read(written).ok()?;
    let text = tree.leaf(*tree.tops().first()?)?;
    let is_whole = leaf::kind(text) == Kind::Number && !text.contains('.');
    is_whole.then(|| text.parse().ok().map(Value::Float))?
}

/// The first word of a text, at white space, and what stands behind it.
fn word_of(text: &str) -> (&str, &str) {
    let text = text.trim_start_matches(is_space);
    text.split_once(is_space).unwrap_or((text, ""))
}

/// The first line of the script in a recording that does not stand in a block of several versions (LAG-27, LAG-28, LAG-34,
/// STORE-34): it says something else than how the computer keeps up and what was stored.
pub(crate) fn fits_several_versions(recording: &Recording) -> Result<(), Halt> {
    let is_one = |line: &str| {
        let words = line.split(is_space).filter(|word| !word.is_empty());
        let mut words = words.skip(3).take(2);
        words.any(|word| word == LAY || pace::is_of_the_computer(word))
    };
    let lines = recording.inputs().iter().filter_map(|input| match input {
        Input::Script { line, .. } => Some(line),
        Input::Tick => None,
    });
    let mut lines = lines.enumerate();
    match lines.find(|(_, line)| !is_one(line)) {
        Some((number, _)) => Err(Halt {
            reason: NO_LINE,
            line: Some(number),
        }),
        None => Ok(()),
    }
}

/// The island `show` in a run (PORT-24): what it sends in each of its ticks.
#[derive(Clone)]
pub(crate) struct Show {
    /// On its clock as the computer keeps up with it.
    pulse: Pulse,
    /// Whether the program or a script lets it send something: without that nobody waits for it, and it for nobody.
    is_there: bool,
    /// The first tick of the program, or of the version that a swap brought.
    first: u64,
    /// The tick in which the time lies until which [`Show::comes`].
    seen: Option<u64>,
    faders: Vec<Fader>,
    devices: Vec<Delivering>,
    /// What the script lets it send in the ticks to come, in the order of its lines, each with its tick.
    sends: VecDeque<(u64, Sends)>,
    /// The last of its ticks in which `Panic` has gone on or off (CUE-46).
    panicked: Option<Moment>,
    /// What comes from outside in the ticks to come, in the same order, whether it computes them or not.
    comes: VecDeque<(u64, Comes)>,
    /// How the last line that sets the wall clock sets it.
    clock: Option<Setting>,
    /// How much may still come in for its next tick.
    room: Load,
    desk: Desk,
}

/// What `show` does with a line of a script in its tick.
#[derive(Clone)]
enum Sends {
    /// The fader of this Control stands on the value; the number is that of the line that says so.
    Hand(usize, Value, usize),
    /// The same by a control of the desk that turns (CUE-40).
    Turn(usize, Value, usize),
    Go(usize, Option<usize>),
    Press(usize),
    Panic,
    /// This bound is missing, so a control of the desk that turns moves nothing (CUE-62).
    Drops(usize),
    /// The value goes to this output.
    To(usize, Value),
}

/// What comes from outside in a tick of `show`.
#[derive(Clone)]
enum Comes {
    /// A device delivers the value at this output.
    To(usize, Value),
    /// This device is there from the beginning, or not (DEVICE-52).
    Begins(usize, bool),
    /// This stands in the file of this source from the beginning; none where it is gone.
    Loads(usize, Option<Value>),
    /// This picture of this source is not there yet.
    Lacks(usize, Late),
    /// The wall clock stands like this from now on.
    Clock(Setting),
}

/// A device in a run, as what the script says of it needs it.
#[derive(Clone)]
struct Delivering {
    /// The first tick of `show` of the program, or of the version that a swap brought it with: what stands in the file
    /// of a source then is there from the beginning (MEDIA-02).
    from: u64,
    is_there: bool,
    /// It has delivered something, or a file of a source was there.
    has_delivered: bool,
    /// Its pictures are unpacked while the program plays. Which of them are there in time, no one else says then.
    is_unpacked: bool,
    /// What it lets go when it goes (DEVICE-42): what it delivered last at [`HELD`], or a list of what ends each of its
    /// notes.
    held: Option<Value>,
    /// How often each note of an instrument was pressed that has not ended as often: a `NoteOff` for another one does not
    /// arrive (PLUG-20).
    down: HashMap<i32, u32>,
    /// The file of the source is not read anew (FILE-66).
    is_read_once: bool,
    /// What it delivers last when it goes (DEVICE-43): each output that its kind brings (GONE-01) with its start value.
    last: Vec<(usize, Value)>,
}

/// A Control in a run.
#[derive(Clone)]
pub(crate) struct Fader {
    output: usize,
    /// Its `:default`, where the fader stands until something moves it (SRC-16); none where it has none.
    start: Option<Result<Value, Lack>>,
    bounds: Option<[Option<Value>; 2]>,
    /// The step of a `:slew` (SRC-14).
    step: Option<Result<f32, Lack>>,
    /// Where something has moved it, and the number of the line that says so, as in [`Happens`].
    stands: Option<(Value, Option<usize>)>,
    /// Whether something has moved it since [`Show::moved_by_itself`] was asked last that does not say where to: a cue
    /// or a control of the desk that turns.
    is_moved_by_itself: bool,
    /// What `show` computed of it last.
    shown: Option<Value>,
    /// Before that, what `show` sent last of the Control of its name before a swap (SRC-24).
    sent: Option<Value>,
}

impl Show {
    /// The island as a run begins at this time, with its clock as the computer keeps up with it. Nothing happens outside so
    /// far.
    pub(crate) fn begin(
        tree: &Tree<'_>,
        scoped: &Scoped,
        checked: &Checked,
        now: i128,
        pace: Clock,
    ) -> Result<Show, &'static str> {
        let mut post = Post::new(tree, scoped, now)?;
        let mut computed =
            |node: usize| compute::alone(tree, scoped, &checked.typed, node, &mut post);
        let mut devices = Vec::new();
        for of in &scoped.outside.sources.devices {
            let last = of.outputs_that_fall().into_iter().map(|output| {
                let of = &scoped.outside.outputs[output];
                match &of.before {
                    Some(Before::Value(before)) => Ok((output, before.clone())),
                    Some(Before::NoPicture(_)) => unreachable!("the last picture stands"),
                    None => {
                        let start = computed(of.init.ok_or(FAULT)?)?.map_err(|_| FAULT)?;
                        Ok((output, finite::as_a_start(start, &scoped.types)?))
                    }
                }
            });
            devices.push(Delivering {
                from: Clock::SHOW.first_from(now),
                is_there: of.is_set_up() && !of.is_a_source(),
                has_delivered: false,
                is_unpacked: false,
                held: None,
                down: HashMap::new(),
                is_read_once: of.says(tree, ":watch", "false"),
                last: last.collect::<Result<_, _>>()?,
            });
        }
        let mut faders = Vec::new();
        for control in &scoped.outside.sources.controls {
            // FINITE-18.
            let start = control.default.map(&mut computed).transpose()?;
            let start = match start {
                Some(Ok(start)) => Some(Ok(finite::as_a_start(start, &scoped.types)?)),
                start => start,
            };
            let bounds = match control.bounds {
                Some([lo, hi]) => Some([computed(lo)?.ok(), computed(hi)?.ok()]),
                None => None,
            };
            let slew = control.slew.map(&mut computed).transpose()?;
            let step = match (&bounds, slew) {
                (
                    Some([Some(Value::Float(lo)), Some(Value::Float(hi))]),
                    Some(Ok(Value::Float(t))),
                ) => Some(Ok(step_of(*lo, *hi, t))),
                (_, Some(Err(lack))) => Some(Err(lack)),
                _ => None,
            };
            faders.push(Fader {
                output: control.output,
                start,
                bounds,
                step,
                stands: None,
                is_moved_by_itself: false,
                shown: None,
                sent: None,
            });
        }
        let board = &scoped.outside.sources.board;
        let is_there = !faders.is_empty() || board.has_a_desk;
        Ok(Show {
            is_there,
            pulse: Pulse::new(pace, Clock::SHOW.first_from(now)),
            first: Clock::SHOW.first_from(now),
            seen: None,
            faders,
            devices,
            sends: VecDeque::new(),
            panicked: None,
            comes: VecDeque::new(),
            clock: None,
            room: Load::default(),
            desk: Desk::default(),
        })
    }

    /// Lets this happen, in this order, and lays into the store what lay there when the run began.
    pub(crate) fn follow(
        &mut self,
        script: Vec<Happens>,
        version: &Version<'_>,
        store: &mut Store,
    ) -> Result<(), Halt> {
        script.into_iter().try_for_each(|of| {
            let line = Some(of.line);
            let done = match &of.moves {
                Moves::Lies(stored, name) => lies(version, *stored, name, &of.value, store),
                _ => {
                    self.is_there = true;
                    self.place(of, version)
                }
            };
            done.map_err(|reason| Halt { reason, line })
        })
    }

    fn place(&mut self, of: Happens, version: &Version<'_>) -> Result<(), &'static str> {
        let Version {
            tree,
            scoped,
            checked,
            ..
        } = version;
        let Happens {
            line,
            k,
            moves,
            value,
        } = of;
        // A script gives a picture only to a camera (DEVICE-34).
        let is_a_device = matches!(moves, Moves::Device(..));
        if !is_a_device && carried::holds_a_raster(&value) {
            return Err(SIGNATURES);
        }
        match moves {
            Moves::Fader(control) => {
                self.sends.push_back((k, Sends::Hand(control, value, line)));
            }
            Moves::Turn(bind, at) => {
                let sends = match self.turned(bind, at, tree, scoped)? {
                    (control, Ok(value)) => Sends::Turn(control, value, line),
                    (_, Err(bound)) => Sends::Drops(bound),
                };
                self.sends.push_back((k, sends));
            }
            Moves::Go(list, cue) => self.sends.push_back((k, Sends::Go(list, cue))),
            Moves::Press(bind) => self.sends.push_back((k, Sends::Press(bind))),
            Moves::Panic => self.sends.push_back((k, Sends::Panic)),
            Moves::Fire(output) => self.sends.push_back((k, Sends::To(output, value))),
            Moves::Send(output) => {
                let element = checked.elements[output].as_ref();
                if !element.is_some_and(|of| of.is_carried(&value, &scoped.types)) {
                    return Err(SIGNATURES);
                }
                self.sends.push_back((k, Sends::To(output, value)));
            }
            Moves::Device(of, says) => {
                match &says {
                    Says::Delivers(output) => is_delivered(*output, &value, scoped, checked)?,
                    Says::Holds(content) => {
                        let kind = scoped.outside.sources.devices[of].kind.name;
                        if Look::Model.is_given_by(kind) {
                            // It has meshes in it, which no port carries.
                            let declared = checked.elements[*content].as_ref();
                            let is_one = |of: &Declared| of.is_type_of_any(&value, &scoped.types);
                            if !matches!(value, Value::Medium(_)) && !declared.is_some_and(is_one) {
                                return Err(SIGNATURES);
                            }
                        } else if !matches!(value, Value::Medium(_)) {
                            fits(*content, &value, scoped, checked)?;
                        }
                        // It is not read anew (FILE-66).
                        let device = &self.devices[of];
                        if device.is_read_once && device.has_delivered {
                            return Err(NO_LINE);
                        }
                    }
                    // Another line of this tick must not say something else of it.
                    Says::Lacks(late) => {
                        let mut here = self.comes.iter().rev().take_while(|come| come.0 == k);
                        let is_another = |come: &(u64, Comes)| match &come.1 {
                            Comes::Lacks(source, said) => {
                                *source == of && said.picture == late.picture && said != late
                            }
                            _ => false,
                        };
                        if here.any(is_another) {
                            return Err(NO_LINE);
                        }
                    }
                    Says::Unreadable | Says::Gone | Says::Back => {}
                }
                self.hears(k, (of, says), value, scoped)?;
            }
            Moves::Clock(setting) => {
                self.clock = Some(setting.clone());
                self.comes.push_back((k, Comes::Clock(setting)));
            }
            Moves::Elsewhere => return Err(SHOW_ENGINE),
            // That is over in a run that goes on.
            Moves::Lies(..) => return Err(NO_LINE),
        }
        Ok(())
    }

    /// What this device says in tick `k`: a value, and with it that it has delivered something; or it goes, and
    /// what it delivers last comes before that, or it comes back. Before the first tick that only says whether it
    /// is there when the run begins (DEVICE-52), and of a source that a swap brings before the first one behind it.
    fn hears(
        &mut self,
        k: u64,
        (of, says): (usize, Says),
        value: Value,
        scoped: &Scoped,
    ) -> Result<(), &'static str> {
        let (device, outside) = (&mut self.devices[of], &scoped.outside);
        let declared = &outside.sources.devices[of];
        let mut comes = |of: Comes| self.comes.push_back((k, of));
        if let Says::Lacks(late) = says {
            comes(Comes::Lacks(of, late));
            return Ok(());
        }
        if let Some(content) = declared.content {
            // Whatever it says, whether the source is there arrives too (FILE-65, FILE-69).
            let (is_there, is_gone) = (matches!(says, Says::Holds(_)), matches!(says, Says::Gone));
            let holds_the_last = [Look::File, Look::Model];
            let holds_the_last = holds_the_last
                .iter()
                .any(|of| of.is_given_by(declared.kind.name));
            device.is_there = is_there;
            device.is_unpacked =
                matches!(&value, Value::Medium(medium) if medium.inside().is_some());
            if k <= device.from {
                comes(Comes::Begins(of, is_there));
                if is_there || is_gone {
                    device.has_delivered = is_there;
                    comes(Comes::Loads(of, is_there.then_some(value)));
                }
                return Ok(());
            }
            // What a `File` or a `Model` gave last still holds (FILE-43, MODEL-04).
            if is_there || is_gone && !holds_the_last {
                let value = if is_there { value } else { Value::Unit };
                comes(Comes::To(content, value));
            }
            device.has_delivered |= is_there || is_gone;
            comes(Comes::To(declared.there, Value::Bool(is_there)));
            if is_there {
                comes(Comes::To(declared.heard, Value::Bool(false)));
            }
            return Ok(());
        }
        let is_back = match says {
            // What is not there delivers nothing; only for a `Pen` the mouse then draws (SRC-35).
            Says::Delivers(_) if !device.is_there && declared.brings(PEN).is_none() => {
                return Err(NO_LINE);
            }
            Says::Delivers(output) => {
                let mut arrives = true;
                if declared.brings(HELD) == Some(output) {
                    device.held = Some(value.clone());
                } else if declared.brings(NOTES) == Some(output) {
                    arrives = goes_down_or_up(&mut device.down, &value);
                    if arrives {
                        sounds_on(&mut device.held, &value);
                    }
                }
                let is_an_event = Value::Bool(outside.outputs[output].events);
                if arrives {
                    comes(Comes::To(output, value));
                }
                comes(Comes::To(declared.heard, is_an_event));
                device.has_delivered = true;
                return Ok(());
            }
            Says::Gone => false,
            Says::Back => true,
            Says::Holds(_) | Says::Unreadable | Says::Lacks(_) => {
                unreachable!("only a source has a content")
            }
        };
        if !is_back && device.is_there && device.has_delivered {
            let last = device.last.clone();
            // DEVICE-42.
            let released = declared.brings(RELEASED).or(declared.brings(NOTES));
            for value in device.held.take().map_or(Vec::new(), let_go) {
                comes(Comes::To(released.expect("what is held is let go"), value));
            }
            for (output, start) in last {
                comes(Comes::To(output, start));
            }
        }
        device.down.clear();
        device.is_there = is_back;
        comes(match k {
            0 => Comes::Begins(of, is_back),
            _ => Comes::To(declared.there, Value::Bool(is_back)),
        });
        Ok(())
    }

    /// So much may come in for the next tick.
    pub(crate) fn has_room(&mut self, room: Load) {
        self.room = room;
    }

    /// Lets one thing more happen in the next tick, in a run that goes on. What would stop the run in
    /// that tick, or as soon as something reads it, does not happen: the reason comes back, and the run
    /// is as it was.
    pub(crate) fn take(&mut self, of: Happens, version: &Version<'_>) -> Result<(), &'static str> {
        let Version {
            tree,
            scoped,
            checked,
            ..
        } = version;
        let turned;
        let (control, value) = match of.moves {
            Moves::Fader(control) => (control, &of.value),
            Moves::Turn(bind, at) => {
                turned = self.turned(bind, at, tree, scoped)?;
                match &turned.1 {
                    Ok(value) => (turned.0, value),
                    Err(_) => return self.place(of, version),
                }
            }
            Moves::Go(..) | Moves::Press(_) | Moves::Panic => {
                return self.take_from_the_desk(of, version);
            }
            Moves::Clock(setting) if !setting.lasts() => return Err(LONG),
            Moves::Lies(..) => return Err(NO_LINE),
            Moves::Device(device, Says::Gone) => {
                let released = self.devices[device].held.clone().map_or(Vec::new(), let_go);
                let size = released.iter().map(carried::load).sum();
                self.room.take_from(released.len(), size)?;
                return self.place(of, version);
            }
            Moves::Device(device, Says::Lacks(_)) if self.devices[device].is_unpacked => {
                return Err(READY);
            }
            Moves::Device(_, Says::Delivers(output))
                if scoped.outside.outputs[output].has_another_size(&of.value) =>
            {
                return Err(ANOTHER_SIZE);
            }
            Moves::Device(_, Says::Back | Says::Unreadable | Says::Lacks(_)) | Moves::Clock(_) => {
                return self.place(of, version);
            }
            _ => {
                // With what a device delivers goes a second message, that it did.
                let more = match of.moves {
                    Moves::Device(_, Says::Holds(_)) => BESIDE_CONTENT,
                    _ => 1,
                };
                self.room
                    .take_from(1 + more, carried::load(&of.value) + more)?;
                return self.place(of, version);
            }
        };
        let fader = &self.faders[control];
        is_read_as(fader.output, value, scoped, checked)?;
        let there = Some((value, None));
        fader.value_at(there).map_err(|halt| halt.reason)?;
        self.place(of, version)
    }

    /// The same for what a cue may do: it is tried beside the run, with all that comes before it in this tick.
    fn take_from_the_desk(
        &mut self,
        of: Happens,
        version: &Version<'_>,
    ) -> Result<(), &'static str> {
        let k = of.k;
        let mut tried = self.clone();
        tried.place(of.clone(), version)?;
        let halted = |halt: Halt| halt.reason;
        let acts = tried.act(k, version).map_err(halted)?;
        for fader in &tried.faders {
            if let Some(value) = fader.value().map_err(halted)? {
                is_read_as(fader.output, &value, &version.scoped, &version.checked)?;
            }
        }
        let new = &acts.sent[acts.before_the_last..];
        let stays = new.iter().filter(|(to, _)| matches!(to, To::Output(_)));
        let sizes: Vec<usize> = stays.map(|(_, value)| carried::size(value)).collect();
        self.room.take_from(sizes.len(), sizes.iter().sum())?;
        self.desk.learn(tried.desk);
        self.place(of, version)
    }

    /// The Control that a control of the desk moves by this [`Bind`], and the value on which its fader stands with it at
    /// this place between 0 and 1 (CUE-40), or the bound without which it does not move (CUE-62).
    fn turned(
        &self,
        bind: usize,
        at: f32,
        tree: &Tree<'_>,
        scoped: &Scoped,
    ) -> Result<(usize, Result<Value, usize>), &'static str> {
        let sources = &scoped.outside.sources;
        let Does::Else(name) = sources.board.binds[bind].does else {
            return Err(FAULT);
        };
        let name = tree.leaf(name);
        let mut controls = sources.controls.iter();
        let control = controls.position(|of| Some(&*of.name) == name);
        let control = control.ok_or(FAULT)?;
        let nodes = sources.controls[control].bounds.ok_or(FAULT)?;
        let bounds = self.faders[control].bounds.as_ref().ok_or(FAULT)?;
        let lacks = |bound: &Option<Value>| !bound.as_ref().is_some_and(finite::is_finite);
        if let Some(missing) = bounds.iter().position(lacks) {
            return Ok((control, Err(nodes[missing])));
        }
        let [Some(Value::Float(lo)), Some(Value::Float(hi))] = bounds else {
            return Err(FAULT);
        };
        Ok((control, Ok(Value::Float(mixed(*lo, *hi, at)))))
    }

    /// After a swap a fader that something has moved stands where it stood in the version before (SRC-16,
    /// ZS-26): the Control of the same name. A device is there as it was, and where the host must open it again it
    /// goes and comes back with the next tick (DEVICE-54).
    pub(crate) fn take_over(
        &mut self,
        before: &Show,
        [from, to]: [&Version<'_>; 2],
    ) -> Result<(), &'static str> {
        self.clock.clone_from(&before.clock);
        let (new, checked) = (&to.scoped, &to.checked);
        let old = &from.scoped.outside;
        for (of, last) in device::stay([from.side(), to.side()])
            .into_iter()
            .enumerate()
        {
            let Some(last) = last else {
                continue;
            };
            let device = &mut self.devices[of];
            device.from = before.devices[last].from;
            device.is_there = before.devices[last].is_there;
            device.has_delivered = before.devices[last].has_delivered;
            device.is_unpacked = before.devices[last].is_unpacked;
            device.held.clone_from(&before.devices[last].held);
            device.down.clone_from(&before.devices[last].down);
            let declared = &new.outside.sources.devices[of];
            if declared.is_opened_again(&to.tree, (&old.sources.devices[last], &from.tree)) {
                self.hears(self.pulse.begun(), (of, Says::Gone), Value::Unit, new)?;
                if declared.is_set_up() {
                    self.hears(self.pulse.begun(), (of, Says::Back), Value::Unit, new)?;
                }
            }
        }
        let old = &old.sources.controls;
        for (control, fader) in new.outside.sources.controls.iter().zip(&mut self.faders) {
            let Some(stood) = old.iter().position(|of| of.name == control.name) else {
                continue;
            };
            let stands = &before.faders[stood].stands;
            if let Some((value, _)) = stands {
                is_read_as(fader.output, value, new, checked)?;
            }
            fader.stands.clone_from(stands);
            fader.is_moved_by_itself = before.faders[stood].is_moved_by_itself;
        }
        let controls = &new.outside.sources.controls;
        self.desk = before.desk.after_a_swap([from, to], |control| {
            controls.iter().position(|of| of.name == old[control].name)
        });
        Ok(())
    }

    /// What stands in the sources that a swap brings has been read before the first tick of `show` behind it, and what comes
    /// with that tick is something new.
    pub(crate) fn has_loaded(&mut self) {
        for device in self.devices.iter_mut().filter(|of| of.from == self.first) {
            device.from = self.first.saturating_sub(1);
        }
    }

    /// Whether `Panic` is on now (CUE-46).
    pub(crate) fn is_dark(&self) -> bool {
        self.desk.is_dark()
    }

    /// How each list of cues stands behind its last tick.
    pub(crate) fn on_cues(&self, version: &Version<'_>) -> Vec<OnCue> {
        let board = &version.scoped.outside.sources.board;
        self.desk
            .on_cues(board, self.pulse.begun().saturating_sub(1))
    }

    /// Whether `Panic` has gone on or off since this moment.
    pub(crate) fn has_panicked_since(&self, moment: Moment) -> bool {
        self.panicked > Some(moment)
    }

    /// Whether `Panic` is on (CUE-46) in what is seen from this time on (CUE-49), as far as the ticks of `show` that are still
    /// to come before that have to do with it: a tick of `main` is seen when it has ended (ISLAND-07).
    pub(crate) fn is_dark_at(&self, time: i128, version: &Version<'_>) -> bool {
        let clock = self.pulse.clock();
        let does = |sends: &Sends| match sends {
            Sends::Panic => true,
            Sends::Press(bind) => version.scoped.outside.sources.board.binds[*bind].is_for_panic(),
            _ => false,
        };
        // Those of the ticks that it leaves out before that are lost (LAG-13).
        let is_seen = |&k: &u64| {
            let by = clock.next_run(k).max(self.pulse.next());
            clock.begins(by) <= time && clock.left_out(by) <= k
        };
        let to_come = self.sends.iter().filter(|(_, sends)| does(sends));
        let presses = to_come.filter(|(k, _)| is_seen(k)).count();
        self.desk.is_dark() != (presses % 2 == 1)
    }

    /// The Controls whose faders a cue or a control of the desk, and no line of their own behind it, has moved since the
    /// last time, by their names, and where they stand.
    pub(crate) fn moved_by_itself<'n>(
        &mut self,
        version: &'n Version<'_>,
    ) -> Vec<(&'n str, Value)> {
        let controls = &version.scoped.outside.sources.controls;
        let faders = controls.iter().zip(&mut self.faders);
        let moved = faders.filter_map(|(control, fader)| {
            let is_moved = std::mem::take(&mut fader.is_moved_by_itself);
            let stands = is_moved.then(|| fader.stands().ok()).flatten()??;
            Some((control.name.as_str(), stands))
        });
        moved.collect()
    }

    /// What has dropped out at a `Go`, a swap, a control of the desk or an action since this was asked last, as it is
    /// written, with its line (CUE-65).
    pub(crate) fn dropped(&mut self, version: &Version<'_>) -> Vec<Place> {
        let dropped = self.desk.dropped().into_iter();
        fn as_written(_: usize, leaf: &str) -> Cow<'_, str> {
            match leaf::kind(leaf) {
                Kind::String => leaf.into(),
                _ => without_a_mark(leaf),
            }
        }
        let dropped = dropped.map(|node| Place {
            word: Some(version.tree.text_as(node, as_written)),
            line: version.tree.nodes()[node].line,
        });
        dropped.collect()
    }

    /// How the wall clock stands behind all lines so far.
    pub(crate) fn clock(&self) -> Option<&Setting> {
        self.clock.as_ref()
    }

    /// The wall clock goes on as in the run before.
    pub(crate) fn has_the_clock(&mut self, setting: Option<Setting>) {
        self.clock = setting;
    }

    /// When the next tick is due that it has neither computed nor left out.
    pub(crate) fn is_due(&self) -> i128 {
        self.pulse.is_due()
    }

    /// When the next tick begins that it computes.
    pub(crate) fn moment(&self) -> Moment {
        self.pulse.moment()
    }

    /// Whether it can send something in this version.
    pub(crate) fn is_there(&self) -> bool {
        self.is_there
    }

    /// Its clock as the computer keeps up with it from now on.
    pub(crate) fn goes_on(&mut self, clock: Clock) {
        self.pulse.goes_on(clock);
    }

    /// Whether it leaves out a tick where it computes again at this time.
    pub(crate) fn would_leave_out(&self, now: i128) -> bool {
        self.pulse.would_leave_out(now, CATCHUP)
    }

    /// Whether no tick has begun yet that is due at this time or later.
    pub(crate) fn has_begun_none_from(&self, time: i128) -> bool {
        self.pulse.has_begun_none_from(time)
    }

    /// It computes no more what was due before this time.
    pub(crate) fn leaves_out(&mut self, end: i128) {
        self.pulse.leaves_out(end);
    }

    /// What has come from outside until this time, whether `show` computes or not (LAG-13): each device sends in the tick of
    /// `show` that a line names, and what is there from the beginning is so in the first tick of every island.
    pub(crate) fn comes(
        &mut self,
        now: i128,
        post: &mut Post,
        version: &Version<'_>,
    ) -> Result<(), Halt> {
        let until = (Clock::SHOW.first_from(now + 1) - 1).max(self.first);
        if self.seen.replace(until) != Some(until) {
            post.stands.get_mut().unwrap().begins(until);
        }
        while let Some((k, of)) = self.comes.pop_front_if(|of| of.0 <= until) {
            match of {
                Comes::Clock(setting) => post.clock = Some(setting),
                _ if k < self.first => {}
                Comes::To(output, value) => {
                    let at = Clock::SHOW.time(k);
                    sends((output, &value), (at, Moment::at(at)), post, version)?;
                }
                Comes::Begins(device, is_there) => post.begins_with(device, is_there),
                Comes::Loads(device, content) => post.begins_with_content(device, content),
                Comes::Lacks(device, late) if k == until => {
                    post.stands.get_mut().unwrap().lacks(device, late);
                }
                Comes::Lacks(..) => {}
            }
        }
        Ok(())
    }

    /// Its next tick: each Control whose value changes, then what the script and the cues let it send
    /// (PORT-24, SRC-08, SRC-19, CUE-59). Gives what the cues send to devices, each by its number among the
    /// [`Outside::sinks`](crate::port::Outside).
    pub(crate) fn turn(
        &mut self,
        post: &mut Post,
        version: &Version<'_>,
    ) -> Result<Vec<(usize, Value)>, Halt> {
        let (scoped, checked) = (&version.scoped, &version.checked);
        let (k, leaves) = (self.pulse.next(), self.pulse.moment());
        let times = (self.pulse.clock().sends(k), leaves);
        self.pulse.goes_to(k + 1);
        let was_dark = self.desk.is_dark();
        let acts = self.act(k, version)?;
        if self.desk.is_dark() != was_dark {
            self.panicked = Some(leaves);
        }
        for fader in &mut self.faders {
            if fader.shown.is_none() && fader.sent.is_none() {
                fader.sent = post.last(fader.output).cloned();
            }
            let value = fader.value()?;
            if let Some(value) = &value
                && fader
                    .shown
                    .as_ref()
                    .is_none_or(|shown| !carried::same(shown, value))
            {
                // It has the type of its `:default`, whether somebody reads it or not (SRC-25), and without one that which
                // its readers give it (SRC-29).
                let element = checked.elements[fader.output].as_ref();
                if element.is_some_and(|of| !of.is_type_of(value, &scoped.types)) {
                    return Err(Halt {
                        reason: SIGNATURES,
                        line: fader.stands.as_ref().and_then(|of| of.1),
                    });
                }
                post.send(fader.output, times.0, times.1, value)?;
            }
            fader.shown = value.or(fader.shown.take());
        }
        for (output, weights) in self.desk.weights(version)? {
            post.weigh(output, times, &weights)?;
        }
        let mut told = Vec::new();
        for (to, value) in acts.sent {
            match to {
                To::Output(output) => sends((output, &value), times, post, version)?,
                To::Device(sink) => told.push((sink, value)),
            }
        }
        Ok(told)
    }

    /// What happens in tick `k` before `show` sends: the faders on their way go on, then each line in its order, also those
    /// of the ticks that it left out right before (LAG-13), and last what a cue lets happen after it (CUE-58).
    fn act(&mut self, k: u64, version: &Version<'_>) -> Result<Acts, Halt> {
        let from = self.pulse.clock().left_out(k);
        let (desk, faders) = (&mut self.desk, &mut self.faders);
        let mut around = Around { version, faders, k };
        let mut acts = Acts::default();
        desk.goes_on(&mut around)?;
        while let Some((of, sends)) = self.sends.pop_front_if(|send| send.0 <= k) {
            let sent = &mut acts.sent;
            acts.before_the_last = sent.len();
            match sends {
                Sends::Hand(control, value, line) => {
                    let fader = &mut around.faders[control];
                    desk.by_hand(fader, control, value, Some(line));
                }
                Sends::Turn(control, value, line) => {
                    let fader = &mut around.faders[control];
                    desk.by_hand(fader, control, value, Some(line));
                    fader.is_moved_by_itself = true;
                }
                _ if of < from => {}
                Sends::To(output, value) => sent.push((To::Output(output), value)),
                Sends::Go(list, cue) => sent.extend(desk.go(&mut around, (list, cue))?),
                Sends::Press(bind) => sent.extend(desk.press(&mut around, bind)?),
                Sends::Panic => desk.panic(),
                Sends::Drops(bound) => desk.drops(bound),
            }
        }
        acts.sent.extend(desk.what_follows(&mut around)?);
        Ok(acts)
    }
}

/// This value goes to an output at these times, or what arrives of one that is not finite.
fn sends(
    (output, value): (usize, &Value),
    (sent, leaves): Times,
    post: &mut Post,
    version: &Version<'_>,
) -> Result<(), &'static str> {
    if finite::is_finite(value) {
        return post.send(output, sent, leaves, value);
    }
    match arrives(output, value, post, version)? {
        Some(value) => post.send(output, sent, leaves, &value),
        None => Ok(()),
    }
}

/// What goes out where a cue sends a value to an input of an island that is not finite: to one for events nothing
/// (PORT-55), to one for a value what a cell would take of it (PORT-53).
fn arrives(
    output: usize,
    value: &Value,
    post: &mut Post,
    version: &Version<'_>,
) -> Result<Option<Value>, &'static str> {
    let Version {
        tree,
        scoped,
        checked,
        ..
    } = version;
    let of = &scoped.outside.outputs[output];
    if of.events {
        return Ok(None);
    }
    let entry = scoped.outside.entry_of(of).ok_or(FAULT)?;
    let start = match entry.init {
        Some(init) => compute::alone(tree, scoped, &checked.typed, init, post)?.ok(),
        None => None,
    };
    let last = post.went(output);
    compute::sent_by_show(value, last, start.as_ref(), &scoped.types)
}

/// What a tick of `show` does beside its Controls.
#[derive(Default)]
struct Acts {
    sent: Vec<Sent>,
    /// How much of that came before the last line.
    before_the_last: usize,
}

impl Fader {
    /// Lets it stand on this value from now on, by the line of this number if one says so.
    pub(crate) fn put(&mut self, value: Value, line: Option<usize>) {
        self.is_moved_by_itself = line.is_none();
        self.stands = Some((value, line));
    }

    /// Its `:default`; none where it has none, or one without a value.
    pub(crate) fn start(&self) -> Option<&Value> {
        self.start.as_ref().and_then(|start| start.as_ref().ok())
    }

    /// The value on which it stands, within the bounds of its `:range` (SRC-11), if it has both.
    pub(crate) fn stands(&self) -> Result<Option<Value>, &'static str> {
        let stands = self.stands.as_ref().map(|of| &of.0);
        let Some(stands) = stands.or(self.start()) else {
            return Ok(None);
        };
        let within = self.within_its_bounds(stands)?;
        Ok(within.or_else(|| Some(stands.clone())))
    }

    /// What `show` computes of it now; none where it sends nothing (SRC-09), also as it has nothing to send (FAIL-02).
    fn value(&self) -> Result<Option<Value>, Halt> {
        self.value_at(self.stands.as_ref().map(|(value, line)| (value, *line)))
    }

    /// The same, had something moved it to this value.
    fn value_at(&self, moved: Option<(&Value, Option<usize>)>) -> Result<Option<Value>, Halt> {
        let start = self.start();
        let Some(stands) = moved.map(|of| of.0).or(start) else {
            return Ok(None);
        };
        if start.is_some_and(|s| std::mem::discriminant(s) != std::mem::discriminant(stands)) {
            // It is another one than the start value, so a line has moved it there.
            return Err(Halt {
                reason: SIGNATURES,
                line: moved.and_then(|of| of.1),
            });
        }
        let value = match self.within_its_bounds(stands)? {
            Some(Value::Float(value)) if self.bounds.is_some() => value,
            value => return Ok(value),
        };
        let step = match self.step {
            Some(Ok(step)) => step,
            Some(Err(_)) => return Ok(None),
            None => return Ok(Some(Value::Float(value))),
        };
        match self.shown.as_ref().or(self.sent.as_ref()).or(start) {
            Some(&Value::Float(before)) => Ok(Some(Value::Float(slewed(before, value, step)))),
            Some(_) => Err(SIGNATURES.into()),
            None => Ok(None),
        }
    }

    /// This value within the bounds of its `:range` (SRC-11); none where one of them has no value.
    fn within_its_bounds(&self, stands: &Value) -> Result<Option<Value>, &'static str> {
        let [lo, hi] = match &self.bounds {
            Some([Some(lo), Some(hi)]) => [lo, hi],
            Some(_) => return Ok(None),
            None => return Ok(Some(stands.clone())),
        };
        let within = match (stands, lo, hi) {
            (Value::Int(f), Value::Int(lo), Value::Int(hi)) => Value::Int(clamped(*f, *lo, *hi)),
            (Value::Float(f), Value::Float(lo), Value::Float(hi)) => {
                Value::Float(clamped(*f, *lo, *hi))
            }
            _ => return Err(SIGNATURES),
        };
        Ok(Some(within))
    }
}

/// Counts how often each note of an instrument is down after this one, and says whether it arrives: the end of one that is
/// not down does not (PLUG-20).
fn goes_down_or_up(down: &mut HashMap<i32, u32>, note: &Value) -> bool {
    let Value::Case { name, payload } = note else {
        unreachable!("a note is a case")
    };
    let Value::Int(number) = payload[0] else {
        unreachable!("a note has a number")
    };
    let count = down.entry(number).or_default();
    let arrives = name == "NoteOn" || *count > 0;
    *count = match name == "NoteOn" {
        true => count.saturating_add(1),
        false => count.saturating_sub(1),
    };
    arrives
}

/// Notes which notes of an instrument sound after this one, each by what ends it: it sounds or not, however often its key
/// went down.
fn sounds_on(held: &mut Option<Value>, note: &Value) {
    let Value::Case { name, payload } = note else {
        unreachable!("a note is a case")
    };
    let ends = Value::Case {
        name: "NoteOff".to_string(),
        payload: payload[..1].to_vec(),
    };
    let held = held.get_or_insert_with(|| Value::List(Vec::new()));
    let Value::List(notes) = held else {
        unreachable!("the notes that sound are a list")
    };
    notes.retain(|of| *of != ends);
    if name == "NoteOn" {
        notes.push(ends);
    }
}

/// What a device delivers at [`RELEASED`] or [`NOTES`] when it goes and holds this: each thing of a list, or that something was
/// held.
fn let_go(held: Value) -> Vec<Value> {
    match held {
        Value::List(things) => things,
        Value::Bool(true) => vec![Value::Unit],
        _ => Vec::new(),
    }
}

/// A value has the type of the output it goes to (PORT-17).
fn fits(
    output: usize,
    value: &Value,
    scoped: &Scoped,
    checked: &Checked,
) -> Result<(), &'static str> {
    let element = checked.elements[output].as_ref();
    let is_of_its_type = element.is_some_and(|of| of.is_type_of(value, &scoped.types));
    match is_of_its_type {
        true => Ok(()),
        false => Err(SIGNATURES),
    }
}

/// What a device delivers has the type of its output. Of the sound of a microphone a script says nothing (DEVICE-20):
/// to the model it is silent, and a line that says so is one.
fn is_delivered(
    output: usize,
    value: &Value,
    scoped: &Scoped,
    checked: &Checked,
) -> Result<(), &'static str> {
    let is_a_sound = scoped.outside.sources.is_a_microphone(output);
    let is_silent = match value {
        Value::Float(sample) => *sample == 0.0,
        Value::Stereo(samples) => samples
            .iter()
            .all(|sample| matches!(sample, Value::Float(x) if *x == 0.0)),
        _ => false,
    };
    match is_a_sound && !is_silent {
        true => Err(SIGNATURES),
        false => fits(output, value, scoped, checked),
    }
}

/// The value of a Control has the type of its `:default` (SRC-25), whoever reads it. One without a `:default` has a
/// type only where somebody reads it (SRC-29).
fn is_read_as(
    output: usize,
    value: &Value,
    scoped: &Scoped,
    checked: &Checked,
) -> Result<(), &'static str> {
    let mut reads = scoped.outside.reads.iter();
    let is_of_its_type = match &checked.elements[output] {
        Some(element) => element.is_type_of(value, &scoped.types),
        None => !reads.any(|read| read.output == Some(output)),
    };
    match is_of_its_type {
        true => Ok(()),
        false => Err(TYPE_AT_A_PORT),
    }
}

/// The value of a fader under `:range [lo hi]` (SRC-11).
fn clamped<T: PartialOrd>(f: T, lo: T, hi: T) -> T {
    if f < lo {
        lo
    } else if f > hi {
        hi
    } else {
        f
    }
}

/// The step of a Control under `:slew t` (SRC-14).
fn step_of(lo: f32, hi: f32, t: f32) -> f32 {
    // The ticks of `show` in a second (PORT-27).
    let rate: f32 = 120.0;
    (hi - lo) / (t * rate)
}

/// What `show` sends of a Control under `:slew`: its last value one step nearer the fader, or the
/// fader once it is near (SRC-15).
fn slewed(v: f32, f: f32, step: f32) -> f32 {
    if (f - v).abs() <= step {
        f
    } else if v < f {
        v + step
    } else {
        v - step
    }
}

/// Why a Control has an error by its numbers (SRC-12, SRC-13, SRC-17, SRC-34), one code for each.
pub(crate) fn findings_on(
    start: &Value,
    bounds: Option<&[Value; 2]>,
    slew: Option<&Value>,
) -> Vec<&'static str> {
    let mut found = Vec::new();
    let (outside, reversed) = match (start, bounds) {
        (Value::Int(of), Some([Value::Int(lo), Value::Int(hi)])) => (of < lo || of > hi, lo > hi),
        (Value::Float(of), Some([Value::Float(lo), Value::Float(hi)])) => {
            (of < lo || of > hi, lo > hi)
        }
        _ => (false, false),
    };
    if outside {
        found.push("E-QUELLE-01");
    }
    if reversed {
        found.push("E-QUELLE-01");
    }
    if bounds.is_some_and(|bounds| {
        [start, &bounds[0], &bounds[1]]
            .into_iter()
            .any(|of| !finite::is_finite(of))
    }) {
        found.push("E-QUELLE-01");
    }
    // NaN is not above 0 either.
    if bounds.is_some() && matches!(slew, Some(&Value::Float(t)) if t.is_nan() || t <= 0.0) {
        found.push("E-QUELLE-02");
    }
    found
}
