//! The devices for sound of a program that plays (`86-devices`), its outputs and its microphones: each is opened beside
//! the ticks, as that takes long, and is opened again when it has gone.

use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use crate::Value;
use crate::command::{State, Told};
use crate::leaf::string_of;
use crate::level::Level;
use crate::media::{Input, Media, Microphone, Output, Played, Speaker};
use crate::message::written;
use crate::play::{Incoming, Peripheral};

/// How long the program waits at its begin for a device: from its first tick on it knows whether that is there
/// (DEVICE-52).
const WAIT: Duration = Duration::from_secs(5);
/// How long it is until a device that was not there is tried again.
const AGAIN: Duration = Duration::from_secs(1);

/// The outputs of the program that plays.
pub(crate) type Speakers = Devices<Box<dyn Speaker>>;
/// Its microphones.
pub(crate) type Microphones = Devices<Ear>;

/// A kind of devices for sound, one of which is open.
pub(crate) trait Audible: Send + Sized + 'static {
    /// How a program calls the kind.
    const KIND: &'static str;
    /// How many channels one has that names no number of them.
    const CHANNELS: u16;

    /// Why the one of this name is gone where nothing opens devices for sound.
    fn missing(name: &str) -> String;

    /// Opens the device of this name, or the one that the system takes.
    fn opens(
        media: &dyn Media,
        device: Option<&str>,
        channels: u16,
        rate: u32,
    ) -> Result<Self, String>;

    /// What it is, for a person.
    fn says(&self) -> String;

    /// Why it is open no more, if so.
    fn problem(&mut self) -> Option<String>;
}

impl Audible for Box<dyn Speaker> {
    const KIND: &'static str = "AudioOut";
    const CHANNELS: u16 = 2;

    fn missing(_: &str) -> String {
        "this program plays no sound".to_string()
    }

    fn opens(
        media: &dyn Media,
        device: Option<&str>,
        channels: u16,
        rate: u32,
    ) -> Result<Self, String> {
        media.speaks(&Output {
            device,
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
}

impl Audible for Ear {
    const KIND: &'static str = "AudioIn";
    const CHANNELS: u16 = 1;

    fn missing(name: &str) -> String {
        format!(
            "this program hears no sound: the line `{name} :back` says that it is there, and then lines say how loud \
             it is"
        )
    }

    fn opens(
        media: &dyn Media,
        device: Option<&str>,
        channels: u16,
        rate: u32,
    ) -> Result<Self, String> {
        let microphone = media.listens(&Input {
            device,
            channels,
            rate,
        })?;
        let level = Level::of(microphone.rate());
        Ok(Ear { microphone, level })
    }

    fn says(&self) -> String {
        self.microphone.says()
    }

    fn problem(&mut self) -> Option<String> {
        self.microphone.problem()
    }
}

/// All devices of one kind of the program that plays.
pub(crate) struct Devices<T> {
    begun: Instant,
    media: Option<Arc<dyn Media>>,
    all: Vec<Open<T>>,
    /// The program has begun.
    is_playing: bool,
}

/// A device of the program.
struct Open<T> {
    of: Peripheral,
    is: Option<T>,
    /// Where it comes from as soon as it is open, or why it cannot be; each reason once.
    coming: Option<Receiver<Result<T, String>>>,
    /// Who opens it looks whether this is still there, and gives up otherwise.
    is_wanted: Arc<()>,
    /// What the program takes it for.
    is_there: bool,
}

/// Devices that close: that takes a while, as what sounds there still ends, and one that opens waits for them.
type Closing<T> = Arc<Mutex<Vec<T>>>;

impl<T: Audible> Devices<T> {
    pub(crate) fn of(media: Option<Arc<dyn Media>>) -> Devices<T> {
        Devices {
            begun: Instant::now(),
            media,
            all: Vec::new(),
            is_playing: false,
        }
    }

    /// Whether no program has opened any yet.
    pub(crate) fn is_first(&self) -> bool {
        !self.is_playing
    }

    /// Opens the devices of a program, or of the version that takes the place of another one, and closes those that it
    /// no longer has. Says of each that has changed how it is.
    pub(crate) fn opens(&mut self, devices: &[Peripheral]) -> Vec<Told> {
        let is_one = |of: &&Peripheral| of.kind == T::KIND && of.is_set_up;
        let mut before = std::mem::take(&mut self.all);
        let mut told = Vec::new();
        for open in &before {
            if !devices
                .iter()
                .any(|of| is_one(&of) && of.name == open.of.name)
            {
                told.push(is_now(&open.of, State::Closed));
            }
        }
        let stay = devices.iter().filter(is_one).map(|of| {
            let stays = before.iter().position(|open| open.of == *of);
            (of, stays.map(|stays| before.swap_remove(stays)))
        });
        let stay: Vec<(&Peripheral, Option<Open<T>>)> = stay.collect();
        let closing = before.into_iter().filter_map(|open| open.is);
        let closing: Closing<T> = Arc::new(Mutex::new(closing.collect()));
        for (of, stays) in stay {
            let open = stays.unwrap_or_else(|| self.opening(of, &closing));
            self.all.push(open);
        }
        if Arc::strong_count(&closing) == 1 {
            std::thread::spawn(move || drop(closing));
        }
        if !self.is_playing {
            for open in &mut self.all {
                told.extend(open.waits());
            }
        }
        self.is_playing = true;
        told
    }

    /// A device that is opened beside the ticks, again and again until that succeeds.
    fn opening(&self, of: &Peripheral, closing: &Closing<T>) -> Open<T> {
        let (send, coming) = channel();
        let open = Open {
            of: of.clone(),
            is: None,
            coming: Some(coming),
            is_wanted: Arc::default(),
            is_there: true,
        };
        let Some(media) = self.media.clone() else {
            let _ = send.send(Err(T::missing(&of.name)));
            return open;
        };
        let (closing, is_wanted) = (Arc::clone(closing), Arc::downgrade(&open.is_wanted));
        let word = |name: &str| of.options.get(name).map(String::as_str);
        let device = word(":device").filter(|word| *word != ":default");
        let device = device.map(string_of);
        let number = |name: &str| word(name).and_then(|word| word.parse::<u32>().ok());
        let channels = number(":channels").and_then(|n| u16::try_from(n).ok());
        let channels = channels.unwrap_or(T::CHANNELS);
        let rate = number(":rate").unwrap_or(48_000);
        std::thread::spawn(move || {
            closing
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clear();
            let mut last = None;
            while Weak::strong_count(&is_wanted) > 0 {
                let opened = T::opens(&*media, device.as_deref(), channels, rate);
                let (is_open, reason) = (opened.is_ok(), opened.as_ref().err().cloned());
                // Who does not wait for it any more has no such device.
                if (is_open || reason != last) && send.send(opened).is_err() || is_open {
                    return;
                }
                last = reason;
                std::thread::sleep(AGAIN);
            }
        });
        open
    }

    /// What has happened to the devices since the last tick, and what there is to tell of them.
    fn turns(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let (mut incoming, mut told) = (Vec::new(), Vec::new());
        let mut all = std::mem::take(&mut self.all);
        for open in &mut all {
            if let Some(problem) = open.is.as_mut().and_then(T::problem) {
                told.push(is_now(&open.of, State::Gone(problem)));
                let closing = Arc::new(Mutex::new(open.is.take().into_iter().collect()));
                let is_there = open.is_there;
                *open = Open {
                    is_there,
                    ..self.opening(&open.of, &closing)
                };
            }
            let coming = open.coming.as_ref().map(Receiver::try_recv);
            if let Some(Ok(opened)) = coming {
                told.push(open.comes(opened));
            }
            let is_there = open.is.is_some();
            if is_there != open.is_there {
                let name = open.of.name.clone();
                incoming.push(match is_there {
                    true => Incoming::Back(name),
                    false => Incoming::Gone(name),
                });
                open.is_there = is_there;
            }
        }
        self.all = all;
        (incoming, told)
    }
}

impl Speakers {
    /// What has happened to the outputs since the last tick, and what there is to tell of them.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        self.turns()
    }

    /// Gives what a tick gives to the output of this name.
    pub(crate) fn plays(&mut self, output: &str, tick: Played) {
        let open = self.all.iter_mut().find(|open| open.of.name == output);
        if let Some(speaker) = open.and_then(|open| open.is.as_mut()) {
            speaker.plays(tick);
        }
    }
}

impl Microphones {
    /// What has happened to the microphones since the last tick of `show`, and how loud it is at each of them
    /// (DEVICE-19).
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let (mut incoming, told) = self.turns();
        let now = self.begun.elapsed();
        for open in &mut self.all {
            let Some(Ear { microphone, level }) = &mut open.is else {
                continue;
            };
            if let Some(level) = level.of_a_tick(microphone.hears(), microphone.at_once(), now) {
                let says = format!("level {}", written(&Value::Float(level)));
                incoming.push(Incoming::Says(open.of.name.clone(), says));
            }
        }
        (incoming, told)
    }
}

impl<T: Audible> Open<T> {
    /// Waits until it is known whether it is there.
    fn waits(&mut self) -> Option<Told> {
        let opened = self.coming.as_ref()?.recv_timeout(WAIT);
        let opened = opened.unwrap_or_else(|_| Err("it does not answer".to_string()));
        Some(self.comes(opened))
    }

    fn comes(&mut self, opened: Result<T, String>) -> Told {
        is_now(
            &self.of,
            match opened {
                Ok(device) => {
                    let says = device.says();
                    self.coming = None;
                    self.is = Some(device);
                    State::Open(says)
                }
                Err(problem) => State::Gone(problem),
            },
        )
    }
}

fn is_now(of: &Peripheral, state: State) -> Told {
    let name = of.name.clone();
    Told::Device { name, state }
}
