//! The keyboard, as far as whoever has a window hears it: what happens to its keys comes in here, and each `Keyboard`
//! of the program that performs delivers it (DEVICE-28 to DEVICE-31).

use crate::Value;
use crate::inlet::Inlet;
use crate::play::{Holds, Incoming};
use crate::shown::shown_value;
use crate::unicode::normal::composed;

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
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keyboard(pub(crate) Inlet<Stroke>);

impl Keyboard {
    /// A stroke for the program that performs. Says whether one hears it.
    pub fn is_struck(&self, stroke: Stroke) -> bool {
        let lets_go = !matches!(stroke, Stroke::Down { .. });
        self.0.takes(stroke, lets_go)
    }
}

/// The keys that are held for a `Keyboard`, each with its place and its name, in the order in which they were pressed.
#[derive(Debug, Default)]
pub(crate) struct Held(Vec<(String, String)>);

impl Held {
    /// What the `Keyboard` of this name delivers for a stroke.
    pub(crate) fn hears(&mut self, device: &str, stroke: &Stroke) -> Vec<Incoming> {
        let mut come = Vec::new();
        let says = |output: &str, text: &str| {
            let text = shown_value(&Value::String(text.to_string()));
            Incoming::Says(device.to_string(), format!("{output} {text}"))
        };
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
                    return come;
                }
                if !is_held {
                    // A key that is held presses once (DEVICE-31).
                    let name = composed(name).into_owned();
                    come.push(says("pressed", &name));
                    self.0.push((place.clone(), name));
                    come.push(self.all(device));
                }
                if !text.is_empty() {
                    come.push(says("text", &composed(text)));
                }
            }
            Stroke::Up { place } => {
                if let Some(k) = self.0.iter().position(|(held, _)| held == place) {
                    // By the name it was pressed with (DEVICE-30).
                    let (_, name) = self.0.remove(k);
                    come.push(says("released", &name));
                    come.push(self.all(device));
                }
            }
            Stroke::Away => {
                while let Some((place, _)) = self.0.first().cloned() {
                    come.extend(self.hears(device, &Stroke::Up { place }));
                }
            }
        }
        come
    }

    fn all(&self, device: &str) -> Incoming {
        let names = self.0.iter().map(|(_, name)| name.clone());
        Incoming::Held(device.to_string(), Holds::Keys(names.collect()))
    }
}
