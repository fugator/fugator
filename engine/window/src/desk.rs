//! What stands in the window and what one does there: the picture, beside it the Controls and triggers, below what the
//! engine has to say (ADR-0155). It knows neither the window nor the GPU: it takes what was told, and gives what was
//! asked for.

use std::collections::VecDeque;

use egui::{Align, Color32, Key, Layout, Rect, RichText, Ui, Vec2};
use fugator::command::{LOSS, Placed, Shown, Told};
use fugator::movable::{Control, Movable};
use fugator::shown::shown_value;
use fugator::{Program, Size, Value};

use crate::paint::PICTURE;
use crate::performer::{Latest, News};

/// The key that makes the picture fill the screen, and brings everything back.
pub const ALONE: Key = Key::F11;

/// How wide the Controls are at first, in points.
const SIDE: f32 = 280.0;

/// What is asked for at the desk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// A line is to come in, as `fugator play` takes it on standard input.
    Line(String),
    /// The version that waits is to come, although something gets lost.
    Confirm,
    /// Another program is to be chosen.
    Programs,
}

/// The desk of a program.
pub struct Desk {
    /// What the program is called.
    name: String,
    size: Size,
    faders: Vec<Fader>,
    triggers: Vec<String>,
    /// The lines that came in and are not judged yet, in their order.
    sent: VecDeque<Sent>,
    findings: Vec<Placed>,
    trouble: Option<Trouble>,
    has_ended: bool,
    latest: Option<Seen>,
    /// Whether nothing is seen but the picture.
    is_alone: bool,
    rate: Rate,
}

/// The last tick, without its picture.
struct Seen {
    number: usize,
    late: usize,
    shown: Shown,
    /// How large its picture is, in texels.
    picture: Option<[u32; 2]>,
}

/// A line on its way.
struct Sent {
    line: String,
    /// Which fader it moves, and to what.
    moves: Option<(String, Stands)>,
}

/// What is wrong and still concerns the program that performs.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Trouble {
    Says(String),
    /// The new version waits for a word, as something would get lost.
    Loss,
}

/// A Control at the desk.
struct Fader {
    control: Control,
    stands: Stands,
    /// Where the engine last took it to; none where nothing has moved it, so that it stands on its `:default`.
    taken: Option<Stands>,
}

/// Where a fader stands.
#[derive(Clone, Debug, PartialEq)]
enum Stands {
    Float(f32),
    Int(i32),
    Bool(bool),
    /// What was typed, for every other type: an expression of Fuga.
    Typed(String),
}

impl Stands {
    /// Where it stands before anything has moved it (SRC-16).
    fn at_first(control: &Control) -> Stands {
        match control.default {
            Some(Value::Float(x)) => Stands::Float(x),
            Some(Value::Int(n)) => Stands::Int(n),
            Some(Value::Bool(b)) => Stands::Bool(b),
            _ => Stands::Typed(String::new()),
        }
    }

    /// As a line writes it.
    fn written(&self) -> String {
        match self {
            // `Display` never writes an exponent, and leaves out the point that makes it a Float (NUM-02).
            Stands::Float(x) => {
                let text = x.to_string();
                match text.contains('.') {
                    true => text,
                    false => text + ".0",
                }
            }
            Stands::Int(n) => n.to_string(),
            Stands::Bool(b) => b.to_string(),
            Stands::Typed(text) => text.trim().to_string(),
        }
    }
}

impl Fader {
    fn of(control: Control) -> Fader {
        Fader {
            stands: Stands::at_first(&control),
            taken: None,
            control,
        }
    }

    /// Shows the fader, and gives the line where someone moves it.
    fn show(&mut self, ui: &mut Ui) -> Option<Sent> {
        ui.label(&self.control.name);
        // The number beside a slider needs its place.
        ui.spacing_mut().slider_width = (ui.available_width() - 70.0).max(40.0);
        let range = self.control.range.as_ref();
        let is_moved = match &mut self.stands {
            Stands::Float(x) => match range {
                Some(&[Value::Float(lo), Value::Float(hi)]) => {
                    ui.add(egui::Slider::new(x, lo..=hi)).changed()
                }
                _ => {
                    // The larger it is, the larger the steps.
                    let speed = (0.01 * x.abs()).max(0.001);
                    let changed = ui.add(egui::DragValue::new(x).speed(speed)).changed();
                    changed && x.is_finite()
                }
            },
            Stands::Int(n) => match range {
                Some(&[Value::Int(lo), Value::Int(hi)]) => {
                    ui.add(egui::Slider::new(n, lo..=hi)).changed()
                }
                _ => ui.add(egui::DragValue::new(n).speed(0.1)).changed(),
            },
            Stands::Bool(b) => ui.checkbox(b, "").changed(),
            Stands::Typed(text) => {
                let default = self.control.default.as_ref().map(shown_value);
                let field = egui::TextEdit::singleline(text)
                    .hint_text(default.unwrap_or_else(|| "a value, then Enter".to_string()))
                    .desired_width(f32::INFINITY);
                let left = ui.add(field).lost_focus();
                left && ui.input(|of| of.key_pressed(Key::Enter)) && !text.trim().is_empty()
            }
        };
        is_moved.then(|| Sent {
            line: format!("{} {}", self.control.name, self.stands.written()),
            moves: Some((self.control.name.clone(), self.stands.clone())),
        })
    }
}

impl Desk {
    /// The desk of a program that is called so, before anything was told of it. Its picture has this size.
    pub fn new(name: String, size: Size) -> Desk {
        Desk {
            name,
            size,
            faders: Vec::new(),
            triggers: Vec::new(),
            sent: VecDeque::new(),
            findings: Vec::new(),
            trouble: None,
            has_ended: false,
            latest: None,
            is_alone: false,
            rate: Rate::default(),
        }
    }

    /// What the program is called.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether nothing is to be seen but the picture, on the whole screen (ADR-0155 sentence 2).
    pub fn is_alone(&self) -> bool {
        self.is_alone
    }

    /// Shows this problem until something better is to be told.
    pub fn trouble(&mut self, problem: String) {
        self.trouble = Some(Trouble::Says(problem));
    }

    /// Takes a tick. What its picture shows is not its concern, only how large it is.
    pub fn takes(&mut self, latest: &Latest) {
        self.latest = Some(Seen {
            number: latest.number,
            late: latest.late,
            shown: latest.shown.clone(),
            picture: latest.picture.as_ref().map(|of| of.size().into()),
        });
    }

    /// Hears what the performance tells.
    pub fn hears(&mut self, news: News) {
        match news {
            News::Begins(text) => {
                self.faders.clear();
                self.sent.clear();
                self.findings.clear();
                (self.trouble, self.has_ended) = (None, false);
                self.has(&text);
            }
            News::Ended(problem) => {
                self.has_ended = true;
                if let Some(problem) = problem {
                    self.trouble(problem);
                }
            }
            News::Told(told) => self.is_told(told),
        }
    }

    fn is_told(&mut self, told: Told) {
        match told {
            Told::Findings(findings) => self.findings = findings,
            Told::Took { .. } => {
                if let Some((name, stands)) = self.sent.pop_front().and_then(|of| of.moves)
                    && let Some(fader) = self.fader(&name)
                {
                    fader.taken = Some(stands);
                }
                if self.trouble != Some(Trouble::Loss) {
                    self.trouble = None;
                }
            }
            Told::Refused { line, reason } => {
                self.trouble(format!("refused  {line}: {reason}"));
                // The word that a loss is confirmed is no line of the desk.
                if self.sent.front().is_none_or(|of| of.line != line) {
                    return;
                }
                if let Some((name, stands)) = self.sent.pop_front().and_then(|of| of.moves)
                    && let Some(fader) = self.fader(&name)
                    && fader.stands == stands
                    && !matches!(stands, Stands::Typed(_))
                {
                    // It stands where it stood. What was typed stays, so that it can be mended.
                    let before = fader.taken.clone();
                    fader.stands = before.unwrap_or_else(|| Stands::at_first(&fader.control));
                }
            }
            Told::Swapped { findings, text, .. } => {
                (self.findings, self.trouble) = (findings, None);
                self.has(&text);
            }
            Told::Kept { reason, findings } => {
                self.findings = findings;
                self.trouble = Some(match reason == LOSS {
                    true => Trouble::Loss,
                    false => Trouble::Says(format!("the program before plays on: {reason}")),
                });
            }
            Told::Stops(reason) => self.trouble(format!("the engine stops: {reason}")),
            // The ticks come another way.
            Told::Tick { .. } => {}
        }
    }

    fn fader(&mut self, name: &str) -> Option<&mut Fader> {
        self.faders.iter_mut().find(|of| of.control.name == name)
    }

    /// The program has this text from now on. A fader that something has moved stands where it stood, if a Control
    /// of its name is still there (SRC-16, ZS-26).
    fn has(&mut self, text: &str) {
        let program = Program {
            text,
            size: self.size,
        };
        let movable = Movable::of(&program).unwrap_or_default();
        let mut before = std::mem::take(&mut self.faders);
        let faders = movable.controls.into_iter().map(|control| {
            let stood = before.iter().position(|of| of.control.name == control.name);
            let mut fader = Fader::of(control);
            if let Some(stood) = stood.map(|k| before.swap_remove(k))
                && stood.taken.is_some()
            {
                (fader.stands, fader.taken) = (stood.stands, stood.taken);
            }
            fader
        });
        self.faders = faders.collect();
        self.triggers = movable.triggers;
    }

    /// Shows the desk, and gives what is asked for at it.
    pub fn show(&mut self, ui: &mut Ui) -> Vec<Asked> {
        let is_pressed = |key| ui.input_mut(|of| of.consume_key(egui::Modifiers::NONE, key));
        if is_pressed(ALONE) || (self.is_alone && is_pressed(Key::Escape)) {
            self.is_alone = !self.is_alone;
        }
        let mut asked = Vec::new();
        if !self.is_alone {
            egui::Panel::bottom("says").show(ui, |ui| self.says(ui, &mut asked));
            if !(self.faders.is_empty() && self.triggers.is_empty()) {
                let side = egui::Panel::right("moves").default_size(SIDE);
                side.show(ui, |ui| {
                    let all = egui::ScrollArea::vertical().auto_shrink(false);
                    all.show(ui, |ui| self.moves(ui, &mut asked));
                });
            }
        }
        let black = egui::Frame::new().fill(Color32::BLACK);
        let central = egui::CentralPanel::default().frame(black);
        central.show(ui, |ui| self.sees(ui));
        asked
    }

    /// The picture, as large as it fits, or the value of a program that has none.
    fn sees(&mut self, ui: &mut Ui) {
        let place = ui.available_rect_before_wrap();
        let Some(latest) = &self.latest else {
            return;
        };
        if let Some(size) = latest.picture {
            let place = fitted(size, place, ui.pixels_per_point());
            let whole = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(PICTURE, place, whole, Color32::WHITE);
        } else if let Some(value) = &latest.shown.value {
            let value = RichText::new(value).monospace().size(24.0);
            ui.centered_and_justified(|ui| ui.label(value));
        }
    }

    fn moves(&mut self, ui: &mut Ui, asked: &mut Vec<Asked>) {
        ui.add_space(6.0);
        let triggers = self.triggers.iter();
        let mut lines = Vec::new();
        ui.horizontal_wrapped(|ui| {
            for name in triggers {
                if ui.button(name).clicked() {
                    lines.push(Sent {
                        line: name.clone(),
                        moves: None,
                    });
                }
            }
        });
        for fader in &mut self.faders {
            ui.add_space(6.0);
            lines.extend(
                ui.push_id(fader.control.name.clone(), |ui| fader.show(ui))
                    .inner,
            );
        }
        // Where nothing performs, nobody would judge a line.
        if self.has_ended {
            return;
        }
        asked.extend(lines.iter().map(|of| Asked::Line(of.line.clone())));
        self.sent.extend(lines);
    }

    /// What the engine has to say: what is wrong, and how the performance goes.
    fn says(&mut self, ui: &mut Ui, asked: &mut Vec<Asked>) {
        ui.add_space(4.0);
        for of in &self.findings {
            let colour = match of.error {
                true => ui.visuals().error_fg_color,
                false => ui.visuals().warn_fg_color,
            };
            ui.colored_label(colour, format!("{}  {} line {}", of.code, of.file, of.line));
        }
        match &self.trouble {
            Some(Trouble::Says(problem)) => {
                ui.colored_label(ui.visuals().error_fg_color, problem);
            }
            Some(Trouble::Loss) => {
                ui.horizontal_wrapped(|ui| {
                    let says = format!("the program before plays on: {LOSS}");
                    ui.colored_label(ui.visuals().warn_fg_color, says);
                    if ui.button("take the new one all the same").clicked() {
                        asked.push(Asked::Confirm);
                    }
                });
            }
            None => {}
        }
        if self.has_ended {
            ui.label("It has ended. When its file is saved, it begins anew.");
        }
        if let Some(latest) = &self.latest {
            for (value, target) in &latest.shown.effects {
                ui.monospace(format!("{value} -> {target}"));
            }
        }
        let now = ui.input(|of| of.time);
        let per_second = self.rate.at(now, self.latest.as_ref().map(|of| of.number));
        ui.horizontal(|ui| {
            ui.strong(&self.name);
            if let Some(latest) = &self.latest {
                ui.weak(format!(
                    "tick {}   {per_second} pictures a second   {} late",
                    latest.number, latest.late
                ));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("programs").clicked() {
                    asked.push(Asked::Programs);
                }
                ui.weak(format!("{}: only the picture", ALONE.name()));
            });
        });
        ui.add_space(2.0);
    }
}

/// How many ticks of the program were shown within the last second.
#[derive(Default)]
struct Rate {
    /// The number of the last tick that was shown, and when each one was, in seconds.
    last: Option<usize>,
    shown: VecDeque<f64>,
}

impl Rate {
    fn at(&mut self, now: f64, tick: Option<usize>) -> usize {
        if tick.is_some() && tick != self.last {
            self.last = tick;
            self.shown.push_back(now);
        }
        while self.shown.pop_front_if(|at| *at <= now - 1.0).is_some() {}
        self.shown.len()
    }
}

/// The largest place in the middle of this one that has the sides of a picture in their proportion, on whole pixels.
fn fitted(size: [u32; 2], place: Rect, pixels_per_point: f32) -> Rect {
    let size = Vec2::from(size.map(|side| side as f32));
    let scale = (place.width() / size.x).min(place.height() / size.y);
    let whole = |of: f32| (of * pixels_per_point).round() / pixels_per_point;
    let sides = egui::vec2(whole(size.x * scale), whole(size.y * scale));
    let from = place.min + ((place.size() - sides) / 2.0).max(Vec2::ZERO);
    Rect::from_min_size(egui::pos2(whole(from.x), whole(from.y)), sides)
}
