//! The list from which one takes a new node, and where that lies and what stands in the file then. Which nodes there are
//! and which of them fit says `../../../src/graph/offers`.

use std::time::{Duration, Instant};

use egui::{Event, Key, Pos2, Rect, Vec2};
use fugator::Size;
use fugator::files::Watched;
use fugator::graph::offers::{Spot, names_of_the_library};
use fugator::graph::{End, of_text};
use fugator_window::texts::{of_a_node, plain};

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

    /// What fits there, as the engine says it of the text in the file.
    fn fits(&self, title: &str, spot: impl Fn(usize, usize) -> Spot) -> Vec<String> {
        let text = self.text();
        let graph = of_text(&text).unwrap();
        let is_called = |title: &str| graph.nodes.iter().position(|of| of.title == title);
        let spot = spot(is_called(title).unwrap(), is_called("main").unwrap());
        let size = Size::read("640x360").unwrap();
        let offers = graph.offers(&text, size, spot).unwrap();
        offers.into_iter().map(|of| of.name).collect()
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
    let fits = desk.fits("cos", |node, main| Spot::Behind(End::Output(node), main));
    assert_eq!(desk.offers(), fits);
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
    let fits = desk.fits("max", |node, _| Spot::Before(End::Input(node, 1)));
    assert_eq!(desk.offers(), fits);
    desk.takes("sqrt");
    assert_eq!(desk.text(), with(&text, "(max b _)", "(max b (sqrt _))"));
}

/// A name comes to a node for the wire that begins at it; what has to leave its place for that gets one, too. The field for
/// a name is that of neither.
#[test]
fn of_two_names_none_is_typed() {
    let program = "(let [a (sin 0.5)]\n  (+ a (floor (cos 0.25)) (tan 0.75)))";
    let mut desk = Desk::new("two names", program);
    let (from, to) = (desk.end("tan", None), desk.end("floor", Some(0)));
    desk.draws(from, to);
    let text = desk.text();
    assert!(text.contains("(floor tan1)"), "{text}");
    assert!(text.contains("cos1 (cos 0.25)"), "{text}");
    desk.types("neu");
    desk.presses(Key::Enter);
    assert_eq!(desk.text(), text);
}

/// On the ground of a region that has no body of its own no node can stand, and the window says so.
#[test]
fn a_region_of_regions_has_no_list() {
    let program = "(let [a (sin 0.5)]\n  (generate (px 8 8) (fn [q] (rgb a a (floor a)))))";
    let mut desk = Desk::new("a region of regions", program);
    let (outer, inner) = (desk.table.node("generate"), desk.table.node("fn"));
    let ground = Pos2::new(
        (outer.left() + inner.left()) / 2.0,
        (inner.top() + inner.bottom()) / 2.0,
    );
    desk.table.clicks_twice(ground);
    let begin = Instant::now();
    while desk.table.sheet.is_offering() {
        assert!(begin.elapsed() < Duration::from_secs(20), "a list");
        std::thread::sleep(Duration::from_millis(1));
        desk.table.frame(Vec::new());
    }
    assert_eq!(desk.text(), program);
}

/// Two clicks on a wire show what fits between, and what one takes goes into the wire. That is one gesture.
#[test]
fn a_new_node_goes_into_a_wire() {
    let mut desk = Desk::new("a node between", PROGRAM);
    let wire = desk.table.sheet.wire_of("+", 0).expect("a wire");
    desk.table.clicks_twice(wire);
    let fits = desk.fits("+", |node, _| Spot::Before(End::Input(node, 0)));
    assert_eq!(desk.offers(), fits);
    desk.takes("abs");
    assert_eq!(desk.text(), with(PROGRAM, "(+ a", "(+ (abs a)"));
    let node = desk.table.node("abs");
    assert!((node.center_top() - wire).length() < 2.0, "{node} {wire}");
    assert!(desk.table.node("abs").top() > desk.table.node("sin").bottom());
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
}

/// Where both nodes at the ends of a new wire have no name, only the new node goes where the list was opened: the old one
/// gets a name, too, but stays. The name of the new one can be typed over.
#[test]
fn only_the_new_node_goes_there() {
    let mut desk = Desk::new("a nested node", PROGRAM);
    let before = desk.boxes();
    let (from, at) = (desk.end("tan", None), desk.ground());
    desk.draws(from, at);
    desk.offers();
    desk.takes("max");
    let node = desk.table.node("max");
    assert!((node.center_top() - at).length() < 2.0, "{node} and {at}");
    let boxes = desk.boxes();
    let beside = boxes.iter().zip(&before);
    for (is, was) in beside {
        assert!((is.left() - was.left()).abs() < 2.0, "{boxes:?} {before:?}");
    }
    assert!(desk.text().contains("max1 (max tan1 _)"), "{}", desk.text());
    desk.types("hell");
    desk.presses(Key::Enter);
    assert!(desk.text().contains("hell (max tan1 _)"), "{}", desk.text());

    // The other way round it has no name at all.
    let program = "(let [a (sin 0.5)\n      b (max a _)]\n  (+ a b))";
    let mut desk = Desk::new("a node before", program);
    let (sin, max) = (desk.table.node("sin"), desk.table.node("max"));
    let (from, at) = (desk.end("max", Some(1)), desk.ground());
    desk.draws(from, at);
    desk.offers();
    desk.takes("sqrt");
    assert_eq!(desk.text(), with(program, "(max a _)", "(max a (sqrt _))"));
    let node = desk.table.node("sqrt");
    assert!((node.center_top() - at).length() < 2.0, "{node} and {at}");
    assert!(is_near(desk.table.node("sin"), sin) && is_near(desk.table.node("max"), max));
}

/// The same where neither end of the wire has a name, and what is in front of the new node goes with that one from then on.
/// What lies above stays where it was, and what lies below makes room, but goes nowhere else.
#[test]
fn a_new_node_goes_between_two_without_a_name() {
    let program = "(let [a (sin 0.5)]\n  (+ a (max (floor (cos a)) 0.5)))";
    for (title, input) in [("max", 0), ("+", 1), ("floor", 0)] {
        let mut desk = Desk::new("a nameless wire", program);
        let boxes = |desk: &Desk| ["sin", "cos", "floor", "max", "+"].map(|of| desk.table.node(of));
        let before = boxes(&desk);
        let wire = desk.table.sheet.wire_of(title, input).expect("a wire");
        desk.table.clicks_twice(wire);
        desk.offers();
        desk.takes("abs");
        let node = desk.table.node("abs");
        assert!((node.center_top() - wire).length() < 2.0, "{node} {wire}");
        let after = boxes(&desk);
        for (is, was) in after.iter().zip(&before) {
            assert!(!is.intersects(node), "{title}: {is} lies on {node}");
            let goes = is.min - was.min;
            let is_below = was.bottom() > wire.y;
            let is_right = goes.x.abs() < 2.0 && goes.y > -2.0 && (is_below || goes.y < 2.0);
            assert!(is_right, "{title}: {after:?} and {before:?}");
        }
        desk.takes_back();
        desk.table.settles();
        let after = boxes(&desk);
        let is_back = after
            .iter()
            .zip(&before)
            .all(|(is, was)| is_near(*is, *was));
        assert!(is_back, "{title}: {after:?} and {before:?}");
    }
}

/// Beside a node that is open, which takes more room than when it is closed, the new one lies where one wants it, too.
#[test]
fn a_new_node_lies_beside_an_open_one() {
    let program = "\
(let [first (states (Aus) ((Aus) (to (Standby) :after 2.0)))
      then (sin 0.5)]
  (list first then))";
    for by in [[70.0, -35.0], [30.0, 15.0], [-185.0, 40.0]] {
        let mut desk = Desk::new("beside an open one", program);
        let opener = desk.table.sheet.opener_of("states").expect("a sign");
        desk.table.clicks(opener);
        desk.table.settles();
        let at = desk.table.node("states").right_bottom() + Vec2::from(by);
        desk.table.clicks_twice(at);
        desk.offers();
        desk.takes("fbm");
        let node = desk.table.node("fbm");
        assert!((node.center_top() - at).length() < 2.0, "{node} and {at}");
    }
}

/// A wire through the edge of a region takes no node, and the line below says so; one in the region does.
#[test]
fn a_wire_through_an_edge_has_no_list() {
    let program = "(let [w (sin 0.5)]\n  (generate (px 8 8) (fn [q] (rgb w w (floor w)))))";
    let mut desk = Desk::new("a wire through an edge", program);
    let through = desk.table.sheet.wire_of("generate", 1).expect("a wire");
    desk.table.clicks_twice(through);
    assert!(!desk.table.sheet.is_offering());
    assert!(desk.table.shows("through an edge"));
    let inside = desk.table.sheet.wire_of("floor", 0).expect("a wire");
    desk.table.clicks_twice(inside);
    desk.offers();
    desk.takes("abs");
    assert_eq!(desk.text(), with(program, "(floor w)", "(floor (abs w))"));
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

/// Below the lines stands what the marked node does, with an example, and a word of that finds it, too. One that the
/// program defines says what stands above its definition, also where it has the name of another one.
#[test]
fn the_list_explains_a_node() {
    let mut desk = Desk::new("a list that explains", PROGRAM);
    desk.table.clicks_twice(desk.ground());
    desk.types("smooth");
    assert_eq!(desk.offers()[0], "smooth");
    let words = of_a_node("smooth").unwrap();
    for part in [&words.says, &words.more] {
        assert!(desk.table.shows(&plain(part)), "{part}");
    }
    // The longest word of what it says finds it.
    let word = words.says.split(|sign: char| !sign.is_alphabetic());
    let word = word.max_by_key(|of| of.len()).unwrap();
    let mut desk = Desk::new("a word that finds", PROGRAM);
    desk.table.clicks_twice(desk.ground());
    desk.types(word);
    let found = desk.offers();
    assert!(found.iter().any(|of| of == "smooth"), "{word}: {found:?}");
    assert!(found.len() < 20, "{word}: {found:?}");

    let text = format!("; Mein eigener Knoten\n(defop kreis [(x Float)] -> Float x)\n{PROGRAM}");
    let mut desk = Desk::new("a node of its own", &text);
    desk.table.clicks_twice(desk.ground());
    desk.types("kreis");
    assert_eq!(desk.offers()[0], "kreis");
    assert!(desk.table.shows("Mein eigener Knoten"));
}

/// A node of a module that the program does not use yet stands in the list, too. Who takes it gets the `use` with it, sees
/// it in the graph at once, and has both back with one key. What performs then is what the graph shows already.
#[test]
fn a_node_of_a_shelf_brings_its_module() {
    let folder = super::folder("a node of a shelf");
    let (file, shelf) = (folder.join("show.fuga"), folder.join("nodes"));
    std::fs::create_dir(&shelf).unwrap();
    std::fs::write(&file, PROGRAM).unwrap();
    let module =
        "(module fx.weich)\n; Macht es weich\n(defop weich [(x Float)] -> Float (* x 0.5))";
    std::fs::write(shelf.join("fx-weich.fuga"), module).unwrap();
    let mut desk = Desk::with_shelves(file.clone(), &[], std::slice::from_ref(&shelf));
    desk.table.clicks_twice(desk.ground());
    desk.types("weich");
    assert_eq!(desk.offers()[0], "weich");
    assert!(desk.table.shows("Macht es weich"));
    let before = desk.boxes();
    desk.presses(Key::Enter);
    desk.table.settles();
    let text = desk.text();
    assert!(
        text.starts_with("(use fx.weich)\n") && text.contains("(weich _)"),
        "{text}"
    );
    let there = desk.table.node("weich");
    assert!(
        desk.boxes()
            .iter()
            .zip(&before)
            .all(|(a, b)| is_near(*a, *b))
    );
    let (project, _) = Watched::gathered_with(&file, &[], &[shelf], None).unwrap();
    desk.table.performs(project);
    assert!(is_near(desk.table.node("weich"), there));
    // Its name can still be typed.
    desk.types("mild");
    desk.presses(Key::Enter);
    assert!(desk.text().contains("mild (weich _)"), "{}", desk.text());
    desk.takes_back();
    desk.takes_back();
    desk.table.settles();
    assert_eq!(desk.text(), PROGRAM);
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
    // Also with the node about which there is the most to say.
    let length = |name: &&str| of_a_node(name).map_or(0, |of| of.says.len() + of.more.len());
    let longest = names_of_the_library().max_by_key(length).unwrap();
    let mut desk = Desk::new("a list with a long word", PROGRAM);
    desk.table.clicks_twice(desk.ground());
    desk.types(longest);
    desk.offers();
    let long = desk.table.sheet.offer_of(longest).expect("a line");
    assert!(
        (long.top() - line.top()).abs() < 1.0,
        "{longest}: {long} {line}"
    );
}

/// A node, its words and a picture of nothing have no list.
#[test]
fn a_node_has_no_list() {
    let mut desk = Desk::new("no list", PROGRAM);
    desk.table.clicks_twice(desk.table.node("sin").center());
    assert!(!desk.table.sheet.is_offering());
}
