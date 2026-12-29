//! Finding something in the text of a file or of all, and putting something else in its place.

use std::ops::Range;

use egui::text::{CCursor, CCursorRange};
use egui::{Id, Key, KeyboardShortcut, Modifiers, Response, TextEdit, Ui};
use fugator::lexed::is_in_a_word;

/// Look for something.
pub const FINDS: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::F);
/// The same in all files of the program.
pub const FINDS_ALL: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::F);
/// Go to where it stands next, or to where it stood before.
pub const NEXT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::F3);
pub const BEFORE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::SHIFT, Key::F3);

/// The fields of the line, as they say it where nothing stands in them.
pub const SOUGHT: &str = "find";
pub const BY: &str = "replace with";
/// Its buttons.
pub const ONE: &str = "replace";
pub const ALL: &str = "all";
pub const WHOLE: &str = "whole words";
pub const EVERYWHERE: &str = "all files";

/// How wide each of the two fields is, in points.
pub(super) const WIDTH: f32 = 160.0;

/// What one looks for, and what is to stand there instead.
#[derive(Default)]
pub(super) struct Find {
    is_open: bool,
    sought: String,
    by: String,
    /// Whether it is not found within a word.
    is_whole: bool,
    /// Whether one looks in all files.
    is_everywhere: bool,
    /// How many places were replaced at last, in how many files, until one goes on.
    replaced: Option<(usize, usize)>,
    /// What was chosen last in the text, as long as that stays as it is: in which field, and where.
    place: Option<(Id, Range<usize>)>,
}

/// A file that one sees.
#[derive(Clone, Copy)]
pub(super) struct One<'t> {
    pub title: &'t str,
    pub text: &'t str,
    /// Where the cursor stands in it.
    pub cursor: usize,
    /// Whether it is one of the program; else it is left from one before, as something typed in it is not sent.
    pub is_of_it: bool,
}

/// What one sees where one looks for it.
pub(super) struct Seen<'t> {
    pub files: Vec<One<'t>>,
    /// The number of the one that is open, and what is chosen in it.
    pub open: usize,
    pub chosen: Range<usize>,
    /// Whether one has the hand in the text.
    pub is_in_the_text: bool,
}

/// A place in the file of this number.
type There = (usize, Range<usize>);

/// The text that a file gets, by its number, and where the cursor stands in that.
pub(super) type Written = (usize, String, usize);

/// What comes of the line that is open for it.
pub(super) enum Does {
    /// This is chosen in the text of this file from now on, and whoever is through with finding goes on in the text.
    Chooses(usize, Range<usize>, bool),
    /// These files get other texts, and this is chosen in this file then. Whoever is through with that goes on in the text.
    Writes(Vec<Written>, usize, Range<usize>, bool),
    /// It closes.
    Leaves,
}

impl Find {
    fn fields() -> [Id; 2] {
        ["what one looks for", "what comes in its place"].map(Id::unique)
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// Whether one writes in one of its fields.
    pub fn has_the_hand(&self, ui: &Ui) -> bool {
        self.is_open && ui.memory(|of| Self::fields().iter().any(|&id| of.has_focus(id)))
    }

    /// Opens it to look for what is chosen in the text, if anything is.
    pub fn opens(&mut self, text: &str, chosen: &Range<usize>, is_everywhere: bool, ui: &Ui) {
        (self.is_open, self.is_everywhere, self.replaced) = (true, is_everywhere, None);
        if !chosen.is_empty() && !text[chosen.clone()].contains('\n') {
            self.sought = text[chosen.clone()].to_string();
        }
        let [id, _] = Self::fields();
        let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        let all = CCursor::new(self.sought.chars().count());
        state
            .cursor
            .set_char_range(Some(CCursorRange::two(CCursor::default(), all)));
        TextEdit::store_state(ui.ctx(), id, state);
        ui.memory_mut(|of| of.request_focus(id));
    }

    /// This place is chosen in the text of a field from now on.
    pub fn goes_to(&mut self, field: Id, place: Range<usize>) {
        self.place = Some((field, place));
    }

    /// The text of the field is another one by now, so nobody knows the place any more.
    pub fn forgets(&mut self) {
        (self.place, self.replaced) = (None, None);
    }

    /// What is chosen in the text of a field that says this and does not have the hand: egui keeps only one end of it then.
    pub fn chosen(&self, field: Id, says: Range<usize>) -> Range<usize> {
        let is_it = |of: &&(Id, Range<usize>)| {
            let is_an_end = says.start == of.1.start || says.start == of.1.end;
            of.0 == field && says.is_empty() && is_an_end
        };
        let place = self.place.as_ref().filter(is_it);
        place.map_or(says, |of| of.1.clone())
    }

    /// Where it stands in this text, in the order of the text.
    pub fn places(&self, text: &str) -> Vec<Range<usize>> {
        if !self.is_open || self.sought.is_empty() {
            return Vec::new();
        }
        let begins = self.sought.starts_with(is_in_a_word);
        let ends = self.sought.ends_with(is_in_a_word);
        // A name ends where a field of it begins, but a number does not end at its point.
        let digits = self.sought.trim_start_matches('-');
        let is_a_number = digits.starts_with(|c: char| c.is_ascii_digit());
        let goes_on = |c: char| is_in_a_word(c) && (c != '.' || is_a_number);
        let is_one = |of: &Range<usize>| {
            let goes_on = begins && text[..of.start].ends_with(is_in_a_word)
                || ends && text[of.end..].starts_with(goes_on);
            !self.is_whole || !goes_on
        };
        let found = text.match_indices(&self.sought);
        let found = found.map(|(at, of)| at..at + of.len());
        found.filter(is_one).collect()
    }

    /// Whether one looks in the file of this number: in the one that is open, and else in all of the program.
    fn is_seen(&self, seen: &Seen<'_>, k: usize) -> bool {
        k == seen.open || self.is_everywhere && seen.files[k].is_of_it
    }

    /// The place that comes next behind this one, or before it. Behind the last one of a file come those of the next file, or
    /// those of the same one again, where one looks only there.
    fn beside(&self, seen: &Seen<'_>, (own, at): (usize, usize), goes_back: bool) -> Option<There> {
        let places = |k: usize| self.places(seen.files[k].text);
        let mut here = places(own).into_iter();
        let found = match goes_back {
            true => here.rfind(|of| of.end <= at),
            false => here.find(|of| of.start >= at),
        };
        let all = seen.files.len();
        let others = (1..=all).map(|k| match goes_back {
            true => (own + all - k) % all,
            false => (own + k) % all,
        });
        let mut others = others.filter(|k| self.is_seen(seen, *k));
        let first = |k: usize| {
            let mut places = places(k).into_iter();
            let of = if goes_back {
                places.next_back()
            } else {
                places.next()
            };
            Some((k, of?))
        };
        found.map(|of| (own, of)).or_else(|| others.find_map(first))
    }

    /// Shows the line, and below it the files that hold what one looks for, where one looks in all. Its keys count also while
    /// one has the hand in the text.
    pub fn shows(&mut self, seen: &Seen<'_>, ui: &mut Ui) -> Option<Does> {
        let (own, chosen) = (seen.open, &seen.chosen);
        let is_here = self.has_the_hand(ui);
        let is_heard = is_here || seen.is_in_the_text;
        let key = |of: &KeyboardShortcut| ui.input_mut(|input| input.consume_shortcut(of));
        // Whoever holds Shift for the one before has pressed the other one, too.
        let back = KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter);
        let mut goes_back = is_heard && key(&BEFORE) || is_here && key(&back);
        let mut goes_on = is_heard && key(&NEXT);
        // How many places each file has, as far as one looks there.
        let mut counts = Vec::new();
        let does = ui.horizontal_wrapped(|ui| {
            let [sought, by] = Self::fields();
            let field = |of: &mut String, id: Id, hint: &str, ui: &mut Ui| {
                let field = TextEdit::singleline(of).id(id).hint_text(hint);
                ui.add(field.code_editor().lock_focus(false).desired_width(WIDTH))
            };
            // Enter takes the hand from a field, and here it goes on.
            let is_entered = |of: &Response, ui: &Ui| {
                let is_it = of.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
                if is_it {
                    of.request_focus();
                }
                is_it
            };
            let sought = field(&mut self.sought, sought, SOUGHT, ui);
            goes_on |= is_entered(&sought, ui);
            let files = seen.files.iter().enumerate();
            counts = files
                .map(|(k, of)| match self.is_seen(seen, k) {
                    true => self.places(of.text).len(),
                    false => 0,
                })
                .collect();
            let all: usize = counts.iter().sum();
            let mut here = self.places(seen.files[own].text).into_iter();
            let place = here.position(|of| of == *chosen);
            let before: usize = counts[..own].iter().sum();
            let says = match (place, all) {
                (_, 0) if self.sought.is_empty() => String::new(),
                (_, 0) => "none".to_string(),
                (Some(place), all) => format!("{} of {all}", before + place + 1),
                (None, all) => all.to_string(),
            };
            ui.weak(says);
            let button = |says: &str, keys: Option<&KeyboardShortcut>, ui: &mut Ui| {
                let of = ui.add_enabled(all > 0, egui::Button::new(says));
                match keys {
                    Some(keys) => of.on_hover_text(ui.ctx().format_shortcut(keys)),
                    None => of,
                }
                .clicked()
            };
            goes_back |= button("<", Some(&BEFORE), ui);
            goes_on |= button(">", Some(&NEXT), ui);
            ui.checkbox(&mut self.is_whole, WHOLE);
            if seen.files.len() > 1 {
                let of = ui.checkbox(&mut self.is_everywhere, EVERYWHERE);
                of.on_hover_text(ui.ctx().format_shortcut(&FINDS_ALL));
            }
            let by = field(&mut self.by, by, BY, ui);
            let is_entered = is_entered(&by, ui);
            let one = button(ONE, None, ui) || is_entered;
            let every_one = button(ALL, None, ui);
            if let Some((places, files)) = self.replaced {
                ui.weak(match files {
                    1 => format!("{places} replaced"),
                    _ => format!("{places} replaced in {files} files"),
                });
            }
            let is_out =
                |of: &Response| of.lost_focus() && ui.input(|input| input.key_pressed(Key::Escape));
            if is_out(&sought) || is_out(&by) || ui.button("x").clicked() {
                self.is_open = false;
                return Some(Does::Leaves);
            }
            if goes_back || goes_on || one || sought.changed() {
                self.replaced = None;
            }
            if every_one && all > 0 {
                return Some(self.replaces_all(seen));
            }
            if place.is_some() && one {
                return Some(self.replaces(seen, !is_entered));
            }
            let (k, place) = if goes_back {
                self.beside(seen, (own, chosen.start), true)
            } else if goes_on || one {
                self.beside(seen, (own, chosen.end), false)
            } else if sought.changed() {
                self.beside(seen, (own, chosen.start), false)
            } else {
                None
            }?;
            // Whoever goes on in another text from this one has the hand there.
            Some(Does::Chooses(k, place, seen.is_in_the_text && k != own))
        });
        let mut does = does.inner;
        if self.is_everywhere && counts.iter().any(|count| *count > 0) {
            ui.horizontal_wrapped(|ui| {
                for (k, of) in seen.files.iter().enumerate().filter(|of| counts[of.0] > 0) {
                    let of = ui.selectable_label(k == own, format!("{}  {}", of.title, counts[k]));
                    if of.clicked() {
                        let first = self.beside(seen, (k, 0), false);
                        does = first.map(|(k, place)| Does::Chooses(k, place, true));
                    }
                }
            });
        }
        does
    }

    /// The text with something else in the chosen place, where the next place is chosen.
    fn replaces(&self, seen: &Seen<'_>, is_done: bool) -> Does {
        let (own, place) = (seen.open, &seen.chosen);
        let text = seen.files[own].text;
        let then = [&text[..place.start], &self.by, &text[place.end..]].concat();
        let end = place.start + self.by.len();
        let mut files = seen.files.clone();
        files[own].text = &then;
        let after = Seen {
            files,
            chosen: end..end,
            ..*seen
        };
        let (k, place) = self
            .beside(&after, (own, end), false)
            .unwrap_or((own, end..end));
        Does::Writes(vec![(own, then.clone(), end)], k, place, is_done)
    }

    /// The texts with something else in all places. Each cursor stays where it is in what stands there.
    fn replaces_all(&mut self, seen: &Seen<'_>) -> Does {
        let own = seen.open;
        let (mut texts, mut places) = (Vec::new(), 0);
        let mut cursor = seen.chosen.end;
        let files = seen.files.iter().enumerate();
        for (k, of) in files.filter(|of| self.is_seen(seen, of.0)) {
            let found = self.places(of.text);
            if found.is_empty() {
                continue;
            }
            places += found.len();
            let at = if k == own { cursor } else { of.cursor };
            let (then, at) = self.instead(of.text, &found, at);
            if k == own {
                cursor = at;
            }
            texts.push((k, then, at));
        }
        self.replaced = Some((places, texts.len()));
        Does::Writes(texts, own, cursor..cursor, true)
    }

    /// The text with something else in these places, and where a cursor stands in it by now.
    fn instead(&self, text: &str, places: &[Range<usize>], from: usize) -> (String, usize) {
        let (mut then, mut at, mut cursor) = (String::new(), 0, None);
        for place in places {
            if from < place.end {
                cursor.get_or_insert(then.len() + from.clamp(at, place.start) - at);
            }
            then += &text[at..place.start];
            then += &self.by;
            at = place.end;
        }
        let cursor = cursor.unwrap_or(then.len() + from.max(at) - at);
        (then + &text[at..], cursor)
    }
}
