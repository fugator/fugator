//! What a program reads from outside (`72-sources`): the Controls and triggers of the island
//! `show`, the devices, and the script that says what happens there (ADR-0091).
//!
//! A line of a script says in which tick of `show` a fader moves, a trigger fires or the show
//! sends something to an input. Its value is an expression of Fuga over the definitions of the
//! program. The engine reads it behind the program, as one more expression that belongs to no
//! island, checks both together and computes it before the run begins.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use crate::carried;
use crate::check::{Checked, NON_FINITE};
use crate::civil::Setting;
use crate::desk::{self, Around, Board, Desk, Does, Sent, Source, To};
use crate::device::{self, Declaration, HELD, RELEASED, SAMPLES};
use crate::effect::SIGNATURES;
use crate::island::Clock;
use crate::leaf::{self, Kind};
use crate::medium::{Look, Medium};
use crate::part::FAULT;
use crate::port::{Load, Post, TYPE_AT_A_PORT, to_input};
use crate::read::{self, Tree, is_space};
use crate::reading::mixed;
use crate::scope::{Declared, Scoped, declared_name};
use crate::session::Version;
use crate::time::LONG;
use crate::{Input, Recording, Value, compute};

/// The reason to stop at a line that ADR-0091 does not allow in a script.
pub(crate) const NO_LINE: &str = "no line of a script";

/// The question whether a Control without a `:default` may stand on a value of another type than its readers give it.
pub(crate) const OF_ITS_READERS: &str = "NR-134";

/// The question whether an output that the program names `notes`, `held`, `level` or `audio` falls when its device goes.
const OF_THE_NAMES: &str = "NR-218";

/// With what stands in a file go two more messages: that the device delivered, and that this is there.
pub(crate) const BESIDE_CONTENT: usize = 2;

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
}

impl Sources {
    /// The Control that has this output.
    pub(crate) fn control(&self, output: usize) -> Option<&Control> {
        self.controls
            .iter()
            .find(|control| control.output == output)
    }

    /// The device of this name.
    pub(crate) fn device(&self, name: &str) -> Option<&Declaration> {
        self.devices.iter().find(|device| device.name == name)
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
#[derive(Clone, Copy, Debug)]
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
}

/// What a line says of a device.
#[derive(Clone, Copy, Debug)]
enum Says {
    /// It delivers the value at this output.
    Delivers(usize),
    /// The value stands from now on in its file, which this output says.
    Holds(usize),
    /// No one can read its new content.
    Unreadable,
    Gone,
    Back,
}

/// The lines of a script, in their order.
#[derive(Debug, Default)]
pub(crate) struct Script<'r> {
    lines: Vec<Line<'r>>,
}

#[derive(Debug)]
struct Line<'r> {
    /// The tick of `show`.
    k: u64,
    moves: Moves,
    /// What is written as its value; a trigger has none.
    value: Option<Written<'r>>,
    /// Or what it says of a picture, a film, a sound or a folder.
    medium: Option<Result<Medium, &'static str>>,
}

/// The value of a line, as it is written.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Written<'r> {
    pub(crate) text: &'r str,
    /// The number of the module that reads it ([`Input::Script`]).
    pub(crate) module: usize,
}

impl<'r> Script<'r> {
    /// The script in a recording, as ADR-0091 says it is written; or the first line that is none.
    pub(crate) fn of(
        tree: &Tree<'_>,
        scoped: &Scoped,
        recording: &'r Recording,
    ) -> Result<Self, Halt> {
        let mut lines: Vec<Line<'r>> = Vec::new();
        for input in recording.inputs() {
            let Input::Script { line, module } = input else {
                continue;
            };
            let halt = |reason| Halt {
                reason,
                line: Some(lines.len()),
            };
            let line = line_of(tree, scoped, line, *module).ok_or_else(|| halt(NO_LINE))?;
            if lines.last().is_some_and(|before| before.k > line.k) {
                return Err(halt(NO_LINE));
            }
            lines.push(line);
        }
        Ok(Script { lines })
    }

    /// What the lines let happen, in their order, with the value of what each writes; or the first of them
    /// whose value is none. A value can rest on the time zone, which the last line before it says that sets the
    /// clock, or this is how the clock stands before the first line.
    pub(crate) fn happens(
        &self,
        version: &Version<'_>,
        mut clock: Option<Setting>,
        value: impl Fn(&Written<'_>, Option<Setting>) -> Result<Value, &'static str>,
    ) -> Result<Vec<Happens>, Halt> {
        let happens = self.lines.iter().enumerate().map(|(number, of)| {
            if let Moves::Clock(setting) = of.moves {
                clock = Some(setting);
            }
            let value = match &of.medium {
                Some(medium) => medium.clone().map(|of| Value::Medium(Arc::new(of))),
                None => of.value.map_or(Ok(Value::Unit), |written| {
                    match of.moves {
                        Moves::Fader(control) => float_at(version, control, written.text),
                        _ => None,
                    }
                    .unwrap_or_else(|| value(&written, clock))
                }),
            };
            let line = Some(number);
            Ok(Happens {
                line: number,
                k: of.k,
                moves: of.moves,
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

/// One line `;; @ k word…`: what it says about the program. The module of this number reads its value.
fn line_of<'r>(tree: &Tree<'_>, scoped: &Scoped, line: &'r str, module: usize) -> Option<Line<'r>> {
    // `;;`, `@`, the tick, and the rest of the line.
    let (_, rest) = word_of(line);
    let (_, rest) = word_of(rest);
    let (tick, rest) = word_of(rest);
    if tick.is_empty() || !tick.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let rest = rest.trim_matches(is_space);
    let (word, rest) = rest.split_once(' ').unwrap_or((rest, ""));
    let rest = rest.trim_matches(is_space);
    // A tick beyond every run is one that never comes.
    let k = tick.parse().unwrap_or(u64::MAX);
    if let Some(moves) = desk_line(tree, scoped, word, rest) {
        return Some(Line {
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
        if word != "wall-clock" {
            return None;
        }
        let setting = Setting::written(rest, Clock::SHOW.time(k))?;
        return Some(Line {
            k,
            moves: Moves::Clock(setting),
            value: None,
            medium: None,
        });
    };
    let outside = &scoped.outside;
    let sources = &outside.sources;
    let mut medium = None;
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
                // One that names no file has none.
                let says = match rest {
                    _ if !device.is_set_up() => return None,
                    ":gone" => Says::Gone,
                    ":unreadable" => Says::Unreadable,
                    _ => Says::Holds(content),
                };
                let holds = matches!(says, Says::Holds(_));
                if holds && Look::File.is_given_by(kind) {
                    (Moves::Device(of, says), Some(rest), rest)
                } else {
                    if holds {
                        let tree = read::read(rest).ok()?;
                        let &[top] = tree.tops() else {
                            return None;
                        };
                        medium = Medium::written(device.kind.name, &tree, top).transpose();
                        medium.as_ref()?;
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
        Some(value) if read::read(value).is_ok_and(|tree| tree.tops().len() == 1) => {}
        None if rest.is_empty() => {}
        _ => return None,
    }
    let value = value.map(|text| Written { text, module });
    Some(Line {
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

/// What the fader of a Control of the type `Float` gets of a number that is written without a point: a `Float` (SRC-28).
/// None at any other text or Control.
fn float_at(
    version: &Version<'_>,
    control: usize,
    written: &str,
) -> Option<Result<Value, &'static str>> {
    let control = &version.scoped.outside.sources.controls[control];
    let of = version.checked.elements[control.output].as_ref();
    let tree = read::read(written).ok()?;
    let text = tree.leaf(*tree.tops().first()?)?;
    let is_whole = leaf::kind(text) == Kind::Number && !text.contains('.');
    let is_a_float = is_whole && control.default.is_some() && of == Some(&Declared::Float);
    let number = is_a_float.then(|| text.parse::<f32>().ok()).flatten()?;
    Some(match number.is_finite() {
        true => Ok(Value::Float(number)),
        false => Err(NON_FINITE),
    })
}

/// The first word of a text, at white space, and what stands behind it.
fn word_of(text: &str) -> (&str, &str) {
    let text = text.trim_start_matches(is_space);
    text.split_once(is_space).unwrap_or((text, ""))
}

/// The island `show` in a run (PORT-24): what it sends in each of its ticks.
#[derive(Clone)]
pub(crate) struct Show {
    begun: u64,
    faders: Vec<Fader>,
    devices: Vec<Delivering>,
    /// What the script lets it send in the ticks to come, in the order of its lines, each with its tick.
    sends: VecDeque<(u64, Sends)>,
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
    /// The value goes to this output.
    To(usize, Value),
    /// This device is there from the beginning, or not (DEVICE-52).
    Begins(usize, bool),
    /// This stands in the file of this source from the beginning; none where it is gone.
    Loads(usize, Option<Value>),
    /// The wall clock stands like this from now on.
    Clock(Setting),
}

/// A device in a run, as what the script says of it needs it.
#[derive(Clone)]
struct Delivering {
    is_there: bool,
    /// It has delivered something, or a file of a source was there.
    has_delivered: bool,
    /// What it delivered last at [`HELD`], where the kind brings that output.
    held: Option<Value>,
    /// It has delivered something at an output that the program names `notes`.
    has_played: bool,
    /// The file of the source is not read anew (FILE-66).
    is_read_once: bool,
    /// What it delivers last when it goes (DEVICE-43): each output with its start value, or why the engine does
    /// not know that.
    last: Result<Vec<(usize, Value)>, &'static str>,
}

/// A Control in a run.
#[derive(Clone)]
pub(crate) struct Fader {
    output: usize,
    /// Its `:default`, where the fader stands until something moves it (SRC-16); none where that is a function.
    start: Option<Value>,
    bounds: Option<[Value; 2]>,
    /// The step of a `:slew` (SRC-14).
    step: Option<f32>,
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
    /// The island as a run begins at this time. Nothing happens outside so far.
    pub(crate) fn begin(
        tree: &Tree<'_>,
        scoped: &Scoped,
        checked: &Checked,
        now: i128,
    ) -> Result<Show, &'static str> {
        let mut post = Post::new(tree, scoped, now)?;
        let mut computed =
            |node: usize| compute::alone(tree, scoped, &checked.typed, node, &mut post);
        let mut devices = Vec::new();
        for of in &scoped.outside.sources.devices {
            let last = of.outputs_that_fall().into_iter().map(|output| {
                let of = &scoped.outside.outputs[output];
                match &of.before {
                    Some(before) => Ok((output, before.clone())),
                    None => Ok((output, computed(of.init.ok_or(FAULT)?)?)),
                }
            });
            devices.push(Delivering {
                is_there: of.is_set_up() && !of.is_a_source(),
                has_delivered: false,
                held: None,
                has_played: false,
                is_read_once: of.says(tree, ":watch", "false"),
                last: match of.names_one_that_falls() {
                    true => Err(OF_THE_NAMES),
                    false => last.collect(),
                },
            });
        }
        let mut faders = Vec::new();
        for control in &scoped.outside.sources.controls {
            let start = control.default.map(&mut computed).transpose()?;
            let bounds = match control.bounds {
                Some([lo, hi]) => Some([computed(lo)?, computed(hi)?]),
                None => None,
            };
            let slew = control.slew.map(&mut computed).transpose()?;
            let step = match (&bounds, slew) {
                (Some([Value::Float(lo), Value::Float(hi)]), Some(Value::Float(t))) => {
                    Some(step_of(*lo, *hi, t)?)
                }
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
        Ok(Show {
            begun: Clock::SHOW.first_from(now),
            faders,
            devices,
            sends: VecDeque::new(),
            clock: None,
            room: Load::default(),
            desk: Desk::default(),
        })
    }

    /// Lets this happen, in this order.
    pub(crate) fn follow(
        &mut self,
        script: Vec<Happens>,
        version: &Version<'_>,
    ) -> Result<(), Halt> {
        script.into_iter().try_for_each(|of| {
            let line = Some(of.line);
            let placed = self.place(of, version);
            placed.map_err(|reason| Halt { reason, line })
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
        match moves {
            Moves::Fader(control) => {
                self.sends.push_back((k, Sends::Hand(control, value, line)));
            }
            Moves::Turn(bind, at) => {
                let (control, value) = self.turned(bind, at, tree, scoped)?;
                self.sends.push_back((k, Sends::Turn(control, value, line)));
            }
            Moves::Go(list, cue) => self.sends.push_back((k, Sends::Go(list, cue))),
            Moves::Press(bind) => self.sends.push_back((k, Sends::Press(bind))),
            Moves::Panic => self.sends.push_back((k, Sends::Panic)),
            Moves::Fire(output) => self.sends.push_back((k, Sends::To(output, value))),
            Moves::Send(output) => {
                fits(output, &value, scoped, checked)?;
                if !carried::is_carried(&value) {
                    return Err(SIGNATURES);
                }
                self.sends.push_back((k, Sends::To(output, value)));
            }
            Moves::Device(of, says) => {
                match says {
                    Says::Delivers(output) => is_delivered(output, &value, scoped, checked)?,
                    Says::Holds(content) => {
                        if !matches!(value, Value::Medium(_)) {
                            fits(content, &value, scoped, checked)?;
                        }
                        // It is not read anew (FILE-66).
                        let device = &self.devices[of];
                        if device.is_read_once && device.has_delivered {
                            return Err(NO_LINE);
                        }
                    }
                    Says::Unreadable | Says::Gone | Says::Back => {}
                }
                self.hears(k, (of, says), value, scoped)?;
            }
            Moves::Clock(setting) => {
                self.clock = Some(setting);
                self.sends.push_back((k, Sends::Clock(setting)));
            }
            Moves::Elsewhere => return Err(SHOW_ENGINE),
        }
        Ok(())
    }

    /// What this device says in tick `k`: a value, and with it that it has delivered something; or it goes, and
    /// what it delivers last comes before that, or it comes back. Before the first tick that only says whether it
    /// is there when the run begins (DEVICE-52).
    fn hears(
        &mut self,
        k: u64,
        (of, says): (usize, Says),
        value: Value,
        scoped: &Scoped,
    ) -> Result<(), &'static str> {
        let (device, outside) = (&mut self.devices[of], &scoped.outside);
        let declared = &outside.sources.devices[of];
        let mut send = |sends: Sends| self.sends.push_back((k, sends));
        if let Some(content) = declared.content {
            // Whatever it says, whether the source is there arrives too (FILE-65, FILE-69).
            let (is_there, is_gone) = (matches!(says, Says::Holds(_)), matches!(says, Says::Gone));
            let is_a_file = Look::File.is_given_by(declared.kind.name);
            device.is_there = is_there;
            if k == 0 {
                send(Sends::Begins(of, is_there));
                if is_there || is_gone {
                    device.has_delivered = is_there;
                    send(Sends::Loads(of, is_there.then_some(value)));
                }
                return Ok(());
            }
            // What a `File` gave last still holds (FILE-43).
            if is_there || is_gone && !is_a_file {
                let value = if is_there { value } else { Value::Unit };
                send(Sends::To(content, value));
            }
            device.has_delivered |= is_there || is_gone;
            send(Sends::To(declared.there, Value::Bool(is_there)));
            if is_there {
                send(Sends::To(declared.heard, Value::Bool(false)));
            }
            return Ok(());
        }
        let is_back = match says {
            // What is not there delivers nothing.
            Says::Delivers(_) if !device.is_there => return Err(NO_LINE),
            Says::Delivers(output) => {
                if declared.brings(HELD) == Some(output) {
                    device.held = Some(value.clone());
                }
                device.has_played |= declared.named_notes() == Some(output);
                let is_an_event = Value::Bool(outside.outputs[output].events);
                send(Sends::To(output, value));
                send(Sends::To(declared.heard, is_an_event));
                device.has_delivered = true;
                return Ok(());
            }
            Says::Gone => false,
            Says::Back => true,
            Says::Holds(_) | Says::Unreadable => unreachable!("only a source has a content"),
        };
        if !is_back && device.is_there && device.has_delivered {
            if device.has_played && declared.named_notes().is_some() {
                return Err(OF_THE_NAMES);
            }
            let last = device.last.clone()?;
            // DEVICE-42.
            let released = declared.brings(RELEASED);
            for value in device.held.take().map_or(Vec::new(), let_go) {
                send(Sends::To(released.expect("what is held is let go"), value));
            }
            for (output, start) in last {
                send(Sends::To(output, start));
            }
        }
        device.is_there = is_back;
        send(match k {
            0 => Sends::Begins(of, is_back),
            _ => Sends::To(declared.there, Value::Bool(is_back)),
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
                (turned.0, &turned.1)
            }
            Moves::Go(..) | Moves::Press(_) | Moves::Panic => {
                return self.take_from_the_desk(of, version);
            }
            Moves::Clock(setting) if !setting.lasts() => return Err(LONG),
            Moves::Device(device, Says::Gone) => {
                let released = self.devices[device].held.clone().map_or(Vec::new(), let_go);
                let size = released.iter().map(carried::size).sum();
                self.room.take_from(released.len(), size)?;
                return self.place(of, version);
            }
            Moves::Device(_, Says::Back | Says::Unreadable) | Moves::Clock(_) => {
                return self.place(of, version);
            }
            _ => {
                // With what a device delivers goes a second message, that it did.
                let more = match of.moves {
                    Moves::Device(_, Says::Holds(_)) => BESIDE_CONTENT,
                    _ => 1,
                };
                self.room
                    .take_from(1 + more, carried::size(&of.value) + more)?;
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
    /// this place between 0 and 1 (CUE-40).
    fn turned(
        &self,
        bind: usize,
        at: f32,
        tree: &Tree<'_>,
        scoped: &Scoped,
    ) -> Result<(usize, Value), &'static str> {
        let sources = &scoped.outside.sources;
        let Does::Else(name) = sources.board.binds[bind].does else {
            return Err(FAULT);
        };
        let name = tree.leaf(name);
        let mut controls = sources.controls.iter();
        let control = controls.position(|of| Some(&*of.name) == name);
        let control = control.ok_or(FAULT)?;
        let Some([Value::Float(lo), Value::Float(hi)]) = self.faders[control].bounds else {
            return Err(FAULT);
        };
        Ok((control, Value::Float(finite(mixed(lo, hi, at))?)))
    }

    /// After a swap a fader that something has moved stands where it stood in the version before (SRC-16,
    /// ZS-26): the Control of the same name. A device is there as it was, and where the host must open it again it
    /// goes and comes back with the next tick (DEVICE-54).
    pub(crate) fn take_over(
        &mut self,
        before: &Show,
        [from, to]: [&Version<'_>; 2],
    ) -> Result<(), &'static str> {
        self.clock = before.clock;
        let (new, checked) = (&to.scoped, &to.checked);
        let old = &from.scoped.outside;
        for (of, last) in device::stay([from.side(), to.side()])?
            .into_iter()
            .enumerate()
        {
            let Some(last) = last else {
                continue;
            };
            let device = &mut self.devices[of];
            device.is_there = before.devices[last].is_there;
            device.has_delivered = before.devices[last].has_delivered;
            device.held.clone_from(&before.devices[last].held);
            device.has_played = before.devices[last].has_played;
            let declared = &new.outside.sources.devices[of];
            if declared.is_opened_again(&to.tree, (&old.sources.devices[last], &from.tree)) {
                self.hears(self.begun, (of, Says::Gone), Value::Unit, new)?;
                if declared.is_set_up() {
                    self.hears(self.begun, (of, Says::Back), Value::Unit, new)?;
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

    /// Whether `Panic` is on (CUE-46).
    pub(crate) fn is_dark(&self) -> bool {
        self.desk.is_dark()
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

    /// How the wall clock stands behind all lines so far.
    pub(crate) fn clock(&self) -> Option<Setting> {
        self.clock
    }

    /// When its next tick begins.
    pub(crate) fn begins(&self) -> i128 {
        Clock::SHOW.begins(self.begun)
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
        let k = self.begun;
        self.begun += 1;
        let at = Clock::SHOW.begins(k);
        let acts = self.act(k, version)?;
        for fader in &mut self.faders {
            if fader.shown.is_none() && fader.sent.is_none() {
                fader.sent = post.last(fader.output).cloned();
            }
            let value = fader.value()?;
            if let Some(value) = &value
                && fader.shown.as_ref().is_none_or(|shown| !same(shown, value))
            {
                // It has the type of its `:default`, whether somebody reads it or not (SRC-25). Without one nobody knows
                // whether it may have another than its readers give it.
                let element = checked.elements[fader.output].as_ref();
                if element.is_some_and(|of| !of.is_type_of(value, &scoped.types)) {
                    return Err(Halt {
                        reason: match fader.start {
                            Some(_) => SIGNATURES,
                            None => OF_ITS_READERS,
                        },
                        line: fader.stands.as_ref().and_then(|of| of.1),
                    });
                }
                post.send(fader.output, at, at, value)?;
            }
            fader.shown = value;
        }
        for (output, weights) in self.desk.weights(version)? {
            post.weigh(output, at, &weights)?;
        }
        if let Some(setting) = acts.clock {
            post.clock = Some(setting);
        }
        for (device, is_there) in acts.begins {
            post.begins_with(device, is_there);
        }
        for (device, content) in acts.loads {
            post.begins_with_content(device, content);
        }
        let mut told = Vec::new();
        for (to, value) in acts.sent {
            match to {
                To::Output(output) => post.send(output, at, at, &value)?,
                To::Device(sink) => told.push((sink, value)),
            }
        }
        Ok(told)
    }

    /// What happens in tick `k` before `show` sends: the faders on their way go on, then each line in its order, and
    /// last what a cue lets happen after it (CUE-58).
    fn act(&mut self, k: u64, version: &Version<'_>) -> Result<Acts, Halt> {
        let (desk, faders) = (&mut self.desk, &mut self.faders);
        let mut around = Around { version, faders, k };
        let mut acts = Acts::default();
        desk.goes_on(&mut around)?;
        while let Some((of, sends)) = self.sends.pop_front_if(|send| send.0 <= k) {
            let sent = &mut acts.sent;
            acts.before_the_last = sent.len();
            match sends {
                Sends::Clock(setting) => acts.clock = Some(setting),
                Sends::Hand(control, value, line) => {
                    let fader = &mut around.faders[control];
                    desk.by_hand(fader, control, value, Some(line));
                }
                Sends::Turn(control, value, line) => {
                    let fader = &mut around.faders[control];
                    desk.by_hand(fader, control, value, Some(line));
                    fader.is_moved_by_itself = true;
                }
                _ if of < k => {}
                Sends::To(output, value) => sent.push((To::Output(output), value)),
                Sends::Begins(device, is_there) => acts.begins.push((device, is_there)),
                Sends::Loads(device, content) => acts.loads.push((device, content)),
                Sends::Go(list, cue) => sent.extend(desk.go(&mut around, (list, cue))?),
                Sends::Press(bind) => sent.extend(desk.press(&mut around, bind)?),
                Sends::Panic => desk.panic(),
            }
        }
        acts.sent.extend(desk.what_follows(&mut around)?);
        Ok(acts)
    }
}

/// What a tick of `show` does beside its Controls.
#[derive(Default)]
struct Acts {
    clock: Option<Setting>,
    /// Which devices are there when the run begins, or not (DEVICE-52).
    begins: Vec<(usize, bool)>,
    /// What stands in the files of the sources then.
    loads: Vec<(usize, Option<Value>)>,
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

    /// Its `:default`.
    pub(crate) fn start(&self) -> Option<&Value> {
        self.start.as_ref()
    }

    /// The value on which it stands, within the bounds of its `:range` (SRC-11).
    pub(crate) fn stands(&self) -> Result<Option<Value>, &'static str> {
        let stands = self.stands.as_ref().map(|of| &of.0);
        let stands = stands.or(self.start.as_ref());
        stands.map(|of| self.within_its_bounds(of)).transpose()
    }

    /// What `show` computes of it now; none where it sends nothing (SRC-09).
    fn value(&self) -> Result<Option<Value>, Halt> {
        self.value_at(self.stands.as_ref().map(|(value, line)| (value, *line)))
    }

    /// The same, had something moved it to this value.
    fn value_at(&self, moved: Option<(&Value, Option<usize>)>) -> Result<Option<Value>, Halt> {
        let start = self.start.as_ref();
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
        let value = match (self.within_its_bounds(stands)?, self.step) {
            (Value::Float(value), Some(step)) => {
                let before = self.shown.as_ref().or(self.sent.as_ref()).or(start);
                let Some(&Value::Float(before)) = before else {
                    return Err(SIGNATURES.into());
                };
                Value::Float(slewed(before, value, step)?)
            }
            (value, _) => value,
        };
        Ok(Some(value))
    }

    /// This value within the bounds of its `:range` (SRC-11).
    fn within_its_bounds(&self, stands: &Value) -> Result<Value, &'static str> {
        let Some([lo, hi]) = &self.bounds else {
            return Ok(stands.clone());
        };
        match (stands, lo, hi) {
            (Value::Int(f), Value::Int(lo), Value::Int(hi)) => {
                Ok(Value::Int(clamped(*f, *lo, *hi)))
            }
            (Value::Float(f), Value::Float(lo), Value::Float(hi)) => {
                Ok(Value::Float(clamped(*f, *lo, *hi)))
            }
            _ => Err(SIGNATURES),
        }
    }
}

/// What a device delivers at [`RELEASED`] when it goes and holds this: each thing of a list, or that something was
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
    let mut devices = scoped.outside.sources.devices.iter();
    let is_a_sound = devices.any(|of| of.brings(SAMPLES) == Some(output));
    match value {
        // Against PORT-17 the model takes this for silence, too.
        Value::Int(0) if is_a_sound => Err(FAULT),
        Value::Float(sample) if is_a_sound && *sample != 0.0 => Err(SIGNATURES),
        _ => fits(output, value, scoped, checked),
    }
}

/// The value of a Control has the type of its `:default` (SRC-25), whoever reads it. One without a `:default` has a
/// type only where somebody reads it (NR-134).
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

/// Whether two values show as the same: 0.0 and -0.0 do not.
pub(crate) fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Float(a), Value::Float(b)) => a.to_bits() == b.to_bits(),
        _ => a == b,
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

fn finite(x: f32) -> Result<f32, &'static str> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(NON_FINITE)
    }
}

/// The step of a Control under `:slew t` (SRC-14).
fn step_of(lo: f32, hi: f32, t: f32) -> Result<f32, &'static str> {
    // The ticks of `show` in a second (PORT-27).
    let rate: f32 = 120.0;
    finite(finite(hi - lo)? / finite(t * rate)?)
}

/// What `show` sends of a Control under `:slew`: its last value one step nearer the fader, or the
/// fader once it is near (SRC-15).
fn slewed(v: f32, f: f32, step: f32) -> Result<f32, &'static str> {
    if finite(f - v)?.abs() <= step {
        Ok(f)
    } else if v < f {
        finite(v + step)
    } else {
        finite(v - step)
    }
}

/// Why a Control has an error by its numbers (SRC-12, SRC-13, SRC-17), one code for each.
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
    if bounds.is_some() && matches!(slew, Some(&Value::Float(t)) if t <= 0.0) {
        found.push("E-QUELLE-02");
    }
    found
}
