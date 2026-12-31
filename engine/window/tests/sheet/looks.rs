//! What stands beside the nodes of what they give, and what the hand sees of it that rests on one of them. What the values
//! are is said by the test, as the engine would say it.

use std::ops::Range;

use egui::{Event, Pos2};
use fugator::Value;
use fugator::glance::{Glance, Looked};
use fugator::play::Seen;
use fugator_window::sheet::{Over, Sheet};

#[path = "../../../tests/shared/asks.rs"]
mod asks;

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
    assert_eq!(table.sheet.watches(), Over::Values);
    table.clicks(button);
    assert_eq!(table.sheet.watches(), Over::Nothing);
    assert!(!table.shows("0.4794"));
    table.clicks(button);
    assert_eq!(table.sheet.watches(), Over::Values);
    assert!(table.shows("0.4794"));
}

/// A sheet that nobody sees asks for nothing.
#[test]
fn nobody_watches_what_is_not_seen() {
    assert_eq!(Sheet::default().watches(), Over::Nothing);
    let mut table = table();
    table.sheet.hides();
    assert_eq!(table.sheet.watches(), Over::Nothing);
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

/// The program with a list that is long and one that is short, and what it is said to cost.
const COUNTS: &str =
    "(defop heavy [(n Float)] -> Float (fold n (range 3000) (fn [a i] (sin (+ a 0.1)))))
(let [n (+ (prev n 0.0) 1.0)
      many (for-each [x (range 30000)] (* n (float x)))
      long (heavy n)
      short (cos n)]
  (+ long short (float (count many))))";

fn costs() -> Seen {
    let mut host = asks::Asks::from_to(0, asks::TICKS);
    let outcome = fugator::play::play(&fugator::Program::new(COUNTS), None, &mut host);
    assert!(
        matches!(outcome, fugator::Outcome::Values { .. }),
        "{outcome:?}"
    );
    Seen {
        costs: host.told.pop().expect("a tick"),
        ..Seen::default()
    }
}

/// The button "times" shows instead what each node costs, and only then someone asks for it: how long it takes at its
/// output, how many bytes go on from it where they are many, and what the whole tick takes. More is seen where the hand rests.
#[test]
fn a_node_says_what_it_costs() {
    let mut table = Table::new(COUNTS);
    table.sheet.runs(costs());
    table.frame(Vec::new());
    let says = |table: &Table, part: &str| {
        let mut all = table.words.iter();
        all.any(|of| of.0.contains(part))
    };
    assert!(!says(&table, "ms") && !says(&table, "120 kB"));
    let button = table.word("times").center();
    table.clicks(button);
    assert_eq!(table.sheet.watches(), Over::Times);
    table.sheet.runs(costs());
    table.frame(Vec::new());
    assert!(
        says(&table, "of 16.7 ms") && says(&table, "· 120 kB"),
        "{:?}",
        table.words
    );
    let node = table.node("heavy").center();
    table.frame(vec![Event::PointerMoved(node)]);
    for _ in 0..60 {
        table.frame(Vec::new());
    }
    assert!(
        says(&table, "itself and what it calls") && says(&table, "processor"),
        "{:?}",
        table.words
    );
    table.clicks(button);
    assert_eq!(table.sheet.watches(), Over::Nothing);
    assert!(!says(&table, "of 16.7 ms"));
}
