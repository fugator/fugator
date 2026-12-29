//! The devices for sound of a program that plays (`86-devices`), its outputs and its microphones: each is opened beside
//! the ticks, as that takes long, and is opened again when it has gone.

use std::time::Instant;

use crate::Value;
use crate::beside::{Beside, Devices, named, number};
use crate::command::Told;
use crate::level::Level;
use crate::media::{Input, Media, Microphone, Output, Played, Samples, Speaker, Stretch};
use crate::message::written;
use crate::play::{Incoming, Peripheral};

/// How many samples a second has where the program names no number.
const RATE: u32 = 48_000;

/// The outputs of the program that plays.
pub(crate) type Speakers = Devices<Box<dyn Speaker>>;
/// Its microphones.
pub(crate) type Microphones = Devices<Ear>;

/// The channels that a device for sound has, or so many where the program does not say it, and its rate.
fn channels_and_rate(of: &Peripheral, channels: u16) -> (u16, u32) {
    let written = number(of, ":channels").and_then(|n| u16::try_from(n).ok());
    let rate = number(of, ":rate").unwrap_or(RATE);
    (written.unwrap_or(channels), rate)
}

impl Beside for Box<dyn Speaker> {
    const KIND: &'static str = "AudioOut";

    fn missing(_: &str) -> String {
        "this program plays no sound".to_string()
    }

    fn opens(media: &dyn Media, of: &Peripheral) -> Result<Self, String> {
        let (channels, rate) = channels_and_rate(of, 2);
        media.speaks(&Output {
            device: named(of)?.as_deref(),
            channels,
            rate,
        })
    }

    fn says(&self) -> String {
        (**self).says()
    }

    fn problem(&mut self) -> Option<String> {
        (**self).problem()
    }
}

/// A microphone and what it has heard that no value of `level` tells yet.
pub(crate) struct Ear {
    microphone: Box<dyn Microphone>,
    level: Level,
    since: Instant,
}

impl Beside for Ear {
    const KIND: &'static str = "AudioIn";

    fn missing(name: &str) -> String {
        format!(
            "this program hears no sound: the line `{name} :back` says that it is there, and then lines say how loud \
             it is"
        )
    }

    fn opens(media: &dyn Media, of: &Peripheral) -> Result<Self, String> {
        let (channels, rate) = channels_and_rate(of, 1);
        let microphone = media.listens(&Input {
            device: named(of)?.as_deref(),
            channels,
            rate,
        })?;
        let level = Level::of(microphone.rate());
        Ok(Ear {
            microphone,
            level,
            since: Instant::now(),
        })
    }

    fn says(&self) -> String {
        self.microphone.says()
    }

    fn problem(&mut self) -> Option<String> {
        self.microphone.problem()
    }
}

impl Speakers {
    /// What has happened to the outputs since the last tick, and what there is to tell of them.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        self.turns()
    }

    /// Gives what a tick gives to the output of this name.
    pub(crate) fn plays(&mut self, output: &str, tick: Played) {
        if let Some((_, speaker)) = self.open().find(|(name, _)| *name == output) {
            speaker.plays(tick);
        }
    }

    /// Gives the output of this name what an island has computed for it.
    pub(crate) fn samples(&mut self, output: &str, samples: Samples) {
        if let Some((_, speaker)) = self.open().find(|(name, _)| *name == output) {
            speaker.samples(samples);
        }
    }
}

impl Microphones {
    /// What has happened to the microphones since the last tick of `show`, and how loud it is at each of them
    /// (DEVICE-19).
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let (mut incoming, told) = self.turns();
        for (name, ear) in self.open() {
            let (heard, at_once) = (ear.microphone.hears(), ear.microphone.at_once());
            let now = ear.since.elapsed();
            if let Some(level) = ear.level.of_a_tick(heard, at_once, now) {
                let says = format!("level {}", written(&Value::Float(level)));
                incoming.push(Incoming::Says(name.to_string(), says));
            }
        }
        (incoming, told)
    }

    /// What the one of this name has heard for these ticks of an island.
    pub(crate) fn samples(&mut self, name: &str, ticks: Stretch) -> Option<Vec<[f32; 2]>> {
        let (_, ear) = self.open().find(|(of, _)| *of == name)?;
        Some(ear.microphone.samples(ticks))
    }
}
