//! Devices of a program that plays which are opened beside its ticks, as that takes long, and are opened again when they
//! have gone: those for sound ([`audio`](crate::audio)), the cameras ([`camera`](crate::camera)) and those
//! for MIDI ([`midi`](crate::midi)).

use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use crate::command::{State, Told};
use crate::media::{Media, NO_ANSWER};
use crate::named::Named;
use crate::play::{Incoming, Peripheral};

/// How long the program waits at its begin for a device: from its first tick on it knows whether that is there
/// (DEVICE-52).
const WAIT: Duration = Duration::from_secs(5);
/// How long it is until a device that was not there is tried again.
const AGAIN: Duration = Duration::from_secs(1);
/// The same for one that does not answer: whoever has tried to open it may still wait for its driver.
const LATER: Duration = Duration::from_secs(30);

/// A kind of such devices, one of which is open.
pub(crate) trait Beside: Send + Sized + 'static {
    /// How a program calls the kind.
    const KIND: &'static str;

    /// Why the one of this name is gone where nothing opens such devices.
    fn missing(name: &str) -> String;

    /// Opens the device as the program declares it.
    fn opens(media: &dyn Media, of: &Peripheral) -> Result<Self, String>;

    /// What it is, for a person, who hears it again when it is something else.
    fn says(&self) -> String;

    /// Why it is open no more, if so.
    fn problem(&mut self) -> Option<String>;

    /// What the one of this name still delivers once it has a problem.
    fn ends(&mut self, _name: &str) -> Vec<Incoming> {
        Vec::new()
    }

    /// What is left of it once it has a problem, for the one that is opened in its place; none where that begins anew.
    fn leaves(&mut self) -> Option<Self> {
        None
    }

    /// It is opened again, and this was left of it.
    fn goes_on(&mut self, _left: Self) {}

    /// How the one of this name is called where it is told how it is.
    fn is_called(name: &str) -> String {
        name.to_string()
    }
}

/// What stands behind `:device`; none for the one that the system takes, and an error for what says none.
pub(crate) fn named(of: &Peripheral) -> Result<Option<Named>, String> {
    let word = of.options.get(":device");
    let Some(word) = word.filter(|word| *word != ":default") else {
        return Ok(None);
    };
    let named = Named::read(word).map(Some);
    named.ok_or_else(|| format!(":device {word} is no name of a device"))
}

/// The number behind this option.
pub(crate) fn number(of: &Peripheral, name: &str) -> Option<u32> {
    of.options.get(name)?.parse().ok()
}

/// All devices of one kind of the program that plays.
pub(crate) struct Devices<T> {
    media: Option<Arc<dyn Media>>,
    all: Vec<Open<T>>,
    /// The program has begun.
    is_playing: bool,
}

/// A device of the program.
struct Open<T> {
    of: Peripheral,
    is: Option<T>,
    /// What is left of it while it is gone.
    left: Option<T>,
    /// What it was last, for a person.
    said: String,
    /// Where it comes from as soon as it is open, or why it cannot be; each reason once.
    coming: Option<Receiver<Result<T, String>>>,
    /// Who opens it looks whether this is still there, and gives up otherwise.
    is_wanted: Arc<()>,
    /// What the program takes it for.
    is_there: bool,
}

/// Devices that close: that takes a while, as what sounds there still ends, and one that opens waits for them.
type Closing<T> = Arc<Mutex<Vec<T>>>;

impl<T: Beside> Devices<T> {
    pub(crate) fn of(media: Option<Arc<dyn Media>>) -> Devices<T> {
        Devices {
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
                told.push(is_now::<T>(&open.of, State::Closed));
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
            left: None,
            said: String::new(),
            coming: Some(coming),
            is_wanted: Arc::default(),
            is_there: true,
        };
        let Some(media) = self.media.clone() else {
            let _ = send.send(Err(T::missing(&of.name)));
            return open;
        };
        let (closing, is_wanted) = (Arc::clone(closing), Arc::downgrade(&open.is_wanted));
        let of = of.clone();
        std::thread::spawn(move || {
            closing
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clear();
            let mut last = None;
            while Weak::strong_count(&is_wanted) > 0 {
                let opened = T::opens(&*media, &of);
                let (is_open, reason) = (opened.is_ok(), opened.as_ref().err().cloned());
                // Who does not wait for it any more has no such device.
                if (is_open || reason != last) && send.send(opened).is_err() || is_open {
                    return;
                }
                last = reason;
                std::thread::sleep(match last.as_deref() {
                    Some(NO_ANSWER) => LATER,
                    _ => AGAIN,
                });
            }
        });
        open
    }

    /// What has happened to the devices since the last tick, and what there is to tell of them.
    pub(crate) fn turns(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let (mut incoming, mut told) = (Vec::new(), Vec::new());
        let mut all = std::mem::take(&mut self.all);
        for open in &mut all {
            if let Some(problem) = open.is.as_mut().and_then(T::problem) {
                told.push(is_now::<T>(&open.of, State::Gone(problem)));
                let ends = open.is.as_mut().map(|of| of.ends(&open.of.name));
                incoming.extend(ends.into_iter().flatten());
                let left = open.is.as_mut().and_then(T::leaves);
                let closing = Arc::new(Mutex::new(open.is.take().into_iter().collect()));
                let is_there = open.is_there;
                *open = Open {
                    left,
                    is_there,
                    ..self.opening(&open.of, &closing)
                };
            }
            let coming = open.coming.as_ref().map(Receiver::try_recv);
            if let Some(Ok(opened)) = coming {
                told.push(open.comes(opened));
            }
            let says = open.is.as_ref().map(T::says);
            if let Some(says) = says.filter(|says| *says != open.said) {
                open.said.clone_from(&says);
                told.push(is_now::<T>(&open.of, State::Open(says)));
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

    /// Those that are open, each with its name.
    pub(crate) fn open(&mut self) -> impl Iterator<Item = (&str, &mut T)> {
        let all = self.all.iter_mut();
        all.filter_map(|open| Some((open.of.name.as_str(), open.is.as_mut()?)))
    }

    /// The same, and beside them what is left of those that are gone.
    pub(crate) fn open_or_left(&mut self) -> impl Iterator<Item = (&str, &mut T)> {
        let all = self.all.iter_mut();
        all.filter_map(|open| {
            let is = open.is.as_mut().or(open.left.as_mut())?;
            Some((open.of.name.as_str(), is))
        })
    }
}

impl<T: Beside> Open<T> {
    /// Waits until it is known whether it is there.
    fn waits(&mut self) -> Option<Told> {
        let opened = self.coming.as_ref()?.recv_timeout(WAIT);
        let opened = opened.unwrap_or_else(|_| Err(NO_ANSWER.to_string()));
        Some(self.comes(opened))
    }

    fn comes(&mut self, opened: Result<T, String>) -> Told {
        is_now::<T>(
            &self.of,
            match opened {
                Ok(mut device) => {
                    if let Some(left) = self.left.take() {
                        device.goes_on(left);
                    }
                    let says = device.says();
                    self.coming = None;
                    self.is = Some(device);
                    self.said.clone_from(&says);
                    State::Open(says)
                }
                Err(problem) => State::Gone(problem),
            },
        )
    }
}

fn is_now<T: Beside>(of: &Peripheral, state: State) -> Told {
    let name = T::is_called(&of.name);
    Told::Device { name, state }
}
