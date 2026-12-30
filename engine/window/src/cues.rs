//! The lists of cues of a program as one plays them (`99-cues`): which cue is active, which one the next `Go` brings, and
//! how far the active one has come, with a button for `Go`, a way to any other cue, and `Panic`. What it gives are lines
//! that a script knows (ADR-0091).

use egui::{Button, Color32, RichText, ScrollArea, Stroke, StrokeKind, Ui, Vec2};
use fugator::movable::{Cue, CueList};
use fugator::play::OnCue;

use crate::press::{Hold, at_once};

/// The line for `Panic`, and for its end.
const LINE: &str = "(Panic)";

/// What stands on the button for `Panic`, and on the one that ends it.
pub const PANIC: &str = "PANIC";
pub const LIGHT: &str = "Panic is on. Hold for picture and sound";

/// What stands in the place of the button for `Go` where that does nothing.
pub const END: &str = "(the last cue is there)";

/// What stands on either as long as the program has not taken the last one.
pub const COMES: &str = "Panic is on its way to the program";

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
    asked: Asked,
    light: Hold,
}

/// Where the last `(Panic)` of the button is. As long as nobody can see what it did, no other one is sent: who sees
/// nothing happen presses again, and the second would end what the first has begun (CUE-48).
#[derive(Clone, Copy, Default)]
enum Asked {
    #[default]
    Nothing,
    Sent,
    /// The program has taken it behind the tick with this number, and the next one shows it.
    Taken(usize),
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

    /// The program has taken this line behind the tick with this number.
    pub(crate) fn took(&mut self, line: &str, after: usize) {
        if line == LINE && matches!(self.asked, Asked::Sent) {
            self.asked = Asked::Taken(after);
        }
    }

    /// The program does not take this line.
    pub(crate) fn refused(&mut self, line: &str) {
        if line == LINE {
            self.asked = Asked::Nothing;
        }
    }

    /// One sees the tick with this number.
    pub(crate) fn sees(&mut self, number: usize) {
        if matches!(self.asked, Asked::Taken(after) if number > after) {
            self.asked = Asked::Nothing;
        }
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
        // It stands below the cues and not among them, where another one would lie under the finger that has just clicked.
        if let Some((list, cue)) = self.opened_one() {
            egui::Panel::bottom("goes").show(ui, |ui| {
                ui.add_space(6.0);
                let goes = Button::new(format!("go to {} now", called(cue)));
                let goes = goes.min_size(Vec2::new(0.0, ROW)).truncate();
                if ui.add_enabled(!runs.has_ended, goes).clicked() {
                    lines.push(format!("(Go {} :cue {})", list.name, cue.key));
                }
                ui.add_space(6.0);
            });
        }
        egui::CentralPanel::default().show(ui, |ui| {
            if self.lists.is_empty() {
                ui.weak("The program has no list of cues.");
                return;
            }
            // However many there are, one gets to each of them, and to the cues.
            let most = 0.5 * ui.available_height();
            let buttons = ScrollArea::vertical().id_salt("lists").max_height(most);
            buttons.show(ui, |ui| {
                for list in &self.lists {
                    let stands = self.stands.iter().find(|of| of.list == list.name);
                    let go = match self.lists.len() {
                        1 => "GO".to_string(),
                        _ => format!("GO {}", list.name),
                    };
                    let is_pressed =
                        ui.push_id(&list.name, |ui| goes_on(&go, list, stands, runs, ui));
                    lines.extend(is_pressed.inner.then(|| line(&list.name)));
                }
            });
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
                        let id = (&list.name, &cue.key);
                        ui.push_id(id, |ui| of.show(&mut self.opened, ui));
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
        if runs.has_ended {
            self.asked = Asked::Nothing;
        }
        let is_on_its_way = !matches!(self.asked, Asked::Nothing);
        let says = |says| if is_on_its_way { COMES } else { says };
        let is_pressed = ui.add_enabled_ui(!runs.has_ended, |ui| match runs.is_dark {
            true => self.light.show(button(says(LIGHT)), ui),
            false => at_once(button(says(PANIC)).fill(RED), ui),
        });
        if !is_pressed.inner || is_on_its_way {
            return None;
        }
        self.asked = Asked::Sent;
        Some(LINE.to_string())
    }

    /// The list and the cue that one has clicked on.
    fn opened_one(&self) -> Option<(&CueList, &Cue)> {
        let (list, key) = self.opened.as_ref()?;
        let list = self.lists.iter().find(|of| of.name == *list)?;
        Some((list, list.cues.iter().find(|of| of.key == *key)?))
    }
}

/// The line that goes on in this list (CUE-15).
fn line(list: &str) -> String {
    format!("(Go {list})")
}

/// Shows which cue the next `Go` brings, on the button for that behind the word `go`, and says whether it was pressed.
fn goes_on(go: &str, list: &CueList, stands: Option<&OnCue>, runs: Runs, ui: &mut Ui) -> bool {
    let named = |key: &String| list.cues.iter().find(|of| of.key == *key);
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
    let is_pressed = ui.add_enabled_ui(is_there, |ui| at_once(button, ui));
    let active = stands.and_then(|of| of.cue.as_ref());
    if let Some(gone) = active.filter(|of| named(of).is_none()) {
        // CUE-54.
        ui.weak(format!("cue {gone} is active and not in the text any more"));
    }
    is_pressed.inner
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
    /// A click on it does nothing yet but bring the button that goes there: so no wrong grip does.
    fn show(&self, opened: &mut Option<(String, String)>, ui: &mut Ui) {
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
        let this = Some((list.clone(), key.clone()));
        if *opened == this {
            let edge = Stroke::new(2.0, WAY);
            ui.painter()
                .rect_stroke(row.rect, 2.0, edge, StrokeKind::Inside);
        }
        if row.clicked() {
            *opened = if *opened == this { None } else { this };
        }
    }
}
