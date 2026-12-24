//! A program that plays: it runs on in time, and what happens outside comes in while it runs.
//!
//! What comes in is what a line of a script says after its tick (ADR-0091), such as `speed 1.5` for a
//! Control and `flash` for a trigger, and takes effect in the tick of the island `show` that the host
//! names. The lines that the run took, each with its tick, are a script: a rehearsal of the program
//! with them computes the same run again, to the bit (ZS-10, ADR-0053 sentence 5). That is what
//! [`recorded`] and [`script_line`] write.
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

use std::ops::ControlFlow;
use std::time::Duration;

use crate::island::{Clock, SECOND};
use crate::kernel::{By, Device};
use crate::session::Version;
use crate::shelf::Shelf;
use crate::source::{NO_LINE, Script, Show};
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

/// What stands around a program that plays: it has the clock, and it knows what happens outside.
pub trait Host {
    /// The program has no error, only these hints, and begins now.
    fn begins(&mut self, findings: &[Finding]);

    /// What has come in for tick `k` of `show`, in its order, once that tick is to begin (see
    /// [`begins_at`]); none ends the run before that tick.
    fn comes_in(&mut self, k: u64) -> Option<Vec<String>>;

    /// The run has taken a line in tick `k` of `show`, or it says why it goes on without it.
    fn judged(&mut self, k: u64, line: &str, judged: Result<(), &'static str>);

    /// What `main` gives in a tick, as soon as it is computed. The run ends where the host breaks
    /// off.
    fn gives(&mut self, tick: Tick) -> ControlFlow<()>;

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
    let (texts, modules) = (Shelf::new(), Shelf::new());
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
        let program = modules.keep(module::read(text, &read, 0).map_err(nothing)?);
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
    let mut takes = |version: &Version<'_>, show: &mut Show, k: u64, line: &str| {
        let line = Input::Script(script_line(k, line).ok_or(NO_LINE)?);
        let line = Recording { inputs: vec![line] };
        let script =
            Script::of(&version.tree, &version.scoped, &line).map_err(|halt| halt.reason)?;
        let value = |value: &str| crate::value_beside(version, size, value);
        let happens = script.happens(value).map_err(|halt| halt.reason)?;
        let mut happens = happens.into_iter();
        happens.try_for_each(|of| show.take(of, &version.scoped, &version.checked))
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
