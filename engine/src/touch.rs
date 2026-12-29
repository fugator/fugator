//! The touch screen, as far as whoever has a window hears it: the fingers on the picture of the program come in here, and
//! each `Touch` of the program that performs delivers them (DEVICE-32, DEVICE-33).

use crate::Value;
use crate::inlet::Inlet;
use crate::leaf::text_of;
use crate::message::written;
use crate::play::{Holds, Incoming, Peripheral};

/// What a finger does. Each has a number of its own as long as it is on the screen.
#[derive(Clone, Debug, PartialEq)]
pub enum Touched {
    Down {
        finger: u64,
        /// The name of the output whose picture it touches.
        output: String,
        at: Place,
    },
    Moves {
        finger: u64,
        at: Place,
    },
    Up {
        finger: u64,
    },
}

/// A place on a picture, or beside it where a finger has left it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// How many texels it is from the upper left corner to the right and down.
    pub at: [f64; 2],
    /// How large the picture is.
    pub size: [u32; 2],
}

impl Place {
    /// Where it is in the world that the camera without options shows (DEVICE-33): the middle is (0, 0), y goes up, and
    /// the height reaches from -1 to 1.
    pub(crate) fn in_world(self) -> [f32; 2] {
        let ([x, y], [width, height]) = (self.at, self.size.map(f64::from));
        [(2.0 * x - width) / height, (height - 2.0 * y) / height].map(|part| part as f32)
    }
}

/// The touch screen of a window. Whoever has the window says here what the fingers do on the picture, and a project that
/// has it ([`crate::project::Project::with_touch_screen`]) hears that when it performs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TouchScreen(pub(crate) Inlet<Touched>);

impl TouchScreen {
    /// A finger does this. Says whether the program that performs has a `Touch` that hears it.
    pub fn is_touched(&self, touched: Touched) -> bool {
        let lets_go = matches!(touched, Touched::Up { .. });
        self.0.takes(touched, lets_go)
    }
}

/// The name behind `:output`, of the output on whose picture the fingers count; none where any does that the window shows.
pub(crate) fn output(of: &Peripheral) -> Option<String> {
    let name = of.options.get(":output")?;
    Some(text_of(name).unwrap_or_else(|| name.clone()))
}

/// The fingers that a `Touch` has on its picture, in the order in which they came.
#[derive(Debug, Default)]
pub(crate) struct Fingers {
    held: Vec<Finger>,
    /// How many there were so far. The next one has this as its `id`, so that nobody takes it for one of before.
    count: i64,
}

#[derive(Debug)]
struct Finger {
    number: u64,
    id: i64,
    at: [f32; 2],
}

impl Fingers {
    /// What the `Touch` of this name delivers for what the fingers have done since the last tick.
    pub(crate) fn hear(
        &mut self,
        device: &str,
        output: Option<&str>,
        touched: &[Touched],
    ) -> Vec<Incoming> {
        let mut come = Vec::new();
        let says = |word: &str, id, at| {
            Incoming::Says(device.to_string(), format!("{word} {}", point(id, at)))
        };
        let mut has_changed = false;
        for of in touched {
            match of {
                Touched::Down {
                    finger,
                    output: touches,
                    at,
                } if output.is_none_or(|only| only == touches) => {
                    let finger = Finger {
                        number: *finger,
                        id: self.count,
                        at: at.in_world(),
                    };
                    self.count += 1;
                    come.push(says("pressed", finger.id, finger.at));
                    self.held.push(finger);
                }
                Touched::Down { .. } => continue,
                Touched::Moves { finger, at } => {
                    let mut held = self.held.iter_mut();
                    let Some(held) = held.find(|held| held.number == *finger) else {
                        continue;
                    };
                    held.at = at.in_world();
                }
                Touched::Up { finger } => {
                    let Some(k) = self.held.iter().position(|held| held.number == *finger) else {
                        continue;
                    };
                    let finger = self.held.remove(k);
                    come.push(says("released", finger.id, finger.at));
                }
            }
            has_changed = true;
        }
        if has_changed {
            let held = self.held.iter().map(|finger| (finger.id, finger.at));
            come.push(Incoming::Held(
                device.to_string(),
                Holds::Fingers(held.collect()),
            ));
        }
        come
    }
}

/// A `TouchPoint` as a program writes it.
pub(crate) fn point(id: i64, at: [f32; 2]) -> String {
    let [x, y] = at.map(|part| written(&Value::Float(part)));
    format!("(TouchPoint :id {id} :pos (vec2 {x} {y}))")
}
