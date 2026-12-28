//! What a hand does in an open score: the text says it, and nothing else than what one has moved.

use egui::{CursorIcon, Event, Key, Modifiers, Pos2, Vec2};
use fugator::graph::slide::Part;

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
    ] {
        let mut desk = Desk::open("part-goes", SCORE);
        let before = desk.part(part);
        let text = desk.slides(part, Vec2::new(24.0, 0.0));
        let (was, is) = other(SCORE, &text);
        assert!(was != is && text.contains(stays), "{part:?}: {was} {is}");
        assert!(was.lines().count() == 1, "{part:?}: {was} {is}");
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
    desk.table.settles();
    let text = desk.text();
    assert_eq!(text.matches("(Key ").count(), 4, "{text}");
    let new = desk.part(Part::Key(0, 2));
    assert!(new.distance(between) < 5.0, "{new} {between}");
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
    let clip = desk.part(Part::Clip(1, 0));
    desk.table.clicks_twice(clip + Vec2::new(60.0, 0.0));
    assert!(!desk.table.sheet.is_offering());
    assert_eq!(desk.text(), SCORE);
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
