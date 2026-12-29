//! What one types into a node where it stands, and what stands in the file of the program then.

use egui::{Event, Key, Pos2, Vec2};

use super::button;
use super::wires::{Desk, with};

const PROGRAM: &str = "\
(defop halb [(x Float)] -> Float (* x 0.125))

(let [a (halb 0.5) ; nah
      b 0.25]
  (+ a (tan 0.75) (cos _) b))";

impl Desk {
    /// Clicks twice on this word of the graph.
    fn opens(&mut self, word: &str) {
        let at = self.table.word(word).center();
        self.table.clicks_twice(at);
    }
}

/// Two clicks on a value give a field with it, in which one types another one, also another node. It stands in the file with
/// Enter, or once one presses something else, and one step back takes it out again.
#[test]
fn one_types_a_value() {
    for (word, typed, that, this) in [
        ("0.75", "1.5", "tan 0.75", "tan 1.5"),
        ("0.75", "(sin b)", "tan 0.75", "tan (sin b)"),
        ("0.5", " 2 ", "halb 0.5", "halb 2"),
        // A node that is itself a value, and one in a definition.
        ("0.25", "0.3", "b 0.25", "b 0.3"),
        ("0.125", "0.2", "x 0.125", "x 0.2"),
    ] {
        for is_entered in [true, false] {
            let mut desk = Desk::new("a value", PROGRAM);
            desk.opens(word);
            desk.types(typed);
            assert_eq!(desk.text(), PROGRAM);
            match is_entered {
                true => desk.presses(Key::Enter),
                false => desk.table.clicks(desk.beside()),
            }
            desk.table.settles();
            assert_eq!(desk.text(), with(PROGRAM, that, this));
            desk.takes_back();
            assert_eq!(desk.text(), PROGRAM);
        }
    }
}

/// An open input gets what one types over its hole, and one that one leaves empty has a hole again.
#[test]
fn one_types_at_an_open_input() {
    let mut desk = Desk::new("a hole", PROGRAM);
    let at = desk.end("cos", Some(0)) + Vec2::new(0.0, 9.0);
    desk.table.clicks_twice(at);
    desk.types("a");
    desk.presses(Key::Enter);
    desk.table.settles();
    let text = with(PROGRAM, "cos _", "cos a");
    assert_eq!(desk.text(), text);
    desk.opens("0.75");
    desk.presses(Key::Delete);
    desk.presses(Key::Enter);
    desk.table.settles();
    assert_eq!(desk.text(), with(&text, "0.75", "_"));
}

/// The same with a number, and one step back opens the input again.
#[test]
fn a_number_at_an_open_input_goes_back() {
    let mut desk = Desk::new("a number", PROGRAM);
    let at = desk.end("cos", Some(0)) + Vec2::new(0.0, 9.0);
    desk.table.clicks_twice(at);
    desk.types("0.3");
    desk.presses(Key::Enter);
    desk.table.settles();
    assert_eq!(desk.text(), with(PROGRAM, "cos _", "cos 0.3"));
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
}

/// Where the computer comes late, two clicks can come at once with what ends the typing before them: they do nothing, as
/// the graph is still that of the text before.
#[test]
fn a_field_opens_only_in_the_graph_of_the_text() {
    let program = "(+ 1.0 2.0 3.0 4.0)";
    let mut desk = Desk::new("late", program);
    desk.opens("1.0");
    desk.types("1.23456");
    (0..60).for_each(|_| desk.table.frame(Vec::new()));
    let at = desk.table.word("4.0").center();
    let clicks = [true, false, true, false].map(|pressed| button(at, pressed));
    desk.table
        .frame([vec![Event::PointerMoved(at)], clicks.to_vec()].concat());
    desk.table.settles();
    let text = with(program, "1.0", "1.23456");
    assert_eq!(desk.text(), text);
    desk.types("9");
    desk.presses(Key::Enter);
    assert_eq!(desk.text(), text);
}

/// What is no expression is red, and nothing is written: with Enter one types on, with Escape all stays as it was.
#[test]
fn what_is_no_value_is_not_written() {
    let mut desk = Desk::new("no value", PROGRAM);
    desk.opens("0.75");
    for typed in ["(sin", "1 2"] {
        desk.types(typed);
        assert_eq!(desk.table.reds, [typed]);
        desk.presses(Key::Enter);
        assert_eq!(desk.text(), PROGRAM);
        // All of it is marked again, and one types over it.
        desk.table.frame(Vec::new());
    }
    desk.types("1.5");
    assert!(desk.table.reds.is_empty());
    desk.presses(Key::Escape);
    desk.table.settles();
    assert_eq!(desk.text(), PROGRAM);
    assert!(desk.table.shows("0.75"));
}

/// Two clicks on the name of a node, or on the head of a definition, give a field for another one, which counts wherever
/// the program reads it.
#[test]
fn one_types_a_name() {
    let mut desk = Desk::new("a name", PROGRAM);
    desk.opens("a");
    desk.types("nah");
    desk.presses(Key::Enter);
    desk.table.settles();
    let text = with(&with(PROGRAM, "[a ", "[nah "), "+ a", "+ nah");
    assert_eq!(desk.text(), text);
    // Something else has this one already.
    desk.opens("nah");
    desk.types("b");
    desk.presses(Key::Enter);
    assert_eq!(desk.text(), text);
    let says = "something else has this name";
    assert!(desk.table.shows(says));
    // Once another one is taken the line no longer says so.
    desk.table.frame(Vec::new());
    desk.types("fern");
    desk.presses(Key::Enter);
    desk.table.settles();
    assert_eq!(
        desk.text(),
        text.replace("nah ", "fern ")
            .replace("nah)", "fern)")
            .replace("+ nah", "+ fern")
            .replace("; fern", "; nah")
    );
    assert!(!desk.table.shows(says));
    desk.takes_back();
    assert_eq!(desk.text(), text);
    desk.opens("defop halb");
    desk.types("teil");
    desk.presses(Key::Enter);
    desk.table.settles();
    assert_eq!(desk.text(), text.replace("halb", "teil"));
    desk.takes_back();
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
}

/// The name of a region is typed where it stands, and not at the lower edge, which can be far below.
#[test]
fn the_name_of_a_region_is_typed_at_its_place() {
    let mut desk = Desk::new(
        "a region",
        "(let [viele (for-each [x (range 3)] (sin (cos (float x))))] viele)",
    );
    let before = desk.table.word("viele");
    desk.opens("viele");
    desk.types("alle");
    let field = desk.table.word("alle");
    assert!(
        (field.center().y - before.center().y).abs() < 12.0,
        "{field} {before}"
    );
}

/// What stands in several lines has no room in a field, and the line below says so.
#[test]
fn several_lines_are_typed_in_the_text() {
    let program = "(let [a \"eins\nzwei\"] a)";
    let mut desk = Desk::new("lines", program);
    desk.opens("\"eins zwei\"");
    desk.types("1");
    desk.presses(Key::Enter);
    assert_eq!(desk.text(), program);
    assert!(
        desk.table
            .shows("this stands in several lines: it is typed in the text")
    );
}

/// Beside values and names two clicks do what they did: on the ground of a region they open the list.
#[test]
fn the_ground_still_opens_the_list() {
    let mut desk = Desk::new("the ground", PROGRAM);
    let main = desk.table.node("main");
    desk.table
        .clicks_twice(Pos2::new(main.left() + 12.0, main.bottom() - 12.0));
    assert!(desk.table.sheet.is_offering());
}
