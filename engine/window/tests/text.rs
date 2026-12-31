//! The text of the program without a window: someone types, sends, and meets a file that has changed. What a program gives
//! is not stated here (AGENTS.md rule 30).

use std::path::PathBuf;
use std::slice::from_ref;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use egui::epaint::TextShape;
use egui::text::CCursor;
use egui::{
    Event, ImeEvent, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2,
    RawInput, Rect, Shape, TouchPhase, Vec2,
};
use fugator::Size;
use fugator::command::{At, Placed, Reason, Told};
use fugator::files::{Root, Watched, gathered};
use fugator::project::Project;
use fugator_window::areas::Areas;
use fugator_window::desk::Desk;
use fugator_window::performer::News;
use fugator_window::text::{
    ALL, ALONE, BACK, BOTH, EVERYWHERE, GIVES, GONE, KEEPS, Marked, NOWHERE, ONE, RENAME, TAKES,
    TO_IT, TOGETHER, TORN, Text, UNSENT, WHOLE,
};
use fugator_window::texts::{in_a_line, of_a_finding, of_a_node, plain};

/// How many folders there were. The tests run at the same time, so none may have the folder of another one.
static FOLDERS: AtomicUsize = AtomicUsize::new(0);

/// A folder with these files, that is gone again behind the test.
struct Folder(PathBuf);

impl Folder {
    fn of(name: &str, files: &[(&str, &str)]) -> Folder {
        let count = FOLDERS.fetch_add(1, Ordering::Relaxed);
        let name = format!("text-{name}-{}-{count}", std::process::id());
        let folder = Folder(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name));
        std::fs::create_dir_all(&folder.0).unwrap();
        for (name, text) in files {
            folder.writes(name, text);
        }
        folder
    }

    fn writes(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    fn holds(&self, name: &str) -> String {
        std::fs::read_to_string(self.0.join(name)).unwrap()
    }

    /// The program in this file, with its modules in the others.
    fn project(&self, name: &str) -> Project {
        let root = Root::Path(self.0.join(name));
        gathered(root, std::slice::from_ref(&self.0), None, None).unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What is shown: the area of the text alone, or a whole desk.
enum Shows {
    Text(Box<Text>),
    Desk(Box<Desk>, Box<Areas>),
}

struct Field {
    context: egui::Context,
    shows: Shows,
    findings: Vec<Placed>,
    /// Each text that is seen, with the place in which it may be seen.
    texts: Vec<(TextShape, Rect)>,
    /// Each piece of the ground that has a colour of its own.
    lit: Vec<Rect>,
}

impl Field {
    fn of(project: &Project) -> Field {
        let mut text = Text::default();
        text.has(project);
        Field::with(Shows::Text(Box::new(text)))
    }

    fn with(shows: Shows) -> Field {
        let context = egui::Context::default();
        context.set_fonts(fugator_window::of_this_computer().unwrap());
        let (findings, texts) = (Vec::new(), Vec::new());
        let mut field = Field {
            context,
            shows,
            findings,
            texts,
            lit: Vec::new(),
        };
        field.rests();
        field
    }

    fn frame(&mut self, events: Vec<Event>) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0))),
            events,
            ..RawInput::default()
        };
        let output = self.context.run_ui(input, |ui| match &mut self.shows {
            Shows::Text(text) => {
                let all = egui::CentralPanel::default();
                all.show(ui, |ui| text.show(ui, &self.findings, None));
            }
            Shows::Desk(desk, areas) => drop(desk.show(areas, ui)),
        });
        self.texts.clear();
        let all = output.shapes.iter().map(|of| &of.shape);
        self.lit = all.filter_map(rect).collect();
        for of in &output.shapes {
            texts(&of.shape, of.clip_rect, &mut self.texts);
        }
        output.drop_without_applying_deltas();
    }

    /// This is the program from now on.
    fn has(&mut self, project: &Project) {
        let Shows::Text(text) = &mut self.shows else {
            panic!("a desk hears that by itself");
        };
        text.has(project);
        self.rests();
    }

    /// Whether the window can close.
    fn lets_go(&mut self) -> bool {
        match &mut self.shows {
            Shows::Text(text) => text.lets_go(),
            Shows::Desk(desk, _) => desk.lets_go(Instant::now()),
        }
    }

    /// Lets half a second pass, in which it looks at the file more than twice.
    fn rests(&mut self) {
        (0..30).for_each(|_| self.frame(Vec::new()));
    }

    fn clicks(&mut self, at: Pos2) {
        self.clicks_with(Modifiers::NONE, at);
    }

    fn clicks_with(&mut self, modifiers: Modifiers, at: Pos2) {
        self.frame(vec![
            Event::ModifiersChanged(modifiers),
            Event::PointerMoved(at),
        ]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers,
            }]);
        }
        self.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
    }

    fn presses(&mut self, modifiers: Modifiers, key: Key) {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]);
        self.frame(Vec::new());
    }

    fn types(&mut self, text: &str) {
        self.frame(vec![Event::Text(text.to_string())]);
        self.frame(Vec::new());
    }

    /// Types as with fingers, one sign after the other.
    fn writes(&mut self, text: &str) {
        for sign in text.chars() {
            self.types(&sign.to_string());
        }
    }

    /// Waits until it is known what the library takes and gives.
    fn learns(&mut self) {
        let begin = Instant::now();
        while let Shows::Text(text) = &self.shows
            && !text.knows_the_words()
        {
            assert!(begin.elapsed() < Duration::from_secs(60));
            std::thread::sleep(Duration::from_millis(5));
            self.frame(Vec::new());
        }
    }

    /// The list of words below the cursor: the marked one, and all.
    fn list(&self) -> Option<(&str, Vec<&str>)> {
        match &self.shows {
            Shows::Text(text) => text.list(),
            Shows::Desk(..) => None,
        }
    }

    fn sends(&mut self) {
        self.presses(Modifiers::COMMAND, Key::Enter);
    }

    /// The text of the file that is open, which has the most lines there.
    fn field(&self) -> &(TextShape, Rect) {
        let lines = |of: &&(TextShape, Rect)| of.0.galley.text().matches('\n').count();
        let longest = self.texts.iter().max_by_key(lines);
        longest.expect("there is a text")
    }

    fn text(&self) -> &str {
        self.field().0.galley.text()
    }

    /// Where the first sign of this piece of the text stands, which is there once.
    fn place(&self, piece: &str) -> Rect {
        let of = &self.field().0;
        let text = of.galley.text();
        assert_eq!(text.matches(piece).count(), 1, "{piece} in {text}");
        let before = text[..text.find(piece).unwrap()].chars().count();
        let place = of.galley.pos_from_cursor(CCursor::new(before));
        place.translate(of.pos.to_vec2())
    }

    /// Puts the cursor before this piece of the text.
    fn goes_before(&mut self, piece: &str) {
        let at = self.place(piece);
        self.clicks(at.center());
    }

    /// The place of a text beside the one of the file.
    fn beside(&self, text: &str) -> Option<Rect> {
        let mut texts = self.texts.iter();
        let (of, _) = texts.find(|(of, _)| of.galley.text() == text)?;
        Some(of.galley.rect.translate(of.pos.to_vec2()))
    }

    /// The desk, where that is shown.
    fn desk(&mut self) -> &mut Desk {
        match &mut self.shows {
            Shows::Desk(desk, _) => desk,
            Shows::Text(_) => panic!("the text is alone"),
        }
    }

    /// Whether the tab of this file has the colour of an error.
    fn is_red(&self, title: &str) -> bool {
        let mut titles = self.texts.iter().map(|of| &of.0);
        let of = titles.find(|of| of.galley.text() == title).expect("a tab");
        of.override_text_color.unwrap_or(of.fallback_color) == self.red()
            || of.galley.job.sections[0].format.color == self.red()
    }

    /// Whether this stands somewhere, as a part of what is said there.
    fn says(&self, what: &str) -> bool {
        let mut texts = self.texts.iter();
        texts.any(|of| of.0.galley.text().contains(what))
    }

    /// The colour of what is wrong.
    fn red(&self) -> egui::Color32 {
        self.context.global_style().visuals.error_fg_color
    }

    fn clicks_on(&mut self, text: &str) {
        let place = self.beside(text).unwrap_or_else(|| {
            let all = self.texts.iter().map(|of| of.0.galley.text());
            panic!("no {text} in {:?}", all.collect::<Vec<_>>())
        });
        self.clicks(place.center());
    }
}

fn texts(shape: &Shape, clip: Rect, found: &mut Vec<(TextShape, Rect)>) {
    match shape {
        Shape::Text(of) => found.push((of.clone(), clip)),
        Shape::Vec(of) => of.iter().for_each(|of| texts(of, clip, found)),
        _ => {}
    }
}

/// The place of a shape that is a rectangle.
fn rect(shape: &Shape) -> Option<Rect> {
    match shape {
        Shape::Rect(of) => Some(of.rect),
        _ => None,
    }
}

const PROGRAM: &str = "\
; Der Abend
(let [a 1.0
      b 2.0]
  (+ a
     b))
";

/// The numbers of the lines stand beside the text, each at its line, and nothing lies over it.
#[test]
fn each_line_has_its_number() {
    let folder = Folder::of("numbers", &[("a.fuga", PROGRAM)]);
    let field = Field::of(&folder.project("a.fuga"));
    for (number, first) in [("1", "; Der"), ("2", "(let"), ("4", "  (+")] {
        let (number, first) = (field.beside(number), field.place(first));
        let number = number.expect("it is there");
        assert!(
            number.right() < first.left() && number.left() >= 0.0,
            "{number} {first}"
        );
        assert!(
            (number.center().y - first.center().y).abs() < 2.0,
            "{number} {first}"
        );
    }
}

/// Nothing half typed gets into the file; what one sends stands there as one has typed it.
#[test]
fn what_is_typed_is_written_once_it_is_sent() {
    let folder = Folder::of("send", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    assert_eq!(field.text(), PROGRAM);
    field.goes_before("1.0");
    field.types("1");
    let typed = PROGRAM.replace("1.0", "11.0");
    assert_eq!(field.text(), typed);
    field.rests();
    assert_eq!(folder.holds("a.fuga"), PROGRAM);
    assert!(field.beside("a *").is_some());
    field.sends();
    assert_eq!(folder.holds("a.fuga"), typed);
    assert!(field.beside("a").is_some());
    field.rests();
    assert_eq!(field.text(), typed);
    // The button does the same, and so does a second time.
    field.types("2");
    field.clicks_on("send");
    assert_eq!(folder.holds("a.fuga"), PROGRAM.replace("1.0", "121.0"));
    // One goes on in the text behind it.
    field.types("3");
    assert_eq!(field.text(), PROGRAM.replace("1.0", "1231.0"));
}

/// A line of its own begins where the form goes on that is open there, and Tab moves on by two.
#[test]
fn a_new_line_begins_within_its_form() {
    let folder = Folder::of("lines", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    for (before, line) in [
        ("b 2.0", "      "),
        ("b)", "    "),
        ("(let", ""),
        ("Abend", ""),
    ] {
        field.goes_before(before);
        field.presses(Modifiers::NONE, Key::Enter);
        let expected = PROGRAM.replace(before, &format!("\n{line}{before}"));
        assert_eq!(field.text(), expected);
        field.presses(Modifiers::COMMAND, Key::Z);
        assert_eq!(field.text(), PROGRAM);
    }
    field.goes_before("(let");
    field.presses(Modifiers::NONE, Key::Tab);
    assert_eq!(field.text(), PROGRAM.replace("(let", "  (let"));
}

/// What another editor writes, or a gesture in the graph, is seen at once, and the cursor stays where it is in it.
#[test]
fn a_file_that_changes_is_seen() {
    let folder = Folder::of("changes", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("b)");
    let changed = PROGRAM.replace("; Der Abend\n", "; Ein Kopf, länger\n; Der Abend\n");
    folder.writes("a.fuga", &changed);
    field.rests();
    assert_eq!(field.text(), changed);
    field.types("ä");
    assert_eq!(field.text(), changed.replace("b)", "äb)"));
}

/// Neither what is typed nor what has come into the file meanwhile gets lost, as long as they are in different lines.
#[test]
fn both_changes_stand_together() {
    let changed = PROGRAM.replace("2.0", "3.0");
    let both = changed.replace("1.0", "11.0");
    for is_seen_before in [true, false] {
        let folder = Folder::of("both", &[("a.fuga", PROGRAM)]);
        let mut field = Field::of(&folder.project("a.fuga"));
        field.goes_before("1.0");
        field.types("1");
        folder.writes("a.fuga", &changed);
        if is_seen_before {
            field.rests();
            assert_eq!(field.text(), both);
            assert!(field.beside(BOTH).is_some());
            assert_eq!(folder.holds("a.fuga"), changed);
        }
        field.sends();
        assert_eq!(field.text(), both);
        assert_eq!(folder.holds("a.fuga"), both);
    }
}

/// Where both are in the same line one says which of them counts, and until then nothing is written.
#[test]
fn one_chooses_where_both_changed_the_same() {
    let changed = PROGRAM.replace("1.0", "5.0");
    let typed = PROGRAM.replace("1.0", "11.0");
    for (button, counts) in [(TAKES, &changed), (KEEPS, &typed)] {
        let folder = Folder::of("torn", &[("a.fuga", PROGRAM)]);
        let mut field = Field::of(&folder.project("a.fuga"));
        field.goes_before("1.0");
        field.types("1");
        folder.writes("a.fuga", &changed);
        field.sends();
        assert!(field.beside(TORN).is_some());
        field.rests();
        field.sends();
        assert_eq!(folder.holds("a.fuga"), changed);
        assert_eq!(field.text(), typed);
        field.clicks_on(button);
        assert!(field.beside(TORN).is_none());
        assert_eq!(field.text(), *counts);
        field.clicks_on("send");
        assert_eq!(folder.holds("a.fuga"), *counts);
    }
}

/// What one chooses counts only there. In all other lines both stay, what is typed and what has come into the file, and a step
/// back does not go behind that.
#[test]
fn one_chooses_only_for_the_same_line() {
    let others = |of: &str| {
        of.replace("Abend", "Morgen")
            .replace("a 5.0", "a 5.0 ; laut")
    };
    for (button, counts) in [(TAKES, "5.0 ; laut"), (KEEPS, "11.0")] {
        let folder = Folder::of("there", &[("a.fuga", PROGRAM)]);
        let mut field = Field::of(&folder.project("a.fuga"));
        field.goes_before("1.0");
        field.types("1");
        field.goes_before("b))");
        field.types("7.0 ");
        folder.writes("a.fuga", &others(&PROGRAM.replace("1.0", "5.0")));
        field.rests();
        assert!(field.beside(TORN).is_some());
        field.clicks_on(button);
        let both = PROGRAM.replace("Abend", "Morgen").replace("1.0", counts);
        let both = both.replace("b))", "7.0 b))");
        assert_eq!(field.text(), both);
        assert!(field.beside(BOTH).is_some());
        field.goes_before("b))");
        for _ in 0..3 {
            field.presses(Modifiers::COMMAND, Key::Z);
        }
        assert_eq!(field.text(), both);
        field.sends();
        assert_eq!(folder.holds("a.fuga"), both);
    }
}

/// Who takes back what is typed in the same line has chosen, too, however long that takes.
#[test]
fn it_is_not_torn_for_ever() {
    let folder = Folder::of("free", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("1.0");
    field.types("1");
    let changed = PROGRAM.replace("1.0", "5.0");
    folder.writes("a.fuga", &changed);
    (0..8).for_each(|_| field.rests());
    assert!(field.beside(TORN).is_some());
    field.presses(Modifiers::NONE, Key::Backspace);
    field.rests();
    assert!(field.beside(TORN).is_none());
    assert_eq!(field.text(), changed);
}

/// Wherever the text around it changes, the cursor stays between the signs between which it is.
#[test]
fn the_cursor_stays_in_its_line() {
    let folder = Folder::of("cursor", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("2.0");
    field.types("1");
    let others = |of: &str| {
        of.replace("Abend\n", "Morgen\n;\n")
            .replace("b))", "b 7.0))")
    };
    folder.writes("a.fuga", &others(PROGRAM));
    field.rests();
    field.types("3");
    assert_eq!(field.text(), others(PROGRAM).replace("2.0", "132.0"));
}

/// Every line stays where it is and as it is, when empty lines come and go beside it.
#[test]
fn an_empty_line_moves_no_other() {
    let program = "(def a 1)\n\n(def b 2)\r\n\n(def c 3)\n";
    let folder = Folder::of("empty", &[("a.fuga", program)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("(def b");
    field.presses(Modifiers::NONE, Key::Backspace);
    field.goes_before("(def c");
    field.presses(Modifiers::NONE, Key::Enter);
    let typed = "(def a 1)\n(def b 2)\n\n\n(def c 3)\n";
    assert_eq!(field.text(), typed);
    folder.writes("a.fuga", &(program.to_string() + "(def n 9)\n"));
    field.sends();
    let both = typed.replace("2)\n", "2)\r\n") + "(def n 9)\n";
    assert_eq!(folder.holds("a.fuga"), both);
}

/// Behind a lost graphics card the window has a clock that begins anew, and the files are looked at all the same.
#[test]
fn a_new_clock_holds_nothing_up() {
    let folder = Folder::of("clock", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    (0..20).for_each(|_| field.rests());
    let mut field = Field::with(field.shows);
    let changed = PROGRAM.replace("2.0", "3.0");
    folder.writes("a.fuga", &changed);
    field.rests();
    assert_eq!(field.text(), changed);
}

/// One step back takes only what one has typed, and never what has come into the file: else the next thing that is sent
/// would write the text from before over that.
#[test]
fn a_step_back_leaves_what_others_have_written() {
    let changed = PROGRAM.replace("2.0", "3.0");
    for is_typed in [true, false] {
        let folder = Folder::of("back", &[("a.fuga", PROGRAM)]);
        let mut field = Field::of(&folder.project("a.fuga"));
        field.goes_before("1.0");
        if is_typed {
            field.types("1");
        }
        folder.writes("a.fuga", &changed);
        field.rests();
        for _ in 0..3 {
            field.presses(Modifiers::COMMAND, Key::Z);
        }
        assert!(field.text().contains("3.0"), "{}", field.text());
        // Nor what stood there when the program had the file before.
        let folder = Folder::of("again", &[("a.fuga", PROGRAM), ("b.fuga", "(sin 1.0)")]);
        let project = folder.project("a.fuga");
        let mut field = Field::of(&project);
        field.goes_before("1.0");
        field.types("1");
        field.sends();
        field.has(&folder.project("b.fuga"));
        folder.writes("a.fuga", &changed);
        field.has(&project);
        field.goes_before("1.0");
        field.presses(Modifiers::COMMAND, Key::Z);
        assert_eq!(field.text(), changed);
    }
}

/// Between two places where one has typed everything is as it was: a finding stands at its line, a node at its place, and
/// what another one writes there gets into the text.
#[test]
fn between_two_typed_places_all_stays() {
    let folder = Folder::of("two", &[("a.fuga", PROGRAM)]);
    let project = folder.project("a.fuga");
    let mut field = Field::of(&project);
    field.goes_before("(let");
    field.presses(Modifiers::NONE, Key::Enter);
    field.goes_before("b)");
    field.types("a ");
    let typed = |of: &str| of.replace("(let", "\n(let").replace("b)", "a b)");
    assert_eq!(field.text(), typed(PROGRAM));
    let name = project.program().name.clone();
    field.findings = vec![Placed {
        code: "E-NAME-01".to_string(),
        file: name.clone(),
        line: 3,
        error: true,
    }];
    let at = PROGRAM.find("2.0").unwrap();
    let marked = Marked {
        file: name,
        text: PROGRAM.to_string(),
        piece: at..at + 3,
    };
    let Shows::Text(text) = &mut field.shows else {
        unreachable!();
    };
    text.marks(Some(marked), true);
    field.rests();
    let (note, line) = (
        field.beside(&in_a_line(&["E-NAME-01"])).unwrap(),
        field.place("2.0"),
    );
    assert!((note.top() - line.top()).abs() < 1.0, "{note} {line}");
    let is_lit = |of: &Rect| of.left_top().distance(line.left_top()) < 2.0;
    assert!(field.lit.iter().any(is_lit), "{line} {:?}", field.lit);
    let changed = PROGRAM.replace("2.0", "3.0");
    folder.writes("a.fuga", &changed);
    field.rests();
    assert!(field.beside(TORN).is_none());
    assert_eq!(field.text(), typed(&changed));
    field.sends();
    assert_eq!(folder.holds("a.fuga"), typed(&changed));
}

/// Where both have made the same change it counts once.
#[test]
fn the_same_change_counts_once() {
    let folder = Folder::of("same", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("1.0");
    field.types("1");
    field.goes_before("b)");
    field.types("a ");
    let one = PROGRAM.replace("1.0", "11.0");
    folder.writes("a.fuga", &one.replace("Abend", "Morgen"));
    field.sends();
    let all = one.replace("Abend", "Morgen").replace("b)", "a b)");
    assert_eq!(folder.holds("a.fuga"), all);
}

/// Each line ends as it did, and a new one as the one in which it begins, also where they do not all end the same.
#[test]
fn the_ends_of_the_lines_stay() {
    let crlf = PROGRAM.replace('\n', "\r\n");
    let first = PROGRAM.replace("1.0\n", "1.0\r\n");
    let second = PROGRAM.replace("2.0]\n", "2.0]\r\n");
    for (text, end) in [(crlf, "\r\n"), (first, "\n"), (second, "\r\n")] {
        let folder = Folder::of("ends", &[("a.fuga", &text)]);
        let mut field = Field::of(&folder.project("a.fuga"));
        assert_eq!(field.text(), PROGRAM);
        field.goes_before("2.0");
        field.presses(Modifiers::NONE, Key::Enter);
        field.goes_before("b)");
        field.types("a ");
        field.sends();
        let expected = text.replace("2.0", &format!("{end}      2.0"));
        assert_eq!(folder.holds("a.fuga"), expected.replace("b)", "a b)"));
    }
}

/// Where only the ends of the lines have changed nothing is torn, and a sign that ends no line by itself ends one with the
/// next.
#[test]
fn another_end_of_a_line_is_no_other_text() {
    let folder = Folder::of("other-ends", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("1.0");
    field.types("1");
    let crlf = PROGRAM.replace('\n', "\r\n");
    folder.writes("a.fuga", &crlf);
    field.rests();
    assert!(field.beside(TORN).is_none() && field.beside(BOTH).is_none());
    field.sends();
    assert_eq!(folder.holds("a.fuga"), crlf.replace("1.0", "11.0"));

    folder.writes("b.fuga", "; Der\rx\n(sin 1.0)\n");
    let mut field = Field::of(&folder.project("b.fuga"));
    field.goes_before("x\n");
    field.presses(Modifiers::NONE, Key::Delete);
    field.sends();
    assert_eq!(folder.holds("b.fuga"), "; Der\r\n(sin 1.0)\n");
    assert_eq!(field.text(), "; Der\n(sin 1.0)\n");
    field.goes_before("1.0");
    field.types("2");
    field.sends();
    assert_eq!(folder.holds("b.fuga"), "; Der\r\n(sin 21.0)\n");
}

/// What is typed and not sent goes along to the next program, and the window does not close before it has said so.
#[test]
fn nothing_typed_is_lost_unasked() {
    let folder = Folder::of("unsent", &[("a.fuga", PROGRAM), ("b.fuga", "(sin 1.0)")]);
    let project = folder.project("a.fuga");
    let mut desk = Desk::new("a.fuga".to_string(), Size::Unknown);
    desk.hears(News::Begins(project.performing()));
    assert!(desk.lets_go(Instant::now()), "nothing is typed");
    let mut field = Field::with(Shows::Desk(Box::new(desk), Box::default()));
    field.goes_before("1.0");
    field.types("1");
    let typed = PROGRAM.replace("1.0", "11.0");

    let mut next = Desk::new("b.fuga".to_string(), Size::Unknown);
    let Shows::Desk(desk, _) = &mut field.shows else {
        unreachable!();
    };
    std::mem::swap(&mut **desk, &mut next);
    desk.takes_over(next.unsent());
    desk.hears(News::Begins(folder.project("b.fuga").performing()));
    field.rests();
    let is_next = |of: &(TextShape, Rect)| of.0.galley.text() == "(sin 1.0)";
    assert!(
        field.texts.iter().any(is_next),
        "the program that performs is seen"
    );
    field.clicks_on("a *");
    assert_eq!(field.text(), typed);

    let warns = |field: &Field| field.beside(&format!("a: {UNSENT}")).is_some();
    assert!(!warns(&field));
    assert!(!field.lets_go(), "it is not sent");
    field.rests();
    assert!(warns(&field));
    // Who types on is told again.
    field.goes_before("11.0");
    field.types("1");
    assert!(!warns(&field));
    assert!(!field.lets_go());
    assert!(field.lets_go(), "one was told");
    field.sends();
    assert!(!warns(&field));
    assert_eq!(folder.holds("a.fuga"), PROGRAM.replace("1.0", "111.0"));
    field.goes_before("111.0");
    field.types("1");
    assert!(!field.lets_go(), "that is new");
}

/// What the engine says stands at its line, also while one types above it.
#[test]
fn a_finding_stands_at_its_line() {
    let folder = Folder::of("findings", &[("a.fuga", PROGRAM)]);
    let project = folder.project("a.fuga");
    let mut field = Field::of(&project);
    let finding = |code: &str, line: u32| Placed {
        code: code.to_string(),
        file: project.program().name.clone(),
        line,
        error: code.starts_with('E'),
    };
    // Two of the same line stand beside each other, and one of another file not at all.
    let mut other = finding("E-TYPE-01", 4);
    other.file = "other.fuga".to_string();
    field.findings = vec![finding("E-NAME-01", 4), finding("W-HINWEIS-01", 4), other];
    let stands = |field: &Field| {
        // The codes stand before the words, so one sees them where the area ends, too (ADR-0191 sentence 3).
        let codes = ["E-NAME-01", "W-HINWEIS-01"];
        let words = codes.map(|of| plain(&of_a_finding(of).unwrap().says));
        let says = format!("E-NAME-01, W-HINWEIS-01  {}", words.join("  "));
        let (note, line) = (field.beside(&says).unwrap(), field.place("(+ a"));
        assert!((note.top() - line.top()).abs() < 1.0, "{note} {line}");
        assert!(note.left() > line.left());
        line.top()
    };
    field.rests();
    let before = stands(&field);
    field.goes_before("(let");
    field.presses(Modifiers::NONE, Key::Enter);
    assert!(stands(&field) > before);
}

/// A program of two files at a desk whose areas are these, with a finding in the last line of the second one, whose lines
/// end as in Windows. It gives the text of that as one sees it, too, and the number of the line.
fn with_a_finding(name: &str, areas: Areas) -> (Folder, Field, String, u32) {
    let head = "; Noch eine Zeile\n".repeat(300);
    let ton = format!(
        "(module abend.ton)\n(defop leise [(x Float)] -> Float (cos x))\n{head}(defop laut [(x Float)] -> Float\n  (sin x))"
    );
    let files = [
        ("show.fuga", "(module show)\n(use abend.ton)\n(laut 1.0)"),
        ("ton.fuga", &*ton.replace('\n', "\r\n")),
    ];
    let folder = Folder::of(name, &files);
    let project = folder.project("show.fuga");
    let mut desk = Desk::new("show.fuga".to_string(), Size::Unknown);
    desk.hears(News::Begins(project.clone().performing()));
    let mut field = Field::with(Shows::Desk(Box::new(desk), Box::new(areas)));
    let begin = Instant::now();
    while !field.desk().sheet().is_ready() {
        assert!(begin.elapsed() < Duration::from_secs(20), "no graph");
        std::thread::sleep(Duration::from_millis(1));
        field.frame(Vec::new());
    }
    let last = u32::try_from(ton.lines().count()).unwrap();
    field.desk().hears(News::Told(Told::Findings(vec![Placed {
        code: "E-NAME-01".to_string(),
        file: project.files().nth(1).unwrap().name.clone(),
        line: last,
        error: true,
    }])));
    field.rests();
    (folder, field, ton, last)
}

/// A click on a finding leads to its line, in whichever file, and to its node in the graph, and so does one on the reason
/// why the program before plays on. A click in the text leads to the node that stands there.
#[test]
fn a_click_leads_from_the_finding_to_the_node() {
    let (folder, mut field, ton, last) = with_a_finding("leads", Areas::default());
    assert!(field.is_red("ton"));
    field.clicks_on(&format!("E-NAME-01  ton.fuga line {last}"));
    field.rests();
    assert_eq!(field.text(), ton);
    let seen = field.field().1;
    assert!(seen.contains_rect(field.place("(sin x)")), "{seen}");
    assert!(field.says(&format!("line {last}:  (sin x)")));
    // The hand is there, too, so one types at that line.
    field.types("(abs 1.0) ");
    assert!(field.text().ends_with("\n  (abs 1.0) (sin x))"));
    // A click on a node behind what is typed means that node.
    field.goes_before("sin x");
    field.rests();
    assert!(field.says(&format!("line {last}:  (sin x)")));
    // The same where all of the click comes at once.
    let at = field.place("laut [").center();
    let clicks = [true, false].map(|pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
    field.frame([vec![Event::PointerMoved(at)], clicks.to_vec()].concat());
    field.rests();
    assert!(field.says(&format!("line {}:  ", last - 1)));

    let project = folder.project("show.fuga");
    let (findings, show) = (Vec::new(), project.files().next().unwrap());
    let at = At {
        word: Some("laut".to_string()),
        file: show.name.clone(),
        line: 3,
    };
    let reason = Reason {
        says: "no reason".to_string(),
        at: Some(at),
    };
    let kept = Told::Kept { reason, findings };
    field.desk().hears(News::Told(kept));
    field.rests();
    field.clicks_on("the program before plays on: no reason: laut, show.fuga line 3");
    field.rests();
    assert!(field.text().starts_with("(module show)"));
    assert!(field.says("line 3:  (laut 1.0)"));
    assert!(!field.is_red("ton *"), "it is without an error now");
}

/// Where the text lies behind the graph, a click on a finding brings it to the front, and the graph shows the node when it
/// is seen again.
#[test]
fn a_finding_brings_the_text_to_the_front() {
    let areas = Areas::read("(beside 1 (tabs 1 graph text) 1 (tabs 1 picture controls))");
    let (_folder, mut field, _, last) = with_a_finding("behind", areas.unwrap());
    let node = format!("line {last}:  (sin x)");
    assert!(field.desk().text().place().is_none());
    field.clicks_on(&format!("E-NAME-01  ton.fuga line {last}"));
    field.rests();
    assert!(field.desk().sheet().place().is_none());
    let seen = field.field().1;
    assert!(seen.contains_rect(field.place("(sin x)")), "{seen}");
    field.clicks_on("graph");
    field.rests();
    assert!(field.desk().text().place().is_none() && field.says(&node));
}

/// Who has chosen a node and goes elsewhere in the text then stays there: with a finding, and by hand, also where the place
/// of the node is known only later.
#[test]
fn a_node_chosen_before_calls_nobody_back() {
    let areas = Areas::read("(beside 1 (tabs 1 graph text) 1 (tabs 1 picture controls))");
    let (folder, mut field, ..) = with_a_finding("before", areas.unwrap());
    let ton = folder
        .project("show.fuga")
        .files()
        .nth(1)
        .unwrap()
        .name
        .clone();
    field.desk().hears(News::Told(Told::Findings(vec![Placed {
        code: "E-NAME-01".to_string(),
        file: ton,
        line: 12,
        error: true,
    }])));
    field.rests();
    field.clicks_on("sin");
    field.clicks_on("E-NAME-01  ton.fuga line 12");
    field.rests();
    let is_at_the_beginning = |field: &Field| {
        let seen = field.field().1;
        seen.contains_rect(field.place("(defop leise"))
    };
    assert!(is_at_the_beginning(&field));

    let (folder, mut field, ton, _) = with_a_finding("later", Areas::default());
    field.clicks_on("ton");
    let windows = |text: &str| text.replace('\n', "\r\n");
    folder.writes("ton.fuga", &windows(&ton.replace("cos", "coss")));
    field.rests();
    field.clicks_on("sin");
    field.rests();
    assert!(is_at_the_beginning(&field), "nobody knows its place yet");
    field.goes_before("s x))\n; Noch");
    field.presses(Modifiers::NONE, Key::Delete);
    field.sends();
    field.rests();
    assert_eq!(folder.holds("ton.fuga"), windows(&ton));
    assert!(is_at_the_beginning(&field));
}

/// The file to which one wants to go can be gone before the text is seen.
#[test]
fn a_line_can_be_gone_already() {
    let long = format!(
        "(module ton)\n{}(defop laut [] -> Float 1.0)",
        "\n".repeat(200)
    );
    let show = "(module show)\n(use ton)\n(laut)";
    let folder = Folder::of("gone-already", &[("a.fuga", show), ("ton.fuga", &long)]);
    let project = folder.project("a.fuga");
    let mut field = Field::of(&project);
    folder.writes("a.fuga", PROGRAM);
    let Shows::Text(text) = &mut field.shows else {
        unreachable!();
    };
    text.goes_to(&project.files().nth(1).unwrap().name, 202);
    let project = folder.project("a.fuga");
    assert_eq!(project.files().count(), 1);
    field.has(&project);
    assert_eq!(field.text(), PROGRAM);
}

/// What one has typed in a file stays there, also when the program is another version, or does not have the file any more.
#[test]
fn what_is_typed_stays_whatever_the_program_is() {
    let files = [
        ("show.fuga", "(module show)\n(use abend.ton)\n(+ 1 2)"),
        ("ton.fuga", "(module abend.ton)\n(defop laut [] 1.0)"),
    ];
    let folder = Folder::of("stays", &files);
    let mut field = Field::of(&folder.project("show.fuga"));
    field.clicks_on("ton");
    field.goes_before("1.0");
    field.types("2");
    let typed = field.text().to_string();
    assert!(typed.contains("21.0"));
    folder.writes("show.fuga", "(module show)\n(+ 1 2)");
    field.has(&folder.project("show.fuga"));
    assert_eq!(field.text(), typed);
    field.sends();
    assert_eq!(folder.holds("ton.fuga"), typed);
}

/// A node on which one clicks in the graph comes into sight, in the file in which it stands.
#[test]
fn a_node_of_the_graph_is_found() {
    let head = "; Noch eine Zeile\n".repeat(300);
    let ton = format!("{head}(module abend.ton)\n(defop laut [(x Float)] -> Float (sin x))");
    let files = [
        ("show.fuga", "(module show)\n(use abend.ton)\n(laut 1.0)"),
        ("ton.fuga", &*ton),
    ];
    let folder = Folder::of("node", &files);
    let project = folder.project("show.fuga");
    let mut desk = Desk::new("show.fuga".to_string(), Size::Unknown);
    desk.hears(News::Begins(project.performing()));
    let mut field = Field::with(Shows::Desk(Box::new(desk), Box::default()));
    let begin = Instant::now();
    let place = loop {
        let Shows::Desk(desk, _) = &field.shows else {
            unreachable!();
        };
        if let Some(place) = desk.sheet().place_of("sin") {
            break place;
        }
        assert!(begin.elapsed() < Duration::from_secs(20), "no graph");
        std::thread::sleep(Duration::from_millis(1));
        field.frame(Vec::new());
    };
    field.clicks(place.center());
    field.rests();
    assert_eq!(field.text(), ton);
    let seen = field.field().1;
    assert!(seen.contains_rect(field.place("(sin x)")), "{seen}");
}

/// Where the file is not there any more, what is typed stays, and the area says why it is not sent.
#[test]
fn a_file_that_is_gone_is_not_written() {
    let folder = Folder::of("gone", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("1.0");
    field.types("1");
    let path = folder.0.join("a.fuga");
    std::fs::remove_file(&path).unwrap();
    field.sends();
    assert!(!path.exists());
    assert!(field.text().contains("11.0"), "what is typed stays");
    let says = |of: &(TextShape, Rect)| of.0.galley.text().contains("a.fuga: ");
    assert!(field.texts.iter().any(says));
}

/// Below the word that one types stand those that begin like it, and Tab takes the marked one. One step back brings what
/// one has typed.
#[test]
fn a_word_is_taken_from_the_list() {
    let folder = Folder::of("words", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.learns();
    field.goes_before("\n      b");
    field.writes(" (s");
    assert!(field.list().is_none(), "a letter alone opens none");
    field.writes("mo");
    let (marked, all) = field.list().expect("some words begin so");
    assert!(all.contains(&"smoothstep") && all.iter().all(|of| of.starts_with("smo")));
    let first = marked.to_string();
    // What the marked one does stands below them.
    let words = of_a_node(&first).unwrap();
    assert!(field.says(&plain(&words.says)) && field.says(&plain(&words.more)));
    field.presses(Modifiers::NONE, Key::Tab);
    assert!(field.list().is_none());
    assert_eq!(
        field.text(),
        PROGRAM.replace("1.0", &format!("1.0 ({first}"))
    );
    field.presses(Modifiers::COMMAND, Key::Z);
    assert_eq!(field.text(), PROGRAM.replace("1.0", "1.0 (smo"));

    // One goes down to another one, which Enter takes then.
    let mut field = Field::of(&folder.project("a.fuga"));
    field.learns();
    field.goes_before("\n      b");
    field.writes(" (smo");
    field.presses(Modifiers::NONE, Key::ArrowDown);
    let second = field.list().unwrap().0.to_string();
    assert_ne!(first, second);
    field.presses(Modifiers::NONE, Key::Enter);
    let typed = PROGRAM.replace("1.0", &format!("1.0 ({second}"));
    assert_eq!(field.text(), typed);
    // And one writes on behind it.
    field.writes(" b ");
    let typed = typed.replace(&second, &format!("{second} b "));
    assert_eq!(field.text(), typed);
}

/// Where what one types comes so late that a key and what follows come at once, each still means what it does alone.
#[test]
fn a_word_is_taken_while_one_types_on() {
    let folder = Folder::of("fast", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.learns();
    field.goes_before("\n      b");
    field.writes(" (smo");
    let key = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let second = field.list().unwrap().1[1].to_string();
    let types = |of: &str| Event::Text(of.to_string());
    field.frame(vec![key(Key::ArrowDown), key(Key::Enter), types(" 2.0)")]);
    field.frame(Vec::new());
    let typed = PROGRAM.replace("1.0", &format!("1.0 ({second} 2.0)"));
    assert_eq!(field.text(), typed);
    // What comes before the key makes another word, for which there is no list yet.
    field.writes(" (smo");
    field.frame(vec![types("x"), key(Key::Tab)]);
    field.frame(Vec::new());
    // So it moves on, as without one.
    let typed = typed.replace("2.0)", "2.0) (smox  ");
    assert_eq!(field.text(), typed);
}

/// One can click on a word of the list, and the hand is in the text again behind that.
#[test]
fn a_click_takes_a_word() {
    let folder = Folder::of("click", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.learns();
    field.goes_before("\n      b");
    field.writes(" (smo");
    let mut lines = field.texts.iter();
    let line = lines.find(|of| of.0.galley.text().starts_with("smoothstep"));
    let line = line.expect("it is in the list").0.clone();
    let line = line.galley.rect.translate(line.pos.to_vec2());
    let word = field.place("smo\n");
    assert!(line.top() > word.bottom(), "the list stands below the word");
    field.clicks(line.center());
    assert!(field.list().is_none());
    field.writes(" ");
    assert_eq!(field.text(), PROGRAM.replace("1.0", "1.0 (smoothstep "));
}

/// Who does not look at the list writes as if there was none.
#[test]
fn the_list_disturbs_nobody() {
    let folder = Folder::of("writes", &[("a.fuga", "\n")]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.learns();
    field.frame(Vec::new());
    let (of, _) = field.field();
    let at = of.pos + Vec2::new(2.0, 4.0);
    field.clicks(at);
    let typed = "(let [abc (smooth now 1.0)\n      de  2.0]\n  abc)";
    for sign in typed
        .replace("\n      ", "\n")
        .replace("\n  abc", "\nabc")
        .chars()
    {
        match sign {
            // What one begins behind a bracket goes to where the form goes on by itself.
            '\n' => field.presses(Modifiers::NONE, Key::Enter),
            sign => field.types(&sign.to_string()),
        }
    }
    assert_eq!(field.text(), format!("{typed}\n"));
    // Escape closes the list alone, and the next one lets go of the text.
    field.writes(" (smo");
    assert!(field.list().is_some());
    field.presses(Modifiers::NONE, Key::Escape);
    assert!(field.list().is_none());
    field.writes("o");
    assert!(
        field.list().is_some(),
        "typing goes on, and the list is there again"
    );
    assert_eq!(field.text(), format!("{typed} (smoo\n"));
    // Where the cursor leaves the word, or Shift chooses, the list has nothing to say.
    field.presses(Modifiers::NONE, Key::ArrowLeft);
    assert!(field.list().is_none());
    field.presses(Modifiers::NONE, Key::ArrowRight);
    assert!(field.list().is_none());
    field.presses(Modifiers::CTRL, Key::Space);
    assert!(field.list().is_some(), "one asks for it");
    field.presses(Modifiers::SHIFT, Key::ArrowUp);
    assert!(field.list().is_none());
    // Without a list Tab moves on.
    for key in [Key::ArrowDown, Key::ArrowDown, Key::Tab] {
        field.presses(Modifiers::NONE, key);
    }
    assert_eq!(field.text(), format!("{typed} (smoo\n  "));
}

/// What comes from elsewhere while the list is open changes nothing in the wrong place.
#[test]
fn a_list_is_of_the_text_that_one_sees() {
    let folder = Folder::of("other", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.learns();
    field.goes_before("\n     b)");
    field.writes(" smo");
    assert!(field.list().is_some());
    let changed = format!("; Noch eine Zeile\n{PROGRAM}");
    folder.writes("a.fuga", &changed);
    field.rests();
    field.presses(Modifiers::NONE, Key::Tab);
    // The list is closed, or it takes the word where it stands by now.
    let before = changed.find("\n     b)").unwrap();
    assert!(field.text().starts_with(&changed[..before]));
    assert!(field.text().ends_with("\n     b))\n"));
}

/// One finds what stands in the text, goes from one place to the next, and puts something else there.
#[test]
fn one_finds_and_replaces() {
    const TEXT: &str = "(let [ton 1.0\n      tonne 2.0]\n  (+ ton tonne ton))\n";
    let folder = Folder::of("finds", &[("a.fuga", TEXT)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("(let");
    field.presses(Modifiers::COMMAND, Key::F);
    field.writes("ton");
    let says = |field: &Field, says: &str| {
        let texts: Vec<&str> = field.texts.iter().map(|of| of.0.galley.text()).collect();
        assert!(field.beside(says).is_some(), "{says}: {texts:?}");
    };
    says(&field, "1 of 5");
    for of in ["2 of 5", "3 of 5"] {
        field.presses(Modifiers::NONE, Key::Enter);
        says(&field, of);
    }
    field.presses(Modifiers::SHIFT, Key::Enter);
    says(&field, "2 of 5");
    field.presses(Modifiers::NONE, Key::F3);
    says(&field, "3 of 5");
    // A word alone is not found in a longer one.
    field.clicks_on(WHOLE);
    says(&field, "2 of 3");
    assert_eq!(field.text(), TEXT);
    // What one replaces is that one, and the next one is chosen.
    let by = field
        .beside("replace with")
        .expect("there is a field for it");
    field.clicks(by.center());
    field.writes("klang");
    field.clicks_on(ONE);
    let once = TEXT.replace("(+ ton", "(+ klang");
    assert_eq!(field.text(), once);
    says(&field, "2 of 2");
    field.clicks_on(ALL);
    let all = "(let [klang 1.0\n      tonne 2.0]\n  (+ klang tonne klang))\n";
    assert_eq!(field.text(), all);
    says(&field, "none");
    // Each of them is one step back.
    field.presses(Modifiers::COMMAND, Key::Z);
    assert_eq!(field.text(), once);
    field.presses(Modifiers::COMMAND, Key::Z);
    assert_eq!(field.text(), TEXT);
    // Nothing of that is in the file as long as one does not send it.
    assert_eq!(folder.holds("a.fuga"), TEXT);
}

/// What one looks for is what is chosen, and what is found is chosen when one goes back into the text.
#[test]
fn what_is_found_is_chosen() {
    const TEXT: &str = "(let [ton 1.0]\n  (+ ton\n     ton))\n";
    let folder = Folder::of("chosen", &[("a.fuga", TEXT)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("ton 1.0");
    for _ in "ton".chars() {
        field.presses(Modifiers::SHIFT, Key::ArrowRight);
    }
    field.presses(Modifiers::COMMAND, Key::F);
    assert!(field.beside("1 of 3").is_some());
    field.presses(Modifiers::NONE, Key::Enter);
    assert!(field.beside("2 of 3").is_some());
    field.presses(Modifiers::NONE, Key::Escape);
    assert!(field.beside("2 of 3").is_none(), "the line is closed");
    field.writes("a");
    assert_eq!(field.text(), TEXT.replace("(+ ton", "(+ a"));
    // Enter in the second field replaces one after the other, and all others stay.
    field.presses(Modifiers::COMMAND, Key::F);
    field.writes("ton");
    let by = field
        .beside("replace with")
        .expect("there is a field for it");
    field.clicks(by.center());
    field.writes("ton2");
    field.presses(Modifiers::NONE, Key::Enter);
    let one = TEXT
        .replace("(+ ton", "(+ a")
        .replace("     ton", "     ton2");
    assert_eq!(field.text(), one);
    field.presses(Modifiers::NONE, Key::Enter);
    assert_eq!(field.text(), one.replace("[ton", "[ton2"));
    // Nothing is found where nothing is sought, and nobody replaces it.
    field.presses(Modifiers::COMMAND, Key::F);
    field.presses(Modifiers::NONE, Key::Backspace);
    field.clicks_on(ALL);
    assert_eq!(field.text(), one.replace("[ton", "[ton2"));
}

/// Another file takes the place of the one in which a list is open, or in which one has found something.
#[test]
fn another_file_has_nothing_of_the_one_before() {
    let long = "(use kurz)\n(let [a 1.0\n      b 2.0]\n  (+ a\n     b))\n";
    let files = [("a.fuga", long), ("kurz.fuga", "(module kurz)\n")];
    let folder = Folder::of("another", &files);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.learns();
    field.goes_before("\n     b)");
    field.writes(" smo");
    assert!(field.list().is_some());
    field.clicks_on("kurz");
    assert!(field.list().is_none());
    field.clicks_on("a *");
    field.goes_before("b 2.0");
    field.presses(Modifiers::COMMAND, Key::F);
    field.writes("b");
    field.presses(Modifiers::NONE, Key::Enter);
    field.clicks_on("kurz");
    field.presses(Modifiers::NONE, Key::F3);
    field.frame(Vec::new());
}

/// What one has typed is not chosen because something was found there before.
#[test]
fn what_is_typed_over_a_found_place_stays() {
    const TEXT: &str = "(let [ton 1.0]\n  (+ ton\n     ton))\n";
    for typed in ["abc", "\u{e4}bc", "ton"] {
        let folder = Folder::of("over", &[("a.fuga", TEXT)]);
        let mut field = Field::of(&folder.project("a.fuga"));
        field.goes_before("(let");
        field.presses(Modifiers::COMMAND, Key::F);
        field.writes("ton");
        field.presses(Modifiers::NONE, Key::Escape);
        field.writes(typed);
        field.presses(Modifiers::COMMAND, Key::F);
        field.presses(Modifiers::NONE, Key::Escape);
        field.writes("x");
        let text = TEXT.replace("[ton", &format!("[{typed}x"));
        assert_eq!(field.text(), text);
    }
}

/// What is chosen from its end to its beginning is the same place.
#[test]
fn one_chooses_from_either_side() {
    const TEXT: &str = "(+ ton\n   ton\n   ton)\n";
    let folder = Folder::of("side", &[("a.fuga", TEXT)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("\n   ton\n");
    for _ in "ton".chars() {
        field.presses(Modifiers::SHIFT, Key::ArrowLeft);
    }
    field.presses(Modifiers::COMMAND, Key::F);
    assert!(field.beside("1 of 3").is_some());
    field.presses(Modifiers::NONE, Key::Enter);
    assert!(field.beside("2 of 3").is_some());
}

/// What was found or marked can be gone in the same moment in which one sees it.
#[test]
fn a_place_can_be_gone_already() {
    const TEXT: &str = "1.0\n2.0\n3.0";
    let folder = Folder::of("gone", &[("a.fuga", TEXT)]);
    let project = folder.project("a.fuga");
    let mut field = Field::of(&project);
    let Shows::Text(text) = &mut field.shows else {
        unreachable!();
    };
    let marked = Marked {
        file: project.program().name.clone(),
        text: TEXT.to_string(),
        piece: 8..11,
    };
    text.marks(Some(marked), true);
    field.rests();
    field.goes_before("1.0");
    field.presses(Modifiers::COMMAND, Key::F);
    field.writes("3.0");
    field.presses(Modifiers::NONE, Key::Escape);
    field.goes_before("1.0");
    for key in [Key::ArrowDown, Key::ArrowDown, Key::End] {
        field.presses(Modifiers::NONE, key);
    }
    let key = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let events = [Key::F3, Key::Backspace, Key::Backspace, Key::Backspace];
    field.frame(events.map(key).to_vec());
    field.frame(Vec::new());
    assert_eq!(field.text(), "1.0\n2.0\n");
}

/// A list that has nothing to offer takes no key, and neither does one that nobody sees.
#[test]
fn a_list_takes_only_keys_that_mean_something_there() {
    let folder = Folder::of("keys", &[("a.fuga", PROGRAM)]);
    let project = folder.project("a.fuga");
    let written = |typed: &str, keys: &[Key]| {
        let mut field = Field::of(&project);
        field.learns();
        field.goes_before("\n      b");
        field.writes(typed);
        assert!(field.list().is_some(), "{typed}");
        for key in keys {
            field.presses(Modifiers::NONE, *key);
        }
        field.text().to_string()
    };
    // One word that is typed already, and one beside a name of one's own: Tab, down and Enter do what they always do.
    let tab = written(" now", &[Key::Tab]);
    assert_eq!(tab, PROGRAM.replace("1.0", "1.0 now  "));
    let line = written(" ab", &[Key::ArrowDown, Key::Enter]);
    assert!(line.contains("1.0 ab\n") && line.lines().count() == PROGRAM.lines().count() + 1);
    // Up and down in the list, and out of it again.
    let one = written(
        " smo",
        &[Key::ArrowDown, Key::ArrowUp, Key::ArrowUp, Key::Enter],
    );
    assert!(one.contains("1.0 smo\n") && one.lines().count() == PROGRAM.lines().count() + 1);

    // Where one has scrolled the word away.
    let long = format!("{PROGRAM}{}", "; Noch eine Zeile\n".repeat(200));
    let folder = Folder::of("sight", &[("a.fuga", &long)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.learns();
    field.goes_before("\n      b");
    field.writes(" smo");
    let at = field.place("1.0 smo").center();
    field.frame(vec![Event::PointerMoved(at)]);
    for _ in 0..40 {
        field.frame(vec![Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: Vec2::new(0.0, -5.0),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        }]);
    }
    assert!(field.place("1.0 smo").bottom() < 0.0, "it is out of sight");
    field.presses(Modifiers::NONE, Key::Tab);
    assert_eq!(field.text(), long.replace("1.0", "1.0 smo  "));
}

/// A name is a whole word also where a field of it begins, and a number not where its point stands.
#[test]
fn a_field_ends_a_word() {
    const TEXT: &str = "(+ p\n   p.uv\n   a.p\n   pp\n   -1\n   -1.5)\n";
    let folder = Folder::of("whole", &[("a.fuga", TEXT)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("(+");
    field.presses(Modifiers::COMMAND, Key::F);
    field.writes("p");
    field.clicks_on(WHOLE);
    assert!(field.beside("1 of 2").is_some());
    let by = field
        .beside("replace with")
        .expect("there is a field for it");
    field.clicks(by.center());
    field.writes("q");
    field.clicks_on(ALL);
    let text = TEXT.replace("(+ p", "(+ q").replace("p.uv", "q.uv");
    assert_eq!(field.text(), text);
    field.presses(Modifiers::COMMAND, Key::F);
    field.writes("-1");
    assert!(field.beside("1 of 1").is_some());
}

/// The line leaves the cursor and what is chosen in the text as they are, however one comes and goes.
#[test]
fn the_line_moves_no_cursor() {
    const TEXT: &str = "(let [ton 1.0]\n  (+ ton\n     2.0))\n";
    let folder = Folder::of("cursor", &[("a.fuga", TEXT)]);
    let project = folder.project("a.fuga");
    // Once more the key that opens it.
    let mut field = Field::of(&project);
    field.goes_before("2.0");
    for key in [Key::F, Key::F] {
        field.presses(Modifiers::COMMAND, key);
    }
    field.presses(Modifiers::NONE, Key::Escape);
    field.writes("z");
    assert_eq!(field.text(), TEXT.replace("2.0", "z2.0"));

    // Whoever puts the cursor behind a found place has not chosen that.
    for goes_over_the_field in [false, true] {
        let mut field = Field::of(&project);
        field.goes_before("(let");
        field.presses(Modifiers::COMMAND, Key::F);
        field.writes("ton");
        field.goes_before(" 1.0]");
        if goes_over_the_field {
            let by = field
                .beside("replace with")
                .expect("there is a field for it");
            field.clicks(by.center());
        }
        field.clicks_on("x");
        field.writes("2");
        assert_eq!(field.text(), TEXT.replace("[ton", "[ton2"));
    }
}

/// What was found is not chosen any more when another editor has written something else there.
#[test]
fn what_was_found_can_be_another_text() {
    for (before, after) in [
        ("; xton\n1.0\n2.0\n", "; \u{fc}be\n1.0\n2.0\n"),
        ("(+ a ton)\n", "(+ abc d)\n"),
    ] {
        let folder = Folder::of("outside", &[("a.fuga", before)]);
        let mut field = Field::of(&folder.project("a.fuga"));
        let first: String = before.chars().take(3).collect();
        field.goes_before(&first);
        field.presses(Modifiers::COMMAND, Key::F);
        field.writes("ton");
        folder.writes("a.fuga", after);
        field.rests();
        field.presses(Modifiers::NONE, Key::Escape);
        field.writes("z");
        assert_eq!(field.text().replacen('z', "", 1), after);
    }
}

/// A click on what stands below the words changes nothing, and one types on.
#[test]
fn a_click_beside_the_words_changes_nothing() {
    let folder = Folder::of("beside", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.learns();
    field.goes_before("\n      b");
    field.writes(" (smo");
    let (marked, _) = field.list().unwrap();
    let marked = format!("{marked} ");
    let below = |of: &&(TextShape, Rect)| of.0.galley.text().starts_with(&marked);
    let of = &field
        .texts
        .iter()
        .rfind(below)
        .expect("it says what it takes")
        .0;
    let at = of.galley.rect.translate(of.pos.to_vec2()).center();
    field.clicks(at);
    assert!(field.list().is_some());
    field.writes("ot");
    assert_eq!(field.text(), PROGRAM.replace("1.0", "1.0 (smoot"));
}

/// What a method of writing with several keys to a sign gives is typed, too, and a word that changes in the same moment is
/// not taken.
#[test]
fn a_list_follows_what_is_typed() {
    let folder = Folder::of("follows", &[("a.fuga", PROGRAM)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.learns();
    field.goes_before("\n      b");
    field.writes(" (");
    for sign in ["s", "m", "o"] {
        field.frame(vec![Event::Ime(ImeEvent::Commit(sign.to_string()))]);
        field.frame(Vec::new());
    }
    assert!(field.list().is_some());
    let key = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    field.frame(vec![key(Key::Backspace), key(Key::Tab)]);
    field.frame(Vec::new());
    assert_eq!(field.text(), PROGRAM.replace("1.0", "1.0 (sm  "));
}

/// Two files, the first of which uses the second.
const SHOW: &str = "\
(module show)
(use ton)
(let [x 1.0
      y (let [x 2.0] (abs x))]
  (laut (+ x y)))
";
const TON: &str = "\
(module ton)
; laut is loud
(defop leise [(x Float)] -> Float (cos x))
(defop laut [(x Float)] -> Float (leise x))
";

fn with_two_files(name: &str) -> (Folder, Field) {
    let folder = Folder::of(name, &[("show.fuga", SHOW), ("ton.fuga", TON)]);
    let field = Field::of(&folder.project("show.fuga"));
    (folder, field)
}

/// One clicks with the key held while the file becomes a shorter one.
#[test]
fn the_text_changes_on_the_way() {
    let short = "(let [a 1.0] a)\n";
    let long = format!("{short}{}(let [ende 1.0] ende)\n", "; ä\n".repeat(20));
    let folder = Folder::of("changes", &[("a.fuga", &long)]);
    // It looks at its files not in each frame, so one of these comes between the click and what follows it.
    for frames in 0..16 {
        folder.writes("a.fuga", &long);
        let mut field = Field::of(&folder.project("a.fuga"));
        let at = field.place("ende)").center();
        folder.writes("a.fuga", short);
        (0..frames).for_each(|_| field.frame(Vec::new()));
        field.clicks_with(Modifiers::COMMAND, at);
        field.rests();
        assert_eq!(field.text(), short);
    }
}

/// From a call one goes to its operator in another file, from there to the next one, and back in as many steps.
#[test]
fn one_goes_to_a_definition_and_back() {
    let (_folder, mut field) = with_two_files("definition");
    let goes = |field: &mut Field| field.presses(Modifiers::NONE, Key::F12);
    let returns = |field: &mut Field| field.presses(Modifiers::ALT, Key::ArrowLeft);
    field.goes_before("aut (+");
    goes(&mut field);
    assert_eq!(field.text(), TON);
    field.goes_before("eise x)");
    goes(&mut field);
    // Whoever is at the place itself does not leave it, so that is no step.
    goes(&mut field);
    returns(&mut field);
    field.types("1");
    assert_eq!(field.text(), TON.replace("(leise x", "(l1eise x"));
    field.presses(Modifiers::NONE, Key::Backspace);
    returns(&mut field);
    field.types("2");
    assert_eq!(field.text(), SHOW.replace("(laut", "(l2aut"));
    // There is no step more, and the hand stays.
    returns(&mut field);
    field.types("3");
    assert_eq!(field.text(), SHOW.replace("(laut", "(l23aut"));
}

/// LET-04: of two bindings that are called the same the nearest one is meant. A click with the key held leads there, and a
/// button does, too.
#[test]
fn one_goes_to_the_nearest_binding() {
    for piece in ["x))]", "x y)"] {
        let (_folder, mut field) = with_two_files("nearest");
        let given = if piece == "x))]" { "x 2.0" } else { "x 1.0" };
        let at = field.place(piece).center();
        field.clicks_with(Modifiers::COMMAND, at);
        field.frame(Vec::new());
        field.types("1");
        assert_eq!(field.text(), SHOW.replace(given, &format!("1{given}")));
    }
    let (_folder, mut field) = with_two_files("button");
    field.goes_before("x y)");
    field.clicks_on(TO_IT);
    field.rests();
    field.clicks_on(BACK);
    field.rests();
    field.types("1");
    assert_eq!(field.text(), SHOW.replace("x y)", "1x y)"));
}

/// What is typed counts, sent or not, and the way back leads to the same sign, also where lines have come before it. While
/// nobody can read what is typed the program says it.
#[test]
fn what_is_typed_has_its_definition() {
    let (_folder, mut field) = with_two_files("typed");
    field.goes_before("(laut (+");
    field.types("(neu 1.0)\n");
    field.goes_before("(module");
    field.types("(defop neu [(z Float)] -> Float z)\n");
    field.goes_before("eu 1.0");
    field.presses(Modifiers::NONE, Key::F12);
    field.types("ganz-\n\n");
    assert!(field.text().starts_with("(defop ganz-\n\nneu [(z"));
    field.presses(Modifiers::ALT, Key::ArrowLeft);
    field.types("1");
    assert!(field.text().contains("(n1eu 1.0)"));

    let (_folder, mut field) = with_two_files("unread");
    field.goes_before("(let [x 1.0");
    field.types("(laut-er (");
    field.goes_before("aut (+");
    field.presses(Modifiers::NONE, Key::F12);
    assert_eq!(field.text(), TON);
    // What is typed there stands in no program yet.
    field.presses(Modifiers::ALT, Key::ArrowLeft);
    field.goes_before("aut-er");
    field.presses(Modifiers::NONE, Key::F12);
    assert!(field.says(&format!("laut-er: {NOWHERE}")));
}

/// A name of the library has no place in the program, so it is said what it takes and gives, as in the list of words. Of a
/// name that nobody knows it says so, until one goes on.
#[test]
fn a_name_of_the_library_says_what_it_is() {
    let (_folder, mut field) = with_two_files("library");
    field.learns();
    field.goes_before("bs x)");
    field.presses(Modifiers::NONE, Key::F12);
    assert_eq!(field.list(), Some(("abs", vec!["abs"])));
    field.presses(Modifiers::NONE, Key::Escape);
    assert_eq!(field.list(), None);
    assert_eq!(field.text(), SHOW);
    // The button does the same.
    field.goes_before("bs x)");
    field.clicks_on(TO_IT);
    field.rests();
    assert_eq!(field.list(), Some(("abs", vec!["abs"])));
    field.goes_before("se ton");
    field.presses(Modifiers::NONE, Key::F12);
    assert!(field.says(&format!("use: {NOWHERE}")));
    field.goes_before("x y)");
    assert!(!field.says(NOWHERE));
}

/// Of a name that only its own module sees it says no more than that.
#[test]
fn a_name_that_is_not_seen_says_so() {
    let ton = TON.replace("(module ton)", "(module ton :private [laut])");
    let folder = Folder::of("unseen", &[("show.fuga", SHOW), ("ton.fuga", &ton)]);
    let mut field = Field::of(&folder.project("show.fuga"));
    field.learns();
    field.goes_before("aut (+");
    field.presses(Modifiers::NONE, Key::F12);
    assert!(field.says(&format!("laut: {NOWHERE}")));
    assert_eq!(field.text(), SHOW);
}

/// The graph follows to the node of the definition, as with a click.
#[test]
fn the_graph_follows_to_a_definition() {
    let (_folder, mut field, _, last) = with_a_finding("follows", Areas::default());
    field.clicks_on(&format!("E-NAME-01  ton.fuga line {last}"));
    field.rests();
    field.clicks_on("show");
    field.rests();
    field.goes_before("aut 1.0");
    field.presses(Modifiers::NONE, Key::F12);
    field.rests();
    assert!(field.says(&format!("line {}:  ", last - 1)));
    field.presses(Modifiers::ALT, Key::ArrowLeft);
    field.rests();
    assert!(field.says("line 3:  (laut 1.0)"));
}

/// One finds in all files of the program: the places of the next file come behind those of this one, and each file stands
/// below with their number.
#[test]
fn one_finds_in_all_files() {
    let (_folder, mut field) = with_two_files("everywhere");
    field.goes_before("(module");
    field.presses(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    field.writes("x");
    let counts = [SHOW, TON].map(|of| of.matches('x').count());
    let all: usize = counts.iter().sum();
    let stands = |field: &Field, k: usize, text: &str| {
        assert!(field.beside(&format!("{k} of {all}")).is_some(), "{k}");
        assert_eq!(field.text(), text);
    };
    stands(&field, 1, SHOW);
    for (title, count) in ["show", "ton"].iter().zip(counts) {
        assert!(field.beside(&format!("{title}  {count}")).is_some());
    }
    for k in 2..=all {
        field.presses(Modifiers::NONE, Key::Enter);
        stands(&field, k, if k > counts[0] { TON } else { SHOW });
    }
    // Behind the last one comes the first again, and before that the last.
    field.presses(Modifiers::NONE, Key::Enter);
    stands(&field, 1, SHOW);
    field.presses(Modifiers::SHIFT, Key::Enter);
    stands(&field, all, TON);
    field.clicks_on(&format!("show  {}", counts[0]));
    stands(&field, 1, SHOW);
    // There one has the hand in the text, and going on into the next file it stays in the text.
    field.presses(Modifiers::SHIFT, Key::F3);
    stands(&field, all, TON);
    field.presses(Modifiers::NONE, Key::F3);
    stands(&field, 1, SHOW);
    // Without the sign one looks only in the file that is open.
    field.clicks_on(EVERYWHERE);
    assert!(field.beside(&format!("1 of {}", counts[0])).is_some());
    field.clicks_on(EVERYWHERE);
    stands(&field, 1, SHOW);
    field.goes_before("(module");
    field.presses(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    field.writes("module ton");
    assert!(field.beside("1 of 1").is_some());
    assert_eq!(field.text(), TON);
    field.presses(Modifiers::NONE, Key::Escape);
    field.types("module hall");
    assert_eq!(field.text(), TON.replace("module ton", "module hall"));
}

/// One replaces in all files, which is said, and nothing of it is written until one sends it. All of it is sent at once, so
/// no version performs with a half of it, and one step takes it back.
#[test]
fn one_replaces_in_all_files_and_sends_them_together() {
    let (folder, mut field) = with_two_files("together");
    let program = folder.0.join("show.fuga");
    let (_, mut watched) = Watched::gathered(&program, from_ref(&folder.0), None).unwrap();
    field.goes_before("(module");
    field.presses(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    field.writes("laut");
    let by = field.beside("replace with").expect("a field for it");
    field.clicks(by.center());
    field.writes("hall");
    field.clicks_on(ALL);
    let places = SHOW.matches("laut").count() + TON.matches("laut").count();
    let said = format!("{places} replaced in 2 files");
    assert!(field.beside(&said).is_some(), "it says so");
    let [show, ton] = [SHOW, TON].map(|of| of.replace("laut", "hall"));
    assert_eq!(field.text(), show);
    assert_eq!(folder.holds("show.fuga"), SHOW);
    assert_eq!(folder.holds("ton.fuga"), TON);

    // Who has opened the line anew is not told of that any more.
    field.presses(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    assert!(field.beside(&said).is_none());

    // Someone looks at the files all the time meanwhile.
    let versions = std::thread::spawn(move || {
        let begin = Instant::now();
        let mut versions = Vec::new();
        while begin.elapsed() < Duration::from_secs(20) && versions.is_empty() {
            versions.extend(watched.look());
        }
        versions
    });
    field.clicks_on(TOGETHER);
    assert_eq!(folder.holds("show.fuga"), show);
    assert_eq!(folder.holds("ton.fuga"), ton);
    let versions = versions.join().unwrap();
    let first = versions[0].as_ref().expect("it can be read");
    let texts: Vec<&str> = first.files().map(|of| of.text.as_str()).collect();
    assert_eq!(texts, [&show, &ton]);
    assert!(field.beside(TOGETHER).is_none(), "nothing is left to send");

    // One goes on in the text at once, and one step takes it back in both.
    field.presses(Modifiers::COMMAND, Key::Z);
    assert_eq!(field.text(), SHOW);
    field.clicks_on("ton *");
    assert_eq!(field.text(), TON);
    field.goes_before("(module");
    // The keys send all as well.
    field.presses(Modifiers::COMMAND | Modifiers::SHIFT, Key::Enter);
    assert_eq!(folder.holds("show.fuga"), SHOW);
    assert_eq!(folder.holds("ton.fuga"), TON);
}

/// In a file that is not open the cursor stays where it is, too, also between two places of one line.
#[test]
fn each_cursor_stays_where_it_is() {
    let (_folder, mut field) = with_two_files("cursors");
    field.clicks_on("ton");
    field.goes_before("leise x)");
    field.clicks_on("show");
    field.goes_before("(module");
    field.presses(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    field.writes("x");
    let by = field.beside("replace with").expect("a field for it");
    field.clicks(by.center());
    field.writes("welle");
    field.clicks_on(ALL);
    field.clicks_on("ton *");
    let ton = TON.replace('x', "welle");
    assert_eq!(field.text(), ton);
    // There stands the name of the first operator.
    field.clicks_on(TO_IT);
    field.rests();
    field.types("s");
    assert_eq!(field.text(), ton.replace("(defop leise", "(defop sleise"));
}

/// Where one of the files cannot be written, as somebody else has changed the same line in it, none is.
#[test]
fn half_of_it_is_never_sent() {
    let (folder, mut field) = with_two_files("half");
    field.goes_before("1.0");
    field.types("2");
    field.clicks_on("ton");
    field.goes_before("cos x");
    field.types("a");
    // It has not looked at the file since, so it finds that only now.
    let other = TON.replace("cos x", "sin x");
    folder.writes("ton.fuga", &other);
    field.clicks_on("show *");
    field.goes_before("(module");
    field.presses(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
    assert!(field.beside(TORN).is_some());
    assert!(field.text().contains("acos x"), "one sees which it is");
    assert_eq!(folder.holds("show.fuga"), SHOW);
    assert_eq!(folder.holds("ton.fuga"), other);
    field.clicks_on(KEEPS);
    field.clicks_on(TOGETHER);
    assert!(folder.holds("show.fuga").contains("21.0"));
    assert!(folder.holds("ton.fuga").contains("acos x"));

    // Nor where a file is gone.
    field.goes_before("cos x");
    field.types("b");
    field.clicks_on("show");
    field.goes_before("1.0");
    field.types("3");
    let shown = folder.holds("show.fuga");
    std::fs::remove_file(folder.0.join("ton.fuga")).unwrap();
    field.goes_before("(module");
    field.presses(Modifiers::COMMAND | Modifiers::SHIFT, Key::Enter);
    assert_eq!(folder.holds("show.fuga"), shown);
    assert!(field.says("ton.fuga: "));
    assert!(field.text().contains("abcos x"));
}

/// Where the last of the files cannot be written, the first has its text again, and one is told why until one sends again.
#[test]
fn what_cannot_be_sent_is_said_until_one_sends_again() {
    let (folder, mut field) = with_two_files("locked");
    for (title, before) in [("show", "1.0"), ("ton", "cos x")] {
        field.clicks_on(title);
        field.goes_before(before);
        field.types(if title == "show" { "2" } else { "a" });
    }
    let last = folder.0.join("ton.fuga");
    let open = std::fs::metadata(&last).unwrap().permissions();
    let mut locked = open.clone();
    locked.set_readonly(true);
    std::fs::set_permissions(&last, locked).unwrap();
    field.clicks_on(TOGETHER);
    std::fs::set_permissions(&last, open).unwrap();
    assert_eq!(folder.holds("show.fuga"), SHOW);
    assert_eq!(folder.holds("ton.fuga"), TON);
    assert!(field.says("ton.fuga: "));
    field.clicks_on(TOGETHER);
    assert!(folder.holds("show.fuga").contains("21.0"));
    assert!(folder.holds("ton.fuga").contains("acos x"));
    assert!(!field.says("ton.fuga: "));
}

/// The line for finding can send, too. Where the text becomes another one by that, the place that was chosen is not known
/// any more.
#[test]
fn one_sends_from_the_line_that_finds() {
    let folder = Folder::of("find-sends", &[("a.fuga", "; Der\ry\n(sin x)\n; x")]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("y\n");
    field.presses(Modifiers::NONE, Key::Enter);
    field.presses(Modifiers::COMMAND, Key::F);
    field.writes("x");
    field.presses(Modifiers::SHIFT, Key::Enter);
    assert!(field.beside("2 of 2").is_some());
    field.presses(Modifiers::COMMAND, Key::Enter);
    let sent = "; Der\r\ny\n(sin x)\n; x";
    assert_eq!(folder.holds("a.fuga"), sent);
    assert_eq!(field.text(), sent.replace("\r\n", "\n"));
    field.presses(Modifiers::NONE, Key::Escape);
    field.types("y");
    assert_eq!(field.text(), sent.replace("\r\n", "\n") + "y");
}

/// What is left from the program before is no file of this one: it is found and sent only by itself.
#[test]
fn a_file_of_another_program_stays_out_of_it() {
    let (folder, mut field) = with_two_files("others");
    folder.writes("vorher.fuga", "; laut\n(sin 1.0)\n; Ende\n; Ende\n");
    field.goes_before("1.0");
    field.types("2");
    field.has(&folder.project("vorher.fuga"));
    field.clicks_on("vorher");
    field.goes_before("1.0");
    field.types("3");
    field.presses(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    field.writes("laut");
    assert!(field.beside("1 of 1").is_some());
    assert!(field.beside(TOGETHER).is_none());
    field.presses(Modifiers::COMMAND | Modifiers::SHIFT, Key::Enter);
    assert!(folder.holds("vorher.fuga").contains("31.0"));
    assert_eq!(folder.holds("show.fuga"), SHOW);
    field.clicks_on("show *");
    field.goes_before("21.0");
    field.sends();
    assert!(folder.holds("show.fuga").contains("21.0"));
}

/// A name gets another one in all files, as one sees them. One step takes it back in all of them, and one brings it again.
#[test]
fn a_name_gets_another_one_everywhere() {
    let (folder, mut field) = with_two_files("rename");
    // What one has typed counts, sent or not.
    field.goes_before("(laut");
    field.types("(leise 2.0) ");
    let typed = SHOW.replace("(laut", "(leise 2.0) (laut");
    let [show, ton] = [&typed, TON].map(|of| {
        // The comment stays as it is.
        of.replace("(laut", "(hell")
            .replace("defop laut", "defop hell")
    });
    field.goes_before("aut (+");
    field.presses(Modifiers::NONE, Key::F2);
    assert!(field.beside("2 places in 2 files").is_some());
    field.writes("hell");
    field.presses(Modifiers::NONE, Key::Enter);
    field.rests();
    assert_eq!(field.text(), show);
    assert!(field.says("hell: 2 places in 2 files"));
    // The hand is in the text again, behind the new name.
    field.types("x");
    assert_eq!(field.text(), show.replace("(hell", "(hellx"));
    field.presses(Modifiers::NONE, Key::Backspace);
    field.clicks_on("ton *");
    assert_eq!(field.text(), ton);
    assert_eq!(folder.holds("ton.fuga"), TON, "nothing is sent");

    let steps = |field: &mut Field, keys: Modifiers, key: Key, [show, ton]: [&str; 2]| {
        field.goes_before("(module");
        field.presses(keys, key);
        let (title, text, sent) = match field.text() == show {
            true => ("ton", ton, TON),
            false => ("show", show, SHOW),
        };
        let sign = if text == sent { "" } else { " *" };
        field.clicks_on(&format!("{title}{sign}"));
        assert_eq!(field.text(), text);
    };
    steps(&mut field, Modifiers::COMMAND, Key::Z, [&typed, TON]);
    steps(
        &mut field,
        Modifiers::COMMAND | Modifiers::SHIFT,
        Key::Z,
        [&show, &ton],
    );
    steps(&mut field, Modifiers::COMMAND, Key::Z, [&typed, TON]);
    steps(&mut field, Modifiers::COMMAND, Key::Y, [&show, &ton]);
    // What one has typed behind that goes back first, and only there.
    field.goes_before("(module");
    let there = field.text().to_string();
    field.types("; new\n");
    field.presses(Modifiers::COMMAND, Key::Z);
    assert_eq!(field.text(), there);
    steps(&mut field, Modifiers::COMMAND, Key::Z, [&typed, TON]);
}

/// Where one has typed on in one of the files, a step in another one goes back only there, and it says so. What one types
/// behind a step back is what comes again.
#[test]
fn a_step_that_goes_back_in_one_file_says_so() {
    let renamed = |name: &str| {
        let (folder, mut field) = with_two_files(name);
        field.goes_before("aut (+");
        field.presses(Modifiers::NONE, Key::F2);
        field.writes("hell");
        field.presses(Modifiers::NONE, Key::Enter);
        field.rests();
        (folder, field)
    };
    let (_folder, mut field) = renamed("alone");
    field.clicks_on("ton *");
    field.goes_before("(module");
    field.types("; new\n");
    let ton = field.text().to_string();
    field.clicks_on("show *");
    field.goes_before("(module");
    field.presses(Modifiers::COMMAND, Key::Z);
    assert_eq!(field.text(), SHOW);
    assert!(field.says(&format!("{ALONE} ton")));
    field.clicks_on("ton *");
    assert_eq!(field.text(), ton);

    // The other file keeps the change alone, and what one had typed there goes back first.
    field.goes_before("(module");
    field.presses(Modifiers::COMMAND, Key::Z);
    field.goes_before("(module");
    field.presses(Modifiers::COMMAND, Key::Z);
    assert_eq!(field.text(), TON);
    field.clicks_on("show");
    assert_eq!(field.text(), SHOW);

    // Two names one after the other: each step says it.
    let (_folder, mut field) = renamed("twice");
    field.goes_before("ell (+");
    field.presses(Modifiers::NONE, Key::F2);
    field.writes("grell");
    field.presses(Modifiers::NONE, Key::Enter);
    field.rests();
    field.clicks_on("ton *");
    field.goes_before("(module");
    field.types("; new\n");
    field.clicks_on("show *");
    for was in ["hell", "laut"] {
        field.goes_before("(module");
        field.presses(Modifiers::COMMAND, Key::Z);
        assert_eq!(field.text(), SHOW.replace("(laut", &format!("({was}")));
        assert!(field.says(&format!("{ALONE} ton")), "{was}");
    }

    let (_folder, mut field) = renamed("again");
    field.goes_before("(module");
    field.presses(Modifiers::COMMAND, Key::Z);
    assert_eq!(field.text(), SHOW);
    field.goes_before("(module");
    field.types("; new\n");
    let there = field.text().to_string();
    field.presses(Modifiers::COMMAND, Key::Z);
    assert_eq!(field.text(), SHOW);
    field.presses(Modifiers::COMMAND, Key::Y);
    assert_eq!(field.text(), there);
    field.clicks_on("ton");
    assert_eq!(field.text(), TON);
}

/// Where somebody else has written another name there meanwhile, that one stays.
#[test]
fn a_name_that_is_gone_gets_no_other_one() {
    let (folder, mut field) = with_two_files("gone");
    field.clicks_on("ton");
    field.goes_before("eise x)");
    field.presses(Modifiers::NONE, Key::F2);
    let other = TON.replace("(leise x)", "(laut x)");
    folder.writes("ton.fuga", &other);
    field.rests();
    field.writes("hell");
    field.presses(Modifiers::NONE, Key::Enter);
    assert!(field.says(&format!("leise: {GONE}")));
    assert_eq!(field.text(), other);
}

/// What another name changes beside itself is said as well.
#[test]
fn a_new_name_says_what_else_it_changes() {
    let text = "(let [a (random) b 2.0]\n  (+ a b a))\n";
    let folder = Folder::of("beside", &[("a.fuga", text)]);
    let mut field = Field::of(&folder.project("a.fuga"));
    field.goes_before("a (random");
    field.presses(Modifiers::NONE, Key::F2);
    field.writes("noise");
    field.presses(Modifiers::NONE, Key::Enter);
    field.rests();
    let said = "noise: 3 places in 1 file; random gives other numbers by it";
    assert!(field.says(said));
    assert!(field.text().contains("(+ noise b noise))"));
}

/// Where it cannot have the name, the line says why, and one types another one.
#[test]
fn a_name_that_is_taken_is_refused() {
    let (_folder, mut field) = with_two_files("taken");
    field.clicks_on("ton");
    field.goes_before("eise x)");
    field.clicks_on(RENAME);
    field.rests();
    field.writes("laut");
    field.clicks_on(GIVES);
    assert!(field.says("something else has this name: laut"));
    assert_eq!(field.text(), TON);
    field.writes("x");
    assert!(!field.says("something else has this name"));
    field.presses(Modifiers::NONE, Key::Backspace);
    for _ in 0.."laut".len() {
        field.presses(Modifiers::NONE, Key::Backspace);
    }
    field.writes("still");
    field.presses(Modifiers::NONE, Key::Enter);
    field.rests();
    assert_eq!(field.text(), TON.replace("leise", "still"));
    assert!(field.beside(GIVES).is_none());

    // Escape closes the line, and one goes on where one was.
    field.goes_before("x))\n(defop laut");
    field.presses(Modifiers::NONE, Key::F2);
    field.writes("y");
    field.presses(Modifiers::NONE, Key::Escape);
    field.rests();
    assert!(field.beside(GIVES).is_none());
    field.types("z");
    assert_eq!(
        field.text(),
        TON.replace("leise", "still").replace("cos x", "cos zx")
    );

    // A name of the library is none of the program.
    field.presses(Modifiers::NONE, Key::Backspace);
    field.goes_before("os x");
    field.presses(Modifiers::NONE, Key::F2);
    assert!(field.says(NOWHERE));
    assert!(field.beside(GIVES).is_none());
    // Nor is there any in what nobody can read.
    field.types("(");
    field.presses(Modifiers::NONE, Key::F2);
    assert!(field.says("the text cannot be read"));
}
