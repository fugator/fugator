//! What stands beside the nodes of what they give, and what the hand sees of it that rests on one of them. What the values
//! are is said by the test, as the engine would say it.

use std::ops::Range;

use egui::{Event, Pos2};
use fugator::Value;
use fugator::glance::{Glance, Looked};
use fugator::play::Seen;

use super::{PROGRAM, Table, is_near};

fn looked(at: Range<usize>, gives: f32) -> Looked {
    Looked {
        at,
        places: 1,
        more: false,
        gives: Some(Glance::Value(Value::Float(gives))),
        range: None,
        lacks: None,
        rests: None,
        came: None,
    }
}

/// Each of these expressions of the program gives this number.
fn seen(of: &[(&str, f32)]) -> Seen {
    let looked = of.iter().map(|(text, gives)| {
        let at = PROGRAM.find(text).expect("it is there");
        looked(at..at + text.len(), *gives)
    });
    Seen {
        values: looked.collect(),
        ..Seen::default()
    }
}

const TWO: [(&str, f32); 2] = [("(sin first)", 0.4794), ("(tan 0.5)", 0.5463)];

fn table() -> Table {
    let mut table = Table::new(PROGRAM);
    table.sheet.runs(seen(&TWO));
    table.frame(Vec::new());
    table
}

/// The value stands below its own node, and takes no place from any.
#[test]
fn a_value_stands_at_its_node() {
    let before = Table::new(PROGRAM);
    let table = table();
    for (title, value) in [("sin", "0.4794"), ("tan", "0.5463")] {
        assert!(!before.shows(value));
        let [node, word] = [table.node(title), table.word(value)];
        assert!(is_near(node, before.node(title)));
        assert!(word.top() > node.bottom() - 4.0, "{word:?} {node:?}");
        assert!(word.top() < node.bottom() + 12.0, "{word:?} {node:?}");
        assert!(word.left() < node.right(), "{word:?} {node:?}");
    }
}

/// The button hides all of them, and then nobody asks the engine for any; a second click brings them back.
#[test]
fn the_button_hides_them() {
    let mut table = table();
    let button = table.word("values").center();
    assert!(table.sheet.watches());
    table.clicks(button);
    assert!(!table.sheet.watches() && !table.shows("0.4794"));
    table.clicks(button);
    assert!(table.sheet.watches() && table.shows("0.4794"));
}

/// A sheet that nobody sees asks for nothing.
#[test]
fn nobody_watches_what_is_not_seen() {
    assert!(!fugator_window::sheet::Sheet::default().watches());
    let mut table = table();
    table.sheet.hides();
    assert!(!table.sheet.watches());
}

/// More of a value is seen once the hand has rested on its node for a while, and no longer once it goes on; before that the
/// window wakes by itself.
#[test]
fn more_is_seen_where_the_hand_rests() {
    let mut table = Table::new(PROGRAM);
    let exact = 0.479_425_55_f32;
    table.sheet.runs(seen(&[("(sin first)", exact)]));
    let more = format!("{exact:?}");
    let node = table.node("sin").center();
    table.frame(vec![Event::PointerMoved(node)]);
    assert!(!table.shows(&more));
    assert!(
        table.waits < std::time::Duration::from_millis(400),
        "{:?}",
        table.waits
    );
    let mut frames = 0;
    while !table.shows(&more) {
        table.frame(Vec::new());
        frames += 1;
        assert!(frames < 100);
    }
    assert!(frames > 3, "{frames}");
    // It lies beside the node.
    assert!(!table.word(&more).intersects(table.node("sin")));
    table.frame(vec![Event::PointerMoved(Pos2::new(5.0, 400.0))]);
    assert!(!table.shows(&more));
    // Also a node that is held says no more than its word.
    table.frame(vec![Event::PointerMoved(node)]);
    table.frame(vec![super::button(node, true)]);
    table.frame(vec![Event::PointerMoved(node + egui::Vec2::splat(30.0))]);
    (0..60).for_each(|_| table.frame(Vec::new()));
    assert!(!table.shows(&more));
}

/// What was seen of one text says nothing of another: until something comes of the new one, no word stands there.
#[test]
fn another_text_has_other_values() {
    let mut table = table();
    let moved = PROGRAM.replace("0.5)))", "0.25)))");
    table.has(&format!("; one line more\n{moved}"));
    assert!(!table.shows("0.4794") && !table.shows("0.5463"));
}
