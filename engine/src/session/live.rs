//! A run that goes on in time: before each tick of the island `show` the host says what has come in.

use std::ops::ControlFlow;

use super::{Session, Version};
use crate::island::Clock;
use crate::kernel::Device;
use crate::play::Host;
use crate::source::{Script, Show};

/// Judges a line that has come in for this tick of `show` and lets the island take it.
pub(crate) type Takes<'t> = &'t mut dyn FnMut(&mut Show, u64, &str) -> Result<(), &'static str>;

/// Computes a program without an error until the host ends the run: with each tick of `show` every
/// tick that begins before the next one.
pub(crate) fn play(
    version: &Version<'_>,
    mut device: Option<&mut (dyn Device + 'static)>,
    host: &mut dyn Host,
    takes: Takes<'_>,
) -> Result<(), &'static str> {
    let script = Script::default();
    let mut session = Session::begin(version, 0, 0, &script, false)?;
    let mut ticks = Vec::new();
    let mut k = 0;
    while let Some(lines) = host.comes_in(k) {
        let show = match &mut session.show {
            Some(show) => show,
            // What the program declares can also be a trigger or an input without `:from`.
            none => none.insert(Show::begin(
                &version.tree,
                &version.scoped,
                &version.checked,
                &script,
                0,
            )?),
        };
        for line in &lines {
            let judged = takes(show, k, line);
            host.judged(k, line, judged);
        }
        k += 1;
        let end = Clock::SHOW.begins(k);
        while let Some(now) = session.next().filter(|&now| now < end) {
            session.compute(now, &mut ticks, device.as_deref_mut())?;
            session.forget();
        }
        let mut ticks = ticks.drain(..);
        if ticks.try_for_each(|tick| host.gives(crate::as_written(tick))) == ControlFlow::Break(())
        {
            break;
        }
    }
    Ok(())
}
