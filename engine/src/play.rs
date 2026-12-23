//! A program that plays: it runs on in time, and what happens outside comes in while it runs.
//!
//! What comes in is what a line of a script says after its tick (ADR-0091), such as `speed 1.5` for a
//! Control and `flash` for a trigger, and takes effect in the tick of the island `show` that the host
//! names. The lines that the run took, each with its tick, are a script: a rehearsal of the program
//! with them computes the same run again, to the bit (ZS-10, ADR-0053 sentence 5). That is what
//! [`recorded`] and [`script_line`] write.
//!
//! No tick is left out, however late it is: what a program gives never depends on how long the engine
//! takes. What `:on-overrun` and `:max-catchup` do instead no rule says yet (box `overrun` of
//! `60-islands`).

use std::ops::ControlFlow;
use std::time::Duration;

use crate::island::{Clock, SECOND};
use crate::kernel::Device;
use crate::port::Post;
use crate::source::{NO_LINE, Script, Show};
use crate::{Finding, Input, Outcome, Program, Recording, Tick, Value};
use crate::{block, compute, read, session};

/// The reason to stop at a program with lines `;; ===`: when it changes to the next version, a
/// rehearsal says by its ticks.
pub const VERSIONS: &str = "a program of several versions is only rehearsed";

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
    let Program { text, size } = *program;
    if !matches!(block::versions(text), Ok(None)) {
        return crate::stop(VERSIONS, Vec::new());
    }
    let nothing = Recording::default();
    let outcome = crate::of_versions(&[text], size, &nothing, |versions, _, findings| {
        let version = &versions[0];
        let mut takes = |show: &mut Show, k: u64, line: &str| {
            let line = Input::Script(script_line(k, line).ok_or(NO_LINE)?);
            let line = Recording { inputs: vec![line] };
            let script = Script::of(&version.tree, &version.scoped, &line)?;
            let mut value = Value::Unit;
            if script.values() > 0 {
                // To read the whole program again takes a while, in a large one longer than a tick.
                let (text, beside) = match script.is_of_literals() {
                    true => ("", None),
                    false => (text, Some(version)),
                };
                crate::with_script(text, beside, size, &script, |of| {
                    let mut post = Post::new(&of.tree, &of.scoped)?;
                    let node = of.tree.values()[0];
                    value =
                        compute::alone(&of.tree, &of.scoped, &of.checked.typed, node, &mut post)?;
                    Ok(())
                })?;
            }
            show.take(&script, value, &version.scoped, &version.checked)
        };
        host.begins(findings);
        session::play(version, device, host, &mut takes)
    });
    outcome.unwrap_or_else(|outcome| outcome)
}

/// What has come in as a line of a script, for this tick of `show`; none where it is more than one
/// line.
pub fn script_line(k: u64, line: &str) -> Option<String> {
    (!line.contains('\n')).then(|| format!(";; @ {k} {line}"))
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
