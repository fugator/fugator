//! Wires that one draws, takes off and puts in elsewhere, and what stands in the file of the program then. What each
//! gesture writes says `../../../tests/edit.rs`.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::{Color32, CursorIcon, Event, Key, Modifiers, Pos2, Vec2};
use fugator::Size;
use fugator::files::Watched;
use fugator::graph::look::WRONG;

use super::{Table, button, folder, is_near};

const PROGRAM: &str = "\
(let [a (sin 0.5) ; nah
      b (cos 0.25)]
  (+ a (tan 0.75)))";

/// A program in its file, and the graph of it.
pub struct Desk {
    file: PathBuf,
    pub table: Table,
}

impl Desk {
    pub fn new(name: &str, program: &str) -> Desk {
        let file = folder(name).join("show.fuga");
        std::fs::write(&file, program).unwrap();
        Desk::of(file, &[])
    }

    fn of(file: PathBuf, others: &[PathBuf]) -> Desk {
        let mut table = Table::new("");
        table.sheet.judges(Size::read("640x360").unwrap());
        table.sheet.keeps_in(file.with_extension("layout.json"));
        let (project, _) = Watched::gathered(&file, others, None).unwrap();
        table.sheet.begins(project);
        table.settles();
        Desk { file, table }
    }

    pub fn text(&self) -> String {
        std::fs::read_to_string(&self.file).unwrap()
    }

    /// The program performs as it stands in its file.
    fn performs(&mut self) {
        let (project, _) = Watched::gathered(&self.file, &[], None).unwrap();
        self.table.performs(project);
    }

    pub fn end(&self, title: &str, input: Option<usize>) -> Pos2 {
        let end = self.table.sheet.end_of(title, input);
        end.unwrap_or_else(|| panic!("no such end of {title}"))
    }

    /// Takes a wire here and lets it go there.
    pub fn draws(&mut self, from: Pos2, to: Pos2) {
        self.table.drags(from, to);
        self.table.settles();
    }

    fn joins(&mut self, from: (&str, Option<usize>), to: (&str, Option<usize>)) {
        let (from, to) = (self.end(from.0, from.1), self.end(to.0, to.1));
        self.draws(from, to);
    }

    pub fn types(&mut self, text: &str) {
        self.table.frame(vec![Event::Text(text.to_string())]);
        self.table.frame(Vec::new());
    }

    pub fn presses(&mut self, key: Key) {
        self.table.presses(Modifiers::NONE, key);
    }

    pub fn takes_back(&mut self) {
        // The key counts where the mouse is.
        let at = self.beside();
        self.table.frame(vec![Event::PointerMoved(at)]);
        self.table.presses(Modifiers::COMMAND, Key::Z);
    }

    /// A place where nothing lies.
    fn beside(&self) -> Pos2 {
        self.table.sheet.place().unwrap().left_bottom() + Vec2::new(12.0, -12.0)
    }

    /// How many boxes and wires are red, once it is known what is wrong.
    fn reds(&mut self) -> usize {
        let begin = Instant::now();
        while !self.table.sheet.is_judged() {
            assert!(begin.elapsed() < Duration::from_secs(20), "no word of it");
            std::thread::sleep(Duration::from_millis(1));
            self.table.frame(Vec::new());
        }
        self.table.frame(Vec::new());
        self.table.wrong
    }
}

/// How the text reads after this has been put in the place of that.
pub fn with(text: &str, that: &str, this: &str) -> String {
    assert_eq!(text.matches(that).count(), 1, "{that} in\n{text}");
    text.replacen(that, this, 1)
}

/// One draws a wire from an output to an input, or from an input to the output, and it stands in the file: in the place of
/// a wire that was there, or of a value.
#[test]
fn a_wire_goes_into_the_text() {
    let output = ("cos", None);
    for (input, that, this) in [
        (("+", Some(0)), "+ a", "+ b"),
        (("tan", Some(0)), "0.75", "b"),
    ] {
        let mut desk = Desk::new("drawn", PROGRAM);
        desk.joins(output, input);
        assert_eq!(desk.text(), with(PROGRAM, that, this));
        // The graph shows it before anything performs.
        assert!(desk.table.sheet.end_of(input.0, input.1).is_some());
    }
    // A hole has a pin to begin at.
    let holed = with(PROGRAM, "0.75", "_");
    let mut desk = Desk::new("drawn-back", &holed);
    desk.joins(("tan", Some(0)), output);
    assert_eq!(desk.text(), with(&holed, "_", "b"));
}

/// Over the body of a node a wire goes in where that is open, or as one more; where nothing is open, and beside every
/// node, nothing happens. With Escape it is as if one had not taken it.
#[test]
fn a_wire_goes_in_where_it_can() {
    let mut desk = Desk::new("body", PROGRAM);
    let from = desk.end("cos", None);
    let plus = desk.table.word("+").center();
    desk.draws(from, plus);
    let more = with(PROGRAM, "(tan 0.75)", "(tan 0.75) b");
    assert_eq!(desk.text(), more);
    let holed = "(let [a (sin 0.5)] (clamp 0.25 _ a))";
    let mut desk = Desk::new("body-open", holed);
    let (from, to) = (desk.end("sin", None), desk.table.word("clamp").center());
    desk.draws(from, to);
    assert_eq!(desk.text(), with(holed, "_", "a"));
    let mut desk = Desk::new("body-closed", PROGRAM);
    let (from, tan, beside) = (
        desk.end("cos", None),
        desk.table.word("tan").center(),
        desk.beside(),
    );
    desk.draws(from, tan);
    desk.draws(from, beside);
    assert_eq!(desk.text(), PROGRAM);
    let to = desk.end("+", Some(0));
    desk.table.frame(vec![Event::PointerMoved(from)]);
    assert_eq!(desk.table.cursor, CursorIcon::Crosshair);
    desk.table.frame(vec![button(from, true)]);
    desk.table.frame(vec![Event::PointerMoved(to)]);
    assert_eq!(desk.table.cursor, CursorIcon::Grabbing);
    desk.presses(Key::Escape);
    desk.table.frame(vec![button(to, false)]);
    desk.table.settles();
    assert_eq!(desk.text(), PROGRAM);
}

/// A wire that comes in one takes off: over another input it goes in there, over nothing it is gone, and back where it
/// was nothing has happened.
#[test]
fn a_wire_is_taken_off() {
    let mut desk = Desk::new("off", PROGRAM);
    let input = desk.end("+", Some(0));
    desk.table.drags(input, input + Vec2::new(30.0, 40.0));
    desk.table.drags(input, input);
    desk.table.settles();
    // It was let go over the body of the node from which it came, or over nothing.
    let off = with(PROGRAM, "+ a", "+ _");
    assert_eq!(desk.text(), off);
    let mut desk = Desk::new("moved", PROGRAM);
    desk.joins(("+", Some(0)), ("tan", Some(0)));
    assert_eq!(desk.text(), with(&off, "0.75", "a"));
    let mut desk = Desk::new("back-in", PROGRAM);
    let away = input + Vec2::new(3.0, 200.0);
    desk.table.frame(vec![Event::PointerMoved(input)]);
    desk.table.frame(vec![button(input, true)]);
    desk.table.frame(vec![Event::PointerMoved(away)]);
    desk.table.frame(vec![Event::PointerMoved(input)]);
    desk.table.frame(vec![button(input, false)]);
    desk.table.settles();
    assert_eq!(desk.text(), PROGRAM);
}

/// A node that needs a name for a wire gets one, which is marked at once: what one types is its name everywhere, and
/// without that it keeps the one it got (ADR-0157). One that something else has is not written.
#[test]
fn one_types_the_name_that_a_node_gets() {
    let drawn = |name: &str| {
        let mut desk = Desk::new(name, PROGRAM);
        desk.joins(("tan", None), ("cos", Some(0)));
        let got = desk.text();
        assert!(
            got.contains("(cos tan1)") && got.contains("tan1 (tan 0.75)"),
            "{got}"
        );
        assert!(desk.table.shows("tan1"), "{:?}", desk.table.words);
        (desk, got)
    };
    let (mut desk, got) = drawn("typed");
    desk.types("licht");
    assert_eq!(desk.text(), got, "it counts once it is whole");
    desk.presses(Key::Enter);
    let typed = got.replace("tan1", "licht");
    assert_eq!(desk.text(), typed);
    // The key is for the field no more.
    desk.presses(Key::A);
    assert_eq!(desk.text(), typed);

    let (mut desk, got) = drawn("typed-beside");
    desk.types("licht");
    let beside = desk.beside();
    desk.table.clicks(beside);
    assert_eq!(desk.text(), got.replace("tan1", "licht"));

    for (name, typed, key) in [
        ("typed-out", "licht", Key::Escape),
        ("typed-same", "tan1", Key::Enter),
    ] {
        let (mut desk, got) = drawn(name);
        desk.types(typed);
        desk.presses(key);
        assert_eq!(desk.text(), got);
        assert!(!desk.table.shows("else has this name"));
    }

    let (mut desk, got) = drawn("typed-taken");
    desk.types("b");
    desk.presses(Key::Enter);
    assert_eq!(desk.text(), got);
    assert!(desk.table.shows("something else has this name: b"));
    // It is still there to be typed.
    desk.types("c");
    desk.presses(Key::Enter);
    assert_eq!(desk.text(), got.replace("tan1", "c"));
}

/// One has back each gesture, the last first, and what one has put somewhere between them.
#[test]
fn a_gesture_is_taken_back() {
    let mut desk = Desk::new("back", PROGRAM);
    let mut texts = vec![desk.text()];
    desk.joins(("cos", None), ("+", Some(0)));
    texts.push(desk.text());
    desk.table.puts("sin", Vec2::new(-40.0, 60.0));
    let put = desk.table.node("sin");
    desk.joins(("tan", None), ("cos", Some(0)));
    texts.push(desk.text());
    desk.types("licht");
    desk.presses(Key::Enter);
    assert_ne!(desk.text(), texts[2]);
    for text in [2, 1].map(|k| texts[k].clone()) {
        desk.takes_back();
        assert_eq!(desk.text(), text);
    }
    assert!(is_near(desk.table.node("sin"), put) || desk.table.node("sin").size() == put.size());
    desk.takes_back();
    assert_eq!(desk.text(), texts[1]);
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
    desk.takes_back();
    assert_eq!(desk.text(), PROGRAM);
}

/// Where the file holds another text than the graph shows, nothing is written over it and the line below says so, and
/// neither where a gesture is taken back.
#[test]
fn another_text_stays_as_it_is() {
    let mut desk = Desk::new("another", PROGRAM);
    desk.joins(("cos", None), ("+", Some(0)));
    let theirs = with(PROGRAM, "0.25", "0.125");
    std::fs::write(&desk.file, &theirs).unwrap();
    desk.takes_back();
    assert_eq!(desk.text(), theirs);
    assert!(desk.table.shows("another text"));
    desk.joins(("sin", None), ("tan", Some(0)));
    assert_eq!(desk.text(), theirs);
    assert!(desk.table.shows("another text"));
    let sin = desk.table.node("sin").center();
    desk.table.clicks(sin);
    assert!(!desk.table.shows("another text"));
    // Once it performs, the graph shows it, and the gesture before cannot come back.
    desk.performs();
    desk.takes_back();
    assert_eq!(desk.text(), theirs);
    desk.joins(("sin", None), ("tan", Some(0)));
    assert_eq!(desk.text(), with(&theirs, "0.75", "a"));
}

/// The graph stays with the last gesture while those before it begin to perform, and nothing is laid out anew when it does.
#[test]
fn a_gesture_does_not_wait_for_the_one_before() {
    let mut desk = Desk::new("behind", PROGRAM);
    desk.joins(("cos", None), ("+", Some(0)));
    let (first, _) = Watched::gathered(&desk.file, &[], None).unwrap();
    desk.joins(("sin", None), ("tan", Some(0)));
    let second = desk.text();
    desk.table.sheet.has(first);
    assert!(desk.table.sheet.is_ready());
    desk.joins(("sin", None), ("+", Some(0)));
    let third = with(&second, "+ b", "+ a");
    assert_eq!(desk.text(), third);
    desk.performs();
    desk.takes_back();
    assert_eq!(desk.text(), second);
}

/// A wire that goes in where it does not fit is written and is red, until it is gone; one that is chosen is red, too, and
/// its node says the error.
#[test]
fn a_wrong_wire_is_red() {
    let program = "(let [ja true\n      a (sin 0.5)]\n  (cos a))";
    let mut desk = Desk::new("wrong", program);
    assert_eq!(desk.reds(), 0);
    desk.joins(("true", None), ("cos", Some(0)));
    assert_eq!(desk.text(), with(program, "cos a", "cos ja"));
    assert_eq!(desk.reds(), 1);
    let cos = desk.table.node("cos").center();
    desk.table.clicks(cos);
    assert!(desk.reds() == 1 && desk.table.lit == 2);
    assert!(desk.table.shows("line 3:  E-"), "{:?}", desk.table.words);
    desk.takes_back();
    assert_eq!(desk.reds(), 0);
}

/// Where one has put a node, it stays when it gets a name, and all others stay as well.
#[test]
fn a_node_with_a_new_name_stays() {
    let mut desk = Desk::new("stays", PROGRAM);
    desk.table.puts("tan", Vec2::new(120.0, 30.0));
    let nodes = ["sin", "cos", "tan", "+"];
    let before = nodes.map(|title| desk.table.node(title).min);
    desk.joins(("tan", None), ("cos", Some(0)));
    let after = nodes.map(|title| desk.table.node(title).min);
    let apart = |of: [Pos2; 4]| of.map(|at| at - of[0]);
    for (was, is) in apart(before).into_iter().zip(apart(after)) {
        assert!((was - is).length() < 1.5, "{before:?} {after:?}");
    }
}

/// A gesture goes into the file in which its node stands, and a module of a program as any other text.
#[test]
fn each_file_gets_its_gestures() {
    let folder = folder("files");
    let write = |name: &str, text: &str| {
        let file = folder.join(name);
        std::fs::write(&file, text).unwrap();
        file
    };
    let show = "(use farben)\n(farben/hell (sin 0.5))\n;; ---\n(module form)\n(defop rund [(x Float)] -> Float (cos x))";
    // For Fuga a line in a file of a module that would divide a program is a comment.
    let farben = "(module farben)\n;; ---\n(defop hell [(x Float)] -> Float\n  (sqrt (abs 0.5)))";
    let (show, farben) = (
        (show, write("show.fuga", show)),
        (farben, write("farben.fuga", farben)),
    );
    let mut desk = Desk::of(show.1.clone(), std::slice::from_ref(&farben.1));
    let read = |of: &Path| std::fs::read_to_string(of).unwrap();
    desk.joins(("defop hell", Some(0)), ("abs", Some(0)));
    let changed = with(farben.0, "0.5", "x");
    assert_eq!(
        [read(&show.1), read(&farben.1)],
        [show.0.to_string(), changed]
    );
    let input = desk.end("cos", Some(0));
    desk.draws(input, desk.beside());
    let changed = with(show.0, "(cos x)", "(cos _)");
    assert_eq!(read(&show.1), changed);
    desk.takes_back();
    desk.takes_back();
    assert_eq!(
        [read(&show.1), read(&farben.1)],
        [show.0, farben.0].map(String::from)
    );
}

/// The colour of what is wrong.
pub(super) fn red() -> Color32 {
    let (red, green, blue) = (WRONG.0, WRONG.1, WRONG.2);
    Color32::from_rgb(red, green, blue)
}
