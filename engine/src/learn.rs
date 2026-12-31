//! Hears which control of a MIDI device someone turns, for a window in which one says so by hand what it is to move
//! ([`edit::turned_by`](crate::edit::turned_by)). It hears the instruments of the computer beside a program that plays, and also where that names none.

use std::collections::{BTreeMap, HashMap};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Weak};
use std::time::Duration;

use crate::command::{State, Told};
use crate::media::Media;
use crate::midi::Desks;
use crate::play::{Incoming, Peripheral};

/// How often it looks what was turned.
const PAUSE: Duration = Duration::from_millis(10);

/// From how far on a control counts as turned, of the way that it can go: two of the 127 steps of MIDI, less what is lost in
/// a `Float`. One that nobody touches can tremble between two of them.
const TURNED: f32 = 1.5 / 127.0;

/// What there is to hear.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// The instruments that it hears, or why there are none.
    Stands(State),
    /// Someone turns the control with this number, on whatever instrument and channel (CUE-39).
    Turned(u8),
}

/// Listens to all instruments until it is dropped.
pub struct Ear {
    heard: Receiver<Heard>,
    /// Who listens looks whether this is still there.
    _is_wanted: Arc<()>,
}

impl Ear {
    /// Listens from now on. Nobody waits here until an instrument is open, and it wakes who hears each time there is something
    /// new.
    pub fn listens(media: Option<Arc<dyn Media>>, wakes: impl Fn() + Send + 'static) -> Ear {
        let (tells, heard) = channel();
        let is_wanted = Arc::new(());
        let wanted = Arc::downgrade(&is_wanted);
        std::thread::spawn(move || {
            if media.is_none() {
                let why = "nothing here opens devices for MIDI".to_string();
                let _ = tells.send(Heard::Stands(State::Gone(why)));
                return wakes();
            }
            let mut desks = Desks::of(media);
            let mut told = desks.opens(&[all()]);
            let mut turns = Turns::default();
            while Weak::strong_count(&wanted) > 0 {
                let (incoming, more) = desks.comes_in();
                told.extend(more);
                let stands = told.drain(..).filter_map(|told| match told {
                    Told::Device { state, .. } => Some(Heard::Stands(state)),
                    _ => None,
                });
                let turned = incoming.into_iter().filter_map(|of| match of {
                    Incoming::Turns(_, number, at) => turns.hears(number, at),
                    _ => None,
                });
                let mut is_new = false;
                for heard in stands.chain(turned.map(Heard::Turned)) {
                    is_new = true;
                    if tells.send(heard).is_err() {
                        return;
                    }
                }
                if is_new {
                    wakes();
                }
                std::thread::sleep(PAUSE);
            }
        });
        Ear {
            heard,
            _is_wanted: is_wanted,
        }
    }

    /// What it has heard since it was asked last.
    pub fn hears(&self) -> impl Iterator<Item = Heard> {
        self.heard.try_iter()
    }
}

/// A `Bindings` hears every instrument there is.
fn all() -> Peripheral {
    Peripheral {
        name: String::new(),
        kind: "Bindings",
        options: BTreeMap::new(),
        is_set_up: true,
        fields: Vec::new(),
        has_a_wall_time: false,
        goes_by_the_clock: false,
    }
}

/// How far each control has gone since one listens: from the lowest place to the highest.
#[derive(Default)]
struct Turns(HashMap<u8, [f32; 2]>);

impl Turns {
    /// This control stands there now. Gives its number once it counts as turned.
    fn hears(&mut self, number: u8, at: f32) -> Option<u8> {
        let [lo, hi] = self.0.entry(number).or_insert([at, at]);
        (*lo, *hi) = (lo.min(at), hi.max(at));
        (*hi - *lo > TURNED).then_some(number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A control that trembles is not turned, wherever it stands, and one that goes on in one direction is, as is a button.
    #[test]
    fn what_trembles_is_not_turned() {
        let heard = |steps: &[(u8, u8)]| {
            let mut turns = Turns::default();
            let mut heard = steps.iter();
            heard.find_map(|&(number, step)| turns.hears(number, f32::from(step) / 127.0))
        };
        for step in 0..127 {
            let trembles = [(7, step), (7, step + 1), (7, step), (7, step)];
            assert_eq!(heard(&trembles), None);
            let last = (step + 2).min(127);
            let turned = [&trembles[..], &[(1, last - 2), (1, last - 1), (1, last)]].concat();
            assert_eq!(heard(&turned), Some(1), "at {step}");
        }
        assert_eq!(heard(&[(64, 127)]), None);
        assert_eq!(heard(&[(64, 127), (64, 0)]), Some(64));
    }
}
