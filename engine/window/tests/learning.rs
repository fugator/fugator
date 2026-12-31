//! Which control of a MIDI device moves a Control, said with a click and a turn (CUE-39): someone's mouse goes in, and what a
//! device says, and the file of the program has the line for it. What the line does is not stated here (AGENTS.md rule 30).

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use fugator::Size;
use fugator::command::{State, Told};
use fugator::learn::Heard;
use fugator::project::{File, Project};
use fugator_window::areas::Areas;
use fugator_window::desk::{Asked, Desk, SHOW};
use fugator_window::learning::{NOTHING, OFF, WAITS};
use fugator_window::performer::News;

/// Two that a control of MIDI can move, and others that it cannot (CUE-44).
const PROGRAM: &str = "\
(Control speed :default 1.0 :range [0 4])
(Control many :default 3 :range [1 9])
(Control wild :default 0.0 :range [-1 1])
(Control free :default 0.5)
(+ (* (control speed) (float (control many))) (+ (control wild) (control free)))
";

/// Its file in a folder of its own, and a desk with a pointer.
struct Table {
    folder: PathBuf,
    context: egui::Context,
    desk: Desk,
    areas: Areas,
    texts: Vec<(String, Rect)>,
    size: Vec2,
}

impl Drop for Table {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

impl Table {
    fn new(name: &str) -> Table {
        let folder = format!("fugator-learning-{}-{name}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("a.fuga"), PROGRAM).unwrap();
        let context = egui::Context::default();
        context.set_fonts(fugator_window::of_this_computer().unwrap());
        let mut table = Table {
            folder,
            context,
            desk: Desk::new("a.fuga".to_string(), Size::Unknown),
            areas: Areas::default(),
            texts: Vec::new(),
            size: Vec2::new(1280.0, 720.0),
        };
        table.desk.hears(News::Begins(table.project()));
        table.settles();
        table
    }

    fn text(&self) -> String {
        std::fs::read_to_string(self.folder.join("a.fuga")).unwrap()
    }

    /// The program as its file is now.
    fn project(&self) -> Project {
        let name = self.folder.join("a.fuga").to_str().unwrap().to_string();
        let text = self.text();
        Project::new(File { name, text }, Vec::new()).unwrap()
    }

    /// What stands in the file performs.
    fn swaps(&mut self) {
        self.desk.hears(News::Told(Told::Swapped {
            from: 7,
            findings: Vec::new(),
            project: self.project(),
            confirm: false,
        }));
        self.settles();
    }

    fn frame(&mut self, events: Vec<Event>) -> Vec<Asked> {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            events,
            ..RawInput::default()
        };
        let mut asked = Vec::new();
        let output = self.context.run_ui(input, |ui| {
            asked.extend(self.desk.show(&mut self.areas, ui));
        });
        self.texts.clear();
        let graph = self.desk.sheet().place();
        for of in &output.shapes {
            // The words in the graph stand there a second time.
            if Some(of.clip_rect) != graph || is_a_button(&of.shape) {
                texts(&of.shape, &mut self.texts);
            }
        }
        output.drop_without_applying_deltas();
        asked
    }

    fn settles(&mut self) {
        let begin = Instant::now();
        while !self.desk.sheet().is_ready() && self.desk.sheet().place().is_some() {
            assert!(begin.elapsed() < Duration::from_secs(20), "no graph");
            std::thread::sleep(Duration::from_millis(1));
            self.frame(Vec::new());
        }
        (0..4).for_each(|_| _ = self.frame(Vec::new()));
    }

    fn clicks(&mut self, at: Pos2) {
        for event in [Event::PointerMoved(at), button(at, true), button(at, false)] {
            assert_eq!(
                self.frame(vec![event]),
                [],
                "it asks the program for nothing"
            );
        }
        self.settles();
    }

    /// The places of the words that stand in one line with the name of a Control.
    fn beside(&self, control: &str) -> Vec<(&str, Pos2)> {
        let all = self.texts.iter();
        let name = all.clone().find(|(of, _)| of == control).unwrap().1;
        let is_beside = |at: &Rect| at.min.x > name.max.x && at.y_range().contains(name.center().y);
        let beside = all.filter(|(_, at)| is_beside(at));
        beside.map(|(of, at)| (of.as_str(), at.center())).collect()
    }

    /// The words there from the left.
    fn says(&self, control: &str) -> Vec<&str> {
        let mut words = self.beside(control);
        words.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
        words.into_iter().map(|of| of.0).collect()
    }

    fn clicks_beside(&mut self, control: &str, word: &str) {
        let mut all = self.beside(control).into_iter();
        let at = all.find(|of| of.0 == word).unwrap().1;
        self.clicks(at);
    }

    fn hears(&mut self, heard: Heard) {
        self.desk.hears(News::Learns(heard));
        self.settles();
    }

    fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|(of, _)| of.contains(text))
    }

    /// Clicks beside the Control and turns the control of this number, and the program performs with it.
    fn learns(&mut self, control: &str, before: &str, number: u8) {
        self.clicks_beside(control, before);
        self.hears(Heard::Turned(number));
        self.swaps();
    }
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// Whether it is the button in the bar of the graph that takes a gesture back.
fn is_a_button(shape: &egui::Shape) -> bool {
    let mut words = Vec::new();
    texts(shape, &mut words);
    words.iter().any(|(of, _)| of == "undo")
}

fn texts(shape: &egui::Shape, into: &mut Vec<(String, Rect)>) {
    match shape {
        egui::Shape::Text(text) => {
            into.push((text.galley.text().to_string(), text.visual_bounding_rect()));
        }
        egui::Shape::Vec(all) => all.iter().for_each(|of| texts(of, into)),
        _ => {}
    }
}

/// One clicks beside a Control and turns a control: the line for it stands in the file, and beside the Control its number. It
/// listens only for so long.
#[test]
fn a_click_and_a_turn_write_the_line() {
    let mut table = Table::new("writes");
    for (control, says) in [
        ("speed", &[NOTHING][..]),
        ("many", &[]),
        ("wild", &[NOTHING]),
        ("free", &[]),
    ] {
        assert_eq!(table.says(control), says, "{control}");
    }
    // Nobody has asked for it.
    table.hears(Heard::Turned(3));
    assert!(table.desk.is_learning().is_none() && table.text() == PROGRAM);
    table.clicks_beside("speed", NOTHING);
    assert_eq!(table.desk.is_learning(), Some("speed"));
    assert_eq!(table.says("speed"), [WAITS]);
    table.hears(Heard::Stands(State::Gone("no device".to_string())));
    assert!(table.shows("no device"));
    table.hears(Heard::Stands(State::Open("the desk".to_string())));
    assert!(table.shows("hears the desk") && !table.shows("no device"));
    table.hears(Heard::Turned(7));
    assert!(table.desk.is_learning().is_none() && !table.shows("hears"));
    let line = "(Bind (midi-cc 7) speed)";
    assert_eq!(table.text().matches(line).count(), 1);
    table.swaps();
    assert_eq!(table.says("speed"), ["MIDI 7", OFF]);
    // Another one turned a moment later is for nobody.
    table.hears(Heard::Turned(8));
    assert_eq!(table.text().matches("(Bind ").count(), 1);
}

/// What it has moved before it moves no more, and one sees that; it can be taken off, and one can have it back.
#[test]
fn it_goes_from_one_to_the_other_and_back() {
    let mut table = Table::new("goes");
    table.learns("speed", NOTHING, 7);
    let first = table.text();
    table.clicks_beside("wild", NOTHING);
    table.hears(Heard::Turned(7));
    table.swaps();
    assert!(table.shows("control 7 moved speed before"));
    assert_eq!(table.says("speed"), [NOTHING]);
    assert_eq!(table.says("wild"), ["MIDI 7", OFF]);
    // That is no longer so once one has it back.
    let undo = table.texts.iter().find(|(of, _)| of == "undo").unwrap().1;
    table.clicks(undo.center());
    table.swaps();
    assert!(table.text() == first && !table.shows("moved speed before"));
    table.learns("wild", NOTHING, 7);
    table.learns("wild", "MIDI 7", 12);
    assert_eq!(table.says("wild"), ["MIDI 12", OFF]);
    assert!(!table.shows("moved speed before"));
    let twelve = table.text();
    table.clicks_beside("wild", OFF);
    table.swaps();
    assert_eq!(table.says("wild"), [NOTHING]);
    assert!(!table.text().contains("(Bind "));
    let back = |table: &mut Table| {
        let undo = table.texts.iter().find(|(of, _)| of == "undo").unwrap().1;
        table.clicks(undo.center());
        table.swaps();
        table.text()
    };
    assert_eq!(back(&mut table), twelve);
    back(&mut table);
    assert_eq!(back(&mut table), first);
    assert_eq!(back(&mut table), PROGRAM);
}

/// It waits until one clicks there once more or presses Escape, and only as long as one sees it. Whoever plays the show, or
/// has the program from another computer, changes nothing with it.
#[test]
fn it_waits_only_where_one_sees_it() {
    let mut table = Table::new("waits");
    let waits = |table: &mut Table| {
        table.clicks_beside("speed", NOTHING);
        assert_eq!(table.desk.is_learning(), Some("speed"));
    };
    waits(&mut table);
    table.clicks_beside("speed", WAITS);
    assert!(table.desk.is_learning().is_none());
    waits(&mut table);
    let escape = |pressed| Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    table.frame(vec![escape(true), escape(false)]);
    table.settles();
    assert!(table.desk.is_learning().is_none());
    // So it does where the program has a `Keyboard`, which hears that key alone.
    waits(&mut table);
    table.desk.waits_no_more();
    table.settles();
    assert_eq!(table.says("speed"), [NOTHING]);
    // Another Control waits in its place.
    waits(&mut table);
    table.hears(Heard::Stands(State::Open("the desk".to_string())));
    table.clicks_beside("wild", NOTHING);
    assert_eq!(
        (table.says("speed"), table.says("wild")),
        (vec![NOTHING], vec![WAITS])
    );
    assert_eq!(table.desk.is_learning(), Some("wild"));
    let lock = table.texts.iter().find(|(of, _)| of == SHOW).unwrap().1;
    table.clicks(lock.center());
    assert!(table.desk.is_learning().is_none() && !table.shows(NOTHING) && !table.shows(WAITS));
    table.hears(Heard::Turned(7));
    assert_eq!(table.text(), PROGRAM);
    // What it said about one of them is not to be seen either.
    let mut shown = Table::new("shown");
    shown.learns("speed", NOTHING, 7);
    shown.learns("wild", NOTHING, 7);
    assert!(shown.shows("moved speed before"));
    let lock = shown.texts.iter().find(|(of, _)| of == SHOW).unwrap().1;
    shown.clicks(lock.center());
    assert!(!shown.shows("moved speed before"));
    let mut follows = Table::new("follows");
    follows.desk.follows();
    follows.settles();
    assert!(!follows.shows(NOTHING));
}

/// Also in a narrow window what it says while it waits lies beside the name and not over it.
#[test]
fn it_covers_no_name() {
    let mut table = Table::new("narrow");
    table.size.x = 400.0;
    table.settles();
    table.clicks_beside("speed", NOTHING);
    assert_eq!(table.desk.is_learning(), Some("speed"));
    let place = |of: &str| table.texts.iter().find(|(text, _)| text == of).unwrap().1;
    assert!(place(WAITS).min.x > place("speed").max.x);
}

/// It is written also where nobody sees the graph; and where the file has another text by now, one sees why it is not.
#[test]
fn it_is_written_without_a_graph() {
    let mut table = Table::new("behind");
    table.areas =
        Areas::read("(beside 1 (tabs 1 text graph log picture) 1 (tabs 1 controls))").unwrap();
    table.settles();
    assert!(table.desk.sheet().place().is_none());
    for number in [7, 8] {
        table.learns(
            "speed",
            if number == 7 { NOTHING } else { "MIDI 7" },
            number,
        );
        assert!(
            table
                .text()
                .contains(&format!("(Bind (midi-cc {number}) speed)"))
        );
        assert_eq!(
            table.says("speed"),
            [format!("MIDI {number}").as_str(), OFF]
        );
    }
    let other = table.text().replace("0.5", "0.7");
    std::fs::write(table.folder.join("a.fuga"), &other).unwrap();
    table.clicks_beside("speed", OFF);
    assert!(table.shows("not written  speed: "), "{:?}", table.texts);
    assert_eq!(table.text(), other);
}
