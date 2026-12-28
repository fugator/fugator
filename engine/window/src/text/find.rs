//! Finding something in the text of a file, and putting something else in its place.

use std::ops::Range;

use egui::text::{CCursor, CCursorRange};
use egui::{Id, Key, KeyboardShortcut, Modifiers, Response, TextEdit, Ui};
use fugator::lexed::is_in_a_word;

/// Look for something.
pub const FINDS: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::F);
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

/// How wide each of the two fields is, in points.
const WIDTH: f32 = 160.0;

/// What one looks for, and what is to stand there instead.
#[derive(Default)]
pub(super) struct Find {
    is_open: bool,
    sought: String,
    by: String,
    /// Whether it is not found within a word.
    is_whole: bool,
    /// What was chosen last in the text, as long as that stays as it is: in which field, and where.
    place: Option<(Id, Range<usize>)>,
}

/// What comes of the line that is open for it.
pub(super) enum Does {
    /// This is chosen in the text from now on.
    Chooses(Range<usize>),
    /// The text becomes this one, with this chosen in it. Whoever is through with that goes on in the text.
    Writes(String, Range<usize>, bool),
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
    pub fn opens(&mut self, text: &str, chosen: &Range<usize>, ui: &Ui) {
        self.is_open = true;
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
        self.place = None;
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

    /// Shows the line for this text in which this is chosen. Its keys count also while one has the hand in the text.
    pub fn shows(
        &mut self,
        text: &str,
        chosen: &Range<usize>,
        is_in_the_text: bool,
        ui: &mut Ui,
    ) -> Option<Does> {
        let is_here = self.has_the_hand(ui);
        let key = |of: &KeyboardShortcut| ui.input_mut(|input| input.consume_shortcut(of));
        // Whoever holds Shift for the one before has pressed the other one, too.
        let back = KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter);
        let mut goes_back = (is_here || is_in_the_text) && key(&BEFORE) || is_here && key(&back);
        let mut goes_on = (is_here || is_in_the_text) && key(&NEXT);
        ui.horizontal_wrapped(|ui| {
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
            let places = self.places(text);
            let own = places.iter().position(|of| of == chosen);
            let says = match (own, places.len()) {
                (_, 0) if self.sought.is_empty() => String::new(),
                (_, 0) => "none".to_string(),
                (Some(own), all) => format!("{} of {all}", own + 1),
                (None, all) => all.to_string(),
            };
            ui.weak(says);
            let is_there = !places.is_empty();
            let button = |says: &str, keys: Option<&KeyboardShortcut>, ui: &mut Ui| {
                let of = ui.add_enabled(is_there, egui::Button::new(says));
                match keys {
                    Some(keys) => of.on_hover_text(ui.ctx().format_shortcut(keys)),
                    None => of,
                }
                .clicked()
            };
            goes_back |= button("<", Some(&BEFORE), ui);
            goes_on |= button(">", Some(&NEXT), ui);
            ui.checkbox(&mut self.is_whole, WHOLE);
            let by = field(&mut self.by, by, BY, ui);
            let is_entered = is_entered(&by, ui);
            let one = button(ONE, None, ui) || is_entered;
            let all = button(ALL, None, ui);
            let is_out =
                |of: &Response| of.lost_focus() && ui.input(|input| input.key_pressed(Key::Escape));
            if is_out(&sought) || is_out(&by) || ui.button("x").clicked() {
                self.is_open = false;
                return Some(Does::Leaves);
            }
            if all && is_there {
                return Some(self.replaces_all(text, &places, chosen));
            }
            if let Some(own) = own.filter(|_| one) {
                return Some(self.replaces(text, &places[own], !is_entered));
            }
            let place = if goes_back {
                before(&places, chosen.start)
            } else if goes_on || one {
                next(&places, chosen.end)
            } else if sought.changed() {
                next(&places, chosen.start)
            } else {
                None
            };
            place.map(Does::Chooses)
        })
        .inner
    }

    /// The text with something else in this place, where the next place is chosen.
    fn replaces(&self, text: &str, place: &Range<usize>, is_done: bool) -> Does {
        let then = [&text[..place.start], &self.by, &text[place.end..]].concat();
        let end = place.start + self.by.len();
        let chosen = next(&self.places(&then), end).unwrap_or(end..end);
        Does::Writes(then, chosen, is_done)
    }

    /// The text with something else in all these places. The cursor stays where it is in what stands there.
    fn replaces_all(&self, text: &str, places: &[Range<usize>], chosen: &Range<usize>) -> Does {
        let (mut then, mut at, mut cursor) = (String::new(), 0, None);
        for place in places {
            if chosen.end < place.end {
                cursor.get_or_insert(then.len() + chosen.end.clamp(at, place.start) - at);
            }
            then += &text[at..place.start];
            then += &self.by;
            at = place.end;
        }
        let cursor = cursor.unwrap_or(then.len() + chosen.end.max(at) - at);
        then += &text[at..];
        Does::Writes(then, cursor..cursor, true)
    }
}

/// The first of these places from here on, or else the first of all.
fn next(places: &[Range<usize>], at: usize) -> Option<Range<usize>> {
    let behind = places.partition_point(|of| of.start < at);
    places.get(behind).or(places.first()).cloned()
}

/// The last of these places up to here, or else the last of all.
fn before(places: &[Range<usize>], at: usize) -> Option<Range<usize>> {
    let before = places.partition_point(|of| of.end <= at);
    let before = before.checked_sub(1).map(|k| &places[k]);
    before.or(places.last()).cloned()
}
