//! A run that goes on in time: before each tick of the island `show` the host says what has come in.

use std::ops::ControlFlow;

use super::{Session, Version};
use crate::island::Clock;
use crate::kernel::Device;
use crate::play::Host;
use crate::source::Show;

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
    let mut session = Session::begin(version, 0, 0, Vec::new(), false)?;
    let mut ticks = Vec::new();
    let mut k = 0;
    while let Some(lines) = host.comes_in(k) {
        for line in &lines {
            let judged = takes(&mut session.show, k, line);
            host.judged(k, line, judged);
        }
        k += 1;
        let end = Clock::SHOW.begins(k);
        while let Some(now) = session.next_before(end) {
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
