//! What a hand does in an open score: the text says it, and nothing else than what one has moved.

use std::time::Duration;

use egui::{CursorIcon, Event, Key, Modifiers, Pos2, Vec2};
use fugator::graph::slide::Part;
use fugator::play::{Head, Seen};

use super::button;
use super::wires::Desk;

const NAME: &str = "Timeline stueck";

/// Keys with values, Clips and all that stands beside the tracks, each written in its own way.
const SCORE: &str = "\
(Timeline stueck
  (Track wind
    (Key 0:00 0.0) ; still
    (Key 0:40 1.0 :ease :in)
    (Key 2:00 0.5))
  (Track film (Clip nacht 0:10 :until 0:30) (Clip tag 0:50 :until 1:20.5))
  (Loop 1:00 1:30)
  (Marker sturm 1:00))
(let [first (control level)] (sin first))";

impl Desk {
    /// A program whose score is open.
    fn open(name: &str, program: &str) -> Desk {
        let mut desk = Desk::new(name, program);
        let sign = desk.table.sheet.opener_of(NAME).expect("a sign");
        desk.table.clicks(sign);
        desk
    }

    fn part(&self, part: Part) -> Pos2 {
        self.table.sheet.part_of(NAME, part).expect("it is seen")
    }

    /// Moves a part by so many points, and gives the text that this makes.
    fn slides(&mut self, part: Part, by: Vec2) -> String {
        let from = self.part(part);
        self.draws(from, from + by);
        self.text()
    }

    /// The place of a time on the scale, where it is written.
    fn time(&self, written: &str) -> Pos2 {
        self.table.word(written).left_center()
    }

    /// Where a click puts a new track: before the scale.
    fn adds(&self) -> Pos2 {
        let name = self.part(Part::Track(0));
        Pos2::new(name.x, self.time("0:30").y)
    }

    /// Whether there is something that one can take back.
    fn has_done(&self) -> bool {
        self.table.shows("undo")
    }
}

/// The two texts, without what they have in common at both ends.
fn other(before: &str, after: &str) -> (String, String) {
    let same = |a: &mut dyn Iterator<Item = char>, b: &mut dyn Iterator<Item = char>| {
        a.zip(b).take_while(|(a, b)| a == b).count()
    };
    let front = same(&mut before.chars(), &mut after.chars());
    let least = before.chars().count().min(after.chars().count()) - front;
    let back = same(&mut before.chars().rev(), &mut after.chars().rev()).min(least);
    let between = |of: &str| {
        let count = of.chars().count();
        of.chars().skip(front).take(count - front - back).collect()
    };
    (between(before), between(after))
}

/// Each part goes with the hand, and only its own numbers become others. One gesture is one step back.
#[test]
fn a_part_goes_with_the_hand() {
    for (part, stays) in [
        (Part::Key(0, 1), "1.0 :ease :in"),
        (Part::Clip(1, 0), "(Clip nacht 0:"),
        (Part::ClipEnd(1, 1), "(Clip tag 0:50 :until 1:"),
        (Part::Loop(0), "(Loop 1:"),
        (Part::LoopBegin(0), " 1:30)"),
        (Part::LoopEnd(0), "(Loop 1:00 1:"),
        (Part::Marker(0), "(Marker sturm 1:"),
        (Part::ClipBegin(1, 1), " :until 1:20.5 :from 0:"),
        (Part::FadeIn(1, 1), "(Clip tag 0:50 :until 1:20.5 :fade-in "),
    ] {
        let mut desk = Desk::open("part-goes", SCORE);
        let before = desk.part(part);
        let text = desk.slides(part, Vec2::new(24.0, 0.0));
        let (was, is) = other(SCORE, &text);
        assert!(was != is && text.contains(stays), "{part:?}: {was} {is}");
        assert!(was.lines().count() <= 1, "{part:?}: {was} {is}");
        let now = desk.part(part);
        assert!(
            (now.x - before.x - 24.0).abs() < 4.0,
            "{part:?}: {before} {now}"
        );
        desk.table.presses(Modifiers::COMMAND, Key::Z);
        assert_eq!(desk.text(), SCORE);
        assert!(!desk.has_done());
    }
}

/// What a Clip has at its end goes to the left.
#[test]
fn a_clip_goes_out() {
    let mut desk = Desk::open("part-out", SCORE);
    let before = desk.part(Part::FadeOut(1, 1));
    let text = desk.slides(Part::FadeOut(1, 1), Vec2::new(-24.0, 0.0));
    let (was, is) = other(SCORE, &text);
    assert!(was.is_empty() && is.starts_with(" :fade-out "), "{is}");
    let now = desk.part(Part::FadeOut(1, 1));
    assert!((now.x - before.x + 24.0).abs() < 4.0, "{before} {now}");
    // Back at the edge there is no word for it.
    let text = desk.slides(Part::FadeOut(1, 1), Vec2::new(60.0, 0.0));
    assert_eq!(text, SCORE);
}

/// Up and down is the value of a Key, and its time stays where the hand does.
#[test]
fn a_key_gets_another_value() {
    let mut desk = Desk::open("part-key", SCORE);
    let text = desk.slides(Part::Key(0, 1), Vec2::new(0.0, 8.0));
    let (was, is) = other(SCORE, &text);
    assert!(was == "1.0" && is.starts_with("0."), "{was} {is}");
    // A hand that shakes on its way along the scale changes no value.
    let value = |text: &str| {
        text.lines()
            .nth(3)
            .unwrap()
            .split(' ')
            .nth(6)
            .map(str::to_string)
    };
    let along = desk.slides(Part::Key(0, 1), Vec2::new(30.0, 3.0));
    assert!(along != text && value(&along) == value(&text), "{along}");
    // A Key stays between those beside it, however far the hand goes.
    let text = desk.slides(Part::Key(0, 1), Vec2::new(-400.0, 0.0));
    assert!(text.contains("(Key 0:00 0."), "{text}");
}

/// While one holds a part, the text stays as it is; with the key it goes back, and what one has let go where it was is no
/// step to take back.
#[test]
fn one_can_think_again_while_one_holds_a_part() {
    let mut desk = Desk::open("part-again", SCORE);
    let from = desk.part(Part::Key(0, 1));
    let to = from + Vec2::new(60.0, 0.0);
    desk.table.frame(vec![Event::PointerMoved(from)]);
    assert_eq!(desk.table.cursor, CursorIcon::Grab);
    let lit = desk.table.lit;
    desk.table.frame(vec![button(from, true)]);
    desk.table.frame(vec![Event::PointerMoved(to)]);
    desk.table.frame(Vec::new());
    assert_eq!(
        (desk.table.cursor, desk.text()),
        (CursorIcon::Grabbing, SCORE.to_string())
    );
    assert!(desk.table.lit > lit);
    // It says where it would stand.
    assert!(desk.table.shows("0:5"), "{:?}", desk.table.words);
    desk.table.presses(Modifiers::NONE, Key::Escape);
    desk.table.frame(vec![button(to, false)]);
    desk.table.settles();
    assert_eq!(desk.text(), SCORE);
    desk.table.drags(from, from + Vec2::new(0.0, 0.4));
    desk.table.settles();
    assert_eq!(desk.text(), SCORE);
    assert!(!desk.has_done());
}

/// Two clicks on a track put a Key there, which is chosen then, and the key takes it out again.
#[test]
fn a_key_comes_with_two_clicks() {
    let mut desk = Desk::open("part-new", SCORE);
    let (a, b) = (desk.part(Part::Key(0, 1)), desk.part(Part::Key(0, 2)));
    let between = a + (b - a) / 2.0;
    desk.table.clicks_twice(between);
    // As the window does, it asks in each frame what is chosen.
    let mut choice = None;
    loop {
        choice = desk.table.sheet.choice().or(choice);
        if desk.table.sheet.is_ready() {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
        desk.table.frame(Vec::new());
    }
    desk.table.settles();
    let text = desk.text();
    assert_eq!(text.matches("(Key ").count(), 4, "{text}");
    let new = desk.part(Part::Key(0, 2));
    assert!(new.distance(between) < 5.0, "{new} {between}");
    // The text is to show it, and not where the whole begins.
    let Some((Some(marked), true)) = choice else {
        panic!("{choice:?}");
    };
    assert!(marked.text[marked.piece].starts_with("(Key 1:"));
    // The line below says what stands there.
    assert!(
        desk.table.shows("line 5:  (Key 1:"),
        "{:?}",
        desk.table.words
    );
    desk.table.frame(vec![Event::PointerMoved(between)]);
    desk.table.presses(Modifiers::NONE, Key::Delete);
    assert_eq!(desk.text(), SCORE);
    // Nothing is chosen now, so nothing goes.
    desk.table.presses(Modifiers::NONE, Key::Delete);
    assert_eq!(desk.text(), SCORE);
    // No list opens over a score, also where nothing can come to stand.
    let between_rows = desk.part(Part::Track(0)) + Vec2::new(200.0, 31.5);
    desk.table.clicks_twice(between_rows);
    assert!(!desk.table.sheet.is_offering());
    assert_eq!(desk.text(), SCORE);
}

/// Two clicks on a track of Clips put one there, of the source of the one before it, and on the scale a marker. Each is
/// chosen then.
#[test]
fn a_clip_and_a_marker_come_with_two_clicks() {
    let mut desk = Desk::open("part-new-clip", SCORE);
    let free = desk.part(Part::Clip(1, 0)) + Vec2::new(60.0, 0.0);
    desk.table.clicks_twice(free);
    desk.table.settles();
    let text = desk.text();
    let (was, is) = other(SCORE, &text);
    assert!(was.is_empty() && is.contains("nacht 0:33)"), "{is}");
    assert!((desk.part(Part::ClipBegin(1, 1)).x - free.x).abs() < 5.0);
    assert!(!desk.table.sheet.is_offering());
    desk.table.frame(vec![Event::PointerMoved(free)]);
    desk.table.presses(Modifiers::NONE, Key::Delete);
    assert_eq!(desk.text(), SCORE);
    let scale = desk.time("0:30");
    desk.table.clicks_twice(scale);
    desk.table.settles();
    let (was, is) = other(SCORE, &desk.text());
    assert!(was.is_empty(), "{was}");
    assert!(is.contains("Marker marker-1 0:30)"), "{is}");
    assert!((desk.part(Part::Marker(1)).x - scale.x).abs() < 5.0);
    desk.table.presses(Modifiers::NONE, Key::Delete);
    assert_eq!(desk.text(), SCORE);
}

/// Where one Clip ends and the next one begins each has its own corner, and what goes on until the next one comes makes room
/// for another one.
#[test]
fn clips_lie_side_by_side() {
    let clips = "(Clip nacht 0:10 :until 0:30) (Clip tag 0:50 :until 1:20.5)";
    let program = SCORE.replace(clips, "(Clip nacht 0:10) (Clip tag 0:50)");
    let mut desk = Desk::open("part-beside", &program);
    let text = desk.slides(Part::FadeOut(1, 0), Vec2::new(-24.0, 0.0));
    let (was, is) = other(&program, &text);
    assert!(was.is_empty() && is.starts_with(" :fade-out "), "{is}");
    assert!(text.contains("(Clip nacht 0:10 :fade-out"), "{text}");
    // Chosen is how it goes, so the key takes that out and not the Clip.
    desk.table.presses(Modifiers::NONE, Key::Delete);
    assert_eq!(desk.text(), program);
    let text = desk.slides(Part::FadeIn(1, 1), Vec2::new(24.0, 0.0));
    assert!(text.contains("(Clip tag 0:50 :fade-in"), "{text}");
    desk.table.presses(Modifiers::COMMAND, Key::Z);
    assert_eq!(desk.text(), program);
    let middle = desk.part(Part::Clip(1, 0));
    desk.table.clicks_twice(middle);
    desk.table.settles();
    let (was, is) = other(&program, &desk.text());
    assert!(was.is_empty() && is.contains("nacht 0:30)"), "{is}");
    // A click on a corner where nothing comes slowly yet chooses the Clip.
    let corner = desk.part(Part::FadeIn(1, 1));
    desk.table.clicks(corner);
    desk.table.presses(Modifiers::NONE, Key::Delete);
    assert_eq!(desk.text(), program);
}

/// Where a Clip with an end of its own lies two clicks put none, and the line below says so. A marker that the program reads
/// stays, too.
#[test]
fn what_cannot_be_is_said() {
    let program = format!("{SCORE}\n(if (passed? stueck.sturm (playhead stueck)) 1.0 2.0)");
    let mut desk = Desk::open("part-why", &program);
    let clip = desk.part(Part::Clip(1, 0));
    desk.table.clicks_twice(clip);
    desk.table.settles();
    assert!(
        desk.table.shows("an end of its own"),
        "{:?}",
        desk.table.words
    );
    let marker = desk.part(Part::Marker(0));
    desk.table.clicks(marker);
    desk.table.presses(Modifiers::NONE, Key::Delete);
    assert!(desk.table.shows("stueck.sturm"), "{:?}", desk.table.words);
    assert_eq!(desk.text(), program);
}

/// Along the scale one draws a loop, which ends where another one stands. With the key there is none, and neither where one
/// is already: from there one moves nothing.
#[test]
fn a_loop_is_drawn_on_the_scale() {
    let mut desk = Desk::open("part-new-loop", SCORE);
    let (from, to) = (desk.time("0:30"), desk.time("1:30"));
    desk.table.frame(vec![Event::PointerMoved(from)]);
    assert_eq!(desk.table.cursor, CursorIcon::Crosshair);
    desk.table.frame(vec![button(from, true)]);
    desk.table.frame(vec![Event::PointerMoved(to)]);
    desk.table.frame(Vec::new());
    assert!(desk.table.shows(" to 1:00"), "{:?}", desk.table.words);
    assert_eq!(desk.text(), SCORE);
    desk.table.presses(Modifiers::NONE, Key::Escape);
    desk.table.frame(vec![button(to, false)]);
    desk.table.settles();
    assert_eq!(desk.text(), SCORE);
    desk.draws(from, to);
    let (was, is) = other(SCORE, &desk.text());
    assert!(was.is_empty() && is.contains("Loop 0:30 1:00)"), "{is}");
    desk.table.presses(Modifiers::COMMAND, Key::Z);
    assert_eq!(desk.text(), SCORE);
    let inside = desk.time("1:00") + Vec2::new(20.0, 0.0);
    desk.draws(inside, inside + Vec2::new(200.0, 0.0));
    assert_eq!(desk.text(), SCORE);
    assert!(!desk.has_done());
}

/// A click on the sign before the scale puts a track there, a click on its name chooses it, and the key takes it away.
#[test]
fn a_track_comes_and_goes() {
    let mut desk = Desk::open("part-new-track", SCORE);
    let adds = desk.adds();
    desk.table.frame(vec![Event::PointerMoved(adds)]);
    assert_eq!(desk.table.cursor, CursorIcon::PointingHand);
    desk.table.clicks(adds);
    let (was, is) = other(SCORE, &desk.text());
    let track = "Track track-1 (Key 0:00 0.0))";
    assert!(was.is_empty() && is.contains(track), "{is}");
    desk.table.presses(Modifiers::NONE, Key::Delete);
    assert_eq!(desk.text(), SCORE);
    let name = desk.part(Part::Track(1));
    desk.table.clicks(name);
    assert!(desk.table.shows("(Track film "), "{:?}", desk.table.words);
    // No hand moves it.
    desk.draws(name, name + Vec2::new(0.0, -40.0));
    assert_eq!(desk.text(), SCORE);
    let name = desk.part(Part::Track(1));
    assert!(!desk.table.shows("delete"));
    desk.table.clicks(name);
    // The button does the same as the key, which a program with a `Keyboard` has for itself.
    desk.table.clicks(desk.table.word("delete").center());
    desk.table.settles();
    let text = desk.text();
    assert!(
        !text.contains("film") && text.contains("(Track wind"),
        "{text}"
    );
    desk.table.frame(vec![Event::PointerMoved(adds)]);
    desk.table.presses(Modifiers::COMMAND, Key::Z);
    assert_eq!(desk.text(), SCORE);
}

/// Two clicks on a Key change the way to it, and on the first one of a track the line below says why not.
#[test]
fn two_clicks_turn_the_way_to_a_key() {
    let mut desk = Desk::open("part-ease", SCORE);
    let key = desk.part(Part::Key(0, 2));
    for ease in [" :ease :in)", " :ease :out)", " :ease :in-out)", ")"] {
        desk.table.clicks_twice(key);
        desk.table.settles();
        let ought = SCORE.replace("2:00 0.5)", &format!("2:00 0.5{ease}"));
        assert_eq!(desk.text(), ought);
        // It is still the same one that is chosen.
        assert!(desk.table.shows("(Key 2:00"), "{:?}", desk.table.words);
    }
    let first = desk.part(Part::Key(0, 0));
    desk.table.clicks_twice(first);
    desk.table.settles();
    assert_eq!(desk.text(), SCORE);
    assert!(desk.table.shows("no way leads"), "{:?}", desk.table.words);
}

/// The last one of a track stays, and the line below says why.
#[test]
fn the_last_one_stays() {
    let program = SCORE.replace(" (Clip tag 0:50 :until 1:20.5)", "");
    let mut desk = Desk::open("part-last", &program);
    let clip = desk.part(Part::Clip(1, 0));
    desk.table.clicks(clip);
    desk.table.presses(Modifiers::NONE, Key::Delete);
    assert_eq!(desk.text(), program);
    assert!(desk.table.shows("the only one"), "{:?}", desk.table.words);
}

/// The part that one has moved stays chosen, and so does another one that stands behind it: a second gesture goes on
/// from there. With another text none is chosen.
#[test]
fn a_part_stays_chosen() {
    let mut desk = Desk::open("part-chosen", SCORE);
    desk.slides(Part::Clip(1, 1), Vec2::new(24.0, 0.0));
    assert!(desk.table.shows("(Clip tag "), "{:?}", desk.table.words);
    let text = desk.slides(Part::Clip(1, 1), Vec2::new(-24.0, 0.0));
    assert!(text.contains("(Clip tag 0:50 :until 1:20.5)"), "{text}");
    std::fs::write(&desk.file, SCORE.replace("0:50", "0:45")).unwrap();
    desk.performs();
    desk.table
        .frame(vec![Event::PointerMoved(desk.part(Part::Clip(1, 1)))]);
    desk.table.presses(Modifiers::NONE, Key::Delete);
    assert!(desk.text().contains("(Clip tag 0:45"));
}

/// Beside the parts the score is the ground on which one moves the sheet.
#[test]
fn a_free_place_moves_the_sheet() {
    let mut desk = Desk::open("part-ground", SCORE);
    let (a, b) = (desk.part(Part::Key(0, 1)), desk.part(Part::Key(0, 2)));
    let between = a + (b - a) / 2.0;
    desk.table.drags(between, between + Vec2::new(30.0, 20.0));
    desk.table.settles();
    assert_eq!(desk.text(), SCORE);
    let now = desk.part(Part::Key(0, 1));
    assert!(now.distance(a + Vec2::new(30.0, 20.0)) < 1.0, "{a} {now}");
}

/// Presses at this place, does something else, and only then moves the hand and lets go.
fn moves_after(desk: &mut Desk, from: Pos2, meanwhile: impl Fn(&mut Desk)) {
    desk.table.frame(vec![Event::PointerMoved(from)]);
    desk.table.frame(vec![button(from, true)]);
    meanwhile(desk);
    for k in 1..5 {
        let at = from + Vec2::new(10.0 * k as f32, 0.0);
        desk.table.frame(vec![Event::PointerMoved(at)]);
    }
    desk.table
        .frame(vec![button(from + Vec2::new(40.0, 0.0), false)]);
    desk.table.settles();
}

/// Whoever has pressed on a part moves none once the text is another one, whether its graph is there already or not: what
/// stands in the same place by now is something else.
#[test]
fn another_text_lets_go_of_a_part() {
    // So many nodes that the graph takes longer than a frame.
    let many: Vec<String> = (0..300).map(|k| format!("(sin {k}.0)")).collect();
    let long = format!("{SCORE}\n(+ {})", many.join(" "));
    let key = "(Key 0:20 0.25)\n    (Key 0:40";
    for (name, program) in [("part-other", SCORE), ("part-other-long", &long)] {
        for (k, other) in [
            program.replace("(Timeline", "; Für später, übrigens\n(Timeline"),
            program.replace("(Key 0:40", key),
        ]
        .iter()
        .enumerate()
        {
            for waits in [true, false] {
                let mut desk = Desk::open(&format!("{name}-{k}-{waits}"), program);
                let from = desk.part(Part::Key(0, 1));
                moves_after(&mut desk, from, |desk| {
                    std::fs::write(&desk.file, other).unwrap();
                    match waits {
                        true => desk.performs(),
                        false => desk.is_told(),
                    }
                });
                assert_eq!(&desk.text(), other, "{name} {waits}");
            }
        }
        // The same with one hand alone, which takes out what it has pressed on.
        let mut desk = Desk::open(&format!("{name}-out"), program);
        let from = desk.part(Part::Key(0, 1));
        desk.table.clicks(from);
        moves_after(&mut desk, from, |desk| {
            desk.table.taps(Modifiers::NONE, Key::Delete)
        });
        let without = "\n    (Key 0:40 1.0 :ease :in)";
        assert_eq!(desk.text(), program.replace(without, ""), "{name}");
    }
}

/// A marker at a time that no step reaches, as large as one sees the scale here.
fn with_a_marker() -> String {
    SCORE.replace("(Marker sturm 1:00)", "(Marker sturm 1:05.3)")
}

/// A part goes to the time of what stands near it, but with Shift in steps. The button turns that around, and stands there
/// only where there is a score.
#[test]
fn a_part_snaps_to_what_is_near() {
    let program = with_a_marker();
    let key = Part::Key(0, 1);
    let snapped = program.replace("(Key 0:40", "(Key 1:05.3");
    let mut desk = Desk::open("part-snaps", &program);
    let by = desk.part(Part::Marker(0)).x - desk.part(key).x + 3.0;
    let goes = |desk: &mut Desk, holds: Modifiers| {
        desk.table.frame(vec![Event::ModifiersChanged(holds)]);
        let text = desk.slides(key, Vec2::new(by, 0.0));
        let none = Event::ModifiersChanged(Modifiers::NONE);
        desk.table.frame(vec![none]);
        desk.table.presses(Modifiers::COMMAND, Key::Z);
        assert_eq!(desk.text(), program);
        text == snapped
    };
    assert!(goes(&mut desk, Modifiers::NONE));
    assert!(!goes(&mut desk, Modifiers::SHIFT));
    desk.table.clicks(desk.table.word("snap").center());
    assert!(!goes(&mut desk, Modifiers::NONE));
    assert!(goes(&mut desk, Modifiers::SHIFT));
    desk.table.clicks(desk.table.word("snap").center());
    assert!(goes(&mut desk, Modifiers::NONE));
    let sign = desk.table.sheet.opener_of(NAME).expect("a sign");
    desk.table.clicks(sign);
    assert!(!desk.table.shows("snap"));
}

/// What one puts in with two clicks, and a loop that one draws, begin where something else stands, too.
#[test]
fn what_is_new_snaps_to_what_is_near() {
    let program = with_a_marker();
    let mut desk = Desk::open("part-new-snaps", &program);
    let marker = desk.part(Part::Marker(0)).x;
    let row = desk.part(Part::Key(0, 1)).y;
    desk.table.clicks_twice(Pos2::new(marker + 3.0, row));
    desk.table.settles();
    assert!(desk.text().contains("(Key 1:05.3 "), "{}", desk.text());
    desk.table.presses(Modifiers::COMMAND, Key::Z);
    let scale = desk.time("0:30").y;
    let end = desk.part(Part::ClipEnd(1, 0)).x;
    let begin = desk.part(Part::ClipBegin(1, 0)).x;
    desk.draws(Pos2::new(begin + 3.0, scale), Pos2::new(end - 3.0, scale));
    let text = desk.text();
    assert!(text.contains("(Loop 0:10 0:30)"), "{text}");
}

/// A playhead that stands still is something that stands there, and one that runs is not.
#[test]
fn a_part_snaps_to_a_playhead_that_stands() {
    let mut desk = Desk::open("part-head", SCORE);
    let key = Part::Key(0, 1);
    let (from, to) = (desk.part(key), desk.part(Part::Clip(1, 1)).x);
    let second = (desk.part(Part::Key(0, 2)).x - desk.part(Part::Key(0, 0)).x) / 120.0;
    let time = 40.0 + f64::from((to - from.x) / second);
    let time = (time * 1000.0).round() / 1000.0 + 0.0004;
    let written = format!("(Key 1:0{:.4}", time - 60.0);
    let head = |time: f64| Seen {
        heads: vec![Head { at: 0, time }],
        ..Seen::default()
    };
    let by = Vec2::new(to - from.x + 2.0, 0.0);
    for (before, stands) in [(time, true), (time - 0.016, false)] {
        desk.table.sheet.runs(head(before));
        desk.table.sheet.runs(head(time));
        let text = desk.slides(key, by);
        assert_eq!(text.contains(&written), stands, "{written} in {text}");
        desk.table.presses(Modifiers::COMMAND, Key::Z);
        assert_eq!(desk.text(), SCORE);
    }
}
