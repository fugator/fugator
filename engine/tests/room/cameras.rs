//! The cameras: each picture that one sees comes in, as large as the program says. A recording has a transparent one for it,
//! so only what does not hang on its colours is the same there.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use fugator::command::{State, Told};
use fugator::medium::{Fit, Onto, Picture, Placed};
use fugator::named::Named;

use super::{Next, Room, heard, is_as_recorded, is_as_with, states, values};

/// A picture of one colour.
struct Plain([u32; 2], [f32; 4]);

impl Picture for Plain {
    fn size(&self) -> [u32; 2] {
        self.0
    }

    fn row(&self, _: u32, texels: &mut [[f32; 4]]) {
        texels.fill(self.1);
    }
}

const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];

impl Room {
    /// The camera sees this colour from now on.
    pub(super) fn shows(&self, colour: [f32; 4], size: [u32; 2]) {
        let onto = Onto {
            size,
            fit: Fit::Cover,
        };
        let picture = Placed::of(&Plain([3, 5], colour), onto, 1);
        *self.seen.lock().unwrap() = Some(Arc::new(picture));
    }
}

/// Whether it has delivered, whether it is there, and whether it has delivered in this tick or just before.
const SEES: &str = "(Camera kamera :size [4 2] :fps 25)\n\
    (let [bild (port kamera image)\n\
          neu (< (age kamera) (seconds 0.01))]\n\
      [(ready? kamera) (ok? kamera) neu])";
/// What it sees itself.
const SHOWS: &str = "(Camera kamera :size [2 1])\n(port kamera image)";

/// DEVICE-34, DEVICE-37: before the first picture there is a transparent one, and each that comes takes its place.
#[test]
fn each_picture_takes_the_place_of_the_one_before() {
    let room = Room::default();
    let told = room.performed(SHOWS, |ticks, _| {
        match ticks {
            5 => room.shows(RED, [2, 1]),
            10 => room.shows(GREEN, [2, 1]),
            15 => return Next::Ends,
            _ => {}
        }
        Next::Plays
    });
    assert!(matches!(states(&told, "kamera")[..], [State::Open(says)] if says == "the room"));
    assert_eq!(heard(&told).len(), 2, "{told:?}");
    // The recording has a transparent picture for each. With their colours in their place it is the same.
    is_as_with(SHOWS, &told, |k, line| {
        let [red, green, blue, opacity] = [RED, GREEN][k];
        let colour = format!("(rgba {red:?} {green:?} {blue:?} {opacity:?})");
        line.replace("(rgba 0.0 0.0 0.0 0.0)", &colour)
    });
    let mut values = values(&told);
    values.dedup();
    assert_eq!(values.len(), 3, "{values:?}");
}

/// DEVICE-35: whoever opens the camera learns how large the program has its pictures, how many it wants in a second, and which
/// one it means.
#[test]
fn a_camera_is_opened_as_the_program_says() {
    let room = Room::default();
    let ends = |_: usize, _: &[Told]| Next::Ends;
    room.performed(SEES, ends);
    room.performed("(Camera kamera :device \"C920\")\n0", ends);
    assert_eq!(
        *room.sights.lock().unwrap(),
        [([4, 2], Some(25.0)), ([1920, 1080], None)]
    );
    assert_eq!(
        *room.asked.lock().unwrap(),
        [None, Some(Named::By("C920".to_string()))]
    );
}

/// ZS-10: that a picture came stands in the recording, so that the program knows there as well when the camera delivered.
#[test]
fn a_recording_says_that_a_picture_came() {
    let room = Room::default();
    let told = room.performed(SEES, |ticks, _| {
        if ticks == 5 || ticks == 9 {
            room.shows(RED, [4, 2]);
        }
        if ticks == 20 { Next::Ends } else { Next::Plays }
    });
    let line = "kamera image (generate (pixels 4 2) (fn [p] (rgba 0.0 0.0 0.0 0.0)))";
    assert_eq!(heard(&told), [line; 2]);
    let mut values = values(&told);
    values.dedup();
    assert!(values.len() > 3, "{values:?}");
    is_as_recorded(SEES, &told);
}

/// DEVICE-51, DEVICE-54: one that goes is told, and one whose declaration changes is opened again.
#[test]
fn a_camera_goes_and_is_opened_again() {
    let room = Room::default();
    let told = room.performed(SEES, |ticks, told| {
        match ticks {
            5 => room.shows(RED, [4, 2]),
            10 => {
                room.is_empty.store(true, Ordering::Relaxed);
                *room.problem.lock().unwrap() = Some("pulled out".to_string());
            }
            20 => room.is_empty.store(false, Ordering::Relaxed),
            _ if ticks > 20 && states(told, "kamera").len() > 3 => return Next::Ends,
            _ => {}
        }
        Next::Plays
    });
    assert!(matches!(
        states(&told, "kamera")[..],
        [
            State::Open(_),
            State::Gone(then),
            State::Gone(_),
            State::Open(_)
        ] if then == "pulled out"
    ));
    assert_eq!(heard(&told)[1..], ["kamera :gone", "kamera :back"]);
    is_as_recorded(SEES, &told);

    let room = Room::default();
    let faster = SEES.replace(":fps 25", ":fps 50");
    let told = room.performed(SEES, |ticks, told| match ticks {
        10 => Next::Swaps(faster.clone()),
        _ if ticks > 10 && states(told, "kamera").len() > 1 => Next::Ends,
        _ => Next::Plays,
    });
    assert!(states(&told, "kamera").len() > 1);
    let sights = room.sights.lock().unwrap();
    assert_eq!(*sights, [([4, 2], Some(25.0)), ([4, 2], Some(50.0))]);
}

/// Where the program calls something of its own by a name that the line of the recording needs, no picture comes in, and that
/// is told once.
#[test]
fn no_picture_comes_without_a_line_for_it() {
    let room = Room::default();
    let text = format!("(defop rgba [(x Float)] -> Float x)\n{SHOWS}");
    let told = room.performed(&text, |ticks, _| {
        room.shows(RED, [2, 1]);
        if ticks == 20 { Next::Ends } else { Next::Plays }
    });
    assert_eq!(heard(&told), [""; 0]);
    let missed = told.iter().filter(|of| matches!(of, Told::Missed { .. }));
    assert_eq!(missed.count(), 1);
}

/// A program that computes too slowly for the camera loses pictures, and goes on.
#[test]
fn a_program_that_is_too_slow_goes_on() {
    let room = Room::default();
    let size = [1920, 1080];
    let text = "(Camera kamera)\n\
        (defisland langsam :tick 1 :out [(n Int :init 0)] (send 1 -> n))\n\
        (if (ready? kamera) (port langsam n) 0)";
    room.shows(RED, size);
    let picture = room.seen.lock().unwrap().clone().unwrap();
    let told = room.performed(text, |ticks, _| {
        *room.seen.lock().unwrap() = Some(Arc::clone(&picture));
        if ticks == 90 { Next::Ends } else { Next::Plays }
    });
    // Behind a standstill of the computer some come late as well.
    let is_on_time = |of: &&Told| matches!(of, Told::Tick { late: None, .. });
    assert_eq!(told.iter().filter(is_on_time).count(), 90);
    assert!(values(&told).len() >= 90);
    assert!(heard(&told).len() > 2);
}
