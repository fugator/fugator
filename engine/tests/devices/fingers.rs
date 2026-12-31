//! `Touch`: the fingers on the picture of a window come in (DEVICE-32, DEVICE-33, DEVICE-42).

use fugator::touch::{Place, TouchScreen, Touched};

use super::*;

/// How often each output has said something, how many fingers are held, and where they are together.
const COUNTS: &str = "(let [a (+ (prev a 0) (count (port t pressed)))
      b (+ (prev b 0) (count (port t released)))
      xs (for-each [f (port t held)] f.pos.x)]
  [(float a) (float b) (float (count (port t held))) (fold 0.0 xs (fn [a b] (+ a b)))])";

const SIZE: [u32; 2] = [1920, 1080];

fn down(finger: u64, at: [f64; 2]) -> Touched {
    Touched::Down {
        finger,
        output: "main".to_string(),
        at: Place { at, size: SIZE },
    }
}

fn moves(finger: u64, at: [f64; 2]) -> Touched {
    Touched::Moves {
        finger,
        at: Place { at, size: SIZE },
    }
}

fn up(finger: u64) -> Touched {
    Touched::Up { finger }
}

/// Performs a program in a window: with each of these ticks a finger does this. Where the computer has stood still many ticks
/// come at once, and two fingers can do something in the same one of `show`: then it is performed once more.
fn touched(text: &str, ticks: usize, touched: Vec<(usize, Touched)>) -> Vec<Told> {
    let begun = Instant::now();
    loop {
        let told = touched_once(text, ticks, touched.clone());
        let is_on_time =
            |of: &Told| !matches!(of, Told::Lasted { .. } | Told::Tick { late: Some(_), .. });
        if told.iter().all(is_on_time) || begun.elapsed() > Duration::from_secs(60) {
            return told;
        }
    }
}

fn touched_once(text: &str, ticks: usize, touched: Vec<(usize, Touched)>) -> Vec<Told> {
    let screen = TouchScreen::default();
    let of = project(text).with_touch_screen(Some(screen.clone()));
    let mut touched = touched.into_iter().peekable();
    let told = performed_as(&of, ticks, Vec::new(), |told| {
        if let Told::Tick { number, .. } = told {
            while let Some((_, of)) = touched.next_if(|(at, _)| at == number) {
                assert!(screen.is_touched(of));
            }
        }
    });
    assert!(!screen.is_touched(up(0)), "it is over");
    let refused = told.iter().any(|of| matches!(of, Told::Refused { .. }));
    assert!(!refused, "{told:?}");
    told
}

/// The values of the last tick.
fn last(told: &[Told]) -> &str {
    let mut shown = told.iter().rev().filter_map(|of| match of {
        Told::Tick { shown, .. } => shown.value.as_deref(),
        _ => None,
    });
    shown.next().unwrap()
}

/// What an output delivers, each as the line that stands for it.
fn delivers<'t>(told: &'t [Told], output: &str) -> Vec<&'t str> {
    let output = format!("t {output} ");
    let lines = heard(told).into_iter();
    lines
        .filter_map(|line| line.strip_prefix(&output))
        .collect()
}

/// ZS-10: the recording gives the same evening.
fn is_as_recorded(text: &str, told: &[Told], ticks: usize) {
    let recorded = project(&format!("{text}\n{}", script_of(told)));
    let rehearsal = Rehearsal {
        ticks,
        size: Size::Unknown,
        limit: None,
    };
    let rehearsed = rehearse(&recorded, rehearsal, None, in_short, None).unwrap();
    let rehearsed = rehearsed.ticks.last().unwrap();
    assert_eq!(rehearsed.value.as_deref(), Some(last(told)));
}

/// DEVICE-32, DEVICE-33: a finger is where it lies in the world of the camera, until it leaves the picture where it was
/// last. Each has an `id` that no other one had.
#[test]
fn a_finger_is_where_it_lies() {
    let text = format!("(Touch t)\n{COUNTS}");
    let all = vec![
        (2, down(7, [960.0, 540.0])),
        (2, down(9, [0.0, 0.0])),
        (3, moves(7, [960.0, 0.0])),
        (3, moves(7, [1500.0, 270.0])),
        // One that was on the screen before the program heard it.
        (3, moves(8, [0.0, 0.0])),
        (4, up(7)),
        (4, up(8)),
        // The system takes the number again, but it is another finger.
        (5, down(7, [960.0, 1080.0])),
    ];
    let told = touched(&text, 12, all);
    assert!(matches!(states(&told)[..], [State::Open(_)]), "{told:?}");
    let point = |id: i32, at: &str| format!("(TouchPoint :id {id} :pos (vec2 {at}))");
    let left = format!("{} 1.0", -1920.0_f32 / 1080.0);
    let pressed = [point(0, "0.0 0.0"), point(1, &left), point(2, "0.0 -1.0")];
    assert_eq!(delivers(&told, "pressed"), pressed);
    assert_eq!(delivers(&told, "released"), [point(0, "1.0 0.5")]);
    // Once in each tick in which something has changed.
    let held = delivers(&told, "held");
    assert_eq!(held.len(), 4, "{held:?}");
    assert_eq!(held[3], format!("[{} {}]", point(1, &left), pressed[2]));
    is_as_recorded(&text, &told, 12);
}

/// DEVICE-33: with an `:output` only the fingers on its picture count.
#[test]
fn only_what_touches_the_output_counts() {
    let on = |finger, output: &str| Touched::Down {
        finger,
        output: output.to_string(),
        at: Place {
            at: [0.0, 0.0],
            size: SIZE,
        },
    };
    let count = |option: &str| {
        let walls = "(Venue v (Output wand :display 1) (Output boden :display 2) (Output decke :display 3))";
        let text = format!("{walls}\n(Touch t {option})\n{COUNTS}");
        let all = vec![
            (2, on(1, "wand")),
            (2, on(2, "boden")),
            (3, up(2)),
            (3, up(1)),
        ];
        let told = touched(&text, 6, all);
        ["pressed", "released"].map(|output| delivers(&told, output).len())
    };
    assert_eq!(count(""), [2, 2]);
    assert_eq!(count(":output wand"), [1, 1]);
    assert_eq!(count(":output decke"), [0, 0]);
}

/// DEVICE-42: no finger hangs, neither where the program calls something of its own `list`, nor where more of what it does
/// waits than the program takes.
#[test]
fn no_finger_hangs() {
    let text = format!("(defop list [(n Int)] -> Int n)\n(Touch t)\n{COUNTS}");
    let mut all = vec![(2, down(1, [3.0, 4.0]))];
    all.extend((0..2000).map(|k| (2, moves(1, [f64::from(k), 4.0]))));
    all.extend([(2, down(2, [5.0, 6.0])), (2, up(2)), (2, up(1))]);
    let told = touched(&text, 10, all);
    assert_eq!(delivers(&told, "released").len(), 1);
    let counts = |of: &str| -> Vec<String> { of.split('|').map(str::to_string).collect() };
    let untouched = touched(&text, 10, Vec::new());
    // As before the first one, but for how often one came and went.
    assert_eq!(counts(last(&told))[2..], counts(last(&untouched))[2..]);
    is_as_recorded(&text, &told, 10);
}

/// DEVICE-52, DEVICE-60: without a window there is no touch screen, and one of several cannot be named.
#[test]
fn a_touch_screen_needs_a_window() {
    let told = performed("(Touch t)\n1", 3, Vec::new(), |_| {});
    assert!(matches!(states(&told)[..], [State::Gone(_)]), "{told:?}");
    assert_eq!(heard(&told), ["t :gone"]);
    for (options, is_there) in [(":device :default", true), (":device \"Tisch\"", false)] {
        let of = project(&format!("(Touch t {options})\n1"));
        let of = of.with_touch_screen(Some(TouchScreen::default()));
        let told = performed_as(&of, 3, Vec::new(), |_| {});
        let is_open = matches!(states(&told)[..], [State::Open(_)]);
        assert_eq!(is_open, is_there, "{told:?}");
    }
}
