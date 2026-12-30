//! What one copies in the graph and puts in again, and what stands in the file of the program then. What a copy reads says
//! `../../../tests/clip.rs`.

use std::path::Path;

use egui::{Event, Key, Modifiers, Pos2, Rect, Vec2};

use super::wires::{Desk, with};
use super::{folder, is_near};

const PROGRAM: &str = "\
(defop halb [(x Float)] -> Float (* x 0.5))
(let [a (sin 0.5)
      b (cos a)]
  (+ b (halb (tan 0.75))))";

impl Desk {
    /// Chooses these nodes.
    pub fn takes_all(&mut self, titles: &[&str]) {
        for (k, title) in titles.iter().enumerate() {
            let at = self.table.node(title).left_top() + Vec2::splat(5.0);
            let shift = Modifiers {
                shift: k > 0,
                ..Modifiers::NONE
            };
            self.table.frame(vec![Event::ModifiersChanged(shift)]);
            self.table.clicks(at);
            self.table
                .frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
        }
    }

    /// The hand is there and presses a key of the clipboard.
    fn clips(&mut self, at: Pos2, event: Event) {
        self.table.frame(vec![Event::PointerMoved(at)]);
        self.table.frame(vec![event]);
        self.table.settles();
    }

    /// What stands in the clipboard.
    fn clipboard(&self) -> String {
        self.table.clipboard.clone()
    }

    /// Puts in there what one has copied last.
    fn puts_in(&mut self, at: Pos2) {
        let text = self.clipboard();
        self.clips(at, Event::Paste(text));
    }

    fn free(&self) -> Pos2 {
        self.table.node("main").left_bottom() + Vec2::new(90.0, -14.0)
    }
}

/// One copies several nodes and puts them in near the hand: they lie to each other as they did, are joined to each other
/// and chosen, so that one can take them somewhere else at once, and nothing else goes anywhere. One step back takes them
/// all out.
#[test]
fn copies_come_near_the_hand() {
    let mut desk = Desk::new("copies", PROGRAM);
    let at = desk.beside();
    desk.takes_all(&["sin", "cos"]);
    desk.clips(at, Event::Copy);
    assert_eq!(desk.clipboard(), "a (sin 0.5)\nb (cos a)");
    assert_eq!(desk.text(), PROGRAM);
    let titles = ["sin", "cos", "tan", "+"];
    let before = titles.map(|of| desk.table.node(of));
    let at = desk.free();
    desk.puts_in(at);
    let once = with(
        PROGRAM,
        "b (cos a)]",
        "b (cos a)\n      a2 (sin 0.5)\n      b2 (cos a2)]",
    );
    assert_eq!(desk.text(), once);
    let after = titles.map(|of| desk.table.node(of));
    assert!(before.iter().zip(&after).all(|(a, b)| is_near(*a, *b)));
    assert!(
        desk.table.shows("2 nodes: a2, b2"),
        "{:?}",
        desk.table.words
    );
    let copies = ["a2", "b2"].map(|name| desk.table.word(name));
    let nodes = ["a", "b"].map(|name| desk.table.word(name));
    let far = |of: [Rect; 2]| of[1].min - of[0].min;
    assert!((far(copies) - far(nodes)).length() < 3.0, "{copies:?}");
    assert!((copies[0].min - at).length() < 260.0, "{copies:?} and {at}");
    // Again, and they do not lie over the ones before.
    desk.puts_in(at);
    let twice = with(&once, "a2)]", "a2)\n      a3 (sin 0.5)\n      b3 (cos a3)]");
    assert_eq!(desk.text(), twice);
    let [first, second] = ["a2", "a3"].map(|name| desk.table.word(name));
    assert!(!first.expand(4.0).intersects(second));
    desk.takes_back();
    assert_eq!(desk.text(), once);
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
}

/// In another region a wire that came from outside leaves a hole where its name is not seen. A node can go out, too, and
/// come in somewhere else.
#[test]
fn a_copy_goes_into_another_region() {
    let mut desk = Desk::new("another region", PROGRAM);
    desk.takes_all(&["cos"]);
    let beside = desk.beside();
    desk.clips(beside, Event::Cut);
    assert_eq!(desk.clipboard(), "(cos a)");
    let gone = "(+ _ (halb (tan 0.75))))";
    let at = desk.table.node("defop halb").left_bottom() + Vec2::new(20.0, -12.0);
    desk.puts_in(at);
    let text = desk.text();
    assert!(text.ends_with(gone), "{text}");
    assert!(
        text.starts_with("(defop halb [(x Float)] -> Float (let [b (cos _)] (* x 0.5)))"),
        "{text}"
    );
    desk.takes_back();
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
}

/// With one key a copy lies beside what it was copied from, also one of a node without a name and one of a definition.
#[test]
fn a_key_puts_a_copy_beside() {
    let mut desk = Desk::new("beside it", PROGRAM);
    desk.takes_all(&["tan"]);
    let was = desk.table.node("tan");
    let at = desk.beside();
    desk.table.frame(vec![Event::PointerMoved(at)]);
    desk.table.presses(Modifiers::COMMAND, Key::D);
    desk.table.settles();
    let once = with(PROGRAM, "(cos a)]", "(cos a)\n      tan1 (tan 0.75)]");
    assert_eq!(desk.text(), once);
    let copy = desk.table.word("tan1");
    assert!(copy.left() > was.right() && copy.left() < was.right() + 200.0);
    desk.takes_back();
    desk.takes_all(&["defop halb"]);
    desk.table.frame(vec![Event::PointerMoved(at)]);
    desk.table.presses(Modifiers::COMMAND, Key::D);
    desk.table.settles();
    let text = desk.text();
    assert!(text.contains("(defop halb2 [(x Float)]"), "{text}");
    assert!(desk.table.node("defop halb2").width() > 0.0);
}

/// A definition and a declaration go into the file in which the one lies that was copied, or into that of the nearest one
/// where one puts them in: they need no body.
#[test]
fn a_definition_goes_into_its_file() {
    let folder = folder("copied definition");
    let write = |name: &str, text: &str| {
        let file = folder.join(name);
        std::fs::write(&file, text).unwrap();
        file
    };
    let read = |of: &Path| std::fs::read_to_string(of).unwrap();
    let show = "(module show)\n(use farben :as f)\n(f/hell (sin 0.5))\n";
    let farben = "(module farben)\n(defop hell [(x Float)] -> Float (sqrt x))\n";
    let files = [write("show.fuga", show), write("farben.fuga", farben)];
    let mut desk = Desk::of(files[0].clone(), &files[1..]);
    desk.takes_all(&["defop hell"]);
    desk.clips(desk.beside(), Event::Copy);
    desk.table.presses(Modifiers::COMMAND, Key::D);
    desk.table.settles();
    let once = format!("{farben}\n(defop hell2 [(x Float)] -> Float (sqrt x))\n");
    assert_eq!(files.each_ref().map(|of| read(of)), [show, &once]);
    let below = desk.table.node("defop hell2").center_bottom() + Vec2::new(0.0, 6.0);
    desk.puts_in(below);
    let twice = read(&files[1]);
    assert_eq!(read(&files[0]), show);
    assert!(
        twice.starts_with(&once) && twice.contains("(defop hell3 "),
        "{twice}"
    );
    // A program that has no body at all.
    let only = "(Control pegel :range [0 1])\n(defop hell [(x Float)] -> Float (sqrt x))\n";
    let mut desk = Desk::new("only definitions", only);
    desk.takes_all(&["defop hell"]);
    let copy = desk.table.word("copy").center();
    desk.table.clicks(copy);
    let paste = desk.table.word("paste").center();
    desk.table.clicks(paste);
    desk.table.settles();
    let text = desk.text();
    assert!(
        text.starts_with(only) && text.contains("(defop hell2 "),
        "{text}"
    );
}

/// A string can go over several lines, and the clipboard of a computer ends them in its own way.
#[test]
fn the_clipboard_ends_lines_in_its_way() {
    let program = "(let [a \"one\r\ntwo\"]\r\n  a)\r\n";
    let mut desk = Desk::new("ends of lines", program);
    let node = desk.table.word("a");
    desk.table.clicks(node.center());
    desk.clips(node.center(), Event::Copy);
    let text = desk.clipboard();
    let at = desk.free();
    desk.clips(at, Event::Paste(text.replace("\r\n", "\n")));
    let text = desk.text();
    assert!(text.contains("a2 \"one\r\ntwo\""), "{text:?}");
}

/// The buttons do the same without a key: what comes in lies in the middle of what one sees.
#[test]
fn the_buttons_copy_too() {
    let mut desk = Desk::new("buttons", PROGRAM);
    assert!(!desk.table.shows("copy") && !desk.table.shows("paste"));
    desk.takes_all(&["sin"]);
    let copy = desk.table.word("copy").center();
    desk.table.clicks(copy);
    let paste = desk.table.word("paste").center();
    desk.table.clicks(paste);
    desk.table.settles();
    let text = with(PROGRAM, "(cos a)]", "(cos a)\n      a2 (sin 0.5)]");
    assert_eq!(desk.text(), text);
}

/// What one has copied elsewhere since does not go into the graph, and the line below says so.
#[test]
fn what_comes_from_elsewhere_stays_out() {
    let mut desk = Desk::new("elsewhere", PROGRAM);
    desk.takes_all(&["sin"]);
    let at = desk.free();
    desk.clips(at, Event::Copy);
    desk.clips(at, Event::Paste("something else".to_string()));
    assert_eq!(desk.text(), PROGRAM);
    assert!(desk.table.shows("it goes into the text"));
}
