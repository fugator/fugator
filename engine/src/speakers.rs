//! The outputs for sound of a program that plays (`86-devices`): each is opened beside the ticks, as that takes long, gets
//! what the program gives to it, and is opened again when it has gone.

use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use crate::command::{State, Told};
use crate::compute::string_of;
use crate::media::{Media, Output, Played, Speaker};
use crate::play::{Incoming, Peripheral};

/// How long the program waits at its begin for an output: from its first tick on it knows whether that is there
/// (DEVICE-52).
const WAIT: Duration = Duration::from_secs(5);
/// How long it is until an output that was not there is tried again.
const AGAIN: Duration = Duration::from_secs(1);

/// The outputs of the program that plays.
#[derive(Default)]
pub(crate) struct Speakers {
    media: Option<Arc<dyn Media>>,
    outputs: Vec<Open>,
    /// The program has begun.
    is_playing: bool,
}

/// An output of the program.
struct Open {
    of: Peripheral,
    speaker: Option<Box<dyn Speaker>>,
    /// Where it comes from as soon as it is open, or why it cannot be; each reason once.
    coming: Option<Receiver<Result<Box<dyn Speaker>, String>>>,
    /// Who opens it looks whether this is still there, and gives up otherwise.
    is_wanted: Arc<()>,
    /// What the program takes it for.
    is_there: bool,
}

/// Outputs that close: that takes a while, as what sounds there still ends, and one that opens waits for them.
type Closing = Arc<Mutex<Vec<Box<dyn Speaker>>>>;

impl Speakers {
    pub(crate) fn of(media: Option<Arc<dyn Media>>) -> Speakers {
        Speakers {
            media,
            ..Speakers::default()
        }
    }

    /// Whether no program has opened any yet.
    pub(crate) fn is_first(&self) -> bool {
        !self.is_playing
    }

    /// Opens the outputs of a program, or of the version that takes the place of another one, and closes those that it
    /// no longer has. Says of each that has changed how it is.
    pub(crate) fn opens(&mut self, devices: &[Peripheral]) -> Vec<Told> {
        let is_one = |of: &&Peripheral| of.kind == "AudioOut" && of.is_set_up;
        let mut before = std::mem::take(&mut self.outputs);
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
        let stay: Vec<(&Peripheral, Option<Open>)> = stay.collect();
        let closing = before.into_iter().filter_map(|open| open.speaker);
        let closing: Closing = Arc::new(Mutex::new(closing.collect()));
        for (of, stays) in stay {
            let open = stays.unwrap_or_else(|| self.opening(of, &closing));
            self.outputs.push(open);
        }
        if Arc::strong_count(&closing) == 1 {
            std::thread::spawn(move || drop(closing));
        }
        if !self.is_playing {
            for open in &mut self.outputs {
                told.extend(open.waits());
            }
        }
        self.is_playing = true;
        told
    }

    /// An output that is opened beside the ticks, again and again until that succeeds.
    fn opening(&self, of: &Peripheral, closing: &Closing) -> Open {
        let (send, coming) = channel();
        let open = Open {
            of: of.clone(),
            speaker: None,
            coming: Some(coming),
            is_wanted: Arc::default(),
            is_there: true,
        };
        let Some(media) = self.media.clone() else {
            let _ = send.send(Err("this program plays no sound".to_string()));
            return open;
        };
        let (closing, is_wanted) = (Arc::clone(closing), Arc::downgrade(&open.is_wanted));
        let word = |name: &str| of.options.get(name).map(String::as_str);
        let device = word(":device").filter(|word| *word != ":default");
        let device = device.map(string_of);
        let number = |name: &str| word(name).and_then(|word| word.parse::<u32>().ok());
        let channels = number(":channels").and_then(|n| u16::try_from(n).ok());
        let rate = number(":rate").unwrap_or(48_000);
        std::thread::spawn(move || {
            closing
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clear();
            let mut last = None;
            while Weak::strong_count(&is_wanted) > 0 {
                let output = Output {
                    device: device.as_deref(),
                    channels: channels.unwrap_or(2),
                    rate,
                };
                let opened = media.speaks(&output);
                let (is_open, reason) = (opened.is_ok(), opened.as_ref().err().cloned());
                // Who does not wait for it any more has no such output.
                if (is_open || reason != last) && send.send(opened).is_err() || is_open {
                    return;
                }
                last = reason;
                std::thread::sleep(AGAIN);
            }
        });
        open
    }

    /// What has happened to the outputs since the last tick, and what there is to tell of them.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let (mut incoming, mut told) = (Vec::new(), Vec::new());
        let mut outputs = std::mem::take(&mut self.outputs);
        for open in &mut outputs {
            if let Some(problem) = open.speaker.as_mut().and_then(|of| of.problem()) {
                told.push(is_now(&open.of, State::Gone(problem)));
                let closing = Arc::new(Mutex::new(open.speaker.take().into_iter().collect()));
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
            let is_there = open.speaker.is_some();
            if is_there != open.is_there {
                let name = open.of.name.clone();
                incoming.push(match is_there {
                    true => Incoming::Back(name),
                    false => Incoming::Gone(name),
                });
                open.is_there = is_there;
            }
        }
        self.outputs = outputs;
        (incoming, told)
    }

    /// Gives what a tick gives to the output of this name.
    pub(crate) fn plays(&mut self, output: &str, tick: Played) {
        let open = self.outputs.iter_mut().find(|open| open.of.name == output);
        if let Some(speaker) = open.and_then(|open| open.speaker.as_mut()) {
            speaker.plays(tick);
        }
    }
}

impl Open {
    /// Waits until it is known whether it is there.
    fn waits(&mut self) -> Option<Told> {
        let opened = self.coming.as_ref()?.recv_timeout(WAIT);
        let opened = opened.unwrap_or_else(|_| Err("it does not answer".to_string()));
        Some(self.comes(opened))
    }

    fn comes(&mut self, opened: Result<Box<dyn Speaker>, String>) -> Told {
        is_now(
            &self.of,
            match opened {
                Ok(speaker) => {
                    let says = speaker.says();
                    self.coming = None;
                    self.speaker = Some(speaker);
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
