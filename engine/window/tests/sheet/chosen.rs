//! What one chooses in the graph with the mouse, and what goes with the keys and the buttons then.

use egui::{Event, Key, Modifiers, Pos2, Rect, Vec2};
use fugator_window::text::Marked;

use super::wires::{Desk, with};
use super::{Table, button, is_near};

const PROGRAM: &str = "\
(defop weich [(x Float)] -> Float (sqrt x))

(let [a (sin 0.5)
      b (cos a)
      c (tan b)]
  (+ (weich a) (floor c)))";

impl Table {
    fn holds(&mut self, modifiers: Modifiers) {
        self.frame(vec![Event::ModifiersChanged(modifiers)]);
    }

    /// Clicks on this word, with others that are chosen already.
    fn chooses(&mut self, words: &[&str]) {
        for (k, word) in words.iter().enumerate() {
            let at = self.word(word).center();
            self.holds(if k > 0 {
                Modifiers::SHIFT
            } else {
                Modifiers::NONE
            });
            self.clicks(at);
        }
        self.holds(Modifiers::NONE);
    }

    /// Draws a frame around these places.
    fn frames(&mut self, places: &[Rect]) {
        let all = places.iter().fold(Rect::NOTHING, |all, of| all.union(*of));
        let all = all.expand(6.0);
        self.holds(Modifiers::SHIFT);
        self.drags(all.min, all.max);
        self.settles();
        self.holds(Modifiers::NONE);
    }
}

/// With Shift one more is chosen, or one fewer, and a click without it chooses one alone. The line below says how many.
#[test]
fn one_chooses_several() {
    let mut desk = Desk::new("choose", PROGRAM);
    desk.table.chooses(&["cos", "tan"]);
    assert!(desk.table.shows("2 nodes: b, c"), "{:?}", desk.table.words);
    desk.table.holds(Modifiers::SHIFT);
    let (cos, beside) = (desk.table.word("cos").center(), desk.beside());
    desk.table.clicks(beside);
    assert!(desk.table.shows("2 nodes: b, c"));
    desk.table.clicks(cos);
    assert!(desk.table.shows("(tan b)") && !desk.table.shows("nodes:"));
    desk.table.holds(Modifiers::NONE);
    desk.table.chooses(&["cos", "tan", "sin"]);
    assert!(desk.table.shows("3 nodes: b, c, a"));
    desk.table.clicks(cos);
    assert!(desk.table.shows("(cos a)") && !desk.table.shows("nodes:"));
    let lit = desk.table.lit;
    desk.presses(Key::Escape);
    assert!(desk.table.lit < lit && !desk.table.shows("(cos a)"));
    assert_eq!(desk.text(), PROGRAM);
}

/// A node that is lit only because the cursor of the text stands in it is not among those that one chooses.
#[test]
fn a_click_leaves_where_one_only_points() {
    let mut desk = Desk::new("pointed", PROGRAM);
    let piece = PROGRAM.find("(sin").unwrap();
    desk.table.sheet.points_at(Marked {
        file: desk.file.to_str().unwrap().to_string(),
        text: PROGRAM.to_string(),
        piece: piece..piece,
    });
    desk.table.settles();
    assert!(desk.table.shows("(sin 0.5)"), "{:?}", desk.table.words);
    let cos = desk.table.word("cos").center();
    desk.table.holds(Modifiers::SHIFT);
    desk.table.clicks(cos);
    desk.table.holds(Modifiers::NONE);
    assert!(desk.table.shows("(cos a)") && !desk.table.shows("nodes:"));
    desk.presses(Key::Delete);
    assert!(desk.text().contains("(sin 0.5)") && !desk.text().contains("(cos a)"));
}

/// A frame chooses what it touches in the region in which it begins, and leaves what was chosen before.
#[test]
fn a_frame_chooses_what_it_touches() {
    let mut desk = Desk::new("frame", PROGRAM);
    let [cos, tan] = ["cos", "tan"].map(|of| desk.table.node(of));
    desk.table.frames(&[cos, tan]);
    assert!(desk.table.shows("2 nodes: b, c"), "{:?}", desk.table.words);
    desk.table.holds(Modifiers::SHIFT);
    let sin = desk.table.word("sin").center();
    desk.table.clicks(sin);
    assert!(desk.table.shows("3 nodes: b, c, a"));
    // Escape gives the frame back.
    let at = desk.table.node("main").right_bottom() - Vec2::splat(6.0);
    desk.table.frame(vec![Event::PointerMoved(at)]);
    desk.table.frame(vec![button(at, true)]);
    desk.table
        .frame(vec![Event::PointerMoved(at - Vec2::splat(200.0))]);
    desk.presses(Key::Escape);
    desk.table
        .frame(vec![button(at - Vec2::splat(200.0), false)]);
    desk.table.settles();
    assert!(
        desk.table.shows("3 nodes: b, c, a"),
        "{:?}",
        desk.table.words
    );
    // Beside `main` and the definition it takes what lies on the sheet.
    let all = desk
        .table
        .node("main")
        .union(desk.table.word("defop weich"));
    desk.table.holds(Modifiers::NONE);
    let beside = desk.beside();
    desk.table.clicks(beside);
    desk.table.frames(&[all]);
    assert!(desk.table.shows("(defop weich"), "{:?}", desk.table.words);
}

/// What is chosen goes with a key or the button, a hole stays where it was read, and one step back brings all of it back.
#[test]
fn what_is_chosen_goes() {
    let mut desk = Desk::new("goes", PROGRAM);
    let main = desk.table.node("main");
    desk.table.chooses(&["cos"]);
    desk.presses(Key::Delete);
    let one = with(
        &with(PROGRAM, "      b (cos a)\n", ""),
        "(tan b)",
        "(tan _)",
    );
    assert_eq!(desk.text(), one);
    assert!(desk.table.sheet.place_of("cos").is_none());
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
    assert!(is_near(desk.table.node("main"), main));

    desk.table.chooses(&["cos", "tan"]);
    let delete = desk.table.word("delete").center();
    desk.table.clicks(delete);
    let both = with(PROGRAM, "\n      b (cos a)\n      c (tan b)", "");
    let both = with(&both, "(floor c)", "(floor _)");
    assert_eq!(desk.text(), both);
    // One can go on with the graph of it before anything performs.
    desk.table.chooses(&["floor"]);
    desk.presses(Key::Backspace);
    assert_eq!(desk.text(), with(&both, "(floor _)", "_"));
    desk.takes_back();
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
}

/// With the other key or button what came in goes on to where the node was read.
#[test]
fn what_comes_in_goes_on() {
    let mut desk = Desk::new("goes-on", PROGRAM);
    desk.table.chooses(&["cos"]);
    desk.table.presses(Modifiers::COMMAND, Key::Delete);
    let one = with(
        &with(PROGRAM, "      b (cos a)\n", ""),
        "(tan b)",
        "(tan a)",
    );
    assert_eq!(desk.text(), one);
    desk.takes_back();
    desk.table.chooses(&["cos", "tan"]);
    let take_out = desk.table.word("take out").center();
    desk.table.clicks(take_out);
    let both = with(PROGRAM, "\n      b (cos a)\n      c (tan b)", "");
    assert_eq!(desk.text(), with(&both, "(floor c)", "(floor a)"));
}

/// A definition goes only when nothing reads it any more, and the line below says why it stays.
#[test]
fn a_definition_that_is_read_stays() {
    let mut desk = Desk::new("read", PROGRAM);
    desk.table.chooses(&["defop weich"]);
    assert!(desk.table.shows("(defop weich"), "{:?}", desk.table.words);
    desk.presses(Key::Delete);
    assert_eq!(desk.text(), PROGRAM);
    assert!(
        desk.table.shows("still reads it: weich"),
        "{:?}",
        desk.table.words
    );
}

/// The keys count only over the graph.
#[test]
fn beside_the_graph_nothing_goes() {
    let mut desk = Desk::new("beside", PROGRAM);
    desk.table.chooses(&["cos"]);
    desk.table
        .frame(vec![Event::PointerMoved(Pos2::new(-10.0, -10.0))]);
    desk.presses(Key::Delete);
    assert_eq!(desk.text(), PROGRAM);
}

/// Several go as far as the one whose head one takes, and the others stay.
#[test]
fn several_go_together() {
    let mut desk = Desk::new("together", PROGRAM);
    let places = |desk: &Desk| ["sin", "cos", "tan", "floor"].map(|of| desk.table.node(of));
    let before = places(&desk);
    desk.table.chooses(&["cos", "tan"]);
    let by = Vec2::new(300.0, 10.0);
    desk.table.puts("tan", by);
    let after = places(&desk);
    let goes = [Vec2::ZERO, by, by, Vec2::ZERO];
    for ((before, after), by) in before.into_iter().zip(after).zip(goes) {
        assert!(is_near(before.translate(by), after), "{before} {after}");
    }
    assert!(desk.table.shows("2 nodes: b, c"));
    desk.takes_back();
    let again = places(&desk);
    assert!(
        before
            .into_iter()
            .zip(again)
            .all(|(was, is)| is_near(was, is))
    );
}
