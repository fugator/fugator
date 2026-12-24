//! The desk without a window: someone's mouse and keys go in, lines come out, and what the engine says about them
//! comes back. What a program gives is not stated here (AGENTS.md rule 30).

use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use fugator::Size;
use fugator::command::{LOSS, Told};
use fugator_window::desk::{ALONE, Asked, Desk};
use fugator_window::performer::News;

const PROGRAM: &str = "\
(Trigger flash)
(Control speed :default 1.0 :range [0 4])
(Control many :default 3 :range [1 9])
(Control on :default false)
(Control free :default 0.5)
(if (fired? flash) 0.0 (if (control on) (control speed) (+ (control free) (float (control many)))))";

/// A desk with a pointer and keys, and the texts it shows with the places where they stand.
struct Table {
    context: egui::Context,
    desk: Desk,
    texts: Vec<(String, Rect)>,
}

impl Table {
    fn new(program: &str) -> Table {
        let context = egui::Context::default();
        context.set_fonts(fugator_window::of_this_computer().unwrap());
        let mut desk = Desk::new("a.fuga".to_string(), Size::Unknown);
        desk.hears(News::Begins(program.to_string()));
        let mut table = Table {
            context,
            desk,
            texts: Vec::new(),
        };
        // Its first frames only find out how much place everything takes.
        for _ in 0..3 {
            table.frame(Vec::new());
        }
        table
    }

    fn frame(&mut self, events: Vec<Event>) -> Vec<Asked> {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 600.0))),
            events,
            ..RawInput::default()
        };
        let mut asked = Vec::new();
        let output = self
            .context
            .run_ui(input, |ui| asked.extend(self.desk.show(ui)));
        self.texts.clear();
        for of in &output.shapes {
            texts(&of.shape, &mut self.texts);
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

    fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|(of, _)| of.contains(text))
    }

    /// Presses at one place and lets go at another.
    fn drags(&mut self, from: Pos2, to: Pos2) -> Vec<Asked> {
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let mut asked = self.frame(vec![Event::PointerMoved(from)]);
        asked.extend(self.frame(vec![button(from, true)]));
        asked.extend(self.frame(vec![Event::PointerMoved(to)]));
        asked.extend(self.frame(vec![button(to, false)]));
        asked
    }

    fn clicks(&mut self, at: Pos2) -> Vec<Asked> {
        self.drags(at, at)
    }

    fn types(&mut self, key: Key) -> Vec<Asked> {
        let event = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![event(true), event(false)])
    }

    /// The place of the widget below the name of a Control, where its handle can be.
    fn below(&self, name: &str) -> Pos2 {
        self.place(name).left_bottom() + Vec2::new(8.0, 13.0)
    }

    fn is_told(&mut self, told: Told) {
        self.desk.hears(News::Told(told));
        self.frame(Vec::new());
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

fn lines(asked: &[Asked]) -> Vec<String> {
    let line = |of: &Asked| match of {
        Asked::Line(line) => line.clone(),
        Asked::Confirm | Asked::Programs => panic!("no line in {asked:?}"),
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
        text: text.replace("free :default 0.5", "free :default 0.25"),
        confirm: false,
    });
    assert!(table.shows("9") && table.shows("0.25"));
    // Where it begins anew, nothing has moved it.
    table.desk.hears(News::Begins(text));
    table.frame(Vec::new());
    assert!(!table.shows("9") && table.shows("4"));
}

/// Where something would get lost, the new version waits for a word, and the desk can give it.
#[test]
fn a_loss_waits_for_a_word() {
    let mut table = Table::new(PROGRAM);
    table.is_told(Told::Kept {
        reason: LOSS.to_string(),
        findings: Vec::new(),
    });
    // What comes in meanwhile does not take the question away.
    table.is_told(took("speed 1.0"));
    let button = table.place("take the new one all the same").center();
    assert_eq!(table.clicks(button), [Asked::Confirm]);
}

/// Where nothing performs, nobody would hear a line.
#[test]
fn nothing_is_asked_for_where_nothing_performs() {
    let mut table = Table::new(PROGRAM);
    table.is_told(Told::Stops("no reason".to_string()));
    table.desk.hears(News::Ended(None));
    table.frame(Vec::new());
    assert!(table.shows("no reason") && table.shows("begins anew"));
    assert_eq!(table.clicks(table.place("flash").center()), []);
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
}
