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
use crate::device::{self, Declaration, Kind};
use crate::effect::SIGNATURES;
use crate::island::Clock;
use crate::late::Late;
use crate::medium::{Look, Medium};
use crate::part::{self, FAULT};
use crate::port::{Entry, Load, Post, TYPE_AT_A_PORT, to_input};
use crate::read::{self, Tree, is_space};
use crate::scope::{Scoped, declared_name};
use crate::session::Version;
use crate::{Input, Recording, Value, compute};

/// The reason to stop at a line that ADR-0091 does not allow in a script.
pub(crate) const NO_LINE: &str = "no line of a script";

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
    /// The show sends to an input with `:from`.
    Elsewhere,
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
}

#[derive(Debug)]
struct Line<'r> {
    /// The tick of `show`.
    k: u64,
    moves: Moves,
    /// What is written as its value; a trigger has none.
    value: Option<&'r str>,
    /// Or what it says of a picture, a film, a sound or a folder.
    medium: Option<Result<Medium, &'static str>>,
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
            let Input::Script(line) = input else {
                continue;
            };
            let halt = |reason| Halt {
                reason,
                line: Some(lines.len()),
            };
            let line = line_of(tree, scoped, line).ok_or_else(|| match sets_the_clock(line) {
                true => halt(part::CALENDAR),
                false => halt(NO_LINE),
            })?;
            if lines.last().is_some_and(|before| before.k > line.k) {
                return Err(halt(NO_LINE));
            }
            lines.push(line);
        }
        Ok(Script { lines })
    }

    /// What the lines let happen, in their order, with the value of what each writes; or the first of them
    /// whose value is none.
    pub(crate) fn happens(
        &self,
        mut value: impl FnMut(&str) -> Result<Value, &'static str>,
    ) -> Result<Vec<Happens>, Halt> {
        let happens = self.lines.iter().enumerate().map(|(number, of)| {
            let value = match &of.medium {
                Some(medium) => medium.clone().map(|of| Value::Medium(Arc::new(of))),
                None => of.value.map_or(Ok(Value::Unit), &mut value),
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

/// One line `;; @ k word…`: what it says about the program.
fn line_of<'r>(tree: &Tree<'_>, scoped: &Scoped, line: &'r str) -> Option<Line<'r>> {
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
    // That it happened is all that such an event says.
    let is_without_a_value = |entry: &Entry| entry.events && tree.text(entry.of) == "Unit";
    let tops = tree.tops().iter();
    let (top, kind) = tops
        .filter_map(|&top| declared_name(tree, top).map(|(head, name)| (top, head, name)))
        .filter(|&(_, head, _)| {
            matches!(head, "defisland" | "Control" | "Trigger") || Kind::of(head).is_some()
        })
        .find_map(|(top, head, name)| (name == word).then_some((top, head)))?;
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
                    _ if port == ":late" => {
                        match Late::written(device.kind.name, &read::read(rest).ok()?)? {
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
                    Says::Delivers(_) if !device.entry(port).is_some_and(is_without_a_value) => {
                        Some(rest)
                    }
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
    // A tick beyond every run is one that never comes.
    let k = tick.parse().unwrap_or(u64::MAX);
    Some(Line {
        k,
        moves,
        value,
        medium,
    })
}

/// Whether a line, which names nothing of the program, sets the wall clock (`74-time`).
fn sets_the_clock(line: &str) -> bool {
    line.split(is_space).filter(|word| !word.is_empty()).nth(3) == Some("wall-clock")
}

/// The first word of a text, at white space, and what stands behind it.
fn word_of(text: &str) -> (&str, &str) {
    let text = text.trim_start_matches(is_space);
    text.split_once(is_space).unwrap_or((text, ""))
}

/// The island `show` in a run (PORT-24): what it sends in each of its ticks.
pub(crate) struct Show {
    begun: u64,
    faders: Vec<Fader>,
    devices: Vec<Delivering>,
    /// What the script lets it send in the ticks to come, in the order of its lines, each with its tick.
    sends: VecDeque<(u64, Sends)>,
    /// How much may still come in for its next tick.
    room: Load,
}

/// What `show` does with a line of a script in its tick.
enum Sends {
    /// The value goes to this output.
    To(usize, Value),
    /// This device is there from the beginning, or not (DEVICE-52).
    Begins(usize, bool),
    /// This stands in the file of this source from the beginning; none where it is gone.
    Loads(usize, Option<Value>),
    /// This picture of this source is not there yet.
    Lacks(usize, Late),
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
    /// The file of the source is not read anew (FILE-66).
    is_read_once: bool,
    /// What it delivers last when it goes (DEVICE-43): each output with its start value, or why the engine does
    /// not know that.
    last: Result<Vec<(usize, Value)>, &'static str>,
}

/// A Control in a run.
struct Fader {
    output: usize,
    /// Its `:default`, where the fader stands until something moves it (SRC-16); none where that is a function.
    start: Option<Value>,
    bounds: Option<[Value; 2]>,
    /// The step of a `:slew` (SRC-14).
    step: Option<f32>,
    /// From which tick on it stands on which value: the last one before the next tick, and those to
    /// come.
    moves: VecDeque<Move>,
    /// What `show` computed of it last.
    shown: Option<Value>,
    /// Before that, what `show` sent last of the Control of its name before a swap (SRC-24).
    sent: Option<Value>,
}

/// A fader stands on this value from a tick on.
#[derive(Clone)]
struct Move {
    k: u64,
    value: Value,
    /// The number of the line that says so, as in [`Happens`].
    line: usize,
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
                let start = scoped.outside.outputs[output].init;
                Ok((output, computed(start.ok_or(FAULT)?)?))
            });
            devices.push(Delivering {
                from: Clock::SHOW.first_from(now),
                is_there: of.is_set_up() && !of.is_a_source(),
                has_delivered: false,
                is_read_once: of.says(tree, ":watch", "false"),
                last: match of.lets_go(tree) || of.falls_without_types(tree) {
                    true => Err(FAULT),
                    false => last.collect(),
                },
            });
        }
        let mut faders = Vec::new();
        for control in &scoped.outside.sources.controls {
            let is_a_value = |node: &usize| !checked.typed.functions.contains(node);
            let start = control.default.filter(is_a_value);
            let start = start.map(&mut computed).transpose()?;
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
                moves: VecDeque::new(),
                shown: None,
                sent: None,
            });
        }
        Ok(Show {
            begun: Clock::SHOW.first_from(now),
            faders,
            devices,
            sends: VecDeque::new(),
            room: Load::default(),
        })
    }

    /// Lets this happen, in this order.
    pub(crate) fn follow(
        &mut self,
        script: Vec<Happens>,
        scoped: &Scoped,
        checked: &Checked,
    ) -> Result<(), Halt> {
        script.into_iter().try_for_each(|of| {
            let line = Some(of.line);
            let placed = self.place(of, scoped, checked);
            placed.map_err(|reason| Halt { reason, line })
        })
    }

    fn place(
        &mut self,
        of: Happens,
        scoped: &Scoped,
        checked: &Checked,
    ) -> Result<(), &'static str> {
        let Happens {
            line,
            k,
            moves,
            value,
        } = of;
        match moves {
            Moves::Fader(control) => {
                let moves = &mut self.faders[control].moves;
                moves.push_back(Move { k, value, line });
            }
            Moves::Fire(output) => self.sends.push_back((k, Sends::To(output, value))),
            Moves::Send(output) => {
                fits(output, &value, scoped, checked)?;
                if !carried::is_carried(&value) {
                    return Err(SIGNATURES);
                }
                self.sends.push_back((k, Sends::To(output, value)));
            }
            Moves::Device(of, says) => {
                match &says {
                    Says::Delivers(output) => fits(*output, &value, scoped, checked)?,
                    Says::Holds(content) => {
                        if !matches!(value, Value::Medium(_)) {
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
                        let mut here = self.sends.iter().rev().take_while(|sent| sent.0 == k);
                        let is_another = |sent: &(u64, Sends)| match &sent.1 {
                            Sends::Lacks(source, said) => {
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
            Moves::Elsewhere => return Err(SHOW_ENGINE),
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
        let mut send = |sends: Sends| self.sends.push_back((k, sends));
        if let Says::Lacks(late) = says {
            send(Sends::Lacks(of, late));
            return Ok(());
        }
        if let Some(content) = declared.content {
            // Whatever it says, whether the source is there arrives too (FILE-65, FILE-69).
            let (is_there, is_gone) = (matches!(says, Says::Holds(_)), matches!(says, Says::Gone));
            let is_a_file = Look::File.is_given_by(declared.kind.name);
            device.is_there = is_there;
            if k <= device.from {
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
                let is_an_event = Value::Bool(outside.outputs[output].events);
                send(Sends::To(output, value));
                send(Sends::To(declared.heard, is_an_event));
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
            for (output, start) in device.last.clone()? {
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
    pub(crate) fn take(
        &mut self,
        of: Happens,
        scoped: &Scoped,
        checked: &Checked,
    ) -> Result<(), &'static str> {
        let control = match of.moves {
            Moves::Fader(control) => control,
            Moves::Device(_, Says::Gone | Says::Back | Says::Unreadable | Says::Lacks(_)) => {
                return self.place(of, scoped, checked);
            }
            _ => {
                // With what a device delivers goes a second message, that it did.
                let more = match of.moves {
                    Moves::Device(_, Says::Holds(_)) => BESIDE_CONTENT,
                    _ => 1,
                };
                self.room
                    .take_from(1 + more, carried::size(&of.value) + more)?;
                return self.place(of, scoped, checked);
            }
        };
        is_read_as(self.faders[control].output, &of.value, scoped, checked)?;
        let k = of.k;
        self.place(of, scoped, checked)?;
        let fader = &mut self.faders[control];
        if let Err(halt) = fader.value(k) {
            fader.moves.pop_back();
            return Err(halt.reason);
        }
        Ok(())
    }

    /// After a swap a fader that something has moved stands where it stood in the version before (SRC-16,
    /// ZS-26): the Control of the same name. A device is there as it was, and where the host must open it again it
    /// goes and comes back with the next tick (DEVICE-54).
    pub(crate) fn take_over(
        &mut self,
        before: &Show,
        [from, to]: [&Version<'_>; 2],
    ) -> Result<(), &'static str> {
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
            let moves = &before.faders[stood].moves;
            for of in moves {
                is_read_as(fader.output, &of.value, new, checked)?;
            }
            fader.moves.clone_from(moves);
        }
        Ok(())
    }

    /// When its next tick begins.
    pub(crate) fn begins(&self) -> i128 {
        Clock::SHOW.begins(self.begun)
    }

    /// Its next tick: each Control whose value changes, then what the script lets it send
    /// (PORT-24, SRC-08, SRC-19).
    pub(crate) fn turn(&mut self, post: &mut Post) -> Result<(), Halt> {
        let k = self.begun;
        self.begun += 1;
        let at = Clock::SHOW.begins(k);
        post.stands.begins();
        for fader in &mut self.faders {
            if fader.shown.is_none() && fader.sent.is_none() {
                fader.sent = post.last(fader.output).cloned();
            }
            let value = fader.value(k)?;
            if let Some(value) = &value
                && fader.shown.as_ref().is_none_or(|shown| !same(shown, value))
            {
                post.send(fader.output, at, at, value)?;
            }
            fader.shown = value;
            fader.forget(k);
        }
        while let Some((of, sends)) = self.sends.pop_front_if(|send| send.0 <= k) {
            match sends {
                _ if of < k => {}
                Sends::To(output, value) => post.send(output, at, at, &value)?,
                Sends::Begins(device, is_there) => post.begins_with(device, is_there),
                Sends::Loads(device, content) => post.begins_with_content(device, content),
                Sends::Lacks(device, late) => post.stands.lacks(device, late),
            }
        }
        Ok(())
    }
}

impl Fader {
    /// Drops the values it has left by tick `k`.
    fn forget(&mut self, k: u64) {
        let begun = self.moves.partition_point(|of| of.k <= k);
        self.moves.drain(..begun.saturating_sub(1));
    }

    /// What `show` computes of it in tick `k`; none where it sends nothing (SRC-09).
    fn value(&self, k: u64) -> Result<Option<Value>, Halt> {
        let moved = self.moves.partition_point(|of| of.k <= k).checked_sub(1);
        let moved = moved.map(|k| &self.moves[k]);
        let stands = moved.map(|of| &of.value).or(self.start.as_ref());
        let Some(stands) = stands else {
            return Ok(None);
        };
        let start = self.start.as_ref();
        if start.is_some_and(|s| std::mem::discriminant(s) != std::mem::discriminant(stands)) {
            // It is another one than the start value, so a line has moved it there.
            return Err(Halt {
                reason: SIGNATURES,
                line: moved.map(|of| of.line),
            });
        }
        let Some([lo, hi]) = &self.bounds else {
            return Ok(Some(stands.clone()));
        };
        // SRC-11.
        let value = match (stands, lo, hi) {
            (Value::Int(f), Value::Int(lo), Value::Int(hi)) => {
                return Ok(Some(Value::Int(clamped(*f, *lo, *hi))));
            }
            (Value::Float(f), Value::Float(lo), Value::Float(hi)) => clamped(*f, *lo, *hi),
            _ => return Err(SIGNATURES.into()),
        };
        let Some(step) = self.step else {
            return Ok(Some(Value::Float(value)));
        };
        let before = self.shown.as_ref().or(self.sent.as_ref()).or(start);
        let Some(&Value::Float(before)) = before else {
            return Err(SIGNATURES.into());
        };
        Ok(Some(Value::Float(slewed(before, value, step)?)))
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

/// The value of a Control has the type that whoever reads its output expects.
fn is_read_as(
    output: usize,
    value: &Value,
    scoped: &Scoped,
    checked: &Checked,
) -> Result<(), &'static str> {
    let mut reads = scoped.outside.reads.iter();
    let element = checked.elements[output].as_ref();
    match reads.any(|read| read.output == Some(output))
        && !element.is_some_and(|element| element.is_type_of(value, &scoped.types))
    {
        true => Err(TYPE_AT_A_PORT),
        false => Ok(()),
    }
}

/// Whether two values show as the same: 0.0 and -0.0 do not.
fn same(a: &Value, b: &Value) -> bool {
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
