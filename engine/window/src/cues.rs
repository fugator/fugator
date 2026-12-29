//! The lists of cues of a program as one plays them (`99-cues`): which cue is active, which one the next `Go` brings, and
//! how far the active one has come, with a button for `Go`, a way to any other cue, and `Panic`. What it gives are lines
//! that a script knows (ADR-0091).

use egui::{Button, Color32, RichText, ScrollArea, Ui, Vec2};
use fugator::movable::{Cue, CueList};
use fugator::play::OnCue;

use crate::press::{Hold, at_once};

/// What stands on the button for `Panic`, and on the one that ends it.
pub const PANIC: &str = "PANIC";
pub const LIGHT: &str = "Panic is on. Hold for picture and sound";

/// What stands in the place of the button for `Go` where that does nothing.
pub const END: &str = "(the last cue is there)";

/// How long `Panic` is not taken a second time, in seconds: who is in a hurry presses twice, and the second time would
/// end it (CUE-48).
const CALM: f64 = 1.0;

/// How high the buttons are with which one plays, and a cue in its list.
const BIG: f32 = 48.0;
const ROW: f32 = 26.0;

/// The colour of the button for `Panic`, and that of the one for `Go`.
const RED: Color32 = Color32::from_rgb(170, 30, 30);
const GREEN: Color32 = Color32::from_rgb(25, 105, 55);

/// The colour of the bar that says how far a cue has come.
const WAY: Color32 = Color32::from_rgb(240, 240, 240);

#[derive(Default)]
pub(crate) struct Cues {
    lists: Vec<CueList>,
    /// How each of them stands, as far as the program has said it.
    stands: Vec<OnCue>,
    /// The list and the cue that one has clicked on.
    opened: Option<(String, String)>,
    /// Whether what is active has become another one, so that it comes into sight.
    is_new: bool,
    /// When `Panic` was pressed last.
    pressed: Option<f64>,
    light: Hold,
}

/// How it is with the program that performs.
#[derive(Clone, Copy)]
pub(crate) struct Runs {
    /// Whether `Panic` is on.
    pub is_dark: bool,
    /// Whether nothing performs, so that nobody hears a line.
    pub has_ended: bool,
}

impl Cues {
    /// A program begins, and none of its cues is active yet (CUE-14).
    pub(crate) fn begins(&mut self) {
        *self = Cues::default();
    }

    /// The program that performs has these lists from now on.
    pub(crate) fn has(&mut self, lists: Vec<CueList>) {
        let is_there = |(list, cue): &(String, String)| {
            let list = lists.iter().find(|of| of.name == *list);
            list.is_some_and(|of| of.cues.iter().any(|of| of.key == *cue))
        };
        self.opened.take_if(|of| !is_there(of));
        self.lists = lists;
    }

    /// They stand so behind the last tick.
    pub(crate) fn stand(&mut self, stands: &[OnCue]) {
        let active = |of: &OnCue| (of.list.clone(), of.cue.clone(), of.next.clone());
        self.is_new |= !stands.iter().map(active).eq(self.stands.iter().map(active));
        self.stands = stands.to_vec();
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.lists.is_empty()
    }

    /// The lines that go on in each list.
    pub(crate) fn lines(&self) -> impl Iterator<Item = String> {
        self.lists.iter().map(|of| line(&of.name))
    }

    /// Shows them, and gives the lines that one has asked for: above how one goes on in each list, below `Panic`, and
    /// between the two the cues, however many they are.
    pub(crate) fn show(&mut self, runs: Runs, ui: &mut Ui) -> Vec<String> {
        let mut lines = Vec::new();
        egui::Panel::bottom("panic")
            .resizable(false)
            .show(ui, |ui| {
                ui.add_space(6.0);
                lines.extend(self.panics(runs, ui));
                ui.add_space(6.0);
            });
        egui::CentralPanel::default().show(ui, |ui| {
            if self.lists.is_empty() {
                ui.weak("The program has no list of cues.");
                return;
            }
            for list in &self.lists {
                let stands = self.stands.iter().find(|of| of.list == list.name);
                let go = match self.lists.len() {
                    1 => "GO".to_string(),
                    _ => format!("GO {}", list.name),
                };
                let is_pressed = ui.push_id(&list.name, |ui| goes_on(&go, list, stands, runs, ui));
                lines.extend(is_pressed.inner.then(|| line(&list.name)));
            }
            ui.separator();
            let all = ScrollArea::vertical().auto_shrink(false);
            all.show(ui, |ui| {
                for list in &self.lists {
                    let stands = self.stands.iter().find(|of| of.list == list.name);
                    if self.lists.len() > 1 {
                        ui.add_space(4.0);
                        ui.strong(&list.name);
                    }
                    for cue in &list.cues {
                        let of = Row {
                            list,
                            cue,
                            stands,
                            is_new: self.is_new,
                        };
                        let row = ui.push_id((&list.name, &cue.key), |ui| {
                            of.show(&mut self.opened, runs, ui)
                        });
                        lines.extend(row.inner);
                    }
                }
            });
            self.is_new = false;
        });
        if !lines.is_empty() {
            self.opened = None;
        }
        lines
    }

    /// The button for `Panic`, or the one that ends it. That one has to be held, as the public sees at once what it does.
    fn panics(&mut self, runs: Runs, ui: &mut Ui) -> Option<String> {
        let size = Vec2::new(ui.available_width(), BIG);
        let button = |says: &str| {
            let says = RichText::new(says).strong().color(Color32::WHITE);
            Button::new(says.size(16.0)).min_size(size)
        };
        let is_pressed = ui.add_enabled_ui(!runs.has_ended, |ui| match runs.is_dark {
            true => {
                // Once it is on, nobody presses it in a hurry any more; the next time it goes on at once again.
                self.pressed = None;
                self.light.show(button(LIGHT), ui)
            }
            false => {
                let now = ui.input(|of| of.time);
                let is_calm = self.pressed.is_none_or(|at| now - at >= CALM);
                let is_pressed = at_once(button(PANIC).fill(RED), ui) && is_calm;
                self.pressed = is_pressed.then_some(now).or(self.pressed);
                is_pressed
            }
        });
        is_pressed.inner.then(|| "(Panic)".to_string())
    }
}

/// The line that goes on in this list (CUE-15).
fn line(list: &str) -> String {
    format!("(Go {list})")
}

/// Shows which cue the next `Go` brings, on the button for that behind the word `go`, and says whether it was pressed.
fn goes_on(go: &str, list: &CueList, stands: Option<&OnCue>, runs: Runs, ui: &mut Ui) -> bool {
    let named = |key: &String| list.cues.iter().find(|of| of.key == *key);
    if let Some(gone) = stands
        .and_then(|of| of.cue.as_ref())
        .filter(|of| named(of).is_none())
    {
        // CUE-54.
        ui.weak(format!("cue {gone} is active and not in the text any more"));
    }
    let next = stands.and_then(|of| of.next.as_ref()).and_then(named);
    let is_over = stands.is_some_and(|of| of.next.is_none());
    let says = match next {
        Some(next) => format!("{go}   {}", called(next)),
        None if is_over => format!("{go}   {END}"),
        None => go.to_string(),
    };
    let says = RichText::new(says).size(20.0).strong();
    let mut button = Button::new(says.color(Color32::WHITE))
        .min_size(Vec2::new(ui.available_width(), BIG))
        .truncate();
    if !is_over {
        button = button.fill(GREEN);
    }
    let is_there = !is_over && !runs.has_ended;
    ui.add_enabled_ui(is_there, |ui| at_once(button, ui)).inner
}

/// How a cue is called, and what it is.
fn called(cue: &Cue) -> String {
    match cue.title.as_ref().or(cue.recall.as_ref()) {
        Some(title) => format!("{}  {title}", cue.key),
        None => cue.key.clone(),
    }
}

/// A cue in its list.
struct Row<'c> {
    list: &'c CueList,
    cue: &'c Cue,
    stands: Option<&'c OnCue>,
    /// Whether it is to come into sight if it is the active one.
    is_new: bool,
}

impl Row<'_> {
    /// A click on it does nothing yet but show the button that goes there: so no wrong grip does.
    fn show(
        &self,
        opened: &mut Option<(String, String)>,
        runs: Runs,
        ui: &mut Ui,
    ) -> Option<String> {
        let (list, key) = (&self.list.name, &self.cue.key);
        let is_it = |of: Option<&String>| of == Some(key);
        let is_active = is_it(self.stands.and_then(|of| of.cue.as_ref()));
        let is_next = is_it(self.stands.and_then(|of| of.next.as_ref()));
        let on_its_way = self.stands.and_then(|of| of.on_its_way);
        let on_its_way = on_its_way.filter(|_| is_active);
        let lasts = self.cue.fade.map(|of| format!("{of:.1} s"));
        // In words, not only in a colour.
        let says = match (is_active, is_next) {
            (true, _) => match on_its_way {
                Some([is_over, lasts]) => format!("now  {is_over:.1} of {lasts:.1} s"),
                None => "now".to_string(),
            },
            (false, true) => format!("next  {}", lasts.unwrap_or_default()),
            (false, false) => lasts.unwrap_or_default(),
        };
        let mut title = RichText::new(called(self.cue)).size(15.0);
        if is_active || is_next {
            title = title.strong();
        }
        let row = Button::selectable(is_active, title)
            .right_text(RichText::new(says).size(13.0))
            .min_size(Vec2::new(ui.available_width(), ROW))
            .truncate();
        let row = ui.add(row);
        if let Some([is_over, lasts]) = on_its_way {
            let mut way = row.rect;
            way.set_top(way.bottom() - 3.0);
            way.set_width(way.width() * (is_over / lasts).clamp(0.0, 1.0));
            ui.painter().rect_filled(way, 0.0, WAY);
        }
        if is_active && self.is_new {
            row.scroll_to_me(None);
        }
        let this = (list.clone(), key.clone());
        let is_open = opened.as_ref() == Some(&this);
        if row.clicked() {
            *opened = (!is_open).then_some(this);
        }
        if !is_open {
            return None;
        }
        let goes = Button::new(format!("go to {key} now")).min_size(Vec2::new(0.0, ROW));
        let is_pressed = ui.indent("goes", |ui| ui.add_enabled(!runs.has_ended, goes).clicked());
        is_pressed.inner.then(|| format!("(Go {list} :cue {key})"))
    }
}
