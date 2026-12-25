//! A program that plays: it runs on in time, and what happens outside comes in while it runs.
//!
//! What comes in is what a line of a script says after its tick (ADR-0091), such as `speed 1.5` for a
//! Control and `flash` for a trigger, and takes effect in the tick of the island `show` that the host
//! names. A message for a device becomes the lines that say what the device delivers of it. The lines that
//! the run took, each with its tick, are a script: a rehearsal of the program with them computes the same
//! run again, to the bit (ZS-10, ADR-0053 sentence 5). That is what [`recorded`] and [`script_line`] write.
//!
//! The devices themselves are with the host: it opens those that [`Host::opens`] names, says when one goes and
//! comes back, and lets shine what [`Host::shines`] gives it.
//!
//! While it plays, another version of the program can take its place, as a swap (`69-swap`): what the new
//! one has a place for goes on. It does so before a tick of `main`, whole or not at all (SWAP-01). Where it
//! has an error, where the engine cannot compute it, or where something would be lost and no one has
//! confirmed that (SWAP-14), the old one plays on. A block with the versions, a line `;; === swap k` before
//! each that came later, is the rehearsal of the same run; [`swap_line`] writes that line.
//!
//! No tick is left out, however late it is: what a program gives never depends on how long the engine
//! takes. What `:on-overrun` and `:max-catchup` do instead no rule says yet (box `overrun` of
//! `60-islands`).

use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::time::Duration;

use crate::dmx::Levels;
use crate::island::{Clock, SECOND};
use crate::kernel::{By, Device};
use crate::message::{self, Heard};
use crate::osc::Message;
use crate::read::apart;
use crate::session::{Judged, Version};
use crate::shelf::Shelf;
use crate::source::{Happens, NO_LINE, Script, Show};
use crate::{
    Finding, Input, Outcome, Place, Program, Recording, Tick, block, module, read, session,
};

/// The reason to stop at a program with lines `;; ===`: when it changes to the next version, a
/// rehearsal says by its ticks. It is no reason of the list of the comparison, which only rehearses.
pub const VERSIONS: &str = "a program of several versions is only rehearsed";

/// Another version of the program that plays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct New {
    pub text: String,
    /// Whether every loss is confirmed (SWAP-12), as by `confirm` in a line `;; === swap k confirm`.
    pub confirm: bool,
}

/// What became of another version. Its findings stand beside each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change<'c> {
    /// It plays, from the tick of `main` on that comes after so many.
    Swapped { after: u64 },
    /// Something would be lost, and that is not confirmed (SWAP-14): the old one plays on.
    Loses,
    /// It has an error: the old one plays on.
    Wrong,
    /// The engine cannot go over to it, for this reason: the old one plays on.
    Kept {
        reason: &'c str,
        /// Where the new version gives it, if that is one place that the engine knows.
        at: Option<&'c Place>,
    },
}

/// Something that has come in.
#[derive(Clone, Debug, PartialEq)]
pub enum Incoming {
    /// A line as in a script behind its tick.
    Line(String),
    /// This message for the device of this name.
    Message(String, Message),
    /// The device of this name has gone (DEVICE-52).
    Gone(String),
    /// It has come back.
    Back(String),
    /// A line that sets the wall clock as the computer has it.
    Clock(String),
}

/// A device that the program declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peripheral {
    pub name: String,
    /// Such as `OscIn`.
    pub kind: &'static str,
    /// The options by which the host opens it, as they are written: a version that says the same of the device
    /// takes it over as it is, open or not (DEVICE-54).
    pub options: BTreeMap<String, String>,
    /// Whether the options say how to open it (DEVICE-58).
    pub is_set_up: bool,
}

/// What stands around a program that plays: it has the clock, and it knows what happens outside.
pub trait Host {
    /// The program has no error, only these hints, and begins now.
    fn begins(&mut self, findings: &[Finding]);

    /// The devices of the program that begins, or of the version that has taken the place of another one; of
    /// two with one name the first. The program takes each that is set up for open until the host says that it
    /// is gone, but for those that the version before had the same: they are as they were.
    fn opens(&mut self, _devices: &[Peripheral]) {}

    /// What has come in for tick `k` of `show`, in its order, once that tick is to begin (see
    /// [`begins_at`]); none ends the run before that tick.
    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>>;

    /// The run has taken a line in tick `k` of `show`, or it says why it goes on without it: what has come in, or
    /// what a device delivers of it.
    fn judged(&mut self, k: u64, of: &Incoming, line: &str, judged: Result<(), &'static str>);

    /// No entry of the device of this name takes a message: none has its address, or its arguments do not fit
    /// (DEVICE-12).
    fn passes_by(&mut self, _device: &str, _message: &Message) {}

    /// What `main` gives in a tick, as soon as it is computed. The run ends where the host breaks
    /// off.
    fn gives(&mut self, tick: Tick) -> ControlFlow<()>;

    /// Where the 512 channels of each device with lamps stand from now on, by its name (DEVICE-88), after each
    /// tick of `show`; of two with one name the first.
    fn shines(&mut self, _lights: &[(&str, Levels)]) {}

    /// Another version of the program, if there is one. It is asked for behind the ticks that begin with
    /// one of `show`, so that the version is read and checked in what is left until the next; and not
    /// while one waits for its tick.
    fn changes(&mut self) -> Option<New> {
        None
    }

    /// What became of the version it gave last. This is said before the lines of its tick are judged.
    fn changed(&mut self, _change: Change<'_>, _findings: &[Finding]) {}
}

/// How long after the begin of the run tick `k` of the island `show` begins (PORT-27).
pub fn begins_at(k: u64) -> Duration {
    let nanoseconds = Clock::SHOW.begins(k) * 1_000_000_000 / SECOND;
    Duration::from_nanos(nanoseconds.try_into().unwrap_or(u64::MAX))
}

/// Plays a program until the host ends the run. A line `;; @` in its text is the comment that it is
/// for Fuga: it belongs to a rehearsal. The ticks in the outcome stay empty, as the host has them.
pub fn play(
    program: &Program<'_>,
    device: Option<&mut (dyn Device + 'static)>,
    host: &mut dyn Host,
) -> Outcome {
    let size = program.size;
    let (texts, pairs, modules) = (Shelf::new(), Shelf::new(), Shelf::new());
    let mut names = Vec::new();
    // The program, or the version that comes after another one, with its findings.
    let mut load = |text: String, before: Option<&Version<'_>>| {
        let nothing = |reason: &'static str| crate::stop(reason, Vec::new());
        let text: &str = texts.keep(text);
        if !matches!(block::versions(text), Ok(None)) {
            return Err(nothing(VERSIONS));
        }
        let read = match crate::read_as_far(text).map_err(nothing)? {
            Ok(read) => read,
            Err(finding) => {
                let findings = vec![finding];
                return Err(Outcome::Error { findings });
            }
        };
        let pairs = pairs.keep(apart::Names::of(&read));
        let read = read.with_pairs_apart(pairs).map_err(nothing)?;
        let program = modules.keep(module::read(text, &read, None).map_err(nothing)?);
        let version = crate::version(text, &read, program, size, Some(&mut names));
        let version = version.map_err(|of| crate::stop(of, Vec::new()))?;
        let mut findings = version.checked.findings.clone();
        if let Some(before) = before {
            findings.extend(crate::renamed([before, &version]).map_err(nothing)?);
        }
        let findings = crate::passed(std::slice::from_ref(&version), findings)?;
        Ok((version, findings))
    };
    let (version, findings) = match load(program.text.to_string(), None) {
        Ok(loaded) => loaded,
        Err(outcome) => return outcome,
    };
    let judged = |version: &Version<'_>, show: &mut Show, k: u64, line: &str| {
        let line = Input::Script {
            line: script_line(k, line).ok_or(NO_LINE)?,
            module: block::last_module(version.text),
        };
        let line = Recording { inputs: vec![line] };
        let script =
            Script::of(&version.tree, &version.scoped, &line).map_err(|halt| halt.reason)?;
        let happens = script.happens(show.clock(), |value, clock| {
            crate::value_beside(version, size, value, clock)
        });
        let happens = happens.map_err(|halt| halt.reason)?;
        let mut happens = happens.into_iter();
        happens.try_for_each(|of| show.take(of, &version.scoped, &version.checked))
    };
    let mut takes = |version: &Version<'_>, show: &mut Show, k: u64, incoming: &Incoming| {
        let mut one = |line: String| {
            let judged = judged(version, show, k, &line);
            Judged::Lines(vec![(line, judged)])
        };
        let (name, message) = match incoming {
            Incoming::Line(line) | Incoming::Clock(line) => return one(line.clone()),
            Incoming::Gone(name) => return one(format!("{name} :gone")),
            Incoming::Back(name) => return one(format!("{name} :back")),
            Incoming::Message(name, message) => (name, message),
        };
        let scoped = &version.scoped;
        let mut devices = scoped.outside.sources.devices.iter();
        let Some(number) = devices.position(|of| of.name == *name) else {
            return Judged::PassesBy;
        };
        let device = &scoped.outside.sources.devices[number];
        let zone = show.clock().map(|clock| &clock.zone);
        let heard = message::heard(version, device, message, zone);
        if heard.is_empty() {
            return Judged::PassesBy;
        }
        let lines = heard.into_iter().filter_map(|of| match of {
            Heard::Value { entry, value, line } => {
                let output = device.output(entry).ok_or(NO_LINE);
                let judged = output.and_then(|output| {
                    let happens = Happens::delivered(k, number, output, value);
                    show.take(happens, scoped, &version.checked)
                });
                Some((line, judged))
            }
            Heard::Refused(reason) => Some((format!("{name} {message}"), Err(reason))),
            Heard::Nothing => None,
        });
        Judged::Lines(lines.collect())
    };
    host.begins(&findings);
    let ended = session::play(version, By::of(device), host, &mut load, &mut takes);
    match ended {
        Ok(()) => Outcome::Values {
            findings,
            ticks: Vec::new(),
        },
        Err(of) => crate::stop(of, findings),
    }
}

/// What has come in as a line of a script, for this tick of `show`; none where it is more than one
/// line.
pub fn script_line(k: u64, line: &str) -> Option<String> {
    (!line.contains('\n')).then(|| format!(";; @ {k} {line}"))
}

/// The line before a version that came after so many ticks of `main`, as in a block (ADR-0076).
pub fn swap_line(after: u64, confirm: bool) -> String {
    let confirm = if confirm { " confirm" } else { "" };
    format!(";; === swap {after}{confirm}")
}

/// The text of a program as the beginning of a recording: behind it stand the lines that a run took,
/// and its own lines `;; @`, which played no part, are other comments. None where a string has such
/// a line in it.
pub fn recorded(text: &str) -> Option<String> {
    let mut without = block::without_script(text);
    if without != text && !read::has_the_same_leaves(&without, text) {
        return None;
    }
    if !without.ends_with('\n') {
        without.push('\n');
    }
    Some(without)
}
