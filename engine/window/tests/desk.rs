//! The desk without a window: someone's mouse and keys go in, lines come out, and what the engine says about them
//! comes back. What a program gives is not stated here (AGENTS.md rule 30).

use std::ops::ControlFlow;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use fugator::command::{At, LOSS, Placed, Reason, Shown, State, Told, UNKNOWN};
use fugator::mapping::{Beam, Mapping, Side, Surface, beside};
use fugator::medium::Fit;
use fugator::mode::Mode;
use fugator::pen::Drawn;
use fugator::picture::{Format, Picture};
use fugator::play::{Held, Host, Incoming, OnCue, Seen, play};
use fugator::project::{File, Project};
use fugator::shown::shown_value;
use fugator::touch::Touched;
use fugator::{Finding, Program, Size, Texels, Tick, Value};
use fugator_window::areas::Areas;
use fugator_window::cues::{COMES, END, LIGHT, PANIC};
use fugator_window::desk::{
    ALONE, Asked, DARK, Desk, Elsewhere, LOCKED, Onto, Projected, SHOW as TO_THE_SHOW, UNLOCK,
};
use fugator_window::kept::Kept;
use fugator_window::mouse::Brush;
use fugator_window::paint::PICTURE;
use fugator_window::performer::{Latest, News};
use fugator_window::press::HELD;
use fugator_window::sheet::Over;
use fugator_window::texts::{of_a_finding, of_a_reason, plain};
use fugator_window::touch::touched;
use winit::dpi::PhysicalPosition;
use winit::event::{DeviceId, ElementState, MouseButton, Touch, TouchPhase, WindowEvent};

const PROGRAM: &str = "\
(Trigger flash)
(Control speed :default 1.0 :range [0 4])
(Control many :default 3 :range [1 9])
(Control on :default false)
(Control free :default 0.5)
(if (fired? flash) 0.0 (if (control on) (control speed) (+ (control free) (float (control many)))))";

/// One with two outputs for a picture.
const VENUE: &str = "\
(Venue halle (Output links :display 1) (Output rechts :display 2))
(output links (generate (pixels 8 4) (fn [p] 0.5)))";

/// The program of one file.
fn project(text: &str) -> Project {
    let file = File {
        name: "a.fuga".to_string(),
        text: text.to_string(),
    };
    Project::new(file, Vec::new()).unwrap()
}

/// A desk with a pointer and keys, and the texts and pictures it shows with the places where they stand, but for the
/// words of its graph and of its text, in which all of the program stands.
struct Table {
    context: egui::Context,
    desk: Desk,
    areas: Areas,
    texts: Vec<(String, Rect)>,
    pictures: Vec<Rect>,
    /// Where one sees something of the last of them.
    sees: Rect,
    /// The words of its graph.
    graph: Vec<(String, Rect)>,
    /// The number of the last tick.
    number: usize,
}

impl Table {
    fn new(program: &str) -> Table {
        let context = egui::Context::default();
        context.set_fonts(fugator_window::of_this_computer().unwrap());
        let mut desk = Desk::new("a.fuga".to_string(), Size::Unknown);
        desk.hears(News::Begins(project(program)));
        desk.takes(&latest(1, Fit::Contain));
        let mut table = Table {
            number: 1,
            context,
            desk,
            areas: Areas::default(),
            texts: Vec::new(),
            pictures: Vec::new(),
            sees: Rect::NOTHING,
            graph: Vec::new(),
        };
        table.settles();
        table
    }

    fn frame(&mut self, events: Vec<Event>) -> Vec<Asked> {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0))),
            events,
            ..RawInput::default()
        };
        let mut asked = Vec::new();
        let output = self.context.run_ui(input, |ui| {
            asked.extend(self.desk.show(&mut self.areas, ui))
        });
        self.texts.clear();
        self.pictures.clear();
        self.graph.clear();
        let graph = self.desk.sheet().place();
        let text = self.desk.text().place();
        for of in &output.shapes {
            if Some(of.clip_rect) == graph {
                texts(&of.shape, &mut self.graph);
                continue;
            }
            if text.is_some_and(|text| text.expand(1.0).contains_rect(of.clip_rect)) {
                continue;
            }
            texts(&of.shape, &mut self.texts);
            let count = self.pictures.len();
            pictures(&of.shape, &mut self.pictures);
            if self.pictures.len() > count {
                self.sees = of.clip_rect.intersect(self.pictures[count]);
            }
        }
        output.drop_without_applying_deltas();
        asked
    }

    /// The place of a text that stands there once.
    fn place(&self, text: &str) -> Rect {
        let mut places = self.texts.iter().filter(|(of, _)| of == text);
        let place = places
            .next()
            .unwrap_or_else(|| panic!("no {text} in {:?}", self.texts));
        assert!(places.next().is_none(), "{text} stands there twice");
        place.1
    }

    /// The place of the picture, which is there once.
    fn picture(&self) -> Rect {
        assert_eq!(self.pictures.len(), 1);
        self.pictures[0]
    }

    fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|(of, _)| of.contains(text))
    }

    /// Presses at one place and lets go at another.
    fn drags(&mut self, from: Pos2, to: Pos2) -> Vec<Asked> {
        let mut asked = self.frame(vec![Event::PointerMoved(from)]);
        asked.extend(self.frame(vec![button(from, true)]));
        asked.extend(self.frame(vec![Event::PointerMoved(to)]));
        asked.extend(self.frame(vec![button(to, false)]));
        asked
    }

    /// Takes an area by its tab and lets go of it there. That asks the program for nothing.
    fn drags_an_area(&mut self, title: &str, to: Pos2) {
        let from = self.place(title).center();
        assert_eq!(self.drags(from, to), []);
        self.settles();
    }

    fn clicks(&mut self, at: Pos2) -> Vec<Asked> {
        self.drags(at, at)
    }

    /// What it is for the program that a finger does this at a place of the window.
    fn touched(&self, phase: TouchPhase, at: Pos2) -> Option<Touched> {
        let location = at * self.context.pixels_per_point();
        let touch = Touch {
            device_id: DeviceId::dummy(),
            phase,
            location: PhysicalPosition::new(location.x, location.y).cast(),
            force: None,
            id: 3,
        };
        touched(&touch, &self.desk, &self.context, "wand")
    }

    /// What it is for the program that the mouse goes to this place of the window, and that its button then goes down or up.
    fn draws(
        &self,
        brush: &mut Brush,
        at: Pos2,
        state: Option<ElementState>,
    ) -> [Option<Drawn>; 2] {
        let at = at * self.context.pixels_per_point();
        let device_id = DeviceId::dummy();
        let moved = WindowEvent::CursorMoved {
            device_id,
            position: PhysicalPosition::new(at.x, at.y).cast(),
        };
        let pressed = state.map(|state| WindowEvent::MouseInput {
            device_id,
            state,
            button: MouseButton::Left,
        });
        [Some(moved), pressed].map(|event| brush.drawn(&event?, &self.desk, Some(&self.context)))
    }

    fn types(&mut self, key: Key) -> Vec<Asked> {
        self.frame(vec![pressed(key, true), pressed(key, false)])
    }

    /// Opens the number beside a slider or below a name, and types another one digit by digit.
    fn types_a_number(&mut self, at: Pos2, text: &str) -> Vec<Asked> {
        let mut asked = self.clicks(at);
        for letter in text.chars() {
            asked.extend(self.frame(vec![Event::Text(letter.to_string())]));
        }
        asked.extend(self.types(Key::Enter));
        asked.extend(self.frame(Vec::new()));
        asked
    }

    /// The place of the widget below the name of a Control, where its handle can be.
    fn below(&self, name: &str) -> Pos2 {
        self.place(name).left_bottom() + Vec2::new(8.0, 13.0)
    }

    fn is_told(&mut self, told: Told) {
        self.desk.hears(News::Told(told));
        self.settles();
    }

    /// Draws until everything has its place; the first frames only find out how much each thing takes.
    fn settles(&mut self) {
        // Its graph is laid out on a thread of its own.
        let begin = Instant::now();
        while !self.desk.sheet().is_ready() {
            assert!(begin.elapsed() < Duration::from_secs(20), "no graph");
            std::thread::sleep(Duration::from_millis(1));
            self.frame(Vec::new());
        }
        for _ in 0..20 {
            let before = std::mem::take(&mut self.texts);
            self.frame(Vec::new());
            if self.texts == before {
                return;
            }
        }
        panic!("it does not come to rest: {:?}", self.texts);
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

fn pressed(key: Key, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        // egui finds out by itself whether a key is held.
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn texts(shape: &egui::Shape, into: &mut Vec<(String, Rect)>) {
    match shape {
        egui::Shape::Text(text) => {
            let place = text.galley.rect.translate(text.pos.to_vec2());
            into.push((text.galley.text().to_string(), place));
        }
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|of| texts(of, into)),
        _ => {}
    }
}

/// A tick whose picture has 8 times 4 texels and lies so on its output.
fn latest(number: usize, fit: Fit) -> Latest {
    let texels = Texels::Float(vec![0.5; 32]);
    let size = vec![8, 4];
    let picture = Picture::of(&Value::Raster { size, texels }).unwrap();
    let picture = picture.lying(fit);
    Latest {
        number,
        shown: Shown {
            value: None,
            effects: Vec::new(),
            picture: None,
            no_picture: None,
            is_dark: false,
            given: None,
        },
        sees: Some(picture.format()),
        picture: Some(picture),
        late: 0,
        seen: Arc::default(),
        version: 1,
    }
}

fn pictures(shape: &egui::Shape, into: &mut Vec<Rect>) {
    match shape {
        egui::Shape::Mesh(mesh) if mesh.texture_id == PICTURE => into.push(mesh.calc_bounds()),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|of| pictures(of, into)),
        _ => {}
    }
}

fn lines(asked: &[Asked]) -> Vec<String> {
    let line = |of: &Asked| match of {
        Asked::Line(line) => line.clone(),
        Asked::Confirm
        | Asked::Again
        | Asked::Programs
        | Asked::On(_)
        | Asked::Throws(..)
        | Asked::Back(_) => {
            panic!("no line in {asked:?}")
        }
    };
    asked.iter().map(line).collect()
}

/// The words of the last line that was asked for.
fn words(asked: &[Asked]) -> (String, String) {
    let lines = lines(asked);
    let line = lines.last().expect("no line");
    let (name, value) = line.split_once(' ').unwrap_or((line, ""));
    (name.to_string(), value.to_string())
}

fn took(line: &str) -> Told {
    Told::Took {
        at: 1,
        after: 1,
        line: line.to_string(),
    }
}

/// Every kind of Control writes a line that a script knows (ADR-0091), with a value of its type and in its range
/// (SRC-10, SRC-11).
#[test]
fn whoever_moves_a_control_writes_a_line() {
    let mut table = Table::new(PROGRAM);
    let from = table.below("speed");
    let (name, value) = words(&table.drags(from, from + Vec2::new(100.0, 0.0)));
    let value: f32 = value.parse().unwrap();
    assert!(name == "speed" && value > 0.0 && value < 4.0, "{value}");
    let to = from + Vec2::new(2000.0, 0.0);
    let line = words(&table.drags(from, to));
    assert_eq!(line, ("speed".to_string(), "4.0".to_string()));
    let from = table.below("many");
    let line = words(&table.drags(from, from + Vec2::new(2000.0, 0.0)));
    assert_eq!(line, ("many".to_string(), "9".to_string()));
    let line = words(&table.clicks(table.below("on")));
    assert_eq!(line, ("on".to_string(), "true".to_string()));
    let from = table.below("free");
    let (name, value) = words(&table.drags(from, from + Vec2::new(60.0, 0.0)));
    assert!(name == "free" && value.contains('.') && value.parse::<f32>().unwrap() > 0.5);
    let line = words(&table.clicks(table.place("flash").center()));
    assert_eq!(line, ("flash".to_string(), String::new()));
}

/// Nothing comes in where nobody moves anything.
#[test]
fn a_desk_alone_asks_for_nothing() {
    let mut table = Table::new(PROGRAM);
    let middle = Pos2::new(100.0, 100.0);
    assert_eq!(table.clicks(middle), []);
    assert_eq!(table.types(Key::Enter), []);
}

/// For any other Control one types an expression, here for one whose type nothing at it says (SRC-09); only Enter sends
/// it.
#[test]
fn any_other_type_is_typed() {
    let mut table = Table::new("(Control later)\n(control later :init 0.0)");
    let place = table.below("later");
    assert_eq!(table.clicks(place), []);
    let typed = Event::Text("(* 0.5 3.0)".to_string());
    assert_eq!(table.frame(vec![typed]), []);
    let line = Asked::Line("later (* 0.5 3.0)".to_string());
    assert_eq!(table.types(Key::Enter), [line]);
}

/// One presses the case of an enum that holds nothing (ENUM-02). Each stands there by its name alone, and pressing the
/// one on which the fader stands asks for nothing (SRC-16).
#[test]
fn a_case_is_chosen_with_one_press() {
    let program = "\
(defenum Sky (Night) (Storm) (Dawn))
(Control sky :default (Storm))
(control sky)";
    let mut table = Table::new(program);
    let press = |table: &mut Table, case: &str| {
        let place = table.place(case).center();
        lines(&table.clicks(place))
    };
    assert_eq!(press(&mut table, "Storm"), Vec::<String>::new());
    assert_eq!(press(&mut table, "Dawn"), ["sky (Dawn)"]);
    // It stands there at once, before the engine has said so.
    assert_eq!(press(&mut table, "Dawn"), Vec::<String>::new());
    table.is_told(took("sky (Dawn)"));
    assert_eq!(press(&mut table, "Dawn"), Vec::<String>::new());
    assert_eq!(press(&mut table, "Night"), ["sky (Night)"]);
    table.is_told(Told::Refused {
        line: "sky (Night)".to_string(),
        reason: "no line of a script".to_string(),
    });
    assert_eq!(press(&mut table, "Dawn"), Vec::<String>::new());
    assert_eq!(press(&mut table, "Storm"), ["sky (Storm)"]);
}

/// Where a case gets something that it holds, one types the value, and where it loses that, one presses it again: the
/// fader stands where it stood (SRC-16).
#[test]
fn a_choice_stands_on_in_another_version() {
    let program = "\
(defenum Sky (Night) (Storm) (Dawn))
(Control sky :default (Storm))
(control sky)";
    let typed = program.replace("(Dawn))", "(Dawn) (Rain (n Float)))");
    let mut table = Table::new(program);
    let press = |table: &mut Table, case: &str| {
        let place = table.place(case).center();
        lines(&table.clicks(place))
    };
    assert_eq!(press(&mut table, "Dawn"), ["sky (Dawn)"]);
    table.is_told(took("sky (Dawn)"));
    table.is_told(swapped(&typed));
    assert!(table.shows("(Dawn)"));
    table.is_told(took("sky (Night)"));
    assert!(table.shows("(Night)"));
    table.is_told(swapped(program));
    assert_eq!(press(&mut table, "Night"), Vec::<String>::new());
    // A case that is gone holds nothing: the fader stands on its `:default` again.
    table.is_told(swapped(&program.replace("(Night) ", "")));
    assert_eq!(press(&mut table, "Storm"), Vec::<String>::new());
    table.is_told(swapped(program));
    assert_eq!(press(&mut table, "Storm"), Vec::<String>::new());
}

/// The button of the value is lit to which a cue has moved the Control, also where a line names the cases by their module.
#[test]
fn a_cue_lights_the_case() {
    let file = |name: &str, text: &str| File {
        name: name.to_string(),
        text: text.to_string(),
    };
    let show = "\
(module show)
(use sky :as s)
(Control sky :default (s/Storm))
(Cues l (Cue 1 :set {sky (s/Dawn)}))
(control sky)";
    let sky = file(
        "sky.fuga",
        "(module sky)\n(defenum Sky (Night) (Storm) (Dawn))",
    );
    let project = Project::new(file("a.fuga", show), vec![sky]).unwrap();
    let project = project.performing();
    let mut table = Table::new("1.0");
    table.desk.hears(News::Begins(project.clone()));
    table.settles();
    let mut moved = Moved::default();
    play(&Program::new(project.text()), None, &mut moved);
    let [value] = &moved.0[..] else {
        panic!("{:?}", moved.0);
    };
    table.is_told(Told::Moved {
        control: "sky".to_string(),
        value: shown_value(value),
    });
    let press = |table: &mut Table, case: &str| {
        let place = table.place(case).center();
        lines(&table.clicks(place))
    };
    assert_eq!(press(&mut table, "Dawn"), Vec::<String>::new());
    assert_eq!(press(&mut table, "Storm").len(), 1);
}

/// The values to which the cues of a program move its Controls once one goes on in the list `l`.
#[derive(Default)]
struct Moved(Vec<Value>);

impl Host for Moved {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        let go = (k == 1).then(|| Incoming::Line("(Go l)".to_string()));
        (k < 8).then(|| go.into_iter().collect())
    }

    fn judged(&mut self, _: u64, _: &Incoming, line: &str, judged: Result<(), &'static str>) {
        assert_eq!(judged, Ok(()), "{line}");
    }

    fn moves(&mut self, faders: Vec<(&str, Value)>) {
        self.0.extend(faders.into_iter().map(|(_, value)| value));
    }

    fn gives(&mut self, _: Tick) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }
}

/// What the engine does not take moves nothing: the fader goes back to where it stood.
#[test]
fn a_refused_line_moves_nothing() {
    let mut table = Table::new(PROGRAM);
    let from = table.below("many");
    // One drag moves it several times, and the engine judges each line.
    for line in lines(&table.drags(from, from + Vec2::new(2000.0, 0.0))) {
        table.is_told(took(&line));
    }
    assert!(table.shows("9"));
    let refused = table.drags(from + Vec2::new(50.0, 0.0), from - Vec2::new(2000.0, 0.0));
    let refused = lines(&refused);
    assert_eq!(refused.last().map(String::as_str), Some("many 1"));
    assert!(!table.shows("9"));
    for line in refused {
        table.is_told(Told::Refused {
            line,
            reason: "no reason".to_string(),
        });
    }
    assert!(table.shows("9") && table.shows("no reason"));
}

/// A fader stands where the engine has it, however its range changes: what it cannot show it does not forget (SRC-16).
#[test]
fn a_smaller_range_moves_nothing() {
    let mut table = Table::new(PROGRAM);
    table.is_told(took("speed 4.0"));
    table.is_told(swapped(&PROGRAM.replace("[0 4]", "[0 2]")));
    assert!(table.shows("2.00") && !table.shows("4.00"));
    assert_eq!(table.frame(Vec::new()), []);
    table.is_told(swapped(PROGRAM));
    assert!(table.shows("4.00"));
}

/// A line that was sent before a swap and is judged behind it moves the fader of the new program, also where it is the
/// first.
#[test]
fn a_line_on_its_way_outlives_a_swap() {
    let mut table = Table::new(PROGRAM);
    let from = table.below("speed");
    let sent = lines(&table.drags(from, from + Vec2::new(2000.0, 0.0)));
    table.is_told(Told::Swapped {
        from: 7,
        findings: Vec::new(),
        project: project(PROGRAM),
        confirm: false,
    });
    assert!(table.shows("4.00"));
    for line in &sent {
        table.is_told(took(line));
    }
    assert!(table.shows("4.00"));
    // The same where the program has begun anew before the desk heard of it.
    table.desk.hears(News::Begins(project(PROGRAM)));
    table.is_told(took("speed 4.0"));
    assert!(table.shows("4.00"));
}

/// A number that is typed counts once it is whole, and one that is no value of its type not at all.
#[test]
fn a_number_is_typed_as_a_whole() {
    let mut table = Table::new(PROGRAM);
    let at = table.place("1.000").center();
    assert_eq!(lines(&table.types_a_number(at, "0.25")), ["speed 0.25"]);
    let at = table.place("3").center();
    assert_eq!(lines(&table.types_a_number(at, "12")), ["many 9"]);
    for no_number in ["inf", "nan", "1e39"] {
        let at = table.place("0.500").center();
        assert_eq!(table.types_a_number(at, no_number), [], "{no_number}");
    }
}

/// What is half typed is still there after a swap.
#[test]
fn a_swap_leaves_what_is_half_typed() {
    let program = "(Control later)\n(control later :init 0.0)";
    let mut table = Table::new(program);
    table.clicks(table.below("later"));
    table.frame(vec![Event::Text("(* 0.5".to_string())]);
    table.is_told(Told::Swapped {
        from: 7,
        findings: Vec::new(),
        project: project(&format!("{program}\n")),
        confirm: false,
    });
    assert!(table.shows("(* 0.5"));
}

/// After a swap a fader that was moved stands where it stood, and any other on its new `:default` (SRC-16, ZS-26).
#[test]
fn a_swap_keeps_what_was_moved() {
    let mut table = Table::new(PROGRAM);
    let from = table.below("many");
    let asked = table.drags(from, from + Vec2::new(2000.0, 0.0));
    for line in lines(&asked) {
        table.is_told(took(&line));
    }
    let text = PROGRAM.replace(":default 3", ":default 4");
    table.is_told(Told::Swapped {
        from: 7,
        findings: Vec::new(),
        project: project(&text.replace("free :default 0.5", "free :default 0.25")),
        confirm: false,
    });
    assert!(table.shows("9") && table.shows("0.25"));
    // Where it begins anew, nothing has moved it.
    table.desk.hears(News::Begins(project(&text)));
    table.frame(Vec::new());
    assert!(!table.shows("9") && table.shows("4"));
}

/// Where something would get lost, the new version waits for a word, and the desk can give it, whatever comes in
/// meanwhile.
#[test]
fn a_loss_waits_for_a_word() {
    let mut table = Table::new(PROGRAM);
    table.is_told(Told::Kept {
        reason: LOSS.into(),
        findings: Vec::new(),
    });
    table.is_told(took("speed 1.0"));
    table.is_told(Told::Refused {
        line: "speed 5.0".to_string(),
        reason: "no reason".to_string(),
    });
    let button = table.place("take the new one all the same").center();
    assert_eq!(table.clicks(button), [Asked::Confirm]);
}

/// That the program that was saved last does not perform stands there until one does.
#[test]
fn a_version_that_waits_is_not_forgotten() {
    let mut table = Table::new(PROGRAM);
    table.is_told(Told::Kept {
        reason: "no reason".into(),
        findings: Vec::new(),
    });
    table.is_told(took("speed 1.0"));
    assert!(table.shows("no reason"));
    table.is_told(Told::Swapped {
        from: 7,
        findings: Vec::new(),
        project: project(PROGRAM),
        confirm: false,
    });
    assert!(!table.shows("no reason"));
}

/// A reason names the word and the place that give it, where there is one.
#[test]
fn a_reason_names_its_place() {
    let mut table = Table::new(PROGRAM);
    let at = At {
        word: Some("hel".to_string()),
        file: "a.fuga".to_string(),
        line: 2,
    };
    table.is_told(Told::Stops(Reason {
        says: "no reason".to_string(),
        at: Some(at),
    }));
    assert!(table.shows("no reason: hel, a.fuga line 2"));
}

/// How it is with a device stands there as long as the program has it and performs.
#[test]
fn a_device_that_is_gone_is_told() {
    let mut table = Table::new(PROGRAM);
    let is = |state| Told::Device {
        name: "pult".to_string(),
        state,
    };
    table.is_told(is(State::Gone("no cable".to_string())));
    assert!(table.shows("pult is gone: no cable"));
    table.is_told(is(State::Open("port 9000".to_string())));
    assert!(table.shows("pult: port 9000") && !table.shows("no cable"));
    table.is_told(is(State::Closed));
    assert!(!table.shows("pult"));
    table.is_told(is(State::Gone("no cable".to_string())));
    table.is_told(Told::Missed {
        device: "licht".to_string(),
        message: "/x 1".to_string(),
        reason: "no reason".to_string(),
    });
    assert!(table.shows("licht /x 1: no reason"));
    table.desk.hears(News::Ended(None));
    table.frame(Vec::new());
    assert!(!table.shows("pult"));
}

/// STORE-23: which islands go on where they were stands there until the program begins once more.
#[test]
fn what_goes_on_is_told() {
    let mut table = Table::new(PROGRAM);
    assert!(!table.shows("on from the run before"));
    for island in ["logik", "zaehler"] {
        let island = island.to_string();
        table.is_told(Told::Resumed { island });
    }
    assert!(table.shows("on from the run before: logik, zaehler"));
    table.desk.hears(News::Begins(project(PROGRAM)));
    table.frame(Vec::new());
    assert!(!table.shows("on from the run before"));
}

/// A finding says in words what is wrong and once what one can do about it, and beside that stands its code. One without
/// words has only that (ADR-0191 sentence 3). A click on the words leads where one on the code does.
#[test]
fn a_finding_is_explained() {
    let mut table = Table::new(PROGRAM);
    let finding = |code: &str, line| Placed {
        code: code.to_string(),
        error: true,
        file: "a.fuga".to_string(),
        line,
    };
    let findings = [("E-NAME-01", 2), ("E-NAME-01", 3), ("E-NOBODY-01", 4)];
    let findings = findings.map(|(code, line)| finding(code, line));
    table.is_told(Told::Findings(findings.to_vec()));
    let words = of_a_finding("E-NAME-01").unwrap();
    let count = |table: &Table, says: &str| {
        let mut texts = table.texts.iter();
        texts.by_ref().filter(|(of, _)| *of == says).count()
    };
    assert_eq!(count(&table, &plain(&words.says)), 2);
    assert_eq!(count(&table, &plain(&words.more)), 1);
    for place in ["E-NAME-01  a.fuga line 2", "E-NAME-01  a.fuga line 3"] {
        assert_eq!(count(&table, place), 1, "{place}");
    }
    assert_eq!(count(&table, "E-NOBODY-01  a.fuga line 4"), 1);
}

/// What stops a program without a finding is explained, too, where there are words for it.
#[test]
fn a_reason_is_explained() {
    for says in [UNKNOWN, LOSS] {
        let reason = Reason::from(says);
        let words = plain(&of_a_reason(&reason).unwrap().says);
        let mut table = Table::new(PROGRAM);
        assert!(!table.shows(&words));
        table.is_told(Told::Kept {
            reason: reason.clone(),
            findings: Vec::new(),
        });
        assert!(table.shows(&words), "{words}");
        let mut table = Table::new(PROGRAM);
        table.is_told(Told::Stops(reason));
        assert!(table.shows(&words), "{words}");
    }
    assert!(of_a_reason(&"no reason".into()).is_none());
}

/// However much there is to say, the picture, the Controls and what one can do keep their place.
#[test]
fn many_findings_leave_room() {
    let mut table = Table::new(PROGRAM);
    let finding = |line| Placed {
        code: "E-NAME-01".to_string(),
        error: true,
        file: "a.fuga".to_string(),
        line,
    };
    table.is_told(Told::Kept {
        reason: LOSS.into(),
        findings: (1..100).map(finding).collect(),
    });
    let button = table.place("take the new one all the same");
    assert!(button.min.y > 300.0, "{button:?}");
    assert_eq!(table.clicks(button.center()), [Asked::Confirm]);
    assert_eq!(table.clicks(table.place("flash").center()).len(), 1);
}

/// Where nothing performs, nobody would hear a line.
#[test]
fn nothing_is_asked_for_where_nothing_performs() {
    let mut table = Table::new(PROGRAM);
    table.is_told(Told::Stops("no reason".into()));
    table.desk.hears(News::Ended(None));
    table.frame(Vec::new());
    assert!(table.shows("no reason"));
    assert_eq!(table.clicks(table.place("flash").center()), []);
    let button = table.place("begin anew now").center();
    assert_eq!(table.clicks(button), [Asked::Again]);
}

fn swapped(text: &str) -> Told {
    Told::Swapped {
        from: 7,
        findings: Vec::new(),
        project: project(text),
        confirm: false,
    }
}

/// A window begins with the graph beside the picture and the Controls below that (ADR-0155 sentence 1), and one drags each
/// by its tab to another place (ADR-0163 sentence 1). There it stays, whatever performs, and also where only the picture was seen meanwhile
/// (ADR-0155 sentence 2).
#[test]
fn an_area_stays_where_one_drags_it() {
    let mut table = Table::new(PROGRAM);
    let (picture, controls) = (table.place("picture"), table.place("controls"));
    let (graph, sheet) = (table.place("graph"), table.desk.sheet().place().unwrap());
    assert!(graph.max.x < picture.min.x && graph.min.y == picture.min.y);
    assert!(controls.min.x == picture.min.x && controls.min.y > picture.max.y + 100.0);
    let begins = table.picture();
    assert!(begins.min.y > picture.max.y && begins.max.y < controls.min.y);
    assert!(sheet.max.x < begins.min.x);
    // To the lower edge of the graph.
    table.drags_an_area("controls", Pos2::new(300.0, 640.0));
    // The log, which lay behind the Controls, stays until it is dragged, too: behind the text.
    assert!(table.place("log").min.x == picture.min.x && table.picture() == begins);
    table.drags_an_area("log", table.place("text").center());
    let put = table.place("controls");
    assert!(put.min.x == graph.min.x && put.min.y > graph.max.y + 100.0);
    let below = table.picture();
    assert!(below.center().y > begins.center().y && below.min.x == begins.min.x);
    assert!(table.desk.sheet().place().unwrap().max.y < put.min.y);
    let from = table.below("speed");
    assert!(from.y > put.max.y);
    let line = words(&table.drags(from, from + Vec2::new(2000.0, 0.0)));
    assert_eq!(line, ("speed".to_string(), "4.0".to_string()));
    let stays = |table: &Table| {
        table.place("controls") == put && table.shows("speed") && table.picture() == below
    };
    table.types(ALONE);
    table.settles();
    let alone = table.picture();
    assert!(alone.width() > below.width() && alone.width() > begins.width());
    table.types(ALONE);
    table.settles();
    assert!(stays(&table));
    table.is_told(swapped(&format!("{PROGRAM}\n")));
    assert!(stays(&table));
    // Without a Control there is nothing in it, and the graph has all the room.
    let sheet = |table: &Table| table.desk.sheet().place().unwrap();
    let before = sheet(&table);
    table.is_told(swapped("1.0"));
    assert!(!table.shows("controls") && table.picture() == below);
    assert!(sheet(&table).height() > before.height() + 100.0);
    table.is_told(swapped(PROGRAM));
    assert!(stays(&table));
    // The same where one opens another program in the window.
    table.desk = Desk::new("b.fuga".to_string(), Size::Unknown);
    table.settles();
    table.desk.hears(News::Begins(project(PROGRAM)));
    table.settles();
    assert!(table.place("controls") == put && table.shows("speed"));
}

/// What a window keeps of its areas brings them back in the next one, whatever they were (#674).
#[test]
fn the_areas_come_back_as_they_were_kept() {
    let mut table = Table::new(PROGRAM);
    let again = |table: &Table| {
        let kept = table.areas.text().expect("nothing to keep");
        let mut next = Table::new("1.0");
        next.areas = Areas::read(&kept).unwrap_or_else(|| panic!("{kept} is not read"));
        // The Controls come only after the first frames.
        next.settles();
        next.is_told(swapped(PROGRAM));
        assert_eq!(next.areas.text(), Some(kept));
        let places = |of: &Table| {
            (
                of.place("picture"),
                of.place("controls"),
                of.pictures.clone(),
                of.desk.sheet().place(),
            )
        };
        assert_eq!(places(&next), places(table));
        assert_eq!(next.shows("speed"), table.shows("speed"));
    };
    assert_eq!(table.areas.text(), None);
    table.drags_an_area("controls", Pos2::new(500.0, 600.0));
    again(&table);
    let line = Pos2::new(700.0, table.place("controls").min.y - 6.0);
    table.drags(line, line + Vec2::new(0.0, 100.0));
    table.settles();
    again(&table);
    let picture = table.place("picture").center();
    table.drags_an_area("controls", picture);
    again(&table);
    for tab in ["picture", "controls"] {
        table.clicks(table.place(tab).center());
        table.settles();
        again(&table);
    }
    // Also what lies in front and has nothing to show just now.
    let kept = table.areas.text();
    table.is_told(swapped("1.0"));
    assert_eq!(table.areas.text(), kept);
}

/// A window that knew no graph has kept where its two areas were. They lie as they did, and the graph beside them.
#[test]
fn the_graph_comes_beside_what_was_kept() {
    for (kept, is_above) in [
        ("(above 0.6 (tabs 1 controls) 0.4 (tabs 1 picture))", true),
        ("(tabs 2 picture controls)", false),
    ] {
        let mut table = Table::new(PROGRAM);
        table.areas = Areas::read(kept).unwrap();
        table.settles();
        let (picture, controls) = (table.place("picture"), table.place("controls"));
        let graph = table.desk.sheet().place().unwrap();
        assert!(graph.max.x < picture.min.x && graph.max.x < controls.min.x);
        assert_eq!(controls.max.y < picture.min.y, is_above);
        assert_eq!(controls.min.y == picture.min.y, !is_above);
        assert!(table.shows("speed"));
        assert!(table.areas.text().unwrap().contains("graph"));
    }
}

/// The graph is that of the version that performs, not of one that was only saved.
#[test]
fn the_graph_is_that_of_what_performs() {
    let mut table = Table::new("(sin 0.5)");
    let nodes = |table: &Table| {
        ["sin", "cos", "tan"].map(|title| table.desk.sheet().place_of(title).is_some())
    };
    assert_eq!(nodes(&table), [true, false, false]);
    table.is_told(Told::Kept {
        reason: "no reason".into(),
        findings: Vec::new(),
    });
    assert_eq!(nodes(&table), [true, false, false]);
    table.is_told(swapped("(cos 0.5)"));
    assert_eq!(nodes(&table), [false, true, false]);
    table.desk.hears(News::Ended(None));
    table.settles();
    assert_eq!(nodes(&table), [false, true, false]);
    table.desk.hears(News::Begins(project("(tan 0.5)")));
    table.settles();
    assert_eq!(nodes(&table), [false, false, true]);
}

/// What a program holds lights in the graph of that version of it and in no other: not in the one before, which the tick
/// may outrun, nor in the one behind it.
#[test]
fn what_holds_lights_in_its_own_version() {
    let program = "(states (Hier) ((Hier) (to (Dort) :after 2.0)))";
    let mut table = Table::new(program);
    let tick = |version: usize| Latest {
        number: 2,
        shown: Shown {
            value: None,
            effects: Vec::new(),
            picture: None,
            no_picture: None,
            given: None,
            is_dark: false,
        },
        picture: None,
        sees: None,
        late: 0,
        seen: Arc::new(Seen {
            states: vec![Held {
                at: 0,
                state: Value::Case {
                    name: "Dort".to_string(),
                    payload: Vec::new(),
                },
                time: Duration::from_secs(1),
                taken: None,
            }],
            ..Seen::default()
        }),
        version,
    };
    let lights = |table: &mut Table, version: usize| {
        table.desk.takes(&tick(version));
        table.frame(Vec::new());
        table.graph.iter().any(|(word, _)| word.contains("Dort"))
    };
    assert!(lights(&mut table, 1));
    table.is_told(swapped(&program.replace("2.0", "3.0")));
    assert!(!table.graph.iter().any(|(word, _)| word.contains("Dort")));
    assert!(!lights(&mut table, 1) && !lights(&mut table, 3));
    assert!(lights(&mut table, 2));
}

/// What one does at the graph asks the program for nothing, and it is an area like any other.
#[test]
fn the_graph_is_an_area() {
    let mut table = Table::new(PROGRAM);
    let node = table.desk.sheet().place_of("fired?").unwrap();
    assert_eq!(table.clicks(node.center()), []);
    table.frame(Vec::new());
    assert!(table.shows("line 6:  (fired? flash)"), "{:?}", table.texts);
    let from = table.desk.sheet().place().unwrap().left_bottom() + Vec2::new(5.0, -5.0);
    assert_eq!(table.drags(from, from + Vec2::new(30.0, -20.0)), []);
    let moved = table.desk.sheet().place_of("fired?").unwrap();
    assert!((moved.min - node.min - Vec2::new(30.0, -20.0)).length() < 0.1);
    // Behind the picture it is not seen, and the tab brings it back as it was.
    table.drags_an_area("graph", table.place("picture").center());
    table.clicks(table.place("picture").center());
    table.settles();
    assert!(table.desk.sheet().place().is_none() && table.pictures.len() == 1);
    table.clicks(table.place("graph").center());
    table.settles();
    assert!(table.desk.sheet().place().is_some() && table.pictures.is_empty());
}

/// It is kept as soon as one lets go of an area and not before, and once.
#[test]
fn an_area_is_kept_when_one_lets_go() {
    let mut table = Table::new(PROGRAM);
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("let-go");
    let _ = std::fs::remove_dir_all(&folder);
    let file = folder.join("areas.txt");
    let mut kept = Kept::of(Some(file.clone()));
    let mut frame = |table: &mut Table, events: Vec<Event>| {
        table.frame(events);
        kept.keep(&table.areas, &table.context);
    };
    let line = Pos2::new(table.place("picture").min.x - 8.0, 400.0);
    let left = |of: f32| line - Vec2::new(of, 0.0);
    frame(&mut table, vec![Event::PointerMoved(line)]);
    frame(&mut table, vec![button(line, true)]);
    frame(&mut table, vec![Event::PointerMoved(left(100.0))]);
    for of in [200.0, 300.0] {
        frame(&mut table, vec![Event::PointerMoved(left(of))]);
        assert!(table.areas.text().is_some() && !file.exists());
    }
    frame(&mut table, vec![button(left(300.0), false)]);
    // What stands there can be read at once, also where an area has just left its place.
    let is_read = |table: &Table| {
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(Areas::read(&text).is_some(), "{text}");
        assert_eq!(Some(text), table.areas.text());
    };
    is_read(&table);
    let (from, to) = (
        table.place("controls").center(),
        table.place("picture").center(),
    );
    frame(&mut table, vec![Event::PointerMoved(from)]);
    frame(&mut table, vec![button(from, true)]);
    frame(&mut table, vec![Event::PointerMoved(to)]);
    frame(&mut table, Vec::new());
    frame(&mut table, vec![button(to, false)]);
    is_read(&table);
    let dropped = table.areas.text();
    table.settles();
    assert_eq!(table.areas.text(), dropped);
    let dropped = dropped.unwrap();
    assert!(dropped.contains(" controls picture mapping)"), "{dropped}");
    // And nothing is written where nothing is new.
    std::fs::remove_file(&file).unwrap();
    for _ in 0..3 {
        frame(&mut table, Vec::new());
    }
    assert!(!file.exists());
}

/// There is a way back to how the areas lay at first, but only where one was moved.
#[test]
fn the_areas_go_back_to_how_they_were() {
    let mut table = Table::new(PROGRAM);
    let (first, button) = (table.texts.clone(), "areas as at first");
    assert!(!table.shows(button));
    table.drags_an_area("picture", table.place("controls").center());
    let at = table.place(button).center();
    assert_eq!(table.clicks(at), []);
    // Away from the button, which is gone.
    table.frame(vec![Event::PointerGone]);
    table.settles();
    assert_eq!(table.areas.text(), None);
    assert_eq!(table.texts, first);
}

/// A text that is damaged gives areas that can be shown, each of them once, or none.
#[test]
fn a_damaged_text_stops_no_window() {
    let text = "(beside 0.2 (tabs 1 controls) 0.8 (above 0.5 (tabs 1 picture)))";
    assert!(Areas::read(text).is_some());
    let words = [
        "(", ")", "tabs", "beside", "above", "picture", "controls", "0", "2", "1e9", "3e38",
        "1e-37", "inf", "NaN", "-1", "graph", "text", "",
    ];
    let parts: Vec<&str> = text.split_inclusive([' ', '(', ')']).collect();
    let mut read = 0;
    let mut table = Table::new(PROGRAM);
    for k in 0..parts.len() {
        for word in words {
            let mut parts = parts.clone();
            parts[k] = word;
            for damaged in [parts.join(" "), parts[..=k].join(" "), parts[k..].join(" ")] {
                if let Some(areas) = Areas::read(&damaged) {
                    read += 1;
                    table.areas = areas;
                    table.settles();
                    assert!(table.shows("controls"), "{damaged}");
                    table.place("picture");
                }
            }
        }
    }
    assert!(read > 5, "only {read} were read");
    for parts in ["1e36 1e36", "3e38 3e38", "1e37 1", "1e-37 3e38", "inf inf"] {
        let (one, other) = parts.split_once(' ').unwrap();
        for dir in ["beside", "above"] {
            let within = format!("({dir} {other} (tabs 1 picture) {one} (tabs 1 controls))");
            for text in [within.clone(), format!("(beside {one} {within})")] {
                table.areas = Areas::read(&text).unwrap();
                table.settles();
                assert!(table.shows("areas as at first"), "{text}");
            }
        }
    }
    let twice = "(tabs 1 picture controls picture)";
    let too_much = "(tabs 1 picture controls) picture";
    let deep = "(tabs 1 ".repeat(100_000);
    for no_areas in ["", "(", "picture", twice, too_much, &deep] {
        assert!(Areas::read(no_areas).is_none());
    }
}

/// The picture is an area like any other.
#[test]
fn the_picture_is_dragged_too() {
    let mut table = Table::new(PROGRAM);
    // To the right edge of the Controls.
    let to = Pos2::new(1270.0, table.place("controls").max.y + 130.0);
    table.drags_an_area("picture", to);
    let (picture, controls) = (table.place("picture"), table.place("controls"));
    assert!(picture.min.x > controls.max.x && picture.min.y == controls.min.y);
    assert!(table.picture().min.x > table.place("speed").max.x);
}

/// Two areas can lie over each other, and the tab of each brings it to the front (ADR-0163 sentence 1). The one in front
/// is there again also where it had nothing to show meanwhile.
#[test]
fn a_tab_brings_an_area_to_the_front() {
    let mut table = Table::new(PROGRAM);
    table.drags_an_area("controls", table.place("picture").center());
    let (picture, controls) = (table.place("picture"), table.place("controls"));
    assert!(controls.min.x != picture.min.x && controls.min.y == picture.min.y);
    for (tab, sees_controls) in [(picture, false), (controls, true), (picture, false)] {
        table.clicks(tab.center());
        table.settles();
        let in_front = |table: &Table| {
            (table.shows("speed"), table.pictures.len())
                == (sees_controls, usize::from(!sees_controls))
        };
        assert!(in_front(&table), "{sees_controls}");
        table.is_told(swapped("1.0"));
        assert!(!table.shows("speed") && table.pictures.len() == 1);
        table.is_told(swapped(PROGRAM));
        assert!(in_front(&table), "{sees_controls}");
    }
    // And one takes it out again, to the right edge.
    table.drags_an_area("controls", Pos2::new(1200.0, 400.0));
    let controls = table.place("controls");
    assert!(table.shows("speed") && table.picture().max.x < controls.min.x);
}

/// One can take the bar beside the tabs as well, with all that lies there; what one drags then is called as its tabs are.
#[test]
fn a_bar_is_dragged_with_its_tabs() {
    let mut table = Table::new(PROGRAM);
    let tab = table.place("picture");
    let beside = tab.right_center() + Vec2::new(300.0, 0.0);
    let to = Pos2::new(1270.0, 400.0);
    table.frame(vec![Event::PointerMoved(beside)]);
    table.frame(vec![button(beside, true)]);
    table.frame(vec![Event::PointerMoved(to)]);
    // It takes a frame to find out how large its name is.
    for _ in 0..3 {
        table.frame(Vec::new());
    }
    let titles = table
        .texts
        .iter()
        .filter(|(of, _)| of == "picture, mapping");
    assert!(titles.count() == 1 && !table.shows("Tabs"));
    table.frame(vec![button(to, false)]);
    table.settles();
    assert!(table.place("picture").min.x > table.place("controls").max.x);
}

/// The line between two areas gives the one what it takes from the other (ADR-0163 sentence 1).
#[test]
fn a_line_changes_the_size_of_the_areas() {
    let mut table = Table::new(PROGRAM);
    let before = table.place("picture").min.x;
    let line = Pos2::new(before - 8.0, 400.0);
    table.drags(line, line - Vec2::new(300.0, 0.0));
    table.settles();
    let after = table.place("picture").min.x;
    assert!((before - after - 300.0).abs() < 10.0, "{before} {after}");
    assert!(table.desk.sheet().place().unwrap().max.x < after);
}

/// One key leaves only the picture, and the same key brings everything back as it was (ADR-0155 sentence 2).
#[test]
fn one_key_leaves_only_the_picture() {
    let mut table = Table::new(PROGRAM);
    let before = table.texts.clone();
    assert!(!table.desk.is_alone());
    table.types(ALONE);
    table.frame(Vec::new());
    assert!(table.desk.is_alone() && !table.shows("speed") && !table.shows("a.fuga"));
    table.types(ALONE);
    table.frame(Vec::new());
    assert!(!table.desk.is_alone());
    assert_eq!(table.texts, before);
    table.types(ALONE);
    table.types(Key::Escape);
    assert!(!table.desk.is_alone());
    table.types(Key::Escape);
    assert!(!table.desk.is_alone());
    // Whoever holds it has pressed it once.
    for _ in 0..5 {
        table.frame(vec![pressed(ALONE, true)]);
        assert!(table.desk.is_alone());
    }
}

const SHOW: &str = "\
(Control w :default 0.0 :range [0 4])
(Cues Evening (Cue 1 :set {w 1.0}))
(Bindings Keys (Bind (key :space) (Go Evening)) (Bind (key :escape) (Panic)))
(control w)";

/// A key that the program binds is a line, as is the button of a list of cues; every other one is none (CUE-41, CUE-15).
#[test]
fn a_key_of_the_program_is_a_line() {
    let mut table = Table::new(SHOW);
    for (key, line) in [
        ("space", "Keys (key :space)"),
        ("escape", "Keys (key :escape)"),
    ] {
        assert!(table.desk.takes_the_key(key));
        assert_eq!(table.desk.presses(key), Some(Asked::Line(line.to_string())));
    }
    assert!(!table.desk.takes_the_key("w"));
    assert_eq!(table.desk.presses("w"), None);
    let line = words(&table.clicks(table.place("(Go Evening)").center()));
    assert_eq!(line, ("(Go".to_string(), "Evening)".to_string()));
    // Another version can have others.
    table.is_told(swapped(PROGRAM));
    assert!(!table.desk.takes_the_key("space") && !table.shows("Evening"));
    table.is_told(swapped(SHOW));
    assert!(table.desk.takes_the_key("space"));
    // Where nothing performs, nobody would judge the line.
    table.desk.hears(News::Ended(None));
    assert!(!table.desk.takes_the_key("space"));
    assert_eq!(table.desk.presses("space"), None);
}

/// A fader that a cue moves is seen where it stands, as one that a hand has moved (CUE-23), and goes on from there.
#[test]
fn a_fader_goes_along_with_a_cue() {
    let mut by_a_cue = Table::new(SHOW);
    let mut by_hand = Table::new(SHOW);
    let before = by_a_cue.texts.clone();
    let moved = |value: &str| Told::Moved {
        control: "w".to_string(),
        value: value.to_string(),
    };
    by_a_cue.is_told(moved("0.5"));
    by_a_cue.is_told(moved("1.25"));
    by_hand.is_told(took("w 1.25"));
    assert_eq!(by_a_cue.texts, by_hand.texts);
    assert_ne!(by_a_cue.texts, before);
    by_a_cue.is_told(Told::Moved {
        control: "v".to_string(),
        value: "2.0".to_string(),
    });
    assert_eq!(by_a_cue.texts, by_hand.texts);
}

/// What gave a cue nothing stands at the desk with its line, while the faders stay where they are (CUE-65).
#[test]
fn what_gives_a_cue_nothing_is_told_with_its_line() {
    let mut table = Table::new(SHOW);
    let before = table.texts.clone();
    let expression = "(at! [0.5] 4)";
    table.is_told(Told::Dropped {
        expression: expression.to_string(),
        file: "a.fuga".to_string(),
        line: 7,
    });
    let has = |texts: &[(String, Rect)], text: &str| texts.iter().any(|of| of.0 == text);
    let mut new = table.texts.iter().filter(|of| !has(&before, &of.0));
    let told = &new.next().expect("something is told").0;
    assert!(
        told.contains(expression) && told.contains("line 7"),
        "{told}"
    );
    assert_eq!(new.next(), None);
    assert!(before.iter().all(|of| has(&table.texts, &of.0)));
}

/// A Control with neither a slider nor a box says in words where a cue or a line has taken it (CUE-27).
#[test]
fn a_control_that_is_typed_says_where_it_stands() {
    let text = "(defenum Scene (Calm) (Storm Float))\n(Control scene :default (Calm))\n(Control scenes :default (Calm))\n1.0";
    let mut table = Table::new(text);
    assert!(!table.shows("(Storm 0.5)"));
    table.is_told(Told::Moved {
        control: "scene".to_string(),
        value: "(Storm 0.5)".to_string(),
    });
    assert!(table.shows("(Storm 0.5)"));
    table.is_told(swapped(text));
    assert!(table.shows("(Storm 0.5)"));
    table.is_told(took("scene (Storm 0.25)"));
    assert!(table.shows("(Storm 0.25)") && !table.shows("(Storm 0.5)"));
    // It is at one of the two only.
    let is_it = |text: &&(String, Rect)| text.0 == "(Storm 0.25)";
    assert_eq!(table.texts.iter().filter(is_it).count(), 1);
}

/// As long as `Panic` is on, the desk says why the picture is black (CUE-49), and a value stands nowhere in its place.
#[test]
fn a_desk_says_why_it_is_dark() {
    let mut table = Table::new(SHOW);
    for is_dark in [true, false] {
        table.desk.takes(&Latest {
            number: 2,
            shown: Shown {
                value: Some("0.125".to_string()),
                effects: Vec::new(),
                picture: None,
                no_picture: None,
                given: None,
                is_dark,
            },
            picture: None,
            sees: None,
            late: 0,
            seen: Arc::default(),
            version: 1,
        });
        table.settles();
        assert_eq!(
            (table.shows(DARK), table.shows("0.125")),
            (is_dark, !is_dark)
        );
    }
    // It hears of it also while no tick comes.
    for is_dark in [true, false] {
        table.is_told(Told::PutOut { is_dark });
        assert_eq!(
            (table.shows(DARK), table.shows("0.125")),
            (is_dark, !is_dark)
        );
    }
}

/// Where the picture stands alone on the screen it lies as its mapping says, and a finger is at the place of the picture
/// that one sees there; beside the surfaces there is none. Beside the graph the picture stands as the program gives it.
#[test]
fn a_finger_on_a_surface_is_where_one_sees_it() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("mapped");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let file = beside(&folder.join("a.fuga"));
    let mut surface = Surface::whole("a".to_string());
    // To the left half of the wall, and out over its upper edge.
    for (k, at) in [(1, [0.5, 0.0]), (3, [0.5, 1.0]), (0, [0.0, -0.1])] {
        assert!(surface.puts(Side::Wall, k, at));
    }
    let mut mapping = Mapping::default();
    mapping.change("wand", |of| of.push(surface));
    mapping.keep(&file).unwrap();
    let mut table = Table::new(PROGRAM);
    table.desk.keeps_mapping_in(file);
    table.desk.hears(News::Begins(project(PROGRAM)));
    table.desk.is_of(Some("wand".to_string()));
    table.settles();
    let at = |table: &Table, at| match table.touched(TouchPhase::Started, at)? {
        Touched::Down { at, .. } => Some(at.at),
        _ => None,
    };
    let whole = table.picture();
    let middle = at(&table, whole.center()).unwrap();
    assert!((middle[0] - 4.0).abs() < 0.1, "{middle:?}");
    table.types(ALONE);
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
    let below = Vec2::new(1.0, screen.height() / 2.0 - 60.0);
    let corner = at(&table, screen.center() + below - Vec2::new(3.0, 0.0)).unwrap();
    assert!(
        (corner[0] - 8.0).abs() < 0.1 && corner[1] > 3.0,
        "{corner:?}"
    );
    assert_eq!(at(&table, screen.center() + below), None);
    // Above the place where the picture would lie by itself.
    let above = Pos2::new(5.0, 30.0);
    assert!(at(&table, above).is_some());
}

/// SRC-26, SRC-30: the mouse draws from where its button goes down on the picture until it goes up, also beside the picture.
/// What it does elsewhere is for the window.
#[test]
fn the_mouse_draws_on_the_picture() {
    let table = Table::new(PROGRAM);
    let (picture, mut brush) = (table.picture(), Brush::default());
    let above = picture.center_top() - picture.height() * Vec2::Y;
    let [down, up] = [ElementState::Pressed, ElementState::Released].map(Some);
    let mut draws = |at, state| table.draws(&mut brush, at, state);
    assert_eq!(draws(picture.center(), None), [None, None]);
    assert_eq!(draws(above, down), [None, None]);
    assert_eq!(draws(picture.center(), up), [None, None]);
    let [None, Some(Drawn::Down(middle))] = draws(picture.center(), down) else {
        panic!("it begins no stroke");
    };
    // The picture has 8 times 4 texels.
    assert_eq!(middle.size, [8, 4]);
    let is_there = |at: [f64; 2], there: [f64; 2]| {
        let apart = at.iter().zip(there).map(|(a, b)| (a - b).abs());
        assert!(apart.fold(0.0, f64::max) < 0.01, "{at:?} {there:?}");
    };
    is_there(middle.at, [4.0, 2.0]);
    let [Some(Drawn::Moves(beside)), Some(Drawn::Up)] = draws(above, up) else {
        panic!("it does not end the stroke");
    };
    is_there(beside.at, [4.0, -4.0]);
    assert_eq!(draws(picture.center(), None), [None, None]);
    // Whoever goes to another window lets go.
    draws(picture.center(), down);
    let away = WindowEvent::Focused(false);
    for ends in [Some(Drawn::Up), None] {
        assert_eq!(brush.drawn(&away, &table.desk, None), ends);
    }
}

/// DEVICE-33: a finger that comes down on the picture is on that place of it, however large it stands there, and stays with
/// the program when it leaves the picture. Any other is for the window.
#[test]
fn a_finger_on_the_picture_is_for_the_program() {
    let mut table = Table::new(PROGRAM);
    for is_alone in [false, true] {
        if is_alone {
            table.types(ALONE);
        }
        let picture = table.picture();
        let place = |at: Pos2, phase| match table.touched(phase, at)? {
            Touched::Down { finger, output, at } => {
                assert_eq!((finger, output.as_str()), (3, "wand"));
                Some(at)
            }
            Touched::Moves { finger, at } => {
                assert_eq!(finger, 3);
                Some(at)
            }
            Touched::Up { .. } => None,
        };
        let middle = place(picture.center(), TouchPhase::Started).unwrap();
        // The picture has 8 times 4 texels.
        assert_eq!(middle.size, [8, 4]);
        let is_there = |at: [f64; 2], there: [f64; 2]| {
            let apart = at.iter().zip(there).map(|(a, b)| (a - b).abs());
            assert!(apart.fold(0.0, f64::max) < 0.01, "{at:?} {there:?}");
        };
        is_there(middle.at, [4.0, 2.0]);
        let corner = place(picture.right_bottom(), TouchPhase::Moved).unwrap();
        is_there(corner.at, [8.0, 4.0]);
        let above = picture.center_top() - picture.height() * Vec2::Y;
        assert_eq!(place(above, TouchPhase::Started), None);
        let beside = place(above, TouchPhase::Moved).unwrap();
        is_there(beside.at, [4.0, -4.0]);
        for phase in [TouchPhase::Ended, TouchPhase::Cancelled] {
            let up = table.touched(phase, above);
            assert_eq!(up, Some(Touched::Up { finger: 3 }));
        }
    }
    // While one chooses something from a menu that lies over it, a finger there is for the menu.
    table.types(ALONE);
    let at = table.picture().center();
    let menu = egui::Area::new(egui::Id::unique("menu")).fixed_pos(at - Vec2::splat(20.0));
    for _ in 0..2 {
        let context = table.context.clone();
        let _ = context.run_ui(RawInput::default(), |ui| {
            table.desk.show(&mut table.areas, ui);
            menu.clone()
                .show(ui.ctx(), |ui| ui.allocate_space(Vec2::splat(40.0)));
        });
    }
    assert_eq!(table.touched(TouchPhase::Started, at), None);
}

/// RASTER-27, DEVICE-33: whether the picture lies in its area as a whole, over all of it or drawn out, a finger is on the texel
/// that is seen there. What is cut off is not there for a finger, and lies over no other area. While another picture goes over
/// into it, what the window draws fills the place, and the finger is on the same texel.
#[test]
fn a_finger_is_on_the_texel_that_is_seen_there() {
    let mut table = Table::new(PROGRAM);
    for is_alone in [false, true] {
        if is_alone {
            table.types(ALONE);
        }
        table.desk.takes(&latest(2, Fit::Stretch));
        table.settles();
        // That fills it.
        let place = table.sees;
        assert_eq!(table.picture(), place);
        for fit in [Fit::Contain, Fit::Cover, Fit::Stretch] {
            table.desk.takes(&latest(2, fit));
            table.settles();
            let (whole, sees) = (table.picture(), table.sees);
            assert!(place.contains_rect(sees), "{fit:?}");
            assert_eq!(sees == place, fit != Fit::Contain, "{fit:?}");
            assert_eq!(whole == sees, fit != Fit::Cover, "{fit:?}");
            let sides = whole.size() / Vec2::new(8.0, 4.0);
            assert!(fit == Fit::Stretch || (sides.x - sides.y).abs() < 0.5);
            let pixels = place.size().round();
            assert_eq!(table.desk.place(), Some([pixels.x as u32, pixels.y as u32]));
            for fades in [false, true] {
                if fades {
                    let fades = latest(2, Fit::Stretch).picture.unwrap();
                    table.desk.shows(&fades, latest(2, fit).sees.unwrap());
                    table.settles();
                    assert_eq!(table.picture(), place);
                }
                for (x, y) in (0..32).map(|k| (k % 8, k / 8)) {
                    let at = whole.min + sides * Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let on = table.touched(TouchPhase::Started, at);
                    let on = on.map(|of| match of {
                        Touched::Down { at, .. } => at.at.map(f64::floor),
                        of => panic!("{of:?}"),
                    });
                    let there = sees.contains(at).then_some([x, y].map(f64::from));
                    assert_eq!(on, there, "{fit:?}, alone: {is_alone}, fades: {fades}");
                }
            }
        }
    }
}

/// The picture goes to another screen, to a window of its own, and comes back; the desk says where it is, how many
/// pictures come there, and when that screen is gone.
#[test]
fn the_picture_goes_to_another_screen() {
    let mut table = Table::new(PROGRAM);
    let screen = "DISPLAY2  1920x1080  60 Hz".to_string();
    let free = |screens: &[&String]| screens.iter().map(|of| (*of).clone()).collect();
    let chooses = |table: &mut Table, button: &str, entry: &str| {
        table.clicks(table.place(button).center());
        table.settles();
        let asked = table.clicks(table.place(entry).center());
        table.settles();
        assert!(!table.shows("a window of its own"), "the list closes");
        asked
    };
    table.desk.is_elsewhere(Elsewhere {
        screens: free(&[&screen]),
        projectors: Vec::new(),
    });
    table.settles();
    let on = Onto::Screen(screen.clone());
    let asked = chooses(&mut table, "projector", &screen);
    assert_eq!(asked, [Asked::On(on.clone())]);
    let mut there = Elsewhere {
        screens: Vec::new(),
        projectors: vec![projected(1, on, "main", 60)],
    };
    table.desk.is_elsewhere(there.clone());
    table.settles();
    let button = "projector: 60 pictures a second";
    let asked = chooses(&mut table, button, "a window of its own");
    assert_eq!(asked, [Asked::On(Onto::Window)]);
    let asked = chooses(&mut table, button, "only in this window");
    assert_eq!(asked, [Asked::Back(None)]);
    assert!(!table.shows("is gone"));
    there.projectors[0].is_gone = true;
    table.desk.is_elsewhere(there);
    table.settles();
    assert!(table.shows(&format!("{screen} is gone")));
    // The picture stays at the desk, too.
    table.picture();
}

fn projected(id: usize, on: Onto, beam: &str, rate: usize) -> Projected {
    Projected {
        id,
        on,
        beam: Some(Beam::read(beam)),
        size: [1920, 1080],
        rate,
        is_gone: false,
    }
}

/// Of several projectors one says for each what it throws, or lets one go; what both throw is a part of one picture.
#[test]
fn each_projector_throws_what_one_says() {
    let mut table = Table::new(VENUE);
    let screen = |k: usize| Onto::Screen(format!("DISPLAY{k}  1920x1080  60 Hz"));
    table.desk.is_elsewhere(Elsewhere {
        screens: Vec::new(),
        projectors: vec![
            projected(3, screen(2), "links", 60),
            projected(5, screen(3), "rechts", 50),
        ],
    });
    table.settles();
    let button = table
        .place("2 projectors: 60, 50 pictures a second")
        .center();
    table.clicks(button);
    table.settles();
    // Those of the second one stand below those of the first. The part that nobody throws yet stands there, too.
    let below = |table: &Table, text: &str| {
        let all = table.texts.iter().filter(|(of, _)| of == text);
        let all = all.map(|(_, at)| at.center());
        all.max_by(|a, b| a.y.total_cmp(&b.y)).unwrap()
    };
    let asked = table.clicks(below(&table, "links 2"));
    assert_eq!(asked, [Asked::Throws(5, Beam::read("links 2"))]);
    // The list stays, so that one can go on.
    table.settles();
    let asked = table.clicks(below(&table, "close"));
    assert_eq!(asked, [Asked::Back(Some(5))]);
}

/// Whoever looks at the part of a projector sees the first one again when that projector is closed.
#[test]
fn a_closed_projector_leaves_no_part_behind() {
    let mut table = Table::new(PROGRAM);
    let thrown = |beams: &[&str]| Elsewhere {
        screens: Vec::new(),
        projectors: (1..)
            .zip(beams)
            .map(|(id, beam)| projected(id, Onto::Window, beam, 60))
            .collect(),
    };
    table.desk.is_of(Some("main".to_string()));
    table.desk.is_elsewhere(thrown(&["main", "main 2"]));
    table.settles();
    table.clicks(table.place("mapping").center());
    table.settles();
    table.clicks(table.place("main 2").center());
    let seen = |table: &Table, name: &str| {
        let of = table.desk.mapper().thrown();
        table.desk.throws(&Beam::read(name)).is(of)
    };
    assert!(seen(&table, "main 2") && !seen(&table, "main"));
    table.desk.is_elsewhere(thrown(&["main 2"]));
    assert!(seen(&table, "main 2"));
    table.desk.is_elsewhere(thrown(&["main"]));
    assert!(seen(&table, "main") && !seen(&table, "main 2"));
}

/// The desk shows the picture of any output of a `Venue`, and the mapping that belongs to it.
#[test]
fn the_desk_turns_to_an_output() {
    let mut table = Table::new(VENUE);
    assert_eq!(table.desk.outputs(), ["links", "rechts"]);
    table.desk.is_of(Some("links".to_string()));
    table.settles();
    assert_eq!(table.desk.turned_to(), None);
    table.clicks(table.place("rechts").center());
    assert_eq!(table.desk.turned_to(), Some("rechts"));
    assert_eq!(table.desk.output(), Some("rechts"));
    // What the program gives first changes nothing of that, and a version without this output shows what it gives.
    table.desk.is_of(Some("links".to_string()));
    assert_eq!(table.desk.output(), Some("rechts"));
    table.is_told(swapped(PROGRAM));
    assert_eq!(table.desk.turned_to(), None);
    table.desk.is_of(Some("main".to_string()));
    assert_eq!(table.desk.output(), Some("main"));
    // A program with one output has nothing to choose.
    table.settles();
    assert!(!table.shows("links"));
}

const EVENING: &str = "\
(Control w :default 0.0 :range [0 4])
(Cues Evening (Cue 1 \"Doors\" :set {w 1.0}) (Cue 2 \"Storm\" :set {w 2.0} :fade 8.0) (Cue 3 :set {w 0.0}))
(control w)";

impl Table {
    /// The program has given a tick, behind which its list stands so.
    fn stands(&mut self, cue: Option<&str>, next: Option<&str>, is_dark: bool) {
        let cues = vec![OnCue {
            list: "Evening".to_string(),
            cue: cue.map(str::to_string),
            next: next.map(str::to_string),
            on_its_way: cue.map(|_| [2.0, 8.0]),
        }];
        self.number += 1;
        self.desk.takes(&Latest {
            number: self.number,
            shown: Shown {
                value: None,
                effects: Vec::new(),
                picture: None,
                no_picture: None,
                given: None,
                is_dark,
            },
            picture: None,
            sees: Some(Format {
                size: [8, 4],
                fit: Fit::Contain,
            }),
            late: 0,
            seen: Arc::new(Seen {
                cues,
                ..Seen::default()
            }),
            version: 1,
        });
        self.settles();
    }

    /// The program takes the line of the button for `Panic` behind the last tick.
    fn takes_the_panic(&mut self) {
        self.is_told(Told::Took {
            at: 0,
            after: self.number,
            line: "(Panic)".to_string(),
        });
    }

    /// What a finger on the screen does, as the window hears it: it is a mouse, too.
    fn touches(&mut self, at: Pos2, seconds: f64) -> Vec<Asked> {
        let touch = |phase| Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(1),
            phase,
            pos: at,
            force: None,
        };
        let begins = touch(egui::TouchPhase::Start);
        let mut asked = self.frame(vec![begins, Event::PointerMoved(at), button(at, true)]);
        for _ in 0..(seconds * 60.0) as usize {
            asked.extend(self.frame(Vec::new()));
        }
        let ends = touch(egui::TouchPhase::End);
        asked.extend(self.frame(vec![ends, button(at, false), Event::PointerGone]));
        self.settles();
        asked
    }

    /// Holds what is there for so many seconds; a frame takes a sixtieth.
    fn holds(&mut self, at: Pos2, seconds: f64) -> Vec<Asked> {
        let mut asked = self.frame(vec![Event::PointerMoved(at)]);
        asked.extend(self.frame(vec![button(at, true)]));
        for _ in 0..(seconds * 60.0) as usize {
            asked.extend(self.frame(Vec::new()));
        }
        asked.extend(self.frame(vec![button(at, false)]));
        self.settles();
        asked
    }

    /// The desk in the view for the show.
    fn of_a_show(program: &str) -> Table {
        let mut table = Table::new(program);
        table.clicks(table.place(TO_THE_SHOW).center());
        table.settles();
        assert!(table.desk.is_locked());
        table
    }
}

/// The desk says which cue is active and which one the next `Go` brings, and the button for that asks for it once, as
/// soon as it is pressed (CUE-15). Behind the last one it asks for nothing (CUE-17).
#[test]
fn one_goes_from_cue_to_cue() {
    let mut table = Table::of_a_show(EVENING);
    table.stands(None, Some("1"), false);
    assert!(table.shows("GO   1  Doors") && !table.shows("now"));
    table.stands(Some("1"), Some("2"), false);
    assert!(table.shows("now  2.0 of 8.0 s") && table.shows("next  8.0 s"));
    let at = table.place("GO   2  Storm").center();
    table.frame(vec![Event::PointerMoved(at)]);
    assert_eq!(
        lines(&table.frame(vec![button(at, true)])),
        ["(Go Evening)"]
    );
    assert_eq!(table.frame(Vec::new()), []);
    assert_eq!(table.frame(vec![button(at, false)]), []);
    // Where a frame takes long it goes down and comes up in one.
    let both = vec![button(at, true), button(at, false)];
    assert_eq!(lines(&table.frame(both)), ["(Go Evening)"]);
    table.stands(Some("3"), None, false);
    assert_eq!(
        table.clicks(table.place(&format!("GO   {END}")).center()),
        []
    );
    // A cue that is not in the text any more is named all the same (CUE-54).
    table.stands(Some("7"), Some("2"), false);
    assert!(table.shows("cue 7") && table.shows("GO   2  Storm"));
}

/// A click on a cue asks for nothing yet: only the button that comes with it goes there (CUE-16).
#[test]
fn a_cue_is_reached_in_two_steps() {
    let mut table = Table::of_a_show(EVENING);
    table.stands(None, Some("1"), false);
    let row = table.place("2  Storm").center();
    assert_eq!(table.clicks(row), []);
    table.settles();
    let goes = table.place("go to 2  Storm now").center();
    assert_eq!(lines(&table.clicks(goes)), ["(Go Evening :cue 2)"]);
    table.settles();
    assert!(!table.shows("go to"));
    // A second click on it takes the button away.
    table.clicks(row);
    table.settles();
    assert!(table.shows("go to 2  Storm now"));
    table.clicks(row);
    table.settles();
    assert!(!table.shows("go to"));
}

/// `Panic` goes on with one press, and who presses twice in a hurry does not end it (CUE-46, CUE-48). It ends only where
/// one holds the button.
#[test]
fn panic_goes_on_at_once_and_ends_on_purpose() {
    let mut table = Table::of_a_show(EVENING);
    table.stands(None, Some("1"), false);
    let at = table.place(PANIC).center();
    let mut asked = table.clicks(at);
    asked.extend(table.clicks(at));
    assert_eq!(lines(&asked), ["(Panic)"]);
    table.takes_the_panic();
    table.stands(None, Some("1"), true);
    assert!(table.shows(LIGHT) && !table.shows(PANIC) && !table.shows(DARK));
    let at = table.place(LIGHT).center();
    assert_eq!(table.clicks(at), []);
    assert_eq!(table.holds(at, 0.5 * HELD), []);
    assert_eq!(lines(&table.holds(at, 3.0 * HELD)), ["(Panic)"]);
    table.takes_the_panic();
    table.stands(None, Some("1"), false);
    assert_eq!(
        lines(&table.clicks(table.place(PANIC).center())),
        ["(Panic)"]
    );
    // Where nothing performs, nobody would hear it.
    table.desk.hears(News::Ended(None));
    table.settles();
    assert_eq!(table.clicks(table.place(PANIC).center()), []);
}

/// The two buttons lie in the same place, so a finger that stays down when one becomes the other presses only the first.
/// Whoever is back in the light can go into the dark again at once.
#[test]
fn a_finger_that_stays_down_presses_one_button() {
    let mut table = Table::of_a_show(EVENING);
    table.stands(None, Some("1"), false);
    let at = table.place(PANIC).center();
    let waits = |table: &mut Table| {
        let frames = (0..(3.0 * HELD * 60.0) as usize).flat_map(|_| table.frame(Vec::new()));
        frames.collect::<Vec<_>>()
    };
    table.frame(vec![Event::PointerMoved(at)]);
    assert_eq!(lines(&table.frame(vec![button(at, true)])), ["(Panic)"]);
    table.takes_the_panic();
    table.stands(None, Some("1"), true);
    assert_eq!(waits(&mut table), []);
    assert_eq!(table.frame(vec![button(at, false)]), []);
    table.frame(vec![button(at, true)]);
    assert_eq!(lines(&waits(&mut table)), ["(Panic)"]);
    table.takes_the_panic();
    table.stands(None, Some("1"), false);
    assert_eq!(waits(&mut table), []);
    assert_eq!(table.frame(vec![button(at, false)]), []);
    assert_eq!(lines(&table.frame(vec![button(at, true)])), ["(Panic)"]);
}

/// Where there are several lists, each says which one its button goes on in.
#[test]
fn each_list_has_its_own_button() {
    let program = format!("{EVENING}\n(Cues Light (Cue 1 \"Blue\" :set {{w 3.0}}))");
    let mut table = Table::of_a_show(&program);
    let at = table.place("GO Light").center();
    assert_eq!(lines(&table.clicks(at)), ["(Go Light)"]);
    let at = table.place("GO Evening").center();
    assert_eq!(lines(&table.clicks(at)), ["(Go Evening)"]);
}

/// In the view for the show there is nothing with which one changes the program, chooses another one or takes a picture
/// away, wherever one clicks. What one plays with is there.
#[test]
fn a_locked_desk_only_plays() {
    let program = format!("(Trigger flash)\n{EVENING}");
    let mut table = Table::of_a_show(&program);
    table.desk.is_elsewhere(Elsewhere {
        screens: vec!["Beamer".to_string()],
        projectors: vec![projected(1, Onto::Window, "main", 60)],
    });
    table.stands(None, Some("1"), false);
    assert!(table.desk.sheet().place().is_none() && table.desk.text().place().is_none());
    assert_eq!(table.desk.watches(), Over::Nothing);
    let names = ["flash", "w", "GO   1  Doors", PANIC, UNLOCK];
    assert!(
        names
            .iter()
            .all(|of| table.texts.iter().any(|text| text.0 == *of))
    );
    assert_eq!(table.pictures.len(), 1);
    let mut asked = Vec::new();
    for x in 0..32 {
        for y in 0..48 {
            let at = Pos2::new(40.0 * x as f32 + 7.0, 15.0 * y as f32 + 7.0);
            asked.extend(table.clicks(at));
        }
    }
    assert!(table.desk.is_locked());
    // It panics where one of them is no line.
    let lines = lines(&asked);
    for line in ["flash", "(Go Evening)", "(Panic)"] {
        assert!(lines.iter().any(|of| of == line), "{line}");
    }
}

/// Who wants to close the window, or to drop another program on it, is told that it is locked, and why the window still
/// closes when one wants it once more. The picture alone is left with the key that has brought it.
#[test]
fn a_locked_desk_says_what_it_does_not_do() {
    let mut table = Table::of_a_show(EVENING);
    assert!(!table.shows(LOCKED));
    assert!(!table.desk.allows("another program"));
    table.settles();
    assert!(table.shows("locked: another program"));
    // That is not what one has to do once more.
    let now = Instant::now();
    let later = |seconds| now + Duration::from_secs_f64(seconds);
    assert!(!table.desk.lets_go(now));
    table.settles();
    assert!(table.shows("Close it once more"));
    // A double click, or a key that is held, is no second wish.
    assert!(!table.desk.lets_go(later(0.2)) && !table.desk.lets_go(later(1.1)));
    assert!(table.desk.lets_go(later(3.0)));
    // After a while it is as before.
    assert!(!table.desk.lets_go(later(10.0)));
    if let Some(before) = now.checked_sub(Duration::from_secs(7)) {
        table.desk.lets_go(before);
        table.settles();
        assert!(!table.shows(LOCKED));
    }
    table.types(ALONE);
    // Whoever sees the picture alone is not to see the desk.
    assert!(!table.desk.lets_go(later(20.0)) && table.desk.is_alone());
    table.types(Key::Escape);
    assert!(table.desk.is_alone());
    table.types(ALONE);
    assert!(!table.desk.is_alone());
    // A click does not unlock it.
    table.settles();
    let at = table.place(UNLOCK).center();
    table.clicks(at);
    assert!(table.desk.is_locked());
    table.holds(at, 2.0 * HELD);
    assert!(!table.desk.is_locked() && !table.shows(LOCKED));
    assert!(table.desk.sheet().place().is_some() && table.shows("programs"));
    assert!(table.desk.allows("another program") && table.desk.lets_go(now));
}

/// In a show and in an installation nobody works on the program, so the desk begins locked, and it says its mode.
#[test]
fn a_show_begins_locked() {
    for (word, mode) in Mode::WORDS {
        let mut table = Table::new(EVENING);
        table.desk.is_in(mode);
        table.settles();
        let is_played = matches!(mode, Mode::Show | Mode::Installation);
        assert_eq!(table.desk.is_locked(), is_played, "{word}");
        assert!(table.shows(word) && table.shows(UNLOCK) == is_played);
    }
}

/// The cues are an area of their own beside the Controls, which is there where the program has a list of them.
#[test]
fn the_cues_are_an_area() {
    let mut table = Table::new(EVENING);
    table.stands(None, Some("1"), false);
    assert!(!table.shows(PANIC));
    table.clicks(table.place("cues").center());
    table.settles();
    let line = lines(&table.clicks(table.place("GO   1  Doors").center()));
    assert_eq!(line, ["(Go Evening)"]);
    table.is_told(swapped(PROGRAM));
    assert!(!table.shows("cues"));
    table.is_told(swapped(EVENING));
    assert!(table.shows("cues") && table.shows(PANIC));
}

/// Below the view for the show stands what is broken or gone, and no hint nor what is as it should be.
#[test]
fn a_locked_desk_says_only_what_is_wrong() {
    let mut table = Table::new(EVENING);
    let device = |name: &str, state| Told::Device {
        name: name.to_string(),
        state,
    };
    table.is_told(device("lamps", State::Open("universe 1".to_string())));
    table.is_told(device("phone", State::Gone("no net".to_string())));
    assert!(table.shows("lamps: universe 1") && table.shows("phone is gone"));
    table.clicks(table.place(TO_THE_SHOW).center());
    table.settles();
    assert!(!table.shows("lamps") && table.shows("phone is gone"));
}

/// Who sees nothing happen presses again. As long as the first `(Panic)` was not taken and its tick not seen, there is no
/// second one, which would end it (CUE-48).
#[test]
fn a_slow_program_gets_one_panic() {
    let mut table = Table::of_a_show(EVENING);
    table.stands(None, Some("1"), false);
    let at = table.place(PANIC).center();
    assert_eq!(lines(&table.clicks(at)), ["(Panic)"]);
    for _ in 0..200 {
        table.frame(Vec::new());
    }
    assert!(table.shows(COMES));
    assert_eq!(table.clicks(at), []);
    table.stands(None, Some("1"), false);
    assert_eq!(table.clicks(at), []);
    table.takes_the_panic();
    assert_eq!(table.clicks(at), []);
    table.stands(None, Some("1"), true);
    assert!(table.shows(LIGHT) && !table.shows(COMES));
}

/// egui calls a finger that rests no press any more after a while, and holding goes on all the same.
#[test]
fn a_finger_unlocks_and_brings_the_light_back() {
    let mut table = Table::of_a_show(EVENING);
    table.stands(None, Some("1"), false);
    let at = table.place("GO   1  Doors").center();
    assert_eq!(lines(&table.touches(at, 3.0)), ["(Go Evening)"]);
    let at = table.place(PANIC).center();
    assert_eq!(lines(&table.touches(at, 3.0)), ["(Panic)"]);
    table.takes_the_panic();
    table.stands(None, Some("1"), true);
    let at = table.place(LIGHT).center();
    assert_eq!(table.touches(at, 0.5 * HELD), []);
    assert_eq!(lines(&table.touches(at, 3.0)), ["(Panic)"]);
    let at = table.place(UNLOCK).center();
    table.touches(at, 0.5 * HELD);
    assert!(table.desk.is_locked());
    table.touches(at, 3.0);
    assert!(!table.desk.is_locked());
}

/// A key that is held on the button goes on by one cue, and so does the other button of the mouse by none.
#[test]
fn a_key_that_is_held_goes_on_once() {
    let mut table = Table::of_a_show(EVENING);
    table.stands(None, Some("1"), false);
    let enter = Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let mut asked = Vec::new();
    for _ in 0..40 {
        table.types(Key::Tab);
        asked = (0..5)
            .flat_map(|_| table.frame(vec![enter.clone()]))
            .collect();
        table.types(Key::Enter);
        if asked.contains(&Asked::Line("(Go Evening)".to_string())) {
            break;
        }
    }
    assert_eq!(lines(&asked), ["(Go Evening)"]);
    let at = table.place("GO   1  Doors").center();
    let other = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Secondary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    table.frame(vec![Event::PointerMoved(at)]);
    assert_eq!(table.frame(vec![other(true)]), []);
    assert_eq!(table.frame(vec![other(false)]), []);
}

/// Whatever is said below, no button for the show moves, and an error leads nowhere while the text is not there.
#[test]
fn no_message_moves_a_button_away() {
    let mut table = Table::of_a_show(EVENING);
    table.stands(None, Some("1"), false);
    let names = ["GO   1  Doors", "2  Storm", PANIC];
    let before = names.map(|of| table.place(of));
    let areas = table.areas.text();
    table.is_told(Told::Refused {
        line: "(Go Evening)".to_string(),
        reason: "no reason".to_string(),
    });
    let error = |k: u32| Placed {
        code: UNKNOWN.to_string(),
        error: true,
        file: "show.fuga".to_string(),
        line: k,
    };
    table.is_told(Told::Findings((1..9).map(error).collect()));
    table.settles();
    assert_eq!(names.map(|of| table.place(of)), before);
    let at = table.place(UNLOCK).center();
    for up in 1..20 {
        table.clicks(Pos2::new(60.0, at.y - 15.0 * up as f32));
    }
    assert_eq!(table.areas.text(), areas);
    // Nor does the button that goes to a cue lie where another cue was.
    let third = table.place("3").center();
    table.clicks(table.place("2  Storm").center());
    table.settles();
    assert_eq!(table.place("3").center(), third);
}

/// However many lists there are, one gets to the button of each.
#[test]
fn many_lists_scroll() {
    let list = |k: usize| format!("(Cues L{k} (Cue 1 :set {{w 1.0}}))");
    let lists: Vec<String> = (0..20).map(list).collect();
    let program = format!(
        "(Control w :default 0.0)\n{}\n(control w)",
        lists.join("\n")
    );
    let mut table = Table::of_a_show(&program);
    let first = table.place("GO L0").center();
    assert!(table.shows(PANIC));
    table.frame(vec![Event::PointerMoved(first)]);
    let wheel = Event::MouseWheel {
        source: egui::MouseWheelSource::Wheel,
        unit: egui::MouseWheelUnit::Point,
        delta: Vec2::new(0.0, -5000.0),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
    };
    table.frame(vec![wheel]);
    for _ in 0..60 {
        table.frame(Vec::new());
    }
    table.settles();
    let last = table.place("GO L19").center();
    assert_eq!(lines(&table.clicks(last)), ["(Go L19)"]);
}
