//! Someone turns a control of an instrument, and the window hears which (`fugator::learn`).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use fugator::command::State;
use fugator::learn::{Ear, Heard};
use fugator::media::Media;

use super::Room;

const CONTROL: u8 = 0xB0;

/// What an ear hears until this is there.
fn until(ear: &Ear, last: impl Fn(&Heard) -> bool) -> Vec<Heard> {
    let begun = Instant::now();
    let mut all = Vec::new();
    while !all.last().is_some_and(&last) {
        assert!(begun.elapsed() < Duration::from_secs(20), "{all:?}");
        all.extend(ear.hears());
        std::thread::sleep(Duration::from_millis(1));
    }
    all
}

fn listens(room: &Room) -> (Ear, Arc<AtomicUsize>) {
    let woken = Arc::new(AtomicUsize::new(0));
    let wakes = Arc::clone(&woken);
    let media: Arc<dyn Media> = Arc::new(room.clone());
    let ear = Ear::listens(Some(media), move || {
        wakes.fetch_add(1, Ordering::Relaxed);
    });
    (ear, woken)
}

/// It says which instruments it hears, then which control is turned, on whatever channel: not one that trembles or was turned
/// before, no note, and no number that MIDI does not have. Each time it wakes the window.
#[test]
fn it_hears_which_control_is_turned() {
    let room = Room::default();
    room.plays(0, [CONTROL, 3, 0]);
    room.plays(0, [CONTROL, 3, 90]);
    let (ear, woken) = listens(&room);
    let stands = until(&ear, |of| matches!(of, Heard::Stands(State::Open(_))));
    assert_eq!(stands, [Heard::Stands(State::Open("the room".to_string()))]);
    for bytes in [
        [CONTROL, 5, 60],
        [CONTROL, 5, 61],
        [CONTROL, 5, 60],
        [0x90, 9, 1],
        [0x90, 9, 100],
        [CONTROL, 200, 1],
        [CONTROL, 200, 100],
        [CONTROL | 4, 7, 60],
        [CONTROL | 4, 7, 61],
        [CONTROL | 4, 7, 62],
    ] {
        room.plays(0, bytes);
    }
    assert_eq!(until(&ear, |_| true), [Heard::Turned(7)]);
    assert!(woken.load(Ordering::Relaxed) >= 2);
}

/// Where there is no instrument it says so, and hears one that comes later. It asks for none once it is dropped, and one that
/// nobody opens is none.
#[test]
fn it_hears_one_that_comes_later() {
    let room = Room::default();
    room.is_empty.store(true, Ordering::Relaxed);
    let (ear, _) = listens(&room);
    let gone = until(&ear, |_| true);
    assert_eq!(
        gone,
        [Heard::Stands(State::Gone("nothing is there".to_string()))]
    );
    room.is_empty.store(false, Ordering::Relaxed);
    let open = until(&ear, |_| true);
    assert_eq!(open, [Heard::Stands(State::Open("the room".to_string()))]);
    // Whoever has opened it lets it go with the ear: then only the test has what it has played.
    drop(ear);
    let begun = Instant::now();
    while Arc::strong_count(&room.played) > 1 {
        assert!(
            begun.elapsed() < Duration::from_secs(20),
            "it still listens"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    let silent = Ear::listens(None, || {});
    assert!(matches!(
        until(&silent, |_| true)[..],
        [Heard::Stands(State::Gone(_))]
    ));
}
