//! What a program reads from outside (`72-sources`): the Controls and triggers of the island
//! `show`, the devices, and the script that says what happens there (ADR-0091).
//!
//! A line of a script says in which tick of `show` a fader moves, a trigger fires or the show
//! sends something to an input. Its value is an expression of Fuga over the definitions of the
//! program. The engine reads it behind the program, as one more expression that belongs to no
//! island, checks both together and computes it before the run begins.

use std::collections::{HashMap, VecDeque};

use crate::carried;
use crate::check::{Checked, NON_FINITE};
use crate::effect::SIGNATURES;
use crate::island::Clock;
use crate::part;
use crate::port::{Post, TYPE_AT_A_PORT, to_input};
use crate::read::{self, Tree, is_space};
use crate::scope::{Declared, Scoped, declared_name};
use crate::{Input, Recording, Value, compute};

/// The kinds of device the engine knows, each with the name of its output, which gives events
/// (SRC-03).
pub(crate) const DEVICES: [(&str, &str); 1] = [("Pen", "pen")];

/// The reason to stop at a line that ADR-0091 does not allow in a script.
pub(crate) const NO_LINE: &str = "no line of a script";
/// The box of the model at what the show sends to an input that reads an output.
const SHOW_ENGINE: &str = "show-engine";

/// What a program declares outside of its islands.
#[derive(Debug, Default)]
pub(crate) struct Sources {
    pub(crate) controls: Vec<Control>,
    /// Each trigger with its output; of two with one name the first.
    pub(crate) triggers: HashMap<String, usize>,
    /// Each device with the name of its output and that output.
    pub(crate) devices: HashMap<String, (&'static str, usize)>,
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

    pub(crate) fn is_device(&self, name: &str) -> bool {
        self.devices.contains_key(name)
    }

    pub(crate) fn device(&self, name: &str, port: &str) -> Option<usize> {
        let &(of, output) = self.devices.get(name)?;
        (of == port).then_some(output)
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
    /// A device delivers the value: its type the engine does not know (SRC-04).
    Device,
    /// The show sends to an input with `:from`.
    Elsewhere,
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
            let stops = |reason| Halt {
                reason,
                line: Some(lines.len()),
            };
            let line = line_of(tree, scoped, line).ok_or_else(|| match sets_the_clock(line) {
                true => stops(part::CALENDAR),
                false => stops(NO_LINE),
            })?;
            if lines.last().is_some_and(|before| before.k > line.k) {
                return Err(stops(NO_LINE));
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
            let value = of.value.map_or(Ok(Value::Unit), &mut value);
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
    let tops = tree.tops().iter();
    let (top, kind) = tops
        .filter_map(|&top| declared_name(tree, top).map(|(head, name)| (top, head, name)))
        .filter(|&(_, head, _)| {
            matches!(head, "defisland" | "Control" | "Trigger")
                || DEVICES.iter().any(|&(kind, _)| kind == head)
        })
        .find_map(|(top, head, name)| (name == word).then_some((top, head)))?;
    let outside = &scoped.outside;
    let sources = &outside.sources;
    let (moves, value) = match kind {
        "Trigger" => {
            let output = sources.triggers.get(word).copied();
            // One that is not written as a declaration stops the program anyway.
            (output.map_or(Moves::Elsewhere, Moves::Fire), None)
        }
        "Control" => {
            let control = sources.controls.iter().position(|c| c.node == top);
            (control.map_or(Moves::Elsewhere, Moves::Fader), Some(rest))
        }
        "defisland" => {
            let (port, rest) = rest.split_once(' ').unwrap_or((rest, ""));
            let island = &outside.islands[outside.island_at(top)?];
            let entry = island.inputs.iter().find(|entry| entry.word == port)?;
            let output = outside.output("show", &to_input(word, port));
            let output = output.filter(|_| entry.from.is_none());
            (output.map_or(Moves::Elsewhere, Moves::Send), Some(rest))
        }
        _ => {
            let (port, rest) = rest.split_once(' ').unwrap_or((rest, ""));
            DEVICES.iter().find(|&&of| of == (kind, port))?;
            (Moves::Device, Some(rest))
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
    Some(Line { k, moves, value })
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
    /// What the script lets it send in the ticks to come, in the order of its lines: the tick, the
    /// output, the value.
    sends: VecDeque<(u64, usize, Value)>,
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
        let mut post = Post::new(tree, scoped)?;
        let mut computed =
            |node: usize| compute::alone(tree, scoped, &checked.typed, node, &mut post);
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
            sends: VecDeque::new(),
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
            Moves::Fire(output) => self.sends.push_back((k, output, value)),
            Moves::Send(output) => {
                // PORT-17.
                let element = checked.elements[output].as_ref();
                let is_of_its_type = |of: &Declared| of.is_type_of(&value, &scoped.types);
                if !element.is_some_and(is_of_its_type) || !carried::is_carried(&value) {
                    return Err(SIGNATURES);
                }
                self.sends.push_back((k, output, value));
            }
            Moves::Device => return Err(SIGNATURES),
            Moves::Elsewhere => return Err(SHOW_ENGINE),
        }
        Ok(())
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
        let Moves::Fader(control) = of.moves else {
            return self.place(of, scoped, checked);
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
    /// ZS-26): the Control of the same name.
    pub(crate) fn take_over(
        &mut self,
        before: &Show,
        old: &Scoped,
        (new, checked): (&Scoped, &Checked),
    ) -> Result<(), &'static str> {
        let old = &old.outside.sources.controls;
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
        while let Some((of, output, value)) = self.sends.pop_front_if(|send| send.0 <= k) {
            if of == k {
                post.send(output, at, at, &value)?;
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
