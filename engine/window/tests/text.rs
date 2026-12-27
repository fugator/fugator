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
use fugator_window::text::{BOTH, TORN, Text};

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
    Desk(Desk, Areas),
}

struct Field {
    context: egui::Context,
    shows: Shows,
    findings: Vec<Placed>,
    /// Each text that is seen, with the place in which it may be seen.
    texts: Vec<(TextShape, Rect)>,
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
        for of in &output.shapes {
            texts(&of.shape, of.clip_rect, &mut self.texts);
        }
        output.drop_without_applying_deltas();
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
    for (button, counts) in [("take the file", &changed), ("keep what is typed", &typed)] {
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

/// A line ends as it did, also where they do not all end the same.
#[test]
fn the_ends_of_the_lines_stay() {
    let crlf = PROGRAM.replace('\n', "\r\n");
    let mixed = PROGRAM.replace("1.0\n", "1.0\r\n");
    for text in [crlf, mixed] {
        let folder = Folder::of("ends", &[("a.fuga", &text)]);
        let mut field = Field::of(&folder.project("a.fuga"));
        assert_eq!(field.text(), PROGRAM);
        field.goes_before("2.0");
        field.presses(Modifiers::NONE, Key::Enter);
        field.sends();
        let expected = text.replace("2.0", "\r\n      2.0");
        assert_eq!(folder.holds("a.fuga"), expected);
    }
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
    let Shows::Text(text) = &mut field.shows else {
        unreachable!();
    };
    text.has(&folder.project("show.fuga"));
    field.rests();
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
    let mut field = Field::with(Shows::Desk(desk, Areas::default()));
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
