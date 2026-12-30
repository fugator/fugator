//! Nodes that one puts into a definition in the graph, and a call that one dissolves, and what stands in the file of the
//! program then. That the program gives the same afterwards says `../../../tests/grouped.rs`.

use egui::{Event, Key, Modifiers, Vec2};

use super::wires::{Desk, with};

const PROGRAM: &str = "\
(defop halb [(x Float)] -> Float (* x 0.5))
(let [a (sin 0.5)
      b (cos a)
      c (tan b)]
  (+ a (halb c)))";

/// With a key several nodes become a definition. A call of it lies where the last of them lay, with a field in which one
/// types the name, which the definition gets with it. One step back each takes that and the definition back.
#[test]
fn nodes_become_a_definition() {
    let mut desk = Desk::new("group", PROGRAM);
    let (tan, sin) = (desk.table.node("tan"), desk.table.node("sin"));
    let at = desk.beside();
    desk.takes_all(&["cos", "tan"]);
    desk.table.frame(vec![Event::PointerMoved(at)]);
    desk.table.presses(Modifiers::COMMAND, Key::G);
    desk.table.settles();
    let grouped = "\
(defop halb [(x Float)] -> Float (* x 0.5))
(defop group1 [(a Float)] -> Float
  (let [b (cos a)
        c (tan b)]
    c))

(let [a (sin 0.5)
      c (group1 a)]
  (+ a (halb c)))";
    assert_eq!(desk.text(), grouped);
    let call = desk.table.node("group1");
    assert!(
        (call.center_top() - tan.center_top()).length() < 60.0,
        "{call:?} {tan:?}"
    );
    // What has a name already stays where one sees it.
    assert!((desk.table.node("sin").min - sin.min).length() < 5.0);
    desk.types("weich");
    desk.table.presses(Modifiers::NONE, Key::Enter);
    desk.table.settles();
    assert_eq!(desk.text(), grouped.replace("group1", "weich"));
    assert!(desk.table.node("weich").width() > 0.0);
    desk.takes_back();
    assert_eq!(desk.text(), grouped);
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
}

/// Another key writes what a definition does in place of its call. The definition stays.
#[test]
fn a_call_becomes_what_it_does() {
    let mut desk = Desk::new("dissolve", PROGRAM);
    let at = desk.beside();
    desk.takes_all(&["halb"]);
    desk.table.frame(vec![Event::PointerMoved(at)]);
    desk.table
        .presses(Modifiers::COMMAND | Modifiers::SHIFT, Key::G);
    desk.table.settles();
    assert_eq!(desk.text(), with(PROGRAM, "(halb c)", "(* c 0.5)"));
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
}

/// The buttons do the same, and each is there only where it can do something.
#[test]
fn the_buttons_group_too() {
    let mut desk = Desk::new("group with buttons", PROGRAM);
    desk.takes_all(&["defop halb"]);
    assert!(!desk.table.shows("group") && !desk.table.shows("dissolve"));
    let beside = desk.beside();
    desk.table.clicks(beside);
    desk.takes_all(&["tan"]);
    assert!(!desk.table.shows("dissolve"));
    let group = desk.table.word("group").center();
    desk.table.clicks(group);
    desk.table.settles();
    desk.table.presses(Modifiers::NONE, Key::Escape);
    let grouped = desk.text();
    assert!(
        grouped.contains("(defop group1 [(b Float)] -> Float (tan b))"),
        "{grouped}"
    );
    assert!(grouped.contains("c (group1 b)]"), "{grouped}");
    let call = desk.table.node("group1").left_top() + Vec2::splat(5.0);
    desk.table.clicks(call);
    let dissolve = desk.table.word("dissolve").center();
    desk.table.clicks(dissolve);
    desk.table.settles();
    assert_eq!(desk.text(), grouped.replace("(group1 b)]", "(tan b)]"));
}

/// Where no definition can hold what is chosen, nothing is written, and the line below says why.
#[test]
fn what_gives_two_values_stays() {
    let mut desk = Desk::new("two values", PROGRAM);
    desk.takes_all(&["sin", "tan"]);
    let group = desk.table.word("group").center();
    desk.table.clicks(group);
    assert_eq!(desk.text(), PROGRAM);
    assert!(desk.table.shows("the selection has several results: a, c"));
}
