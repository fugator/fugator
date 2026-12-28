//! The text of the program without a window: someone types, sends, and meets a file that has changed. What a program gives
//! is not stated here (AGENTS.md rule 30).

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::epaint::TextShape;
use egui::text::CCursor;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2};
use fugator::Size;
use fugator::command::Placed;
use fugator::files::{Root, gathered};
use fugator::project::Project;
use fugator_window::areas::Areas;
use fugator_window::desk::Desk;
use fugator_window::performer::News;
use fugator_window::text::{BOTH, KEEPS, Marked, TAKES, TORN, Text, UNSENT};

/// A folder with these files, that is gone again behind the test.
struct Folder(PathBuf);

impl Folder {
    fn of(name: &str, files: &[(&str, &str)]) -> Folder {
        let name = format!("text-{name}-{}", std::process::id());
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
    Text(Text),
    Desk(Box<Desk>, Areas),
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
        Field::with(Shows::Text(text))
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
            Shows::Desk(desk, _) => desk.lets_go(),
        }
    }

    /// Lets half a second pass, in which it looks at the file more than twice.
    fn rests(&mut self) {
        (0..30).for_each(|_| self.frame(Vec::new()));
    }

    fn clicks(&mut self, at: Pos2) {
        self.frame(vec![Event::PointerMoved(at)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.frame(Vec::new());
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

    fn clicks_on(&mut self, text: &str) {
        let place = self.beside(text).unwrap_or_else(|| panic!("no {text}"));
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
    let (note, line) = (field.beside("E-NAME-01").unwrap(), field.place("2.0"));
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
    assert!(desk.lets_go(), "nothing is typed");
    let mut field = Field::with(Shows::Desk(Box::new(desk), Areas::default()));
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
        let (note, line) = (field.beside("E-NAME-01  W-HINWEIS-01"), field.place("(+ a"));
        let note = note.unwrap();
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
    let mut field = Field::with(Shows::Desk(Box::new(desk), Areas::default()));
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
