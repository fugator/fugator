//! The list from which one takes a new node, and where that lies and what stands in the file then. Which nodes there are
//! and which of them fit says `../../../src/graph/offers`.

use std::time::{Duration, Instant};

use egui::{Event, Key, Pos2, Rect, Vec2};

use super::wires::{Desk, with};
use super::{button, is_near};

const PROGRAM: &str = "\
(let [a (sin 0.5) ; nah
      b (cos 0.25)]
  (+ a (tan 0.75)))";

impl Desk {
    /// Waits until it is known what fits, and gives it.
    fn offers(&mut self) -> Vec<String> {
        let begin = Instant::now();
        assert!(self.table.sheet.is_offering(), "no list");
        while self.table.sheet.offers().is_none() {
            assert!(self.table.sheet.is_offering(), "the list has gone");
            assert!(begin.elapsed() < Duration::from_secs(20), "no offers");
            std::thread::sleep(Duration::from_millis(1));
            self.table.frame(Vec::new());
        }
        self.table.frame(Vec::new());
        let offers = self.table.sheet.offers().unwrap();
        offers.into_iter().map(str::to_string).collect()
    }

    /// Takes the first node that is there when one types this.
    fn takes(&mut self, typed: &str) {
        self.types(typed);
        self.presses(Key::Enter);
        assert!(!self.table.sheet.is_offering());
    }

    /// A place on the ground of `main` beside its nodes.
    fn ground(&self) -> Pos2 {
        let main = self.table.node("main");
        Pos2::new(main.left() + 12.0, main.bottom() - 12.0)
    }

    fn boxes(&self) -> Vec<Rect> {
        ["sin", "cos", "+", "tan"]
            .map(|of| self.table.node(of))
            .to_vec()
    }
}

/// Two clicks on free ground open the list with all there is. What one takes lies there and is read by nobody, and nothing
/// else goes anywhere. Its name can be typed at once.
#[test]
fn a_new_node_lies_where_one_wants_it() {
    let mut desk = Desk::new("a new node", PROGRAM);
    let (at, before) = (desk.ground(), desk.boxes());
    desk.table.clicks_twice(at);
    let all = desk.offers();
    assert!(
        ["fbm", "sin", "generate"]
            .iter()
            .all(|of| all.iter().any(|name| name == of))
    );
    // As long as one types nothing they stand in the order of their topics, also `/`.
    assert_eq!(all[..4], ["+", "-", "*", "/"]);
    desk.takes("fbm");
    let text = with(PROGRAM, "(cos 0.25)", "(cos 0.25)\n      fbm1 (fbm _)");
    assert_eq!(desk.text(), text);
    let node = desk.table.node("fbm");
    assert!((node.center_top() - at).length() < 2.0, "{node} and {at}");
    let beside = desk.boxes().into_iter().zip(&before);
    assert!(
        beside.into_iter().all(|(is, was)| is_near(is, *was)),
        "{:?} and {before:?}",
        desk.boxes()
    );
    desk.types("rauschen");
    desk.presses(Key::Enter);
    assert_eq!(desk.text(), with(&text, "fbm1", "rauschen"));
    desk.takes_back();
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
    desk.table.settles();
    let after = desk.boxes().into_iter().zip(&before);
    assert!(after.into_iter().all(|(is, was)| is_near(is, *was)));
}

/// A new wire that one lets go of over free ground leads to a new node, of those only that take what it carries. The other
/// way round it is a node that gives what is wanted.
#[test]
fn a_loose_wire_leads_to_a_new_node() {
    let mut desk = Desk::new("a node behind", PROGRAM);
    let (from, at) = (desk.end("cos", None), desk.ground());
    desk.draws(from, at);
    let fits = desk.offers();
    assert!(fits.iter().any(|of| of == "max"));
    assert!(!fits.iter().any(|of| of == "upper"), "{fits:?}");
    // One can take it with the mouse, too.
    desk.types("max");
    let line = desk.table.sheet.offer_of("max").expect("a line").center();
    desk.table.clicks(line);
    let text = with(PROGRAM, "(cos 0.25)", "(cos 0.25)\n      max1 (max b _)");
    assert_eq!(desk.text(), text);
    let node = desk.table.node("max");
    assert!((node.center_top() - at).length() < 2.0, "{node} and {at}");
    desk.presses(Key::Escape);

    let (hole, at) = (desk.end("max", Some(1)), desk.ground());
    desk.draws(hole, at + Vec2::new(0.0, -4.0));
    let fits = desk.offers();
    assert!(!fits.iter().any(|of| of == "upper"), "{fits:?}");
    desk.takes("sqrt");
    assert_eq!(desk.text(), with(&text, "(max b _)", "(max b (sqrt _))"));
}

/// Two clicks on a wire show what fits between, and what one takes goes into the wire. That is one gesture.
#[test]
fn a_new_node_goes_into_a_wire() {
    let mut desk = Desk::new("a node between", PROGRAM);
    let wire = desk.table.sheet.wire_of("+", 0).expect("a wire");
    desk.table.clicks_twice(wire);
    let fits = desk.offers();
    assert!(fits.iter().any(|of| of == "abs"));
    assert!(!fits.iter().any(|of| of == "upper"), "{fits:?}");
    desk.takes("abs");
    assert_eq!(desk.text(), with(PROGRAM, "(+ a", "(+ (abs a)"));
    assert!(desk.table.node("abs").top() > desk.table.node("sin").bottom());
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
}

/// Escape and a click beside the list close it, and so does another text of the program. The arrows go through its lines.
#[test]
fn the_list_closes() {
    let mut desk = Desk::new("a list", PROGRAM);
    let at = desk.ground();
    desk.table.clicks_twice(at);
    desk.offers();
    desk.presses(Key::Escape);
    assert!(!desk.table.sheet.is_offering());

    desk.table.clicks_twice(at);
    desk.offers();
    let beside = desk.table.sheet.place().unwrap().right_top() + Vec2::new(-8.0, 8.0);
    desk.table.frame(vec![Event::PointerMoved(beside)]);
    desk.table.frame(vec![button(beside, true)]);
    desk.table.frame(vec![button(beside, false)]);
    assert!(!desk.table.sheet.is_offering());

    desk.table.clicks_twice(at);
    desk.offers();
    desk.table.has("(+ 1.0 2.0)");
    assert!(!desk.table.sheet.is_offering());
    assert_eq!(desk.text(), PROGRAM);

    let mut desk = Desk::new("lines of a list", PROGRAM);
    desk.table.clicks_twice(at);
    desk.types("sin");
    let found = desk.offers();
    assert_eq!(found[0], "sin");
    desk.presses(Key::ArrowDown);
    desk.presses(Key::Enter);
    assert!(
        desk.text().contains(&format!("({}", found[1])),
        "{}",
        desk.text()
    );
}

/// What one types stays where it is while the lines below it become fewer. At first the topic stands over the first line.
#[test]
fn the_list_stays_in_its_place() {
    let mut desk = Desk::new("a list that stays", PROGRAM);
    desk.table.clicks_twice(desk.ground());
    let first = desk.offers()[0].clone();
    let first = desk.table.sheet.offer_of(&first).expect("a line");
    desk.types("fbm");
    let line = desk.table.sheet.offer_of("fbm").expect("a line");
    assert!((line.bottom() - first.top()).abs() < 1.0, "{line} {first}");
}

/// A node, its words and a picture of nothing have no list.
#[test]
fn a_node_has_no_list() {
    let mut desk = Desk::new("no list", PROGRAM);
    desk.table.clicks_twice(desk.table.node("sin").center());
    assert!(!desk.table.sheet.is_offering());
}
