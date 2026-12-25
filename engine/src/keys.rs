//! The keyboard, as far as whoever has a window hears it: what happens to its keys comes in here, and each `Keyboard`
//! of the program that performs delivers it (DEVICE-28 to DEVICE-31).

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::Value;
use crate::shown::shown_value;
use crate::unicode::normal::composed;

/// How many strokes wait at most for a program that takes none.
const WAITING: usize = 1000;

/// What happens to a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stroke {
    Down {
        /// Which key of the keyboard it is, so that two with one name are told apart.
        place: String,
        /// The name that the W3C gives it as `KeyboardEvent.key`, such as `A` or `Shift` (DEVICE-29).
        name: String,
        /// What is typed with it; empty where nothing is.
        text: String,
        /// Whether it is held, and the system says so again.
        is_again: bool,
    },
    Up {
        place: String,
    },
    /// Nobody hears any more what happens to the keys, so none counts as held.
    Away,
}

/// The keyboard of a window. Whoever has the window says here what happens to its keys, and a project that has it
/// ([`crate::project::Project::with_keyboard`]) hears that when it performs.
#[derive(Clone, Debug, Default)]
pub struct Keyboard(Arc<Mutex<Waiting>>);

#[derive(Debug, Default)]
struct Waiting {
    strokes: Vec<Stroke>,
    /// Whether the program that performs has a `Keyboard` that is open.
    is_heard: bool,
}

impl PartialEq for Keyboard {
    fn eq(&self, other: &Keyboard) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Keyboard {}

impl Keyboard {
    /// A stroke for the program that performs. Says whether one hears it.
    pub fn is_struck(&self, stroke: Stroke) -> bool {
        let mut waiting = self.waiting();
        if waiting.is_heard && waiting.strokes.len() < WAITING {
            waiting.strokes.push(stroke);
        }
        waiting.is_heard
    }

    /// What has happened since the last time. From now on strokes wait only if someone hears them.
    fn takes(&self, is_heard: bool) -> Vec<Stroke> {
        let mut waiting = self.waiting();
        waiting.is_heard = is_heard;
        std::mem::take(&mut waiting.strokes)
    }

    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What a performance hears of the keyboard of its window, if it has one. When it is over, nobody hears that.
#[derive(Default)]
pub(crate) struct Ears(Option<Keyboard>);

impl Ears {
    pub(crate) fn of(keyboard: Option<Keyboard>) -> Ears {
        Ears(keyboard)
    }

    pub(crate) fn are_there(&self) -> bool {
        self.0.is_some()
    }

    /// What has happened to the keys since the last time, if a device was open then to hear it.
    pub(crate) fn hear(&self, is_open: bool) -> Vec<Stroke> {
        self.0
            .as_ref()
            .map(|of| of.takes(is_open))
            .unwrap_or_default()
    }
}

impl Drop for Ears {
    fn drop(&mut self) {
        self.hear(false);
    }
}

/// The keys that are held for a `Keyboard`, each with its place and its name as it is written, in the order in which they
/// were pressed.
#[derive(Debug, Default)]
pub(crate) struct Held(Vec<(String, String)>);

impl Held {
    /// What the `Keyboard` of this name delivers for a stroke, as the lines of a script.
    pub(crate) fn hears(&mut self, device: &str, stroke: &Stroke) -> Vec<String> {
        let mut lines = Vec::new();
        match stroke {
            Stroke::Down {
                place,
                name,
                text,
                is_again,
            } => {
                let is_held = self.0.iter().any(|(held, _)| held == place);
                if !is_held && *is_again {
                    // It was pressed before this one heard it, and is held for others.
                    return lines;
                }
                if !is_held {
                    // A key that is held presses once (DEVICE-31).
                    let name = written(name);
                    lines.push(format!("{device} pressed {name}"));
                    self.0.push((place.clone(), name));
                    lines.push(self.line(device));
                }
                if !text.is_empty() {
                    lines.push(format!("{device} text {}", written(text)));
                }
            }
            Stroke::Up { place } => {
                if let Some(k) = self.0.iter().position(|(held, _)| held == place) {
                    // By the name it was pressed with (DEVICE-30).
                    let (_, name) = self.0.remove(k);
                    lines.push(format!("{device} released {name}"));
                    lines.push(self.line(device));
                }
            }
            Stroke::Away => {
                while let Some((place, _)) = self.0.first().cloned() {
                    lines.extend(self.hears(device, &Stroke::Up { place }));
                }
            }
        }
        lines
    }

    fn line(&self, device: &str) -> String {
        if self.0.is_empty() {
            // Of `[]` a script does not know what it is a list of.
            return format!("{device} held (list String)");
        }
        let names: Vec<_> = self.0.iter().map(|(_, name)| name.as_str()).collect();
        format!("{device} held [{}]", names.join(" "))
    }
}

/// A text as a script has it, in the form that every text of a device has (DEVICE-61).
fn written(text: &str) -> String {
    shown_value(&Value::String(composed(text).into_owned()))
}
