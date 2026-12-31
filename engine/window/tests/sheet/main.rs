//! The graph on its sheet without a window: someone's mouse goes in, and what is drawn comes out. What the graph of a
//! text has is no concern of these tests (`../../../tests/graph.rs`), nor what a program gives (AGENTS.md rule 30).

mod chosen;
mod copied;
mod grouped;
mod looks;
mod nodes;
mod score;
mod typed;
mod wires;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::epaint::ColorMode;
use egui::{
    Color32, CursorIcon, Event, Frame, Key, Modifiers, MouseWheelSource, MouseWheelUnit,
    PointerButton, Pos2, RawInput, Rect, Shape, TouchPhase, Vec2,
};
use fugator::Value;
use fugator::graph::Places;
use fugator::graph::look::{CHOSEN, Colour};
use fugator::play::{Head, Held, Seen};
use fugator::project::{File, Project};
use fugator_window::sheet::Sheet;
use fugator_window::text::Marked;

/// Two nodes that a wire joins, one beside them, and a name for each to find it by.
const PROGRAM: &str = "\
(Control level :default 0.5)
(let [first (control level)
      then (sin first)]
  (+ (cos then) (tan 0.5)))";

/// How exact a place is, in points.
const NEAR: f32 = 0.6;

/// A sheet with a pointer, and the words it shows with the places where they stand.
struct Table {
    context: egui::Context,
    sheet: Sheet,
    area: Vec2,
    words: Vec<(String, Rect)>,
    /// Those of the words that are red.
    reds: Vec<String>,
    /// How many boxes and wires stand out, one with dashes as many times as it has some.
    lit: usize,
    /// The same of those that are red.
    wrong: usize,
    /// How many shapes it is made of.
    shapes: usize,
    /// How long it waits for the next frame where nothing asks for one before.
    waits: Duration,
    cursor: CursorIcon,
    /// What was copied last.
    clipboard: String,
}

impl Table {
    fn new(program: &str) -> Table {
        Table::on(program, Vec2::new(900.0, 700.0))
    }

    fn on(program: &str, area: Vec2) -> Table {
        let context = egui::Context::default();
        context.set_fonts(fugator_window::of_this_computer().unwrap());
        let mut table = Table {
            context,
            sheet: Sheet::default(),
            area,
            words: Vec::new(),
            reds: Vec::new(),
            lit: 0,
            wrong: 0,
            shapes: 0,
            waits: Duration::MAX,
            clipboard: String::new(),
            cursor: CursorIcon::Default,
        };
        table.has(program);
        table
    }

    /// A sheet whose program begins and has its places in this file.
    fn with(file: &Path, program: &str) -> Table {
        let mut table = Table::new("");
        table.sheet.keeps_in(file.to_path_buf());
        table.begins(program);
        table
    }

    fn begins(&mut self, text: &str) {
        let project = Project::new(file("a", text), Vec::new()).unwrap();
        self.sheet.begins(project);
        self.settles();
    }

    /// The program has this text from now on, and its graph is laid out.
    fn has(&mut self, text: &str) {
        self.performs(Project::new(file("a", text), Vec::new()).unwrap());
    }

    fn performs(&mut self, project: Project) {
        self.sheet.has(project);
        self.settles();
    }

    /// Waits for the graph.
    fn settles(&mut self) {
        let begin = Instant::now();
        while !self.sheet.is_ready() {
            assert!(begin.elapsed() < Duration::from_secs(20), "no graph");
            std::thread::sleep(Duration::from_millis(1));
            self.frame(Vec::new());
        }
        self.frame(Vec::new());
        self.frame(Vec::new());
    }

    fn frame(&mut self, events: Vec<Event>) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.area)),
            events,
            ..RawInput::default()
        };
        let output = self.context.run_ui(input, |ui| {
            let all = egui::CentralPanel::default().frame(Frame::NONE);
            all.show(ui, |ui| self.sheet.show(ui));
        });
        self.words.clear();
        let Colour(r, g, b) = CHOSEN;
        [self.lit, self.wrong] = [Color32::from_rgb(r, g, b), wires::red()].map(|colour| {
            let shapes = output.shapes.iter();
            shapes.filter(|of| has_line(&of.shape, colour)).count()
        });
        self.shapes = output.shapes.len();
        self.waits = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        self.cursor = output.platform_output.cursor_icon;
        for command in &output.platform_output.commands {
            if let egui::OutputCommand::CopyText(text) = command {
                self.clipboard.clone_from(text);
            }
        }
        for of in &output.shapes {
            words(&of.shape, &mut self.words);
        }
        let reds = output.shapes.iter().filter_map(|of| red_word(&of.shape));
        self.reds = reds.collect();
        output.drop_without_applying_deltas();
    }

    fn drags(&mut self, from: Pos2, to: Pos2) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.frame(vec![button(from, true)]);
        self.frame(vec![Event::PointerMoved(to)]);
        self.frame(vec![button(to, false)]);
        self.frame(Vec::new());
    }

    fn clicks(&mut self, at: Pos2) {
        self.drags(at, at);
        self.settles();
    }

    fn clicks_twice(&mut self, at: Pos2) {
        // Long enough after the click before.
        (0..60).for_each(|_| self.frame(Vec::new()));
        for pressed in [true, false, true, false] {
            self.frame(vec![button(at, pressed)]);
        }
        self.frame(Vec::new());
    }

    /// Takes a node in its middle and lets it go that far away.
    fn puts(&mut self, title: &str, by: Vec2) {
        let from = self.node(title).center();
        self.drags(from, from + by);
        self.settles();
    }

    fn presses(&mut self, modifiers: Modifiers, key: Key) {
        self.taps(modifiers, key);
        self.settles();
    }

    /// Presses a key and does not wait for what comes of it.
    fn taps(&mut self, modifiers: Modifiers, key: Key) {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]);
    }

    /// Turns the wheel, or moves two fingers on a pad.
    fn turns(&mut self, unit: MouseWheelUnit, delta: Vec2, at: Pos2) {
        self.turns_with(Modifiers::NONE, unit, delta, at);
    }

    fn turns_with(&mut self, modifiers: Modifiers, unit: MouseWheelUnit, delta: Vec2, at: Pos2) {
        let wheel = Event::MouseWheel {
            unit,
            delta,
            phase: TouchPhase::Move,
            source: MouseWheelSource::Unknown,
            modifiers,
        };
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![wheel]);
        self.frame(Vec::new());
    }

    fn node(&self, title: &str) -> Rect {
        let place = self.sheet.place_of(title);
        place.unwrap_or_else(|| panic!("no node {title}"))
    }

    /// The place of a word that stands there once.
    fn word(&self, text: &str) -> Rect {
        let mut places = self.words.iter().filter(|(of, _)| of == text);
        let place = places
            .next()
            .unwrap_or_else(|| panic!("no {text} in {:?}", self.words));
        assert!(places.next().is_none(), "{text} stands there twice");
        place.1
    }

    fn shows(&self, text: &str) -> bool {
        self.words.iter().any(|(of, _)| of.contains(text))
    }
}

fn file(name: &str, text: &str) -> File {
    File {
        name: name.to_string(),
        text: text.to_string(),
    }
}

/// A program of this many bindings, each of which takes the one before.
fn chain(bindings: usize) -> String {
    let names: String = (1..=bindings)
        .map(|k| format!("a{k} (sin a{})\n", k - 1))
        .collect();
    format!("(let [a0 1.0\n{names}] a{bindings})")
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn words(shape: &Shape, into: &mut Vec<(String, Rect)>) {
    match shape {
        Shape::Text(text) => {
            let place = text.galley.rect.translate(text.pos.to_vec2());
            into.push((text.galley.text().to_string(), place));
        }
        Shape::Vec(shapes) => shapes.iter().for_each(|of| words(of, into)),
        _ => {}
    }
}

/// A word that is red.
fn red_word(shape: &Shape) -> Option<String> {
    let Shape::Text(of) = shape else { return None };
    let first = of.galley.job.sections.first()?;
    (first.format.color == wires::red()).then(|| of.galley.text().to_string())
}

/// Whether a box or a wire has this colour.
fn has_line(shape: &Shape, colour: Color32) -> bool {
    match shape {
        Shape::Rect(of) => of.stroke.color == colour,
        Shape::Path(of) => of.stroke.color == ColorMode::Solid(colour),
        Shape::LineSegment { stroke, .. } => stroke.color == colour,
        _ => false,
    }
}

fn is_near(a: Rect, b: Rect) -> bool {
    let sides = [a.min - b.min, a.max - b.max];
    sides.iter().all(|by| by.length() < NEAR)
}

/// Each node stands in the area at first, with its word in its box, however wide the letters of the font are.
#[test]
fn the_words_stand_in_their_nodes() {
    for area in [
        Vec2::new(900.0, 700.0),
        Vec2::new(2000.0, 1500.0),
        Vec2::new(400.0, 500.0),
    ] {
        let table = Table::on(PROGRAM, area);
        let sheet = table.sheet.place().unwrap();
        for title in ["sin", "cos", "tan", "+", "control"] {
            let node = table.node(title);
            assert!(sheet.contains_rect(node), "{title} in {area:?}");
            let word = table.word(title);
            assert!(node.contains_rect(word), "{title}: {word:?} in {node:?}");
        }
        assert!(table.node("control").max.y < table.node("sin").min.y);
    }
}

/// The hand that drags the sheet moves everything as far as it goes, but never the whole of it out of sight.
#[test]
fn the_sheet_is_dragged() {
    let mut table = Table::new(PROGRAM);
    let before = table.node("sin");
    let from = Pos2::new(20.0, 400.0);
    let by = Vec2::new(37.0, -21.0);
    table.drags(from, from + by);
    assert!(is_near(table.node("sin"), before.translate(by)));
    // One who drags slowly gets as far.
    let before = table.node("sin");
    table.frame(vec![Event::PointerMoved(from)]);
    table.frame(vec![button(from, true)]);
    (1..=20).for_each(|k| table.frame(vec![Event::PointerMoved(from + k as f32 * by / 20.0)]));
    table.frame(vec![button(from + by, false)]);
    assert!(is_near(table.node("sin"), before.translate(by)));
    for far in [Vec2::new(-1e4, -1e4), Vec2::new(1e4, 1e4)] {
        table.drags(from, from + far);
        let sheet = table.sheet.place().unwrap();
        let main = table.node("main");
        assert!(main.expand(60.0).intersects(sheet), "{main:?}");
    }
}

/// As long as nobody has moved it, all of it is seen, also in a smaller area; then it stays where one has put it.
#[test]
fn it_fits_until_it_is_moved() {
    let small = Vec2::new(600.0, 300.0);
    let mut table = Table::new(PROGRAM);
    table.area = small;
    table.frame(Vec::new());
    let fits = Table::on(PROGRAM, small);
    assert!(is_near(table.node("main"), fits.node("main")));
    table.drags(Pos2::new(5.0, 100.0), Pos2::new(15.0, 105.0));
    let moved = table.node("main");
    table.area = Vec2::new(900.0, 700.0);
    table.frame(Vec::new());
    assert!(is_near(table.node("main"), moved));
    // Also where there was no room for it meanwhile.
    for area in [Vec2::new(60.0, 50.0), Vec2::ZERO, Vec2::new(900.0, 700.0)] {
        table.area = area;
        table.frame(Vec::new());
    }
    assert!(is_near(table.node("main"), moved));
    // Whoever has asked for the whole gets it of the next version, too.
    table.clicks(table.word("whole").center());
    let longer = PROGRAM.replace("(tan 0.5)", "(tan (exp (abs (sqrt (floor 0.5)))))");
    table.has(&longer);
    let whole = Table::on(&longer, table.area);
    assert!(is_near(table.node("main"), whole.node("main")));
}

/// The wheel enlarges it where the pointer is, and turned back it stands as before; it ends at a size at which one still
/// sees something.
#[test]
fn the_wheel_enlarges_at_the_pointer() {
    let mut table = Table::new(PROGRAM);
    let before = table.node("sin");
    let at = before.min;
    let line = MouseWheelUnit::Line;
    table.turns(line, Vec2::new(0.0, 1.0), at);
    let after = table.node("sin");
    let ratio = after.width() / before.width();
    assert!((1.1..1.3).contains(&ratio), "{ratio}");
    assert!((after.min - at).length() < NEAR, "{after:?} {at:?}");
    let word = table.word("sin");
    assert!(after.contains_rect(word), "{word:?} in {after:?}");
    table.turns(line, Vec2::new(0.0, -1.0), at);
    assert!(is_near(table.node("sin"), before));
    for (delta, most) in [(1000.0, 1e4), (-1000.0, 40.0)] {
        table.turns(line, Vec2::new(0.0, delta), at);
        let width = table.node("sin").width();
        assert!(width > 1.0 && width < most, "{width}");
    }
}

/// Two fingers on a pad move it, and enlarge it with the key for that or apart from each other.
#[test]
fn a_pad_moves_it() {
    let mut table = Table::new(PROGRAM);
    let before = table.node("sin");
    let by = Vec2::new(12.0, 30.0);
    table.turns(MouseWheelUnit::Point, by, before.center());
    let moved = before.translate(by);
    assert!(is_near(table.node("sin"), moved));
    let ratio = |table: &Table| table.node("sin").width() / moved.width();
    let up = Vec2::new(0.0, 50.0);
    table.turns_with(
        Modifiers::COMMAND,
        MouseWheelUnit::Point,
        up,
        moved.center(),
    );
    let first = ratio(&table);
    assert!(first > 1.05);
    table.frame(vec![Event::Zoom(1.5)]);
    assert!((ratio(&table) / first - 1.5).abs() < 0.01);
    assert!((table.node("sin").center() - moved.center()).length() < NEAR);
}

/// A click on a node says what it is and where it stands in the text, and the node and its wires stand out; a click
/// beside all nodes takes that back.
#[test]
fn a_click_chooses_a_node() {
    let mut table = Table::new(PROGRAM);
    assert!(table.shows("keeps state") && table.lit == 0);
    table.clicks(table.node("sin").center());
    assert!(table.shows("line 3:  named then  (sin first)") && !table.shows("keeps state"));
    // Its box, and a wire on each side of it.
    assert_eq!(table.lit, 3);
    table.clicks(table.node("tan").center());
    assert!(table.shows("line 4:  (tan 0.5)"));
    assert_eq!(table.lit, 2);
    let beside = table.node("main").right_bottom() - Vec2::new(4.0, 4.0);
    table.clicks(beside);
    assert!(table.shows("keeps state") && table.lit == 0);
    // Whoever drags the sheet chooses nothing, and whoever takes a node chooses that.
    table.drags(beside, beside + Vec2::new(50.0, 0.0));
    assert_eq!(table.lit, 0);
    table.puts("sin", Vec2::new(50.0, 0.0));
    assert!(table.lit == 3 && table.shows("(sin first)"));
}

/// A line counts in its file, whatever modules that holds, and what the window adds to read by stands in none and is not
/// shown.
#[test]
fn a_line_counts_in_its_file() {
    let mut table = Table::new(PROGRAM);
    let farben = "(module farben :private [halb])\n\n(defop hell [(x Float)] -> Float\n  (sqrt x))\n(defop halb [(x Float)] -> Float (exp x))";
    let show = "(use farben)\n(use form)\n(farben/hell 0.5)\n;; ---\n(module\nform)\n(defop rund [(x Float)] -> Float (cos x))";
    let project = Project::new(file("show", show), vec![file("farben", farben)]).unwrap();
    let project = project.performing();
    assert_ne!(project.text(), project.written());
    table.performs(project);
    for (title, line) in [
        ("farben/hell", "show line 3:  (farben/hell 0.5)"),
        ("cos", "show line 7:  (cos x)"),
        ("sqrt", "farben line 4:  (sqrt x)"),
        ("exp", "farben line 5:  (exp x)"),
    ] {
        table.clicks(table.node(title).center());
        assert!(table.shows(line), "{line} in {:?}", table.words);
    }
    assert!(table.shows("form)") && !table.shows("outside"));
}

/// What goes through the edge of a region stands out on both sides of it, and a wire with dashes, too.
#[test]
fn a_wire_stands_out_as_far_as_it_goes() {
    let mut table = Table::new("(let [a (sin 0.5)] (if (< a 0.2) (cos 0.1) (tan (exp a))))");
    table.clicks(table.node("sin").center());
    // The box, the wire to the comparison, and three pieces into the branch.
    assert_eq!(table.lit, 1 + 1 + 3);
    let mut table = Table::new("(let [a (+ (prev a 0.0) (sin 0.5))] a)");
    table.clicks(table.node("sin").center());
    let through = table.lit;
    table.clicks(table.node("prev").center());
    assert!(table.lit > through + 5, "{}", table.lit);
}

/// Where nobody asks for a frame, it does so itself until the graph is there.
#[test]
fn the_graph_comes_by_itself() {
    let mut table = Table::new(PROGRAM);
    assert!(table.waits > Duration::from_secs(1), "{:?}", table.waits);
    let project = Project::new(file("a", &chain(2000)), Vec::new()).unwrap();
    table.sheet.has(project);
    table.frame(Vec::new());
    assert!(!table.sheet.is_ready() && table.waits < Duration::from_millis(100));
}

/// In a narrow area the buttons still can be pressed.
#[test]
fn there_is_room_for_the_buttons() {
    for width in [120.0, 160.0, 215.0, 260.0, 400.0] {
        let mut table = Table::on(&chain(30), Vec2::new(width, 500.0));
        for (button, is_whole) in [("whole", true), ("100%", false), ("whole", true)] {
            table.clicks(table.word(button).center());
            let sheet = table.sheet.place().unwrap();
            let main = table.node("main");
            assert_eq!(sheet.contains_rect(main), is_whole, "{button} at {width}");
        }
    }
}

/// Two buttons show the whole of it and its own size again, and so does a double click beside all of it for the whole.
#[test]
fn there_is_a_way_back_to_the_whole() {
    let mut table = Table::new(PROGRAM);
    let whole = table.node("main");
    let corner = whole.right_bottom() - Vec2::new(4.0, 4.0);
    let line = MouseWheelUnit::Line;
    for double in [false, true] {
        let by = if double { -2.0 } else { 2.0 };
        table.turns(line, Vec2::new(0.0, by), corner);
        assert!(!is_near(table.node("main"), whole));
        match double {
            false => table.clicks(table.word("whole").center()),
            true => table.clicks_twice(table.node("main").right_bottom() + Vec2::splat(20.0)),
        }
        assert!(is_near(table.node("main"), whole), "{double}");
    }
    let small = Table::on(PROGRAM, Vec2::new(900.0, 260.0)).node("sin");
    assert!(small.width() < 0.9 * table.node("sin").width());
    let mut table = Table::on(PROGRAM, Vec2::new(900.0, 260.0));
    table.clicks(table.word("100%").center());
    assert!((table.node("sin").width() - Table::new(PROGRAM).node("sin").width()).abs() < NEAR);
}

/// Its own size leads away from nothing: what is chosen stays where one sees it, or else what is in the middle.
#[test]
fn its_own_size_stays_where_one_is() {
    let area = Vec2::new(900.0, 260.0);
    for is_chosen in [true, false] {
        let mut table = Table::on(&chain(60).replace("(sin a49)", "(cos a49)"), area);
        // The whole of it is so small that one sees no more than where something is.
        table.clicks(table.word("whole").center());
        let small = table.node("cos");
        assert!(small.height() < 10.0, "{small}");
        if is_chosen {
            table.clicks(small.center());
        } else {
            // It goes to the middle by hand, where the whole has its own.
            let from = small.center() + Vec2::new(200.0, 0.0);
            table.drags(from, from + (table.node("main").center() - small.center()));
        }
        let before = table.node("cos").center();
        table.clicks(table.word("100%").center());
        let node = table.node("cos");
        assert!(node.height() > 20.0, "{node}");
        let far = (node.center() - before).length();
        // A drag begins only when the hand has moved some way.
        assert!(far < 3.0, "{is_chosen}: {before} {node}");
    }
}

/// Who points at a place of a file sees its node: it is chosen, and comes into sight where it is not. What one sees already
/// goes nowhere.
#[test]
fn a_place_of_a_file_has_its_node() {
    let show = format!("(module show)\n(use farben)\n{}", chain(60));
    let farben =
        "(module farben)\n; Noch eine Zeile\n(defop hell [(x Float)] -> Float\n  (cos (sqrt x)))";
    let mut table = Table::on(&show, Vec2::new(900.0, 400.0));
    let with = |farben: &str| {
        let files = vec![file("abend/farben.fuga", farben)];
        Project::new(file("show.fuga", &show), files).unwrap()
    };
    table.performs(with(farben));
    let points = |table: &mut Table, name: &str, text: &str, piece: &str| {
        let at = text.find(piece).unwrap();
        table.sheet.points_at(Marked {
            file: name.to_string(),
            text: text.to_string(),
            piece: at..at,
        });
        table.frame(Vec::new());
        table.frame(Vec::new());
    };
    let area = Rect::from_min_size(Pos2::ZERO, table.area);
    assert!(!area.intersects(table.node("sqrt")));
    points(&mut table, "abend/farben.fuga", farben, "sqrt");
    let node = table.node("sqrt");
    assert!(area.contains_rect(node) && node.height() > 10.0, "{node}");
    assert!(
        table.shows("farben.fuga line 4:  (sqrt x)"),
        "{:?}",
        table.words
    );
    assert!(table.lit > 0);
    // Who has pointed there knows where that stands in the text.
    assert_eq!(table.sheet.choice(), Some((None, false)));
    points(&mut table, "abend/farben.fuga", farben, "(cos");
    assert!(table.shows("line 4:  (cos (sqrt x))"));
    assert!(is_near(table.node("sqrt"), node), "it was in sight already");
    // The name of a binding means its node.
    points(&mut table, "show.fuga", &show, "a7 ");
    assert!(table.shows("named a7"), "{:?}", table.words);
    // Where the graph shows another text, what is chosen stays.
    let other = farben.replace("sqrt", "exp");
    points(&mut table, "abend/farben.fuga", &other, "exp");
    assert!(table.shows("named a7"), "{:?}", table.words);
    // A comment has no node.
    points(&mut table, "abend/farben.fuga", farben, "Noch");
    assert_eq!(table.lit, 0);
    // One points there before the graph of the new text is seen.
    table.sheet.has(with(&other));
    points(&mut table, "abend/farben.fuga", &other, "exp");
    table.settles();
    assert!(table.shows("line 4:  (exp x)"), "{:?}", table.words);
}

/// The line between the parts of two files says which one begins there.
#[test]
fn a_file_has_its_name_above_its_part() {
    let mut table = Table::new("1.0");
    let show = file("show.fuga", "(module show)\n(use ton)\n(sin (laut 1.0))");
    let ton = "(module ton)\n(defop laut [(x Float)] -> Float (cos x))";
    let project = Project::new(show, vec![file("abend/ton.fuga", ton)]);
    table.performs(project.unwrap());
    let name = table.word("ton.fuga");
    let (above, below) = (table.node("sin"), table.node("cos"));
    assert!(
        above.bottom() < name.top() && name.bottom() < below.top(),
        "{name}"
    );
}

/// When another version performs, the sheet stays where one has put it, and the node one had chosen is still that, if it
/// is still there.
#[test]
fn a_new_version_moves_nothing() {
    let mut table = Table::new(PROGRAM);
    table.drags(Pos2::new(20.0, 400.0), Pos2::new(120.0, 450.0));
    table.clicks(table.node("control").center());
    let before = table.node("control");
    table.has(&PROGRAM.replace("tan", "exp"));
    assert!(is_near(table.node("control"), before));
    assert!(table.lit == 2 && table.shows("named first") && table.shows("exp"));
    table.has(&PROGRAM.replace("first", "zero"));
    assert!(table.lit == 0 && table.shows("keeps state"));
}

/// How far a node may lie from where it was let go, as places are whole numbers of the sheet.
const WHOLE: f32 = 1.5;

fn is_there(a: Rect, b: Rect) -> bool {
    (a.min - b.min).length() < WHOLE
}

/// An empty folder of this test.
fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// One takes a node by its head: it goes with the hand, lies where one lets it go, and the others stay.
#[test]
fn a_node_goes_with_the_hand() {
    let mut table = Table::new(PROGRAM);
    let titles = ["sin", "cos", "control", "+"];
    let before = titles.map(|title| table.node(title));
    let tan = table.node("tan");
    let (from, by) = (tan.center(), Vec2::new(140.0, -90.0));
    table.frame(vec![Event::PointerMoved(from)]);
    assert_eq!(table.cursor, CursorIcon::Grab);
    table.frame(vec![button(from, true)]);
    for k in 1..=10 {
        table.frame(vec![Event::PointerMoved(from + k as f32 * by / 10.0)]);
        let far = k as f32 * by / 10.0;
        assert!(is_near(table.node("tan"), tan.translate(far)), "{k}");
    }
    assert_eq!(table.cursor, CursorIcon::Grabbing);
    let word = table.word("tan");
    assert!(table.node("tan").contains_rect(word), "{word:?}");
    table.frame(vec![button(from + by, false)]);
    table.settles();
    assert!(is_there(table.node("tan"), tan.translate(by)));
    for (title, was) in titles.into_iter().zip(before) {
        assert!(is_there(table.node(title), was), "{title}");
    }
    // One who only presses it, or drags the ground beside it, moves no node from another.
    let far = |table: &Table| table.node("tan").min - table.node("sin").min;
    let was = far(&table);
    table.clicks(table.node("tan").center());
    let beside = table.node("main").right_bottom() - Vec2::new(4.0, 4.0);
    table.drags(beside, beside - Vec2::new(30.0, 30.0));
    assert!((far(&table) - was).length() < NEAR);
}

/// A region is taken by its words above; within, one drags the sheet. What lies in it goes with it.
#[test]
fn a_region_is_taken_by_its_words() {
    let mut table = Table::new("(let [a (sin 0.5)] (if (< a 0.2) (cos 0.1) (tan (exp a))))");
    let (region, tan) = (table.node("if"), table.node("tan"));
    let by = Vec2::new(70.0, 25.0);
    let ground = region.left_bottom() + Vec2::new(3.0, -3.0);
    table.drags(ground, ground + by);
    table.settles();
    assert!(is_near(table.node("if"), region.translate(by)));
    let sin = table.node("sin");
    let head = table.word("if").center();
    table.drags(head, head + by);
    table.settles();
    assert!(is_there(table.node("if"), region.translate(2.0 * by)));
    assert!(is_there(table.node("tan"), tan.translate(2.0 * by)));
    assert!(is_there(table.node("sin"), sin));
}

/// A node that one lets go far outside of its region is seen there on the way, and lies there afterwards.
#[test]
fn a_node_goes_out_of_its_region() {
    let mut table = Table::new("(let [a (sin 0.5)] (if (< a 0.2) (cos 0.1) (tan (exp a))))");
    for _ in 0..3 {
        let at = table.node("exp").center();
        table.turns(MouseWheelUnit::Line, Vec2::new(0.0, 3.0), at);
        let exp = table.node("exp");
        let sheet = table.sheet.place().unwrap();
        let to = sheet.min + Vec2::new(60.0, 40.0);
        table.frame(vec![Event::PointerMoved(exp.center())]);
        table.frame(vec![button(exp.center(), true)]);
        table.frame(vec![Event::PointerMoved(to)]);
        assert!(table.shows("exp"));
        table.frame(vec![button(to, false)]);
        table.settles();
        let now = table.node("exp");
        // The larger it is shown, the more a whole number of the sheet is.
        let whole = 1.5 * now.height() / 27.0;
        assert!((now.center() - to).length() < whole, "{now:?} {to:?}");
    }
}

/// The places stand in a file: whoever begins again finds each node where one has put it, also with another version of
/// the text, and where one lets the graph lie by itself there is no file.
#[test]
fn a_file_keeps_the_places() {
    let file = folder("places").join("a.layout.json");
    let mut table = Table::with(&file, PROGRAM);
    let by_itself = table.node("tan").min - table.node("sin").min;
    table.puts("sin", Vec2::new(0.0, 0.0));
    assert!(!file.exists() && !table.shows("tidy") && !table.shows("undo"));
    table.puts("tan", Vec2::new(170.0, 30.0));
    let far = |table: &Table, title| table.node(title).min - table.node("sin").min;
    let places = ["tan", "cos", "+"].map(|title| (title, far(&table, title)));
    let is_as_put = |table: &Table| {
        let mut places = places.iter();
        places.all(|(title, was)| {
            let scale = table.node(title).height() / 27.0;
            (far(table, title) / scale - *was).length() < 2.0 * WHOLE
        })
    };
    assert!(is_as_put(&table));
    let kept = std::fs::read_to_string(&file).unwrap();
    let mut table = Table::with(&file, PROGRAM);
    assert!(is_as_put(&table));
    // To look at it writes nothing else.
    assert_eq!(std::fs::read_to_string(&file).unwrap(), kept);
    let longer = PROGRAM.replace("(let [", "(let [other (exp 0.5)\n");
    table.has(&longer);
    assert!(is_as_put(&table) && table.shows("exp"));
    table.clicks(table.word("tidy").center());
    let is_by_itself = |table: &Table| {
        let new = Table::new(&longer);
        let scale = table.node("sin").height() / new.node("sin").height();
        (far(table, "tan") / scale - far(&new, "tan")).length() < WHOLE
    };
    assert!(is_by_itself(&table) && !file.exists() && !table.shows("tidy"));
    table.clicks(table.word("undo").center());
    assert!(is_as_put(&table) && file.exists() && !table.shows("undo"));
    table.puts("tan", Vec2::new(-40.0, 60.0));
    assert!(!is_as_put(&table));
    table.presses(Modifiers::COMMAND, Key::Z);
    assert!(is_as_put(&table));
    assert!((far(&table, "tan") - by_itself).length() > 50.0);
}

/// A file that nobody can read holds nothing up: the graph lies by itself, and the line below says it. It stays as it is
/// until one puts a node somewhere.
#[test]
fn a_broken_file_holds_nothing_up() {
    let file = folder("broken places").join("a.layout.json");
    std::fs::write(&file, "<<<<<<< HEAD").unwrap();
    let mut table = Table::with(&file, PROGRAM);
    assert!(is_near(table.node("tan"), Table::new(PROGRAM).node("tan")));
    assert!(table.shows("a.layout.json"));
    table.has(&PROGRAM.replace("tan", "exp"));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "<<<<<<< HEAD");
    table.puts("exp", Vec2::new(100.0, 40.0));
    let beside = table.node("main").right_bottom() - Vec2::new(4.0, 4.0);
    table.clicks(beside);
    assert!(!table.shows("a.layout.json"));
    // Nor does one that nobody can write, whose folder is gone.
    std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    let was = table.node("exp");
    table.puts("exp", Vec2::new(0.0, 60.0));
    assert!(is_there(
        table.node("exp"),
        was.translate(Vec2::new(0.0, 60.0))
    ));
    // It says so at once, and what there is to say about a node when one chooses one.
    assert!(table.shows("a.layout.json"));
    table.clicks(table.node("exp").center());
    assert!(!table.shows("a.layout.json") && table.shows("(exp"));
}

/// Those that made room for a node go back with it when one takes it back, and what lies on the same ground stays where
/// one sees it, also where that was the first node that one put somewhere.
#[test]
fn undo_moves_the_ground_nowhere() {
    for first in [Vec2::ZERO, Vec2::new(40.0, 0.0)] {
        let mut table = Table::new(PROGRAM);
        if first != Vec2::ZERO {
            table.puts("tan", first);
        }
        let titles = ["sin", "cos", "tan", "control", "+"];
        let was = titles.map(|title| table.node(title));
        let [sin, _, tan, control, _] = was;
        table.puts("control", sin.center() - control.center());
        assert!(table.node("sin").top() > sin.bottom(), "no room was made");
        assert!(is_there(table.node("tan"), tan));
        table.presses(Modifiers::COMMAND, Key::Z);
        for (title, was) in titles.into_iter().zip(was) {
            assert!(is_there(table.node(title), was), "{title} after {first:?}");
        }
    }
}

/// Where the places cannot be written it tries that again, also when nobody moves anything any more.
#[test]
fn it_writes_the_places_as_soon_as_it_can() {
    let folder = folder("again");
    let file = folder.join("a.layout.json");
    let mut table = Table::with(&file, PROGRAM);
    std::fs::create_dir(&file).expect("a folder in the place of the file");
    table.puts("tan", Vec2::new(40.0, 0.0));
    assert!(table.shows("a.layout.json"), "{:?}", table.words);
    assert!(table.waits < Duration::from_secs(3), "{:?}", table.waits);
    let frames = |table: &mut Table| (0..200).for_each(|_| table.frame(Vec::new()));
    frames(&mut table);
    assert!(table.shows("a.layout.json"), "{:?}", table.words);
    std::fs::remove_dir(&file).expect("nothing in it");
    frames(&mut table);
    assert!(!table.shows("a.layout.json"), "{:?}", table.words);
    let kept = Places::of(&file).expect("places");
    assert!(!kept.is_empty() && table.waits > Duration::from_secs(3));
    std::fs::remove_dir_all(folder).unwrap();
}

/// One sees the node go back that one takes back, wherever it lies, and the others stay.
#[test]
fn undo_moves_the_node_and_no_other() {
    let titles = ["sin", "cos", "tan", "control", "+"];
    for (moved, by) in [
        ("cos", [-60.0, 0.0]),
        ("sin", [-90.0, -40.0]),
        ("+", [30.0, 80.0]),
    ] {
        let mut table = Table::new(PROGRAM);
        table.puts("tan", Vec2::new(40.0, 0.0));
        let was = titles.map(|title| table.node(title));
        table.puts(moved, Vec2::from(by));
        let before = titles.map(|title| table.node(title));
        // Another one makes room only where something lies on it.
        let others = |k: &usize| titles[*k] != moved && is_there(was[*k], before[*k]);
        let others: Vec<usize> = (0..titles.len()).filter(others).collect();
        assert!(others.len() > 1, "{moved}: {was:?} {before:?}");
        table.presses(Modifiers::COMMAND, Key::Z);
        for k in others {
            assert!(
                is_there(table.node(titles[k]), before[k]),
                "{moved} {}",
                titles[k]
            );
        }
        let node = titles.iter().position(|title| *title == moved).unwrap();
        assert!(is_there(table.node(moved), was[node]), "{moved}");
    }
}

/// Escape lets a node go back to where it was, and a new version that comes meanwhile takes it out of nobody's hand.
#[test]
fn one_can_think_again_while_one_holds_a_node() {
    let mut table = Table::new(PROGRAM);
    let tan = table.node("tan");
    let (from, by) = (tan.center(), Vec2::new(90.0, 40.0));
    table.frame(vec![Event::PointerMoved(from)]);
    table.frame(vec![button(from, true)]);
    table.frame(vec![Event::PointerMoved(from + by)]);
    assert!(is_near(table.node("tan"), tan.translate(by)));
    table.presses(Modifiers::NONE, Key::Escape);
    assert!(is_near(table.node("tan"), tan));
    table.frame(vec![button(from + by, false)]);
    table.settles();
    assert!(is_near(table.node("tan"), tan) && !table.shows("undo"));

    table.frame(vec![Event::PointerMoved(from)]);
    table.frame(vec![button(from, true)]);
    table.frame(vec![Event::PointerMoved(from + by)]);
    table.has(&PROGRAM.replace("0.5)))", "0.25)))"));
    let second = from + 1.5 * by;
    table.frame(vec![Event::PointerMoved(second)]);
    let held = table.node("tan");
    assert!(held.contains(second), "{held:?} {second:?}");
    table.frame(vec![button(second, false)]);
    table.settles();
    assert!(is_there(table.node("tan"), held) && table.shows("undo"));
}

/// A click on its sign opens a node, so that one sees the diagram in it, and another one closes it. The others make room
/// for it and go back, also where one has put one of them somewhere, and the node stays where one has clicked it.
#[test]
fn a_node_opens_at_its_sign() {
    let program = "\
(let [first (states (Aus) (_ (to (Notfall) :when false)) ((Aus) (to (Standby) :after 2.0)))
      then (sin 0.5)]
  (list first (cos then)))";
    for put in [None, Some("sin"), Some("cos")] {
        let mut table = Table::new(program);
        if let Some(put) = put {
            table.puts(put, Vec2::new(0.0, 30.0));
        }
        let titles = ["states", "sin", "cos", "list"];
        let closed = titles.map(|title| table.node(title));
        assert!(!table.shows("Standby"));
        let sign = table.sheet.opener_of("states").expect("a sign");
        table.frame(vec![Event::PointerMoved(sign)]);
        table.frame(Vec::new());
        assert_eq!(table.cursor, CursorIcon::PointingHand);
        table.clicks(sign);
        let open = table.node("states");
        assert!(open.height() > closed[0].height() + 40.0 && open.contains(sign));
        for word in ["Aus", "Standby", "Notfall", "after 2.0", "when false"] {
            assert!(open.contains_rect(table.word(word)), "{word}");
        }
        assert!(table.node("list").top() > open.bottom());
        table.clicks(table.sheet.opener_of("states").expect("a sign"));
        assert!(!table.shows("Standby"));
        let again = titles.map(|title| table.node(title));
        let shift = again[0].min - closed[0].min;
        for (title, (was, is)) in titles.into_iter().zip(closed.into_iter().zip(again)) {
            assert!(
                is_there(is, was.translate(shift)),
                "{title}, {put:?}: {was:?} {is:?}"
            );
        }
        assert_eq!(table.shows("undo"), put.is_some());
    }
}

/// What the program holds is seen in its node, closed or open, and goes with it in the hand. With the next version it is
/// gone until that says what it holds.
#[test]
fn the_state_that_holds_is_seen() {
    let program = "\
(let [first (states (Aus) ((Aus) (to (Standby) :after 2.0)))
      then (sin 0.5)]
  (list first then))";
    let mut table = Table::new(program);
    let case = |name: &str| Value::Case {
        name: name.to_string(),
        payload: Vec::new(),
    };
    let held = |name: &str| Seen {
        states: vec![Held {
            at: program.find("(states").unwrap(),
            state: case(name),
            time: Duration::from_millis(1500),
            taken: None,
        }],
        ..Seen::default()
    };
    assert!(!table.shows("1.5 s"));
    table.sheet.runs(held("Standby"));
    table.frame(Vec::new());
    let is_seen = |table: &Table, word: &str| {
        let mut words = table.words.iter().filter(|(of, _)| of.contains(word));
        let (Some((_, at)), None) = (words.next(), words.next()) else {
            panic!("{word} is not there once in {:?}", table.words);
        };
        assert!(table.node("states").contains_rect(*at), "{word}");
        *at
    };
    let at = is_seen(&table, "Standby");
    is_seen(&table, "1.5 s");
    // In the hand it goes along.
    let from = table.node("states").left_top() + Vec2::new(12.0, 10.0);
    table.frame(vec![Event::PointerMoved(from)]);
    table.frame(vec![button(from, true)]);
    let by = Vec2::new(60.0, 40.0);
    table.frame(vec![Event::PointerMoved(from + by)]);
    table.frame(Vec::new());
    // The text of the node that one holds stands below the graph and says "Standby" too.
    let goes_along =
        |(of, to): &(String, Rect)| of.contains("Standby") && is_there(*to, at.translate(by));
    assert!(
        table.words.iter().any(goes_along),
        "{at:?} {:?}",
        table.words
    );
    table.frame(vec![button(from + by, false)]);
    table.settles();
    // Open, the box of the state says it, and that of another one does when that holds.
    table.clicks(table.sheet.opener_of("states").expect("a sign"));
    let places = ["Standby", "Aus"].map(|name| {
        table.sheet.runs(held(name));
        table.frame(Vec::new());
        is_seen(&table, "1.5 s")
    });
    assert!(places[0].top() > places[1].bottom(), "{places:?}");
    table.has(&program.replace("2.0", "3.0"));
    assert!(table.shows("Standby") && !table.shows("1.5 s"));
}

/// As long as the graph of a new version is not laid out one sees that of the one before, and in that nothing is said of
/// what the new one holds, though it stands at the same place in the text.
#[test]
fn an_old_graph_stays_dark() {
    let program = |lines: usize| {
        let more = (0..lines).map(|k| format!("\n      x{k} (sin (* {k}.5 (cos y)))"));
        let more: String = more.collect();
        format!(
            "(let [first (states (Aus) ((Aus) (to (Standby) :after 2.0)))\n      y 0.5{more}]\n  first)"
        )
    };
    let mut table = Table::new(&program(0));
    let held = Seen {
        states: vec![Held {
            at: program(0).find("(states").unwrap(),
            state: Value::Case {
                name: "Aus".to_string(),
                payload: Vec::new(),
            },
            time: Duration::from_millis(1500),
            taken: None,
        }],
        ..Seen::default()
    };
    table.sheet.runs(held.clone());
    table.frame(Vec::new());
    assert!(table.shows("1.5 s"));
    let project = Project::new(file("a", &program(400)), Vec::new()).unwrap();
    table.sheet.has(project);
    table.sheet.runs(held);
    let mut dark = 0;
    while !table.sheet.is_ready() {
        table.frame(Vec::new());
        if !table.sheet.is_ready() {
            assert!(!table.shows("1.5 s"));
            dark += 1;
        }
    }
    assert!(dark > 0);
    table.settles();
    assert!(table.shows("1.5 s"));
}

/// A `Timeline` opens and closes as well, which is its text as long as it is closed.
#[test]
fn a_timeline_opens_at_its_sign() {
    let program = "\
(Timeline stueck (Track wind (Key 0:00 0.0) (Key 2:00 1.0)) (Marker sturm 1:00))
(let [first (control level)] (sin first))";
    let mut table = Table::new(program);
    let text = "(Timeline stueck (Track wind (Key 0:00 0.0)";
    assert!(table.shows(text) && !table.shows("1:30"));
    let sin = table.node("sin");
    let sign = table.sheet.opener_of("Timeline stueck").expect("a sign");
    table.clicks(sign);
    let open = table.node("Timeline stueck");
    assert!(open.contains(sign) && !table.shows(text));
    for word in ["wind", "sturm", "0:00", "1:30"] {
        assert!(open.contains_rect(table.word(word)), "{word}");
    }
    assert!(table.node("sin").top() > open.bottom());
    // Each head is one line more, as long as the node is open.
    let shapes = table.shapes;
    let head = |time: f64| Head { at: 0, time };
    table.sheet.runs(Seen {
        heads: vec![head(12.5), head(90.0)],
        ..Seen::default()
    });
    table.frame(Vec::new());
    assert_eq!(table.shapes, shapes + 2);
    table.clicks(table.sheet.opener_of("Timeline stueck").expect("a sign"));
    assert!(table.shows(text) && !table.shows("1:30"));
    let shapes = table.shapes;
    table.sheet.runs(Seen::default());
    table.frame(Vec::new());
    assert_eq!(table.shapes, shapes);
    assert!(is_there(table.node("sin"), sin));
}

/// Whatever one does while nodes are open, opening and closing them changes no place that is kept: closed, all lie as if
/// one had never looked into any, and "undo" takes back no more than one has put somewhere (ADR-0158).
#[test]
fn opening_a_node_changes_no_place() {
    let program = "\
(let [first (states (Aus) (_ (to (Notfall) :when false)) ((Aus) (to (Standby) :after 2.0)))
      second (when true (states (Rot) ((Rot) (to (Gruen) :after 2.0)) ((Gruen) (to (Rot) :after 1.0))))
      then (sin 0.5)]
  (list first (cos then) (tan 0.5) second))";
    let titles = ["states", "when", "sin", "cos", "tan", "list"];
    let folder = folder("open");
    let mut chance = 11_u64;
    let mut below = |n: usize| {
        chance = chance
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (chance >> 33) as usize % n
    };
    let mut there = 0;
    for round in 0..12 {
        let file = folder.join(format!("{round}.layout.json"));
        let mut table = Table::with(&file, program);
        let mut is_open = false;
        let mut puts = 0;
        for _ in 0..8 {
            let kept = Places::of(&file).expect("places");
            match below(5) {
                0 | 1 => {
                    let sign = table.sheet.opener_of("states").expect("a sign");
                    table.clicks(sign);
                    is_open = !is_open;
                    assert_eq!(table.shows("Standby"), is_open);
                    let now = table.sheet.opener_of("states").expect("a sign");
                    assert!((now.y - sign.y).abs() < NEAR, "{sign:?} {now:?}");
                    assert_eq!(kept, Places::of(&file).expect("places"));
                }
                2 if puts > 0 => {
                    table.presses(Modifiers::COMMAND, Key::Z);
                    puts -= 1;
                }
                _ => {
                    let title = titles[below(titles.len())];
                    let by = [0; 2].map(|_| below(300) as f32 - 150.0);
                    let to = table.node(title).translate(Vec2::from(by));
                    table.puts(title, Vec2::from(by));
                    puts += 1;
                    there += usize::from(is_open && is_there(table.node(title), to));
                }
            }
        }
        if is_open {
            table.clicks(table.sheet.opener_of("states").expect("a sign"));
        }
        // Another window that begins with what is kept shows the same.
        let other = Table::with(&file, program);
        let closed = titles.map(|title| other.node(title));
        let again = titles.map(|title| table.node(title));
        let sizes = [&closed, &again].map(|of| of[0].width());
        let scale = sizes[1] / sizes[0];
        for (k, title) in titles.into_iter().enumerate() {
            let from = |of: &[Rect; 6]| of[k].min - of[0].min;
            let far = from(&again) - scale * from(&closed);
            assert!(far.length() < 2.0 * NEAR, "{title} in {round}: {far:?}");
        }
        for _ in 0..puts {
            table.presses(Modifiers::COMMAND, Key::Z);
        }
        assert!(!table.shows("undo") && !file.exists(), "{round}");
    }
    assert!(there > 10, "{there}");
    std::fs::remove_dir_all(folder).unwrap();
}

/// Where one has put nodes somewhere, what one looks at stays where one sees it, also when something new comes above.
#[test]
fn what_one_looks_at_stays() {
    let mut table = Table::new(PROGRAM);
    table.puts("tan", Vec2::new(150.0, 0.0));
    let titles = ["sin", "cos", "tan", "+"];
    let before = titles.map(|title| table.node(title));
    table.has(&PROGRAM.replace("(control level)", "(abs (floor (control level)))"));
    let moved = titles.iter().zip(before);
    let moved = moved.filter(|(title, was)| !is_there(table.node(title), *was));
    assert_eq!(moved.count(), 0);
    assert!(table.shows("floor"));
}

/// Where the text cannot be read there is no graph of it, and the next one that can be read has one again.
#[test]
fn a_text_that_cannot_be_read_says_so() {
    let mut table = Table::new("(let [a 1");
    assert!(table.shows("no graph"));
    table.has(PROGRAM);
    assert!(!table.shows("no graph") && table.shows("sin"));
    table.has(")");
    assert!(table.shows("no graph") && !table.shows("sin"));
    // And one without a node has an empty one.
    table.has("");
    assert!(!table.shows("no graph"));
    table.clicks(Pos2::new(300.0, 300.0));
}

/// What nobody sees costs nothing: of a long program only the nodes in the area are drawn, and from far away no words.
#[test]
fn only_what_one_sees_is_drawn() {
    let mut table = Table::new(&chain(800));
    let words = table.words.iter().filter(|(of, _)| of == "sin").count();
    assert!((3..60).contains(&words), "{words}");
    let shapes = table.shapes;
    table.clicks(table.word("whole").center());
    assert!(!table.shows("sin"));
    // The whole is the whole, however long it is, and there one sees each node.
    let sheet = table.sheet.place().unwrap();
    assert!(sheet.contains_rect(table.node("main")));
    assert!(
        table.shapes > 1600 && table.shapes > 2 * shapes,
        "{shapes} of {}",
        table.shapes
    );
}
