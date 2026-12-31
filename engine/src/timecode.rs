//! The timecodes that a program follows (`86-devices`, TC-01 to TC-25): where one is between two readings, and, in a
//! program that plays, what comes in of a sound input ([`ltc`]) or of MIDI ([`mtc`]) and what is delivered for it
//! ([`follow`]).

mod follow;
mod label;
mod ltc;
mod mtc;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use crate::Value;
use crate::beside::{Beside, Devices, named};
use crate::command::Told;
use crate::device::CLOCK;
use crate::island::SECOND;
use crate::library::Input;
use crate::media::{Instruments, Line, Media, Midi};
use crate::message::written;
use crate::named::Named;
use crate::play::{Incoming, Peripheral};
use crate::time;
use follow::{Follower, Picture, Reading};

/// Where a show is as long as nothing has said where the timecode is: a day before its begin (TC-08).
pub(crate) const BEFORE_THE_SHOW: i64 = -86_400 * SECOND as i64;
/// For how many seconds it goes on without a new reading where the program does not say it (TC-07).
pub(crate) const FREEWHEEL: i32 = 2;
/// How long the one that is followed may be silent until another one counts, in units of time (TC-25).
const SILENT: i128 = 2 * SECOND;

/// A `ClockReading` (TC-03).
pub(crate) fn reading(at: i64, speed: f32) -> Value {
    let names = Input::ClockReading.names();
    let values = [Value::Duration(at), Value::Float(speed)];
    Value::Record {
        name: names.name,
        fields: names.parts.into_iter().zip(values).collect(),
    }
}

/// Where the timecode is so many units after this reading (TC-05).
pub(crate) fn place(of: &Value, units: i128) -> i64 {
    let Value::Record { fields, .. } = of else {
        unreachable!("only a reading comes in there")
    };
    let [(_, Value::Duration(at)), (_, Value::Float(speed))] = fields[..] else {
        unreachable!("a reading has a place and a speed")
    };
    time::bounded(time::later(at.into(), units, speed))
}

/// How much later than it was heard sound comes at most, in units of time, also where what comes in goes some ticks ahead
/// ([`AHEAD`](crate::together::AHEAD)).
const LATE: i128 = SECOND * 3 / 20;

/// Each `Timecode` of the program that plays.
pub(crate) struct Timecodes {
    devices: Devices<Followed>,
    /// What the program was told last by the one of this name, and when.
    told: HashMap<String, (Instant, Reading)>,
}

/// A timecode that comes in, and what is made of it.
pub(crate) struct Followed {
    from: From,
    follower: Follower,
    /// When it was opened: all its times count from there.
    since: Instant,
    /// Until when its sound was heard.
    heard: Option<Instant>,
}

enum From {
    Sound(Box<dyn Line>, ltc::Reader),
    Midi(Box<dyn Instruments>, Senders),
}

/// Something that names a time.
enum Read {
    Picture(Picture),
    /// A whole time at once (TC-24).
    Whole(i128),
}

impl Beside for Followed {
    const KIND: &'static str = "Timecode";

    fn missing(name: &str) -> String {
        format!(
            "this program hears no timecode: the line `{name} :back` says that it is there, and then lines say where it \
             is"
        )
    }

    fn opens(media: &dyn Media, of: &Peripheral) -> Result<Self, String> {
        let device = named(of)?;
        let from = match of.options.get(":source").map(String::as_str) {
            Some(":mtc") => From::Midi(
                media.names_times(device.as_ref())?,
                Senders::of(device.as_ref()),
            ),
            _ => {
                let channel = of.options.get(":channel").map_or("1", String::as_str);
                let counted = channel.parse::<u32>().ok().and_then(|n| n.checked_sub(1));
                let counted = counted.ok_or_else(|| format!("there is no channel {channel}"))?;
                let line = media.follows(device.as_ref(), counted)?;
                let reader = ltc::Reader::of(line.rate());
                From::Sound(line, reader)
            }
        };
        Ok(Followed {
            from,
            follower: Follower::default(),
            since: Instant::now(),
            heard: None,
        })
    }

    fn says(&self) -> String {
        match &self.from {
            From::Sound(line, _) => line.says(),
            From::Midi(on, _) => on.says(),
        }
    }

    fn problem(&mut self) -> Option<String> {
        match &mut self.from {
            From::Sound(line, _) => line.problem(),
            From::Midi(on, _) => on.problem(),
        }
    }

    fn ends(&mut self, name: &str) -> Vec<Incoming> {
        let now = units_between(self.since, Instant::now());
        let last = self.follower.stays_away(now).into_iter();
        last.map(|of| Incoming::Says(name.to_string(), line(of)))
            .collect()
    }
}

impl Followed {
    /// What the device delivers in the tick that lies at this instant (TC-02).
    fn reads(&mut self, now: Instant) -> Vec<Reading> {
        let since = self.since;
        let at = |of: Instant| units_between(since, of);
        let read: Vec<Read> = match &mut self.from {
            From::Sound(line, reader) => {
                let heard = line.hears();
                self.heard = heard.last().map(|heard| heard.ended).or(self.heard);
                let heard = heard.into_iter();
                heard
                    .flat_map(|heard| reader.hears(&heard.samples, at(heard.ended)))
                    .map(Read::Picture)
                    .collect()
            }
            From::Midi(on, senders) => {
                let heard = on.hears().into_iter();
                heard.filter_map(|midi| senders.hears(midi, at)).collect()
            }
        };
        // Until then all has been heard: sound comes in blocks, or it does not come any more.
        let (now, heard) = (at(now), at(self.heard.unwrap_or(now)));
        let heard = heard.max(now - LATE);
        let mut readings = Vec::new();
        for read in read {
            match read {
                Read::Picture(picture) => readings.extend(self.follower.sees(picture, now)),
                Read::Whole(names) => readings.push(self.follower.goes_to(names, now)),
            }
        }
        readings.extend(self.follower.waits(now, heard));
        readings
    }
}

/// How many units of show time lie between two instants.
fn units_between(from: Instant, to: Instant) -> i128 {
    let units = |of: std::time::Duration| (of.as_nanos() as i128) * SECOND / 1_000_000_000;
    units(to.saturating_duration_since(from)) - units(from.saturating_duration_since(to))
}

/// The devices for MIDI on which a timecode may come.
struct Senders {
    /// The program names one of them.
    is_named: bool,
    /// The one that counts, and when it sent something last (TC-25).
    followed: Option<(u32, i128)>,
    reader: mtc::Reader,
}

impl Senders {
    fn of(named: Option<&Named>) -> Senders {
        Senders {
            is_named: named.is_some(),
            followed: None,
            reader: mtc::Reader::default(),
        }
    }

    /// What this names, if it is a time and from the device that counts. `at` says when an instant lies.
    fn hears(&mut self, midi: Midi, at: impl Fn(Instant) -> i128) -> Option<Read> {
        let (from, came) = match midi {
            Midi::Quarter { from, at: came, .. } | Midi::Whole { from, at: came, .. } => {
                (from, at(came))
            }
            Midi::Gone { from } => {
                // One that the program names may come back as another one.
                self.followed = self
                    .followed
                    .filter(|(followed, _)| !(self.is_named && *followed == from));
                return None;
            }
            Midi::Message { .. } => return None,
        };
        if let Some((followed, last)) = self.followed
            && followed != from
        {
            if came - last < SILENT {
                return None;
            }
            self.reader = mtc::Reader::default();
        }
        self.followed = Some((from, came));
        match midi {
            Midi::Quarter { says, .. } => self.reader.quarter(says, came).map(Read::Picture),
            Midi::Whole { says, .. } => {
                self.reader = mtc::Reader::default();
                mtc::whole(says).map(Read::Whole)
            }
            _ => None,
        }
    }
}

impl Timecodes {
    pub(crate) fn of(media: Option<Arc<dyn Media>>) -> Timecodes {
        Timecodes {
            devices: Devices::of(media),
            told: HashMap::new(),
        }
    }

    /// Opens those of a program or of its next version ([`Devices::opens`]).
    pub(crate) fn opens(&mut self, devices: &[Peripheral]) -> Vec<Told> {
        self.devices.opens(devices)
    }

    /// What has happened to the timecodes since the last tick of `show`, and what each delivers in the one that lies at
    /// this instant (TC-02).
    pub(crate) fn comes_in(&mut self, tick: Instant) -> (Vec<Incoming>, Vec<Told>) {
        let (mut incoming, told) = self.devices.turns();
        for (name, followed) in self.devices.open() {
            // One that was opened again goes on from what the program has.
            if let Some((when, last)) = self.told.get(name) {
                let when = units_between(followed.since, *when);
                followed.follower.goes_on_from(when, *last);
            }
            let readings = followed.reads(tick);
            if let Some(last) = readings.last() {
                self.told.insert(name.to_string(), (tick, *last));
            }
            let readings = readings.into_iter();
            incoming.extend(readings.map(|of| Incoming::Says(name.to_string(), line(of))));
        }
        (incoming, told)
    }
}

/// What a script has behind the name of the device. A `Float` alone does not hold hours to the millisecond.
fn line(Reading { at, speed }: Reading) -> String {
    let (whole, part) = (at.div_euclid(SECOND), at.rem_euclid(SECOND));
    let part = written(&Value::Float(time::in_seconds(part)));
    let speed = written(&Value::Float(speed));
    format!("{CLOCK} (ClockReading :at (+ (seconds {whole}) (seconds {part})) :speed {speed})")
}
