//! `Pen`: what the mouse draws on the picture of a window comes in (SRC-05, SRC-26 to SRC-32, SRC-35).

use fugator::pen::{Drawn, Mouse};
use fugator::play::script_line;
use fugator::touch::Place;

use super::*;

/// The vertices of all the pieces so far: where they lie, how hard the pen presses and how wide their stroke is; and
/// whether a tablet is there.
const CANVAS: &str = "(let [here (for-each [e (port stift pen)] (match e ((Committed s) s)))
      all  (append (prev all (list PenStroke)) here)]
  [(if (ok? stift) 1.0 0.0) (float (count all))
   (fold 0.0 all (fn [n s] (fold (+ n s.width) (points s.curve) (fn [n p] (+ n p.pos.x (* 7.0 p.pos.y) p.pressure)))))])";

/// The middle of this picture is (0, 0) of the world, its upper edge 1.
const SIZE: [u32; 2] = [1920, 1080];

fn place(at: [f64; 2]) -> Place {
    Place { at, size: SIZE }
}

/// Performs a program in a window: with each of these ticks the mouse does this.
fn drawn(text: &str, ticks: usize, drawn: Vec<(usize, Drawn)>) -> Vec<Told> {
    let mouse = Mouse::default();
    let of = project(text).with_mouse(Some(mouse.clone()));
    let mut drawn = drawn.into_iter().peekable();
    let told = performed_as(&of, ticks, Vec::new(), |told| {
        if let Told::Tick { number, .. } = told {
            while let Some((_, of)) = drawn.next_if(|(at, _)| at == number) {
                assert!(mouse.draws(of));
            }
        }
    });
    assert!(!mouse.draws(Drawn::Up), "it is over");
    let refused = told.iter().any(|of| matches!(of, Told::Refused { .. }));
    assert!(!refused, "{told:?}");
    told
}

/// The value of the last tick.
fn last(told: &[Told]) -> &str {
    let mut shown = told.iter().rev().filter_map(|of| match of {
        Told::Tick { shown, .. } => shown.value.as_deref(),
        _ => None,
    });
    shown.next().unwrap()
}

/// Each piece that the `Pen` of this name delivers: the number of its stroke, and its vertices as they are written.
fn pieces<'t>(told: &'t [Told], pen: &str) -> Vec<(&'t str, Vec<&'t str>)> {
    let before = format!("{pen} pen (Committed (PenStroke :id (StrokeId ");
    let lines = heard(told)
        .into_iter()
        .filter_map(|line| line.strip_prefix(&before));
    let pieces = lines.map(|line| {
        let (number, rest) = line.split_once(") :curve (curve [").unwrap();
        let vertices = rest.strip_suffix("]) :width 0.008))").unwrap();
        let vertices = vertices.split("(PenSample :pos (vec2 ").skip(1);
        let vertices = vertices.map(|of| {
            let (at, how) = of.split_once(')').unwrap();
            assert_eq!(how.trim_end(), " :pressure 0.5 :tilt (vec2 0.0 0.0))");
            at
        });
        (number, vertices.collect())
    });
    pieces.collect()
}

/// ZS-10: the recording gives the same evening.
fn is_as_recorded(text: &str, told: &[Told], ticks: usize) {
    let lines = told.iter().filter_map(|of| match of {
        Told::Heard { at, line, .. } => Some(script_line(*at, line)? + "\n"),
        _ => None,
    });
    let recorded = project(&format!("{text}\n{}", lines.collect::<String>()));
    let rehearsal = Rehearsal {
        ticks,
        size: Size::Unknown,
        limit: None,
    };
    let rehearsed = rehearse(&recorded, rehearsal, None, in_short, None).unwrap();
    let rehearsed = rehearsed.ticks.last().unwrap();
    assert_eq!(rehearsed.value.as_deref(), Some(last(told)));
}

/// A mouse that goes to the right from tick 2 on, by 30 texels of the picture in each tick, and lets go in the last.
fn to_the_right(last: usize) -> Vec<(usize, Drawn)> {
    let at = |k: usize| place([960.0 + 30.0 * (k - 2) as f64, 540.0]);
    let mut all = vec![(2, Drawn::Down(at(2)))];
    all.extend((3..last).map(|k| (k, Drawn::Moves(at(k)))));
    all.push((last, Drawn::Up));
    all
}

/// SRC-05, SRC-30, SRC-31: a stroke comes in pieces while the mouse draws, all of one `StrokeId`, and each begins where
/// the one before ends. No tablet is there meanwhile (SRC-35).
#[test]
fn a_stroke_comes_in_pieces() {
    let text = format!("(Pen stift)\n{CANVAS}");
    let told = drawn(&text, 40, to_the_right(30));
    assert!(matches!(states(&told)[..], [State::Gone(_)]), "{told:?}");
    assert_eq!(heard(&told)[0], "stift :gone");
    let pieces = pieces(&told, "stift");
    assert!(pieces.len() > 2, "{pieces:?}");
    assert!(pieces.iter().all(|of| of.0 == pieces[0].0), "{pieces:?}");
    assert_eq!(pieces[0].1[0], "0.0 0.0");
    for pair in pieces.windows(2) {
        assert_eq!(pair[0].1.last(), pair[1].1.first());
    }
    // A straight way is one piece of a curve: two ends, and a handle at each.
    assert!(pieces.iter().all(|of| of.1.len() == 4), "{pieces:?}");
    is_as_recorded(&text, &told, 40);
}

/// A click is a point (DRAW-75), and the next stroke has another `StrokeId`. What the mouse does with no stroke begun is
/// none.
#[test]
fn each_stroke_has_an_id_of_its_own() {
    let text = format!("(Pen stift)\n{CANVAS}");
    let up = |k| (k, Drawn::Up);
    let all = vec![
        (1, Drawn::Moves(place([5.0, 5.0]))),
        up(1),
        (2, Drawn::Down(place([960.0, 0.0]))),
        // It stays where it is.
        (2, Drawn::Moves(place([960.0, 0.0]))),
        up(2),
        (3, Drawn::Down(place([1500.0, 540.0]))),
        (3, Drawn::Moves(place([1500.0, 810.0]))),
        up(3),
        // Of one that never ended comes what there is of it.
        (4, Drawn::Down(place([960.0, 1080.0]))),
        (4, Drawn::Down(place([960.0, 0.0]))),
    ];
    let told = drawn(&text, 12, all);
    let pieces = pieces(&told, "stift");
    assert_eq!(pieces.len(), 3, "{pieces:?}");
    assert_eq!(pieces[0].1, ["0.0 1.0"; 4]);
    assert_eq!((pieces[1].1[0], pieces[1].1[3]), ("1.0 0.0", "1.0 -0.5"));
    assert_eq!(pieces[2].1, ["0.0 -1.0"; 4]);
    assert!(pieces[0].0 != pieces[1].0 && pieces[1].0 != pieces[2].0);
    is_as_recorded(&text, &told, 12);
}

/// SRC-32: each `Pen` hears the mouse, also one that names a tablet.
#[test]
fn each_pen_gets_the_strokes() {
    let text = format!("(Pen stift)\n(Pen huion :device \"Huion\")\n{CANVAS}");
    let told = drawn(&text, 20, to_the_right(6));
    let [one, other] = ["stift", "huion"].map(|pen| pieces(&told, pen));
    assert!(!one.is_empty());
    assert_eq!(one, other);
}

/// The stroke goes on, with its id, where the program says something else of its `Pen` meanwhile (SRC-05).
#[test]
fn a_stroke_outlives_a_swap() {
    let text = |options: &str| format!("(Pen stift {options})\n{CANVAS}");
    let mouse = Mouse::default();
    let of = project(&text("")).with_mouse(Some(mouse.clone()));
    let after = Changed::Version {
        project: Ok(project(&text(":fit (FitCurve :tolerance 0.01)"))),
        confirm: false,
    };
    let at = |k: usize| place([10.0 * k as f64, 540.0]);
    let (mut k, mut left) = (0, None);
    let told = performed_as(&of, 24, vec![after], |told| match told {
        Told::Swapped { .. } => left = Some(12),
        Told::Tick { .. } => {
            k += 1;
            mouse.draws(match (k, left) {
                (1, _) => Drawn::Down(at(k)),
                (_, Some(0)) => Drawn::Up,
                _ => Drawn::Moves(at(k)),
            });
            left = left.map(|left: usize| left.saturating_sub(1));
        }
        _ => {}
    });
    let swapped = |of: &Told| matches!(of, Told::Swapped { .. });
    let swap = told.iter().position(swapped).unwrap();
    assert!(!self::pieces(&told[swap..], "stift").is_empty(), "{told:?}");
    let pieces = pieces(&told, "stift");
    assert!(pieces.iter().all(|of| of.0 == pieces[0].0), "{pieces:?}");
    for pair in pieces.windows(2) {
        assert_eq!(pair[0].1.last(), pair[1].1.first());
    }
}

/// DRAW-74: a place that is nowhere is no point of a stroke.
#[test]
fn a_place_that_is_nowhere_does_not_count() {
    let text = format!("(Pen stift)\n{CANVAS}");
    let mut all = to_the_right(10);
    let whole = drawn(&text, 20, all.clone());
    all.insert(3, (4, Drawn::Moves(place([1e300, f64::NAN]))));
    let told = drawn(&text, 20, all);
    assert_eq!(last(&told), last(&whole));
}

/// SRC-27: `:fit` says how far the curve may lie from the points, so that a corner stays one or is cut.
#[test]
fn the_curve_is_as_near_as_the_program_says() {
    let count = |options: &str| {
        let text = format!("(Pen stift {options})\n{CANVAS}");
        let corner = [
            [0.0, 0.0],
            [400.0, 10.0],
            [800.0, 0.0],
            [810.0, 400.0],
            [800.0, 800.0],
        ];
        let mut all = vec![(2, Drawn::Down(place(corner[0])))];
        all.extend(corner[1..].iter().map(|&at| (2, Drawn::Moves(place(at)))));
        all.push((2, Drawn::Up));
        let told = drawn(&text, 8, all);
        pieces(&told, "stift")
            .iter()
            .map(|of| of.1.len())
            .sum::<usize>()
    };
    let near = count("");
    assert_eq!(count(":fit (FitCurve :tolerance 0.001)"), near);
    assert!(count(":fit (FitCurve :tolerance 2.0)") < near);
}

/// What is no number there is told, and the strokes come as without `:fit`.
#[test]
fn a_tolerance_that_is_not_read_is_told() {
    let says = |of: &str| {
        let text = format!("(Pen stift :fit (FitCurve :tolerance {of}))\n{CANVAS}");
        let told = drawn(&text, 3, Vec::new());
        match states(&told)[..] {
            [State::Gone(why)] => why.contains(":tolerance"),
            _ => panic!("{told:?}"),
        }
    };
    assert_eq!(["2.0", "2", "(/ 4.0 2.0)"].map(says), [false, false, true]);
}

/// Without a window there is no mouse, and it says so.
#[test]
fn without_a_window_nothing_draws() {
    let text = format!("(Pen stift)\n{CANVAS}");
    let told = performed(&text, 3, Vec::new(), |_| {});
    let [State::Gone(why)] = states(&told)[..] else {
        panic!("{told:?}");
    };
    assert!(why.contains("in a window"), "{why}");
    assert_eq!(heard(&told), ["stift :gone"]);
}
