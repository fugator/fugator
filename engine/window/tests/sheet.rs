//! The graph on its sheet without a window: someone's mouse goes in, and what is drawn comes out. What the graph of a
//! text has is no concern of these tests (`../tests/graph.rs`), nor what a program gives (AGENTS.md rule 30).

use std::time::{Duration, Instant};

use egui::epaint::ColorMode;
use egui::{
    Color32, Event, Frame, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2,
    RawInput, Rect, Shape, TouchPhase, Vec2,
};
use fugator::graph::look::{CHOSEN, Colour};
use fugator::project::{File, Project};
use fugator_window::sheet::Sheet;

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
    /// How many boxes and wires stand out, one with dashes as many times as it has some.
    lit: usize,
    /// How many shapes it is made of.
    shapes: usize,
    /// How long it waits for the next frame where nothing asks for one before.
    waits: Duration,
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
            lit: 0,
            shapes: 0,
            waits: Duration::MAX,
        };
        table.has(program);
        table
    }

    /// The program has this text from now on, and its graph is laid out.
    fn has(&mut self, text: &str) {
        self.performs(Project::new(file("a", text), Vec::new()).unwrap());
    }

    fn performs(&mut self, project: Project) {
        self.sheet.has(project);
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
        self.lit = output.shapes.iter().filter(|of| is_lit(&of.shape)).count();
        self.shapes = output.shapes.len();
        self.waits = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        for of in &output.shapes {
            words(&of.shape, &mut self.words);
        }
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

/// Whether a box or a wire has the colour of the node one has chosen.
fn is_lit(shape: &Shape) -> bool {
    let Colour(red, green, blue) = CHOSEN;
    let chosen = Color32::from_rgb(red, green, blue);
    match shape {
        Shape::Rect(of) => of.stroke.color == chosen,
        Shape::Path(of) => of.stroke.color == ColorMode::Solid(chosen),
        Shape::LineSegment { stroke, .. } => stroke.color == chosen,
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
    // Whoever drags the sheet at a node chooses nothing.
    let from = table.node("sin").center();
    table.drags(from, from + Vec2::new(50.0, 0.0));
    assert_eq!(table.lit, 0);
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

/// Two buttons show the whole of it and its own size again, and so does a double click for the whole.
#[test]
fn there_is_a_way_back_to_the_whole() {
    let mut table = Table::new(PROGRAM);
    let whole = table.node("main");
    let corner = whole.right_bottom() - Vec2::new(4.0, 4.0);
    let line = MouseWheelUnit::Line;
    for double in [false, true] {
        table.turns(line, Vec2::new(0.0, 2.0), corner);
        assert!(!is_near(table.node("main"), whole));
        match double {
            false => table.clicks(table.word("whole").center()),
            true => {
                // Long enough after the click before.
                (0..60).for_each(|_| table.frame(Vec::new()));
                for pressed in [true, false, true, false] {
                    table.frame(vec![button(corner, pressed)]);
                }
                table.frame(Vec::new());
            }
        }
        assert!(is_near(table.node("main"), whole), "{double}");
    }
    let small = Table::on(PROGRAM, Vec2::new(900.0, 260.0)).node("sin");
    assert!(small.width() < 0.9 * table.node("sin").width());
    let mut table = Table::on(PROGRAM, Vec2::new(900.0, 260.0));
    table.clicks(table.word("100%").center());
    assert!((table.node("sin").width() - Table::new(PROGRAM).node("sin").width()).abs() < NEAR);
}

/// When another version performs, the sheet stays where one has put it, and the node one had chosen is none any more.
#[test]
fn a_new_version_moves_nothing() {
    let mut table = Table::new(PROGRAM);
    table.drags(Pos2::new(20.0, 400.0), Pos2::new(120.0, 450.0));
    table.clicks(table.node("control").center());
    let before = table.node("control");
    table.has(&PROGRAM.replace("tan", "exp"));
    assert!(is_near(table.node("control"), before));
    assert!(table.lit == 0 && table.shows("keeps state") && table.shows("exp"));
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
