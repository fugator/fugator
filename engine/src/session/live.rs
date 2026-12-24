//! A run that goes on in time: before each tick of the island `show` the host says what has come in, and
//! between two it can bring another version of the program.

use std::ops::ControlFlow;

use super::{Running, Session, Version};
use crate::device::{Declaration, Ports};
use crate::dmx::Levels;
use crate::island::Clock;
use crate::kernel::Device;
use crate::play::{Change, Host, Incoming, Peripheral};
use crate::source::Show;
use crate::{Finding, Outcome, Stopped, Tick};

/// Reads and checks a program, with the version it is to come after, and gives it with its findings; or
/// says what the engine says to it.
pub(crate) type Loads<'l, 'v> =
    &'l mut dyn FnMut(String, Option<&Version<'v>>) -> Result<(Version<'v>, Vec<Finding>), Outcome>;

/// Judges what has come in for this tick of `show` and lets the island take it.
pub(crate) type Takes<'t> = &'t mut dyn FnMut(&Version<'_>, &mut Show, u64, &Incoming) -> Judged;

/// What became of something that has come in.
pub(crate) enum Judged {
    /// It says these lines, and each was taken or not, for this reason.
    Lines(Vec<(String, Result<(), &'static str>)>),
    /// A message that no entry of its device takes.
    PassesBy,
}

/// The clock of the slowest island for which the run keeps what it could read if a version to come
/// brought it, also with an `:offset` of one of its ticks. For any other one, and where there is no room
/// for that, a swap looks whether something is missing.
const SLOWEST: Clock = Clock::raster(1);

/// A version that has passed the checker and waits for the next tick of `main`.
struct Waiting<'v> {
    version: Version<'v>,
    findings: Vec<Finding>,
    confirm: bool,
}

/// Computes a program without an error until the host ends the run: with each tick of `show` every
/// tick that begins before the next one. A version that the host brings then takes the place of the one
/// that plays before the next tick of `main`; what comes in with that tick is for the new one.
pub(crate) fn play<'v>(
    mut version: Version<'v>,
    mut device: Option<&mut (dyn Device + 'static)>,
    host: &mut dyn Host,
    loads: Loads<'_, 'v>,
    takes: Takes<'_>,
) -> Result<(), Stopped> {
    let session = Session::begin(&version, 0, 0, true);
    let mut session = session.map_err(|reason| version.stopped(reason))?;
    host.opens(&version.peripherals());
    let mut waiting: Option<Waiting<'v>> = None;
    let mut k = 0;
    while let Some(incoming) = host.comes_in(k) {
        let end = Clock::SHOW.begins(k + 1);
        let mut take = |session: &mut Session, version: &Version<'_>| -> Vec<_> {
            if !incoming.is_empty() {
                let islands: Vec<_> = session.running.iter().map(Running::reads).collect();
                let room = session.post.room(&version.scoped.outside, &islands);
                session.show.has_room(room);
            }
            let show = &mut session.show;
            let judged = incoming.iter().map(|of| takes(version, show, k, of));
            judged.collect()
        };
        let tell = |host: &mut dyn Host, judged: Vec<Judged>| {
            for (of, judged) in incoming.iter().zip(judged) {
                match (judged, of) {
                    (Judged::Lines(lines), of) => {
                        for (line, judged) in lines {
                            host.judged(k, of, &line, judged);
                        }
                    }
                    (Judged::PassesBy, Incoming::Message(device, message)) => {
                        host.passes_by(device, message);
                    }
                    (Judged::PassesBy, _) => {}
                }
            }
        };
        let mut ticks = None;
        let is_with_main = k > 0 && session.now() == Clock::SHOW.begins(k);
        if let Some(new) = waiting.take_if(|_| is_with_main) {
            let swapped = session.swapped([&version, &new.version], new.confirm);
            // Whether the engine can compute it, only its ticks say, and until then the old one could
            // go on.
            let swapped = swapped.and_then(|swapped| {
                let Some(mut after) = swapped else {
                    return Ok(None);
                };
                let judged = take(&mut after, &new.version);
                let ticks = after.computed(&new.version, end, device.as_deref_mut())?;
                Ok(Some((after, judged, ticks)))
            });
            match swapped {
                Ok(Some((after, judged, computed))) => {
                    let change = Change::Swapped {
                        after: session.ticks_of_main(),
                    };
                    host.changed(change, &new.findings);
                    host.opens(&new.version.peripherals());
                    tell(host, judged);
                    (session, version, ticks) = (after, new.version, Some(computed));
                }
                Ok(None) => host.changed(Change::Loses, &new.findings),
                Err(reason) => {
                    let at = new.version.stopped(reason).at;
                    let at = at.as_ref();
                    host.changed(Change::Kept { reason, at }, &new.findings);
                }
            }
        }
        let ticks = match ticks {
            Some(ticks) => ticks,
            None => {
                tell(host, take(&mut session, &version));
                let computed = session.computed(&version, end, device.as_deref_mut());
                computed.map_err(|reason| version.stopped(reason))?
            }
        };
        let mut ticks = ticks.into_iter();
        if ticks.try_for_each(|tick| host.gives(crate::as_written(tick))) == ControlFlow::Break(())
        {
            break;
        }
        host.shines(&session.lights(&version, end - 1));
        if waiting.is_none()
            && let Some(new) = host.changes()
        {
            match loads(new.text, Some(&version)) {
                Ok((version, findings)) => {
                    waiting = Some(Waiting {
                        version,
                        findings,
                        confirm: new.confirm,
                    });
                }
                Err(Outcome::Stop {
                    reason,
                    findings,
                    at,
                }) => {
                    let (reason, at) = (&reason, at.as_ref());
                    host.changed(Change::Kept { reason, at }, &findings);
                }
                Err(Outcome::Error { findings } | Outcome::Values { findings, .. }) => {
                    host.changed(Change::Wrong, &findings);
                }
            }
        }
        k += 1;
    }
    Ok(())
}

impl Version<'_> {
    /// The devices of the program, of two with one name the first.
    fn peripherals(&self) -> Vec<Peripheral> {
        let devices = self.devices().map(|(_, of)| Peripheral {
            name: of.name.clone(),
            kind: of.kind.name,
            options: of.opening(&self.tree),
            is_set_up: of.is_set_up(),
        });
        devices.collect()
    }

    /// The devices, each with its number, of two with one name the first.
    fn devices(&self) -> impl Iterator<Item = (usize, &Declaration)> {
        let sources = &self.scoped.outside.sources;
        let is_first =
            |of: &Declaration| sources.device(&of.name).is_some_and(|d| d.node == of.node);
        let devices = sources.devices.iter().enumerate();
        devices.filter(move |(_, of)| is_first(of))
    }
}

impl Session {
    /// Where the channels of each device with lamps stand at this time, by its name.
    fn lights<'n>(&mut self, version: &'n Version<'_>, now: i128) -> Vec<(&'n str, Levels)> {
        let outside = &version.scoped.outside;
        let with_lamps = version
            .devices()
            .filter(|(_, of)| of.kind.ports == Ports::Lamps);
        let levels = with_lamps.map(|(number, of)| {
            let levels = self.lights.levels(now, &version.tree, outside, number);
            (of.name.as_str(), levels)
        });
        levels.collect()
    }

    /// Computes every tick that begins before the end, and gives those of `main`.
    fn computed(
        &mut self,
        version: &Version<'_>,
        end: i128,
        mut device: Option<&mut (dyn Device + 'static)>,
    ) -> Result<Vec<Tick>, &'static str> {
        let mut ticks = Vec::new();
        while let Some(now) = self.next_before(end) {
            let computed = self.compute(version, now, &mut ticks, device.as_deref_mut());
            computed.map_err(|halt| halt.reason)?;
            self.forget(Some(SLOWEST));
        }
        Ok(ticks)
    }
}
