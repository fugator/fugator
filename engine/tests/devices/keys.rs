//! `Keyboard`: what happens to the keys of a window comes in (DEVICE-28 to DEVICE-31, DEVICE-42, DEVICE-61).

use fugator::keys::{Keyboard, Stroke};
use fugator::play::script_line;

use super::*;

/// How often each output has said something, and how many keys are held.
const COUNTS: &str = "(let [a (+ (prev a 0) (count (port t pressed)))
      b (+ (prev b 0) (count (port t released))) c (+ (prev c 0) (count (port t text)))]
  [a b c (count (port t held)) (if (ok? t) 1 0)])";

fn down(place: &str, name: &str, text: &str) -> Stroke {
    let [place, name, text] = [place, name, text].map(str::to_string);
    Stroke::Down {
        place,
        name,
        text,
        is_again: false,
    }
}

fn again(place: &str, name: &str, text: &str) -> Stroke {
    let [place, name, text] = [place, name, text].map(str::to_string);
    Stroke::Down {
        place,
        name,
        text,
        is_again: true,
    }
}

fn up(place: &str) -> Stroke {
    Stroke::Up {
        place: place.to_string(),
    }
}

/// Performs a program in a window: with each of these ticks a stroke happens.
fn struck(text: &str, ticks: usize, strokes: Vec<(usize, Stroke)>) -> Vec<Told> {
    let keyboard = Keyboard::default();
    let of = project(text).with_keyboard(Some(keyboard.clone()));
    let mut strokes = strokes.into_iter().peekable();
    let told = performed_as(&of, ticks, Vec::new(), |told| {
        if let Told::Tick { number, .. } = told {
            while let Some((_, stroke)) = strokes.next_if(|(at, _)| at == number) {
                assert!(keyboard.is_struck(stroke));
            }
        }
    });
    assert!(!keyboard.is_struck(up("KeyA")), "it is over");
    told
}

/// How many keys are held in the last tick and whether the device is there, as [`COUNTS`] says it.
fn in_the_end(told: &[Told]) -> Vec<&str> {
    last(told).rsplit('|').take(2).collect()
}

/// The values of the last tick.
fn last(told: &[Told]) -> &str {
    let mut shown = told.iter().rev().filter_map(|of| match of {
        Told::Tick { shown, .. } => shown.value.as_deref(),
        _ => None,
    });
    shown.next().unwrap()
}

/// DEVICE-29 to DEVICE-31: a key that is held presses once and types each time, and it is let go by the name with which
/// it was pressed.
#[test]
fn a_key_is_let_go_as_it_was_pressed() {
    let text = format!("(Keyboard t)\n{COUNTS}");
    let strokes = vec![
        (2, down("ShiftLeft", "Shift", "")),
        (2, down("KeyA", "A", "A")),
        (3, again("KeyA", "A", "A")),
        // One that was held before the program heard it.
        (3, again("KeyB", "B", "B")),
        (4, up("ShiftLeft")),
        (4, up("KeyB")),
        (5, again("KeyA", "a", "a")),
        (5, up("KeyA")),
    ];
    let told = struck(&text, 12, strokes);
    assert!(matches!(states(&told)[..], [State::Open(_)]), "{told:?}");
    let heard = heard(&told);
    let of = |output: &str| -> Vec<&str> {
        let lines = heard.iter().filter_map(|line| line.strip_prefix(output));
        lines.collect()
    };
    assert_eq!(of("t pressed "), ["\"Shift\"", "\"A\""]);
    assert_eq!(of("t released "), of("t pressed "));
    assert_eq!(of("t text ").len(), 3);
    assert_eq!(of("t held ").len(), 4);
    let untouched = struck(&text, 12, Vec::new());
    assert_eq!(in_the_end(&told), in_the_end(&untouched));
    // The same evening, as its recording gives it (ZS-10).
    let lines = told.iter().filter_map(|of| match of {
        Told::Heard { at, line, .. } => Some(script_line(*at, line)? + "\n"),
        _ => None,
    });
    let recorded = project(&format!("{text}\n{}", lines.collect::<String>()));
    let rehearsal = Rehearsal {
        ticks: 12,
        size: Size::Unknown,
        limit: None,
    };
    let rehearsed = rehearse(&recorded, rehearsal, None, in_short, None).unwrap();
    assert_eq!(
        rehearsed.ticks.last().unwrap().value.as_deref(),
        Some(last(&told))
    );
}

/// Whoever leaves the window lets every key go (PLUG-12), each as DEVICE-30 says.
#[test]
fn whoever_leaves_lets_go() {
    let text = format!("(Keyboard t)\n{COUNTS}");
    let strokes = vec![
        (2, down("KeyA", "\"", "\"")),
        (2, down("KeyB", "\\", "\\")),
        (4, Stroke::Away),
        (5, up("KeyA")),
        (5, Stroke::Away),
    ];
    let told = struck(&text, 10, strokes);
    let heard = heard(&told);
    let released = heard.iter().filter(|line| line.starts_with("t released"));
    assert_eq!(released.count(), 2, "{heard:?}");
    let untouched = struck(&text, 10, Vec::new());
    assert_eq!(in_the_end(&told), in_the_end(&untouched));
}

/// DEVICE-30: a key hangs neither where the program calls something of its own `list`, nor where more strokes wait than
/// it takes.
#[test]
fn no_key_hangs() {
    let text = format!("(defop list [(n Int)] -> Int n)\n(Keyboard t)\n{COUNTS}");
    let mut strokes = vec![(2, down("KeyA", "a", "a"))];
    strokes.extend((0..2000).map(|_| (2, again("KeyA", "a", "a"))));
    strokes.extend([
        (2, down("KeyB", "b", "b")),
        (2, up("KeyB")),
        (2, up("KeyA")),
    ]);
    let told = struck(&text, 10, strokes);
    let refused = told.iter().any(|of| matches!(of, Told::Refused { .. }));
    assert!(!refused, "{told:?}");
    let released = heard(&told).contains(&"t released \"a\"");
    assert!(released);
    let untouched = struck(&text, 10, Vec::new());
    assert_eq!(in_the_end(&told), in_the_end(&untouched));
}

/// DEVICE-61: a text comes in the same however its signs are put together.
#[test]
fn a_text_is_in_its_normal_form() {
    let [one, two] = ["\u{e4}", "a\u{308}"].map(|text| {
        let told = struck("(Keyboard t)\n1", 6, vec![(2, down("Quote", text, text))]);
        heard(&told)
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>()
    });
    assert_eq!(one, two);
}

/// DEVICE-52, DEVICE-60: without a window there is no keyboard, and there is only one.
#[test]
fn a_keyboard_needs_a_window() {
    let told = performed("(Keyboard t)\n1", 3, Vec::new(), |_| {});
    assert!(matches!(states(&told)[..], [State::Gone(_)]), "{told:?}");
    assert_eq!(heard(&told), ["t :gone"]);
    for (options, is_there) in [
        (":device :default", true),
        // PLUG-04: the first of its kind.
        (":device 0", true),
        (":device 1", false),
        (":device \"Pult\"", false),
    ] {
        let of = project(&format!("(Keyboard t {options})\n1"));
        let of = of.with_keyboard(Some(Keyboard::default()));
        let told = performed_as(&of, 3, Vec::new(), |_| {});
        let is_open = matches!(states(&told)[..], [State::Open(_)]);
        assert_eq!(is_open, is_there, "{told:?}");
    }
}
