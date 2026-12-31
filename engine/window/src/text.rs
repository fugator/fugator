//! The text of the program, as an area of the window. One types in it as in any editor. What one types performs once one
//! sends it: it is written into its file, and goes on from there like what any other editor writes. A gesture in the graph
//! is seen here at once, and so is the node on which one clicks there. Below the word that one types stand those that begin
//! like it, and a line above the text finds and replaces.

mod find;
mod lines;
mod list;
mod naming;
mod page;
mod together;
mod ways;

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};
use egui::{
    Align, Align2, Color32, Context, Event, EventFilter, FontId, Frame, Galley, Id, ImeEvent, Key,
    KeyboardShortcut, Margin, Modifiers, Pos2, Rect, RichText, Stroke, StrokeKind, TextBuffer,
    TextEdit, TextStyle, Ui, Vec2,
};
use fugator::command::{At, Placed};
use fugator::files::{Rewritten, put_all_back};
use fugator::graph::offers::words::Words;
use fugator::lexed::{Sort, is_a_name, partner, pieces};
use fugator::project::Project;

use crate::texts::in_a_line;
pub use find::{ALL, BEFORE, BY, EVERYWHERE, FINDS, FINDS_ALL, NEXT, ONE, SOUGHT, WHOLE};
pub use lines::{Other, others};
pub use list::ASKS;
pub use naming::{GIVES, GONE, NEW_NAME, RENAME, RENAMES};
pub use page::{BOTH, TORN, is_the_same};
pub use together::ALONE;
pub use ways::{BACK, DEFINES, RETURNS, TO_IT};
/// What the window says when it is to close with something in it that is not sent, behind the names of the files.
pub const UNSENT: &str = "What is typed here is not sent. Close the window once more to let it go.";
use find::{Does, Find, One, Seen as Sought, Written};
use lines::{Counts, hunks, moved};
use list::{Heard, List, Picked};
use naming::{Named, Naming};
use page::Page;
use together::{Changed, Goes, Together};
use ways::{Step, Way, Ways};

/// What the area says of a word that it knows nothing about, behind that one.
pub const NOWHERE: &str = "no place that is seen from here gives this name.";

/// The buttons with which one says what counts in the same place, beside [`TORN`].
pub const TAKES: &str = "take the file there";
pub const KEEPS: &str = "keep what is typed there";

/// Send what is typed.
pub const SENDS: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter);
/// The same, as other editors have it.
const SAVES: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
/// Send what is typed in all files at once.
pub const SENDS_ALL: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Enter);
const SAVES_ALL: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S);
/// One step back or on again, as the field itself knows them.
const GOES_BACK: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
const GOES_ON: [KeyboardShortcut; 2] = [
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z),
    KeyboardShortcut::new(Modifiers::COMMAND, Key::Y),
];
/// The button that sends all.
pub const TOGETHER: &str = "send all";

/// How far a form stands behind the bracket in which it lies, when a line begins with it.
const WITHIN: usize = 2;

/// What the engine says about a line, and whether there is an error in it.
#[derive(Default)]
struct Note {
    codes: Vec<String>,
    /// Why the program before plays on.
    kept: Option<String>,
    is_error: bool,
}

/// The text that was seen last, in its colours.
struct Painted {
    job: LayoutJob,
    pieces: Vec<(Range<usize>, Sort)>,
    font: FontId,
    is_dark: bool,
}

/// The text of the program.
#[derive(Default)]
pub struct Text {
    /// Its files, that of the program first. Behind them stand those of one before in which something is typed and not sent.
    pages: Vec<Page>,
    /// How many of them are of this program.
    files: usize,
    /// The one that is seen.
    open: usize,
    /// The node that is chosen in the graph: its file as the program has it, and its place there.
    marked: Option<Marked>,
    /// Whether it still has to come into sight.
    goes_there: bool,
    /// The file and its line to which one wants to go, until the text is seen.
    asked: Option<(String, u32)>,
    /// Where one has just clicked, or what one has asked for, until the graph hears of it.
    points: Option<Marked>,
    /// Where one wants to go from the text, until it is shown again, and the ways that one has gone.
    way: Option<Way>,
    ways: Ways,
    /// The name that gets another one, and where one has asked for that, until the text is shown again.
    naming: Option<Naming>,
    names: Option<Step>,
    /// What one has changed in several files at once.
    together: Together,
    /// Why nothing was sent when one wanted that last.
    problem: Option<String>,
    field: Field,
    /// The program as it was heard of last.
    project: Option<Project>,
    /// What each file knows of words, and where that comes from while somebody still gathers it.
    words: BTreeMap<String, Words>,
    coming: Option<Receiver<BTreeMap<String, Words>>>,
    /// Where it stands; none where it is not seen.
    place: Option<Rect>,
}

/// The field in which one types, and what is there beside it.
#[derive(Default)]
struct Field {
    painted: Option<Painted>,
    list: Option<List>,
    find: Find,
    /// What is chosen in the text and has to come into sight.
    goes: Option<Range<usize>>,
    /// What is to be chosen in the text when one goes on there now.
    hand: Option<Range<usize>>,
    /// Where one has just clicked.
    clicked: Option<usize>,
    /// What there is to say about the word from which one wants to go, until one goes on.
    says: Option<String>,
}

/// What there is to say about the text of a file.
struct Said {
    notes: BTreeMap<usize, Note>,
    marked: Option<Range<usize>>,
    /// Whether that has to come into sight.
    goes_there: bool,
}

/// A piece of a file of the program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marked {
    pub file: String,
    /// The text of the file as the program has it.
    pub text: String,
    pub piece: Range<usize>,
}

impl Text {
    /// This is the program from now on. What is typed and not sent stays, whatever becomes of the program.
    pub fn has(&mut self, project: &Project) {
        let open = self.pages.get(self.open).map(|of| of.name.clone());
        let mut before = std::mem::take(&mut self.pages);
        for file in project.files() {
            let there = before.iter().position(|of| of.name == file.name);
            let page = there.map(|k| before.remove(k));
            self.pages.push(page.unwrap_or_else(|| Page::of(file)));
        }
        self.files = self.pages.len();
        self.pages.extend(before.into_iter().filter(Page::is_typed));
        let is_open = |of: &Page| Some(&of.name) == open.as_ref();
        let open = self.pages.iter().position(is_open);
        self.open = open.unwrap_or_default();
        let (out, coming) = channel();
        self.project = Some(project.clone());
        let project = project.clone();
        // What the library takes and gives is asked of the checker, the first time.
        std::thread::spawn(move || {
            let files = project.files().enumerate();
            let words = files.map(|(k, of)| (of.name.clone(), Words::of(&project, k)));
            let _ = out.send(words.collect());
        });
        self.coming = Some(coming);
    }

    /// What is typed and not sent, for the area of another program.
    pub fn unsent(mut self) -> Text {
        self.pages.retain(Page::is_typed);
        Text {
            // None of them is open then, so the program that comes is seen.
            open: self.pages.len(),
            pages: self.pages,
            ..Text::default()
        }
    }

    /// Whether the window can close. Where something is typed and not sent it says so first, and lets that go when one wants to
    /// close it once more.
    pub fn lets_go(&mut self) -> bool {
        let typed = self.pages.iter_mut().filter(|of| of.is_typed());
        // Each of them is told now, also behind the first one that was not.
        typed.fold(true, |all, of| {
            all & std::mem::replace(&mut of.is_told, true)
        })
    }

    /// What it says about that, until one types on or has sent it.
    pub fn warns(&self) -> Option<String> {
        let told = self.pages.iter().filter(|of| of.is_told && of.is_typed());
        let names: Vec<&str> = told.map(|of| title(&of.name)).collect();
        (!names.is_empty()).then(|| format!("{}: {UNSENT}", names.join(", ")))
    }

    /// This node is chosen in the graph, or none; one that somebody has just chosen comes into sight.
    pub fn marks(&mut self, marked: Option<Marked>, is_new: bool) {
        self.goes_there &= marked.is_some();
        self.marked = marked;
        let there = |of: &Marked| self.pages.iter().position(|page| page.name == of.file);
        if let Some(k) = self.marked.as_ref().filter(|_| is_new).and_then(there) {
            (self.open, self.goes_there) = (k, true);
        }
    }

    /// Goes to a line of a file, counted from 1, once the text is seen, as far as there is one then.
    pub fn goes_to(&mut self, file: &str, line: u32) {
        self.asked = Some((file.to_string(), line));
    }

    fn goes(&mut self) {
        let Some((file, line)) = self.asked.take() else {
            return;
        };
        let Some(k) = self.pages.iter().position(|of| of.name == file) else {
            return;
        };
        let page = &self.pages[k];
        let Some(line) = page.places().line(line) else {
            (self.open, self.goes_there) = (k, false);
            return;
        };
        let begin = page::begins(&page.text)[line];
        let text = page.text[begin..].lines().next().unwrap_or_default();
        self.goes_on_at(k, begin + text.len() - text.trim_start().len());
    }

    /// One goes on at this place of the file of this number, and the graph follows; to a node one goes no more.
    fn goes_on_at(&mut self, k: usize, at: usize) {
        (self.open, self.goes_there) = (k, false);
        self.field.goes = Some(at..at);
        self.field.hand = Some(at..at);
        self.points = Some(self.pages[k].marked(at));
    }

    /// Goes the way that one wants to go. Where no place in the program gives the name, the list says what the library knows
    /// of it.
    fn goes_the_way(&mut self, context: &Context) {
        let (way, project) = (self.way.take(), self.project.as_ref());
        let Some(way) = way else {
            return;
        };
        self.field.says = None;
        // The text can be another one than when one asked, as others change it, too.
        let from = match way {
            Way::Back => {
                if let Some((k, at)) = self.ways.back(&self.pages) {
                    self.goes_on_at(k, at);
                }
                return;
            }
            Way::From(step) => step.by_now(&self.pages),
        };
        let Some((own, at)) = from else {
            return;
        };
        let page = &self.pages[own];
        let there = project.and_then(|of| ways::definition(of, &self.pages, page, at));
        if let Some((k, to)) = there {
            // Whoever is at the place itself does not leave it.
            if k != own || at < to.start || at > to.end {
                self.ways.leaves(Step::at(page, at));
            }
            self.goes_on_at(k, to.start);
            return;
        }
        let pieces = pieces(&page.text);
        let known = self.words.get(&page.name);
        let known = known.and_then(|of| of.of_the_one(&page.text, &pieces, at));
        if let Some((place, word)) = known {
            // The list stands behind the word, for whoever has the hand there.
            chooses(context, id(page), &page.text, &(place.end..place.end));
            context.memory_mut(|of| of.request_focus(id(page)));
            self.field.list = List::of(&page.text, (place, vec![word]), true);
            return;
        }
        let is_it = |(of, sort): &&(Range<usize>, Sort)| {
            let is_a_word = is_a_name(*sort) || *sort == Sort::Keyword;
            is_a_word && of.start <= at && at <= of.end
        };
        let word = pieces.iter().find(is_it);
        self.field.says = word.map(|(of, _)| format!("{}: {NOWHERE}", &page.text[of.clone()]));
        self.field.hand = Some(at..at);
    }

    /// The place to which one has pointed in the text since this was asked before, if to one.
    pub fn points(&mut self) -> Option<Marked> {
        self.points.take()
    }

    /// Nobody sees it, as long as it is not shown again.
    pub fn hides(&mut self) {
        self.place = None;
    }

    /// Where it stands in the window; none where it is not seen.
    pub fn place(&self) -> Option<Rect> {
        self.place
    }

    /// The words of the list below the cursor, the marked one first of the two; none where no list is open.
    pub fn list(&self) -> Option<(&str, Vec<&str>)> {
        self.field.list.as_ref().map(List::names)
    }

    /// Whether what the program and the library say of words is there by now.
    pub fn knows_the_words(&self) -> bool {
        self.coming.is_none()
    }

    /// Shows the file that is open. The findings are those of the program that was judged last, and `kept` is where the
    /// engine says why that does not perform.
    pub fn show(&mut self, ui: &mut Ui, findings: &[Placed], kept: Option<(&At, String)>) {
        self.place = Some(ui.available_rect_before_wrap());
        let now = ui.input(|input| input.time);
        ui.ctx().request_repaint_after_secs(page::PATIENCE as f32);
        for page in &mut self.pages {
            let id = id(page);
            if std::mem::take(&mut page.is_new) {
                stays(ui.ctx(), id, &page.text, &page.text);
            }
            if let Some(before) = page.looks(now) {
                stays(ui.ctx(), id, &before, &page.text);
                self.field.find.forgets();
            }
        }
        if let Some(Ok(words)) = self.coming.as_ref().map(Receiver::try_recv) {
            (self.words, self.coming) = (words, None);
        }
        self.goes();
        let Some(page) = self.pages.get(self.open) else {
            ui.weak("There is no text.");
            return;
        };
        if ui.memory(|of| of.has_focus(id(page))) {
            let key = |of: &KeyboardShortcut| ui.input_mut(|input| input.consume_shortcut(of));
            if key(&DEFINES) {
                let at = chosen(ui.ctx(), id(page), &page.text);
                self.way = at.map(|of| Way::From(Step::at(page, of.end)));
            } else if key(&RETURNS) {
                self.way = Some(Way::Back);
            } else if key(&RENAMES) {
                let at = chosen(ui.ctx(), id(page), &page.text);
                self.names = at.map(|of| Step::at(page, of.end));
            }
        }
        self.goes_the_way(ui.ctx());
        self.asks_for_a_name(ui);
        let page = &self.pages[self.open];
        let has_the_hand = ui.memory(|of| of.has_focus(id(page)));
        self.together.looks(&self.pages);
        if has_the_hand {
            self.goes_together(ui);
        }
        // Whoever has just replaced something sends it from there.
        let is_heard = has_the_hand || self.field.find.has_the_hand(ui);
        // With Shift each of them means all files, so that is asked first.
        let is_pressed = |[one, other]: [&KeyboardShortcut; 2]| {
            let is_it = |input: &mut egui::InputState| {
                input.consume_shortcut(one) | input.consume_shortcut(other)
            };
            is_heard && ui.input_mut(is_it)
        };
        let mut are_sent = is_pressed([&SENDS_ALL, &SAVES_ALL]);
        let mut is_sent = is_pressed([&SENDS, &SAVES]);
        let mut is_by_a_button = false;
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (k, page) in self.pages.iter().enumerate() {
                let sign = if page.is_typed() { " *" } else { "" };
                let mut title = RichText::new(format!("{}{sign}", title(&page.name)));
                let is_wrong = |of: &Placed| of.error && of.file == page.name;
                let is_kept = kept.as_ref().is_some_and(|(at, _)| at.file == page.name);
                // In the one that is open one sees it at the line.
                if k != self.open && (is_kept || findings.iter().any(is_wrong)) {
                    title = title.color(ui.visuals().error_fg_color);
                }
                let of = ui.selectable_label(k == self.open, title);
                if of.on_hover_text(&page.name).clicked() {
                    self.open = k;
                }
            }
            let page = &self.pages[self.open];
            let is_typed = page.is_typed() && !page.is_torn;
            let send = ui.add_enabled(is_typed, egui::Button::new("send"));
            let keys = ui.ctx().format_shortcut(&SENDS);
            let one = send.on_hover_text(keys).clicked();
            is_sent |= one;
            let of_it = &self.pages[..self.files];
            let mut all = false;
            if of_it.iter().filter(|of| of.is_typed()).count() > 1 {
                let send = ui.button(TOGETHER);
                let keys = ui.ctx().format_shortcut(&SENDS_ALL);
                all = send.on_hover_text(keys).clicked();
                are_sent |= all;
            } else {
                // The next button is another one, also for whoever has pressed this one.
                ui.skip_ahead_auto_ids(1);
            }
            is_by_a_button = one || all;
            let to_it = ui.button(TO_IT);
            let keys = ui.ctx().format_shortcut(&DEFINES);
            if to_it.on_hover_text(keys).clicked() {
                let at = chosen(ui.ctx(), id(page), &page.text);
                self.way = at.map(|of| Way::From(Step::at(page, of.end)));
            }
            let another = ui.button(RENAME);
            let keys = ui.ctx().format_shortcut(&RENAMES);
            if another.on_hover_text(keys).clicked() {
                let at = chosen(ui.ctx(), id(page), &page.text);
                self.names = at.map(|of| Step::at(page, of.end));
            }
            let back = ui.add_enabled(!self.ways.is_empty(), egui::Button::new(BACK));
            let keys = ui.ctx().format_shortcut(&RETURNS);
            if back.on_hover_text(keys).clicked() {
                self.way = Some(Way::Back);
            }
        });
        if are_sent {
            self.sends((0..self.files).collect(), ui.ctx());
        } else if is_sent {
            self.sends(vec![self.open], ui.ctx());
        }
        if is_by_a_button {
            // There is nothing left to press, and so one goes on in the text.
            let page = &self.pages[self.open];
            self.field.hand = chosen(ui.ctx(), id(page), &page.text);
        }
        if let Some(problem) = &self.problem {
            ui.colored_label(ui.visuals().warn_fg_color, problem);
        }
        let page = &mut self.pages[self.open];
        let mut before = None;
        if page.is_torn {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(ui.visuals().warn_fg_color, TORN);
                for (says, counts) in [(TAKES, Counts::Theirs), (KEEPS, Counts::Mine)] {
                    if ui.button(says).clicked() {
                        before = page.comes(Some(counts));
                    }
                }
            });
        } else if let Some(says) = &page.says {
            ui.colored_label(ui.visuals().warn_fg_color, says);
        }
        if let Some(before) = before {
            stays(ui.ctx(), id(page), &before, &page.text);
            self.field.find.forgets();
        }
        if let Some(says) = &self.field.says {
            ui.weak(says);
        }
        self.names(ui);
        self.finds(has_the_hand, ui);
        let page = &mut self.pages[self.open];
        let mut notes: BTreeMap<usize, Note> = BTreeMap::new();
        let places = page.places();
        for of in findings.iter().filter(|of| of.file == page.name) {
            if let Some(line) = places.line(of.line) {
                let note = notes.entry(line).or_default();
                note.codes.push(of.code.clone());
                note.is_error |= of.error;
            }
        }
        if let Some((at, says)) = kept.filter(|(at, _)| at.file == page.name)
            && let Some(line) = places.line(at.line)
        {
            let note = notes.entry(line).or_default();
            note.kept = Some(says);
            note.is_error = true;
        }
        let marked = self.marked.as_ref().filter(|of| of.file == page.name);
        let marked = marked.and_then(|of| places.piece(&of.text, of.piece.clone()));
        // As long as the program has another text than the file, its place is not known.
        let goes_there = marked.is_some() && std::mem::take(&mut self.goes_there);
        let said = Said {
            notes,
            marked,
            goes_there,
        };
        let words = self.words.get(&page.name);
        let picked = self.field.shows(page, &said, words, ui);
        if let Some(at) = self.field.clicked.take() {
            self.points = Some(page.marked(at));
            self.goes_there = false;
            self.field.says = None;
            if ui.input(|input| input.modifiers.command) {
                self.way = Some(Way::From(Step::at(page, at)));
            }
        }
        if self.way.is_some() || self.names.is_some() {
            ui.ctx().request_repaint();
        }
        match picked {
            Some(Picked::Word(word)) => self.field.hand = self.field.takes(page, word, ui),
            Some(Picked::Beside) => self.field.hand = chosen(ui.ctx(), id(page), &page.text),
            None => {}
        }
        // The field lets go of the hand and of what is chosen when one clicks beside it, so it gets them back behind that.
        if let Some(place) = self.field.hand.take() {
            chooses(ui.ctx(), id(page), &page.text, &place);
            ui.memory_mut(|of| of.request_focus(id(page)));
        }
    }

    /// Writes what is typed in these files into them, all at once: a version that performs has all of it or nothing. Where
    /// one of them cannot be written none is, and one sees which.
    fn sends(&mut self, which: Vec<usize>, context: &Context) {
        self.problem = None;
        let which: Vec<usize> = which
            .into_iter()
            .filter(|&k| self.pages[k].is_typed())
            .collect();
        let mut stops = None;
        for &k in &which {
            let page = &mut self.pages[k];
            let (is_ready, before) = page.is_ready();
            if let Some(before) = before {
                stays(context, id(page), &before, &page.text);
                self.field.find.forgets();
            }
            if !is_ready {
                stops.get_or_insert(k);
            }
        }
        if let Some(k) = stops {
            self.open = k;
            return;
        }
        let typed = |&k: &usize| Some((k, self.pages[k].typed_over()?));
        let (which, typed): (Vec<usize>, Vec<Rewritten>) = which.iter().filter_map(typed).unzip();
        let can_change = self.project.as_ref().map_or(Ok(()), Project::can_change);
        if let Err(problem) = can_change.and_then(|()| put_all_back(&typed)) {
            self.problem = Some(problem);
            return;
        }
        for (k, of) in which.into_iter().zip(typed) {
            let page = &mut self.pages[k];
            if let Some(before) = page.is_sent(of.to) {
                stays(context, id(page), &before, &page.text);
                self.field.find.forgets();
            }
        }
    }

    /// These files get other texts at once, and this is chosen in one of them then, if in any.
    fn change_to(
        &mut self,
        texts: Vec<Written>,
        chosen: Option<(usize, &Range<usize>)>,
        context: &Context,
    ) {
        let mut change = Vec::new();
        for (k, text, at) in texts {
            let page = &mut self.pages[k];
            let place = match chosen {
                Some((own, place)) if own == k => place.clone(),
                _ => at..at,
            };
            change.push(Changed {
                file: page.name.clone(),
                before: page.text.clone(),
                after: text.clone(),
            });
            becomes(page, text, &place, context);
        }
        self.together.has(change);
    }

    /// Takes a change of several files back in all of them, or brings it again.
    fn goes_together(&mut self, ui: &Ui) {
        let own = &self.pages[self.open].name;
        let [back, on] = [Goes::Back, Goes::On].map(|goes| self.together.next(goes, own));
        let is_pressed = |of: &[KeyboardShortcut]| {
            ui.input_mut(|input| of.iter().any(|of| input.consume_shortcut(of)))
        };
        // The key with Shift is the other one, too, so that is asked first.
        let is_shifted = ui.input(|input| input.modifiers.shift);
        let (goes, number) = if let Some(on) = on.filter(|_| is_pressed(&GOES_ON)) {
            (Goes::On, on)
        } else if let Some(back) = back.filter(|_| !is_shifted) {
            // What one has typed since in this file goes back first, and what one has typed in another one stays.
            let Some((before, others)) = self.together.alone(back, own, &self.pages) else {
                return;
            };
            if !is_pressed(&[GOES_BACK]) {
                return;
            }
            if !others.is_empty() {
                let others: Vec<&str> = others.into_iter().map(title).collect();
                let says = format!("{ALONE} {}", others.join(", "));
                let before = before.clone();
                let own = own.clone();
                self.together.is_without(back, &own);
                self.steps(vec![(self.open, before)], Goes::Back, ui.ctx());
                self.field.says = Some(says);
                return;
            }
            (Goes::Back, back)
        } else {
            return;
        };
        let steps = self.together.steps(goes, number, &self.pages);
        self.steps(steps, goes, ui.ctx());
    }

    /// These files get the texts that they had before a step, or behind it.
    fn steps(&mut self, texts: Vec<(usize, String)>, goes: Goes, context: &Context) {
        for (k, text) in texts {
            let page = &mut self.pages[k];
            if goes == Goes::On || !goes_back(page, &text, context) {
                let place = still(page, &text, context);
                becomes(page, text, &place, context);
            }
        }
        (self.field.goes, self.field.says) = (None, None);
        self.field.find.forgets();
    }

    /// Opens the line in which the name gets another one for that one has asked, or says why there is none.
    fn asks_for_a_name(&mut self, ui: &Ui) {
        let (step, project) = (self.names.take(), self.project.as_ref());
        let Some((step, project)) = step.zip(project) else {
            return;
        };
        match Naming::of(project, &self.pages, step, ui) {
            Ok(naming) => (self.naming, self.field.says) = (Some(naming), None),
            Err(says) => (self.naming, self.field.says) = (None, Some(says)),
        }
    }

    /// The line in which a name gets another one everywhere, and what comes of it.
    fn names(&mut self, ui: &mut Ui) {
        let Some(project) = &self.project else {
            return;
        };
        let Some(naming) = &mut self.naming else {
            return;
        };
        let context = ui.ctx().clone();
        let cursor = |of: &Page| chosen(&context, id(of), &of.text).map_or(0, |of| of.end);
        let named = naming.shows(project, &self.pages, cursor, ui);
        let Some(naming) = named.is_some().then(|| self.naming.take()).flatten() else {
            return;
        };
        let from = naming.from().by_now(&self.pages);
        if let Some(Named::Everywhere(texts, beside)) = named {
            let is_one = !texts.is_empty();
            self.change_to(texts, None, ui.ctx());
            self.field.says = is_one.then(|| naming.is_given(&beside));
            self.field.find.forgets();
        }
        if let Some((k, at)) = from {
            // One goes on where one has asked for it, also where that stands somewhere else by the new name.
            let at = naming.from().by_now(&self.pages).map_or(at, |of| of.1);
            (self.open, self.goes_there) = (k, false);
            self.field.goes = Some(at..at);
            self.field.hand = Some(at..at);
        }
    }

    /// The line in which one says what to find, and what comes of it.
    fn finds(&mut self, has_the_hand: bool, ui: &mut Ui) {
        let find = &mut self.field.find;
        let page = &self.pages[self.open];
        let own = || chosen(ui.ctx(), id(page), &page.text);
        if has_the_hand || find.has_the_hand(ui) {
            let key = |of: &KeyboardShortcut| ui.input_mut(|input| input.consume_shortcut(of));
            let is_everywhere = key(&FINDS_ALL);
            if is_everywhere || key(&FINDS) {
                let of = own().filter(|_| has_the_hand).unwrap_or_default();
                find.opens(&page.text, &of, is_everywhere, ui);
            }
        }
        if !find.is_open() {
            return;
        }
        let mut place = own().unwrap_or_default();
        match has_the_hand {
            true => find.goes_to(id(page), place.clone()),
            false => place = find.chosen(id(page), place),
        }
        let files = self.pages.iter().enumerate();
        let files = files.map(|(k, of)| One {
            title: title(&of.name),
            text: &of.text,
            cursor: chosen(ui.ctx(), id(of), &of.text).map_or(0, |of| of.end),
            is_of_it: k < self.files,
        });
        let files = files.collect();
        let sought = Sought {
            files,
            open: self.open,
            chosen: place.clone(),
            is_in_the_text: has_the_hand,
        };
        let (k, place, is_done) = match find.shows(&sought, ui) {
            Some(Does::Chooses(k, place, is_done)) => (k, place, is_done),
            Some(Does::Leaves) => (self.open, place, true),
            Some(Does::Writes(texts, k, place, is_done)) => {
                self.change_to(texts, Some((k, &place)), ui.ctx());
                (k, place, is_done)
            }
            None => return,
        };
        if k != self.open {
            (self.open, self.goes_there) = (k, false);
        }
        let page = &self.pages[k];
        chooses(ui.ctx(), id(page), &page.text, &place);
        self.field.goes = Some(place.clone());
        self.field.hand = is_done.then(|| place.clone());
        self.field.find.goes_to(id(page), place);
    }
}

impl Field {
    /// What the keys mean here, before the field gets them. It says whether one asks for the words that can stand there.
    fn hears(&mut self, page: &mut Page, ui: &Ui) -> bool {
        let at = chosen(ui.ctx(), id(page), &page.text);
        let at = at.filter(Range::is_empty).map(|of| of.end);
        self.list = self.list.take().filter(|of| of.is_of(&page.text, at));
        match self.list.as_mut().and_then(|of| of.hears(ui)) {
            Some(Heard::Closes) => self.list = None,
            Some(Heard::Takes(word)) => drop(self.takes(page, word, ui)),
            None => {}
        }
        indents(&page.text, id(page), ui);
        ui.input_mut(|input| input.consume_shortcut(&ASKS))
    }

    /// Puts this word of the list in the place of the one that is typed, and gives the place of the cursor behind it.
    fn takes(&mut self, page: &mut Page, word: usize, ui: &Ui) -> Option<Range<usize>> {
        let (text, end) = self.list.take()?.takes(&page.text, word);
        becomes(page, text, &(end..end), ui.ctx());
        Some(end..end)
    }

    /// Shows the field, and says where one clicks in the list.
    fn shows(
        &mut self,
        page: &mut Page,
        said: &Said,
        words: Option<&Words>,
        ui: &mut Ui,
    ) -> Option<Picked> {
        let id = id(page);
        let has_the_hand = ui.memory(|of| of.has_focus(id));
        if !has_the_hand {
            // It is that of another file, or nobody types here.
            self.list = None;
        }
        let is_asked = has_the_hand && self.hears(page, ui);
        let is_typed = |of: &Event| match of {
            Event::Text(of) | Event::Ime(ImeEvent::Commit(of)) => !of.trim().is_empty(),
            _ => false,
        };
        let is_typed = ui.input(|input| input.events.iter().any(is_typed));
        let font = TextStyle::Monospace.resolve(ui.style());
        let lines = page.text.matches('\n').count() + 1;
        let digits = lines.to_string().len().max(3);
        let wide = ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0'));
        // The numbers, with a sign of space on each side.
        let beside = ((digits + 2) as f32 * wide).ceil().min(f32::from(i8::MAX));
        let size = ui.available_size();
        let area = egui::ScrollArea::both().id_salt(id);
        let area = area.auto_shrink([false, false]).show(ui, |ui| {
            let painted = &mut self.painted;
            let mut layout = |ui: &Ui, text: &dyn TextBuffer, _: f32| -> Arc<Galley> {
                let text = text.as_str();
                let there = painted.take().filter(|of| of.is(text, &font, ui));
                let job = painted.insert(there.unwrap_or_else(|| Painted::of(text, &font, ui)));
                ui.fonts_mut(|fonts| fonts.layout_job(job.job.clone()))
            };
            let field = TextEdit::multiline(&mut page.text)
                .id(id)
                .code_editor()
                .frame(Frame::NONE.inner_margin(Margin {
                    left: beside as i8,
                    right: 0,
                    top: 2,
                    bottom: 2,
                }))
                .desired_width(size.x)
                .min_size(size)
                .layouter(&mut layout);
            let shown = field.show(ui);
            let is_changed = shown.response.changed();
            page.is_told &= !is_changed;
            if is_changed {
                self.find.forgets();
                (self.goes, self.says) = (None, None);
            }
            let seen = Seen {
                text: &page.text,
                galley: &shown.galley,
                corner: shown.galley_pos.to_vec2(),
                clip: ui.clip_rect(),
                wide,
                font: &font,
            };
            seen.says(&said.notes, ui);
            let comes = |place: Rect| {
                if !seen.clip.shrink(beside).contains_rect(place) {
                    ui.scroll_to_rect(place, Some(Align::Center));
                }
            };
            if let Some(marked) = &said.marked {
                let first = seen.marks(marked, ui);
                if said.goes_there {
                    comes(first);
                }
            }
            if let Some(of) = self.goes.take() {
                comes(seen.place(of.start));
            }
            let cursor = shown.cursor_range;
            let chosen = cursor.or(shown.state.cursor.char_range());
            let chosen = chosen.map(|of| match has_the_hand {
                true => bytes(&page.text, of),
                false => self.find.chosen(id, bytes(&page.text, of)),
            });
            seen.finds(&self.find.places(&page.text), chosen.as_ref(), ui);
            let cursor = cursor.filter(|_| shown.response.has_focus());
            let at = cursor.map(|of| byte(&page.text, of.primary.index.0));
            // Of a click within one frame the cursor above knows nothing yet.
            let clicked = shown.state.cursor.char_range();
            let clicked = clicked.filter(|_| shown.response.clicked());
            self.clicked = clicked.map(|of| byte(&page.text, of.primary.index.0));
            let pieces = self.painted.as_ref();
            let pair = at.zip(pieces).and_then(|(at, of)| of.pair(&page.text, at));
            for at in pair.into_iter().flatten() {
                let place = seen.place(at);
                let of = Rect::from_min_size(place.min, Vec2::new(wide, place.height()));
                let line = Stroke::new(1.0, ui.visuals().text_color());
                ui.painter().rect_stroke(of, 1.0, line, StrokeKind::Outside);
            }
            seen.counts(&said.notes, beside, ui);
            // Words stand there while one types one, and as long as one stays with it.
            if is_asked || is_changed && (is_typed || self.list.is_some()) {
                let none = Words::default();
                let at = at.filter(|_| cursor.is_some_and(|of| of.is_empty()));
                let found = at.zip(self.painted.as_ref()).and_then(|(at, painted)| {
                    let words = words.unwrap_or(&none);
                    words.at(&page.text, &painted.pieces, at)
                });
                self.list = found.and_then(|of| List::of(&page.text, of, is_asked));
            }
            let place = self.list.as_ref().map(|of| seen.place(of.begins()));
            (place, seen.clip)
        });
        let (place, clip) = area.inner;
        let (list, place) = self.list.as_mut().zip(place)?;
        // Where one has scrolled the word away the list waits, and hears nothing.
        let picked = if clip.intersects(place) {
            list.shows(place, ui)
        } else {
            list.hides();
            None
        };
        let has_the_hand = ui.memory(|of| of.has_focus(id));
        if !has_the_hand && picked.is_none() {
            self.list = None;
        }
        // Escape closes the list then, and leaves the hand where it is.
        let filter = EventFilter {
            tab: true,
            horizontal_arrows: true,
            vertical_arrows: true,
            escape: self.list.as_ref().is_some_and(List::is_seen),
        };
        ui.memory_mut(|of| of.set_focus_lock_filter(id, filter));
        picked
    }
}

/// The text of a file as it is seen just now.
struct Seen<'s> {
    text: &'s str,
    galley: &'s Galley,
    /// Where it begins in the window, which can lie above what is to be seen.
    corner: Vec2,
    clip: Rect,
    /// How wide a sign is.
    wide: f32,
    font: &'s FontId,
}

impl Seen<'_> {
    /// The lines that are to be seen, with their numbers from 0.
    fn lines(&self) -> impl Iterator<Item = (usize, Rect)> {
        let lines = self.galley.rows.iter().enumerate();
        let lines = lines.map(|(k, of)| (k, of.rect().translate(self.corner)));
        lines.filter(|(_, of)| of.bottom() >= self.clip.top() && of.top() <= self.clip.bottom())
    }

    /// Where a sign of the text stands, without its width. What was known of the text before somebody typed in this moment
    /// can stand behind its end by now.
    fn place(&self, at: usize) -> Rect {
        let before = self.text[..self.text.floor_char_boundary(at)]
            .chars()
            .count();
        let place = self.galley.pos_from_cursor(CCursor::new(before));
        place.translate(self.corner)
    }

    /// Writes behind each line what the engine says about it.
    fn says(&self, notes: &BTreeMap<usize, Note>, ui: &Ui) {
        for (k, line) in self.lines() {
            if let Some(note) = notes.get(&k) {
                let at = Pos2::new(line.right() + 2.0 * self.wide, line.top());
                let (says, font) = (note.in_words(), self.font.clone());
                let painter = ui.painter();
                painter.text(at, Align2::LEFT_TOP, says, font, note.colour(ui));
            }
        }
    }

    /// Marks what is found, and with a line around it what of that is chosen.
    fn finds(&self, places: &[Range<usize>], chosen: Option<&Range<usize>>, ui: &Ui) {
        if places.is_empty() {
            return;
        }
        let begins = page::begins(self.text);
        for (k, line) in self.lines() {
            let begin = begins[k];
            let end = begins.get(k + 1).copied().unwrap_or(self.text.len() + 1);
            let first = places.partition_point(|of| of.start < begin);
            let there = places[first..].iter().take_while(|of| of.start < end);
            let x = |at: usize| {
                let before = self.text[begin..at].chars().count();
                line.left() + self.galley.rows[k].x_offset(before.into())
            };
            for of in there {
                let place = Rect::from_x_y_ranges(x(of.start)..=x(of.end), line.y_range());
                let colour = ui.visuals().warn_fg_color;
                let ground = colour.gamma_multiply(0.25);
                ui.painter().rect_filled(place, 2.0, ground);
                if chosen == Some(of) {
                    let line = Stroke::new(1.0, colour);
                    ui.painter()
                        .rect_stroke(place, 2.0, line, StrokeKind::Outside);
                }
            }
        }
    }

    /// Marks a piece of the text, and gives the place where it begins.
    fn marks(&self, piece: &Range<usize>, ui: &Ui) -> Rect {
        let [first, last] = [piece.start, piece.end].map(|at| self.place(at));
        let colour = ui.visuals().selection.bg_fill.gamma_multiply(0.4);
        for (_, line) in self.lines() {
            let middle = line.center().y;
            if middle < first.top() || middle > last.bottom() {
                continue;
            }
            let has = |end: &Rect| end.y_range().contains(middle);
            let left = if has(&first) { first } else { line }.left();
            let right = if has(&last) {
                last.left()
            } else {
                line.right()
            };
            let of = Rect::from_x_y_ranges(left..=right, line.y_range());
            ui.painter().rect_filled(of, 0.0, colour);
        }
        first
    }

    /// Writes its number beside each line. They stay where they are when the text goes to the side.
    fn counts(&self, notes: &BTreeMap<usize, Note>, beside: f32, ui: &Ui) {
        let left = self.clip.left();
        let ground = left..=left + beside - 0.5 * self.wide;
        let ground = Rect::from_x_y_ranges(ground, self.clip.y_range());
        let painter = ui.painter();
        painter.rect_filled(ground, 0.0, ui.visuals().panel_fill);
        for (k, line) in self.lines() {
            let at = Pos2::new(ground.right() - 0.5 * self.wide, line.top());
            let note = notes.get(&k);
            let colour = note.map_or(ui.visuals().weak_text_color(), |of| of.colour(ui));
            let number = (k + 1).to_string();
            painter.text(at, Align2::RIGHT_TOP, number, self.font.clone(), colour);
        }
    }
}

impl Note {
    fn in_words(&self) -> String {
        let codes: Vec<&str> = self.codes.iter().map(String::as_str).collect();
        let says = [in_a_line(&codes), self.kept.clone().unwrap_or_default()];
        let says = says.into_iter().filter(|of| !of.is_empty());
        says.collect::<Vec<_>>().join("  ")
    }

    fn colour(&self, ui: &Ui) -> Color32 {
        match self.is_error {
            true => ui.visuals().error_fg_color,
            false => ui.visuals().warn_fg_color,
        }
    }
}

impl Painted {
    fn of(text: &str, font: &FontId, ui: &Ui) -> Painted {
        let is_dark = ui.visuals().dark_mode;
        let pieces = pieces(text);
        let mut job = LayoutJob::default();
        // Each piece goes up to the next one, and what has the same colour is one.
        let colours = pieces.iter();
        let colours = colours.map(|(of, sort)| (of.start, colour(*sort, is_dark)));
        let first = [(0, ui.visuals().text_color())].into_iter();
        let mut parts: Vec<(usize, Color32)> = first.chain(colours).collect();
        parts.dedup_by_key(|(_, colour)| *colour);
        let ends = parts.iter().skip(1).map(|(at, _)| *at).chain([text.len()]);
        for ((start, colour), end) in parts.iter().zip(ends) {
            let format = TextFormat::simple(font.clone(), *colour);
            job.append(&text[*start..end], 0.0, format);
        }
        Painted {
            job,
            pieces,
            font: font.clone(),
            is_dark,
        }
    }

    fn is(&self, text: &str, font: &FontId, ui: &Ui) -> bool {
        self.job.text == text && self.font == *font && self.is_dark == ui.visuals().dark_mode
    }

    /// The bracket behind this place of the text, or else the one before it, with the other one that belongs to it.
    fn pair(&self, text: &str, at: usize) -> Option<[usize; 2]> {
        let mut places = [Some(at), at.checked_sub(1)].into_iter().flatten();
        places.find_map(|at| Some([at, partner(text, &self.pieces, at)?]))
    }
}

/// In which colour a piece of the text stands.
fn colour(sort: Sort, is_dark: bool) -> Color32 {
    let (dark, light) = match sort {
        Sort::Comment => (0x7a8a78, 0x5f7a5c),
        Sort::String => (0xd9a06a, 0x9a4f10),
        Sort::Value => (0x9fc7e8, 0x1f5f9a),
        Sort::Keyword => (0xc3a3e6, 0x7a3fb0),
        Sort::Head => (0xe8dfa8, 0x6a5a00),
        Sort::Capital => (0x8fd0b8, 0x146b52),
        Sort::Name => (0xd4d4d4, 0x202020),
        Sort::Bracket => (0x9a9a9a, 0x606060),
    };
    let [_, r, g, b] = u32::to_be_bytes(if is_dark { dark } else { light });
    Color32::from_rgb(r, g, b)
}

/// Enter begins the next line where the text of the form goes on, and Tab moves on by the same.
fn indents(text: &str, id: Id, ui: &Ui) {
    let state = TextEdit::load_state(ui.ctx(), id);
    let Some(cursor) = state.and_then(|of| of.cursor.char_range()) else {
        return;
    };
    let at = byte(text, cursor.primary.index.0.min(cursor.secondary.index.0));
    ui.input_mut(|input| {
        for event in &mut input.events {
            let typed = match event {
                Event::Key {
                    key: key @ (Key::Enter | Key::Tab),
                    pressed: true,
                    modifiers,
                    ..
                } if modifiers.is_none() => match key {
                    Key::Tab => " ".repeat(WITHIN),
                    _ => format!("\n{}", " ".repeat(indentation(text, at))),
                },
                _ => continue,
            };
            // The field takes no line that is empty this way.
            if typed != "\n" {
                *event = Event::Text(typed);
            }
        }
    });
}

/// How far a line stands from the left that begins at this place of the text: in the form that is open there.
fn indentation(text: &str, at: usize) -> usize {
    let pieces = pieces(text);
    let is_within =
        |(of, sort): &(Range<usize>, Sort)| *sort == Sort::String && of.start < at && at < of.end;
    if pieces.iter().any(is_within) {
        return 0;
    }
    let mut open = Vec::new();
    for (of, sort) in pieces.iter().take_while(|(of, _)| of.start < at) {
        match &text[of.clone()] {
            _ if *sort != Sort::Bracket => {}
            "(" => open.push((of.start, WITHIN)),
            "[" | "{" => open.push((of.start, 1)),
            _ => drop(open.pop()),
        }
    }
    let Some((bracket, by)) = open.pop() else {
        return 0;
    };
    let line = text[..bracket].rfind('\n').map_or(0, |at| at + 1);
    text[line..bracket].chars().count() + by
}

/// Where the sign of this number begins in a text.
fn byte(text: &str, sign: usize) -> usize {
    text.char_indices()
        .nth(sign)
        .map_or(text.len(), |(at, _)| at)
}

/// The bytes that are chosen by a cursor.
fn bytes(text: &str, cursor: CCursorRange) -> Range<usize> {
    let [first, last] = cursor.sorted_cursors().map(|of| byte(text, of.index.0));
    first..last
}

/// The cursor by which these bytes are chosen.
fn cursor(text: &str, chosen: &Range<usize>) -> CCursorRange {
    let there = |at: usize| CCursor::new(text[..at].chars().count());
    CCursorRange::two(there(chosen.start), there(chosen.end))
}

/// What is chosen in the text of this field; none where nobody has been in there yet.
fn chosen(context: &Context, id: Id, text: &str) -> Option<Range<usize>> {
    let state = TextEdit::load_state(context, id)?;
    Some(bytes(text, state.cursor.char_range()?))
}

/// Chooses this in the text of a field.
fn chooses(context: &Context, id: Id, text: &str, place: &Range<usize>) {
    let mut state = TextEdit::load_state(context, id).unwrap_or_default();
    state.cursor.set_char_range(Some(cursor(text, place)));
    TextEdit::store_state(context, id, state);
}

/// The cursor of a page where it stands in this text of it.
fn still(page: &Page, text: &str, context: &Context) -> Range<usize> {
    let at = chosen(context, id(page), &page.text).unwrap_or_default();
    let at = moved(&hunks(&page.text, text), at.end);
    at..at
}

/// Goes back in the steps of a page to this text, if that is the one before.
fn goes_back(page: &mut Page, text: &str, context: &Context) -> bool {
    let id = id(page);
    let mut state = TextEdit::load_state(context, id).unwrap_or_default();
    let mut steps = state.undoer();
    let mut now = (
        state.cursor.char_range().unwrap_or_default(),
        page.text.clone(),
    );
    // Where the cursor was meanwhile is a step of its own.
    while now.1 == page.text {
        match steps.undo(&now) {
            Some(before) => now = before.clone(),
            None => return false,
        }
    }
    if now.1 != text {
        return false;
    }
    state.cursor.set_char_range(Some(now.0));
    state.set_undoer(steps);
    TextEdit::store_state(context, id, state);
    (page.text, page.is_told) = (now.1, false);
    true
}

/// The page has this text from now on, as if one had typed it, with this chosen in it. One step back brings the one before.
fn becomes(page: &mut Page, text: String, place: &Range<usize>, context: &Context) {
    let id = id(page);
    let mut state = TextEdit::load_state(context, id).unwrap_or_default();
    let mut steps = state.undoer();
    let before = state.cursor.char_range().unwrap_or_default();
    let before = (before, std::mem::replace(&mut page.text, text));
    // Where only the cursor is another one than at the last step, a step more would bring nothing back.
    let is_there = steps
        .clone()
        .undo(&before)
        .is_some_and(|of| of.1 == before.1);
    if !is_there {
        steps.add_undo(&before);
    }
    // What one types right behind that is a step of its own.
    steps.add_undo(&(cursor(&page.text, place), page.text.clone()));
    state.set_undoer(steps);
    TextEdit::store_state(context, id, state);
    chooses(context, id, &page.text, place);
    page.is_told = false;
}

/// Leaves the cursor where it is in what stands there, when the text around it is another one by now. What the field knows of
/// before goes: with one step back it would bring back the whole text of then, and not only what one has typed.
fn stays(context: &Context, id: Id, before: &str, after: &str) {
    let Some(mut state) = TextEdit::load_state(context, id) else {
        return;
    };
    state.clear_undoer();
    if let Some(cursor) = state.cursor.char_range() {
        let hunks = hunks(before, after);
        let there = |of: CCursor| {
            let at = moved(&hunks, byte(before, of.index.0));
            CCursor::new(after[..at].chars().count())
        };
        let cursor = CCursorRange::two(there(cursor.secondary), there(cursor.primary));
        state.cursor.set_char_range(Some(cursor));
    }
    TextEdit::store_state(context, id, state);
}

/// What a file is called where one knows its folder.
pub fn called(name: &str) -> &str {
    let called = std::path::Path::new(name).file_name();
    called.and_then(|of| of.to_str()).unwrap_or(name)
}

/// What a file is called in here.
fn title(name: &str) -> &str {
    let title = std::path::Path::new(name).file_stem();
    title.and_then(|of| of.to_str()).unwrap_or(name)
}

fn id(page: &Page) -> Id {
    Id::unique(("text", &page.name))
}
