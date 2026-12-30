//! Giving a name another one everywhere in the program, in what one sees of its files, sent or not.

use std::collections::BTreeSet;

use egui::text::CCursor;
use egui::text_selection::CCursorRange;
use egui::{Id, Key, KeyboardShortcut, Modifiers, TextEdit, Ui};
use fugator::edit::{Beside, Refusal, Splice, everywhere, places};
use fugator::links::links;
use fugator::project::Project;

use super::NOWHERE;
use super::find::{WIDTH, Written};
use super::lines::{Hunk, moved};
use super::page::Page;
use super::ways::{Step, as_typed};

/// Open the line in which the name at the cursor gets another one.
pub const RENAMES: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::F2);

/// The button that does the same, what stands in the field for the new name, and the button that gives it.
pub const RENAME: &str = "rename";
pub const NEW_NAME: &str = "new name";
pub const GIVES: &str = "rename everywhere";

/// What the line says where the name is not there any more.
pub const GONE: &str = "this name does not stand there any more.";

/// The line in which a name gets another one.
pub(super) struct Naming {
    /// Where one has asked for it.
    from: Step,
    name: String,
    typed: String,
    /// In how many places it stands, and in how many files.
    stands: (usize, usize),
    /// Why it cannot have the name that was typed last.
    problem: Option<String>,
}

/// What comes of the line.
pub(super) enum Named {
    /// These files get other texts, and this is another one by it as well.
    Everywhere(Vec<Written>, Vec<Beside>),
    /// It closes.
    Leaves,
}

/// The pieces of the program that a name stands in, each with the number of its file.
fn in_files(of: &Project, pages: &[Page], splices: Vec<Splice>) -> Option<Vec<(usize, Splice)>> {
    let own = splices.into_iter().map(|splice| {
        let (file, range) = of.placed(splice.range)?;
        let k = pages.iter().position(|page| page.name == file.name)?;
        let text = splice.text;
        Some((k, Splice { range, text }))
    });
    own.collect()
}

impl Naming {
    fn field() -> Id {
        Id::unique("the new name")
    }

    /// Opens the line for the name at a place, or says why there is none.
    pub fn of(project: &Project, pages: &[Page], from: Step, ui: &Ui) -> Result<Naming, String> {
        let unread = || Refusal::Unread.to_string();
        let (k, at) = from.by_now(pages).ok_or_else(unread)?;
        let of = as_typed(project, pages).ok_or_else(unread)?;
        let text = of.written();
        links(text).ok_or_else(unread)?;
        let place = of.written_at(&pages[k].name, at).ok_or_else(unread)?;
        let there = places(text, place).ok_or(NOWHERE)?;
        let name = text[there[0].clone()].to_string();
        let files = there.iter().filter_map(|of_it| of.placed(of_it.clone()));
        let files: BTreeSet<&str> = files.map(|(file, _)| file.name.as_str()).collect();
        // It is typed over the old one, which is chosen for that.
        let mut state = TextEdit::load_state(ui.ctx(), Self::field()).unwrap_or_default();
        let all = CCursor::new(name.chars().count());
        let all = CCursorRange::two(CCursor::default(), all);
        state.cursor.set_char_range(Some(all));
        TextEdit::store_state(ui.ctx(), Self::field(), state);
        ui.memory_mut(|of| of.request_focus(Self::field()));
        Ok(Naming {
            from,
            typed: name.clone(),
            name,
            stands: (there.len(), files.len()),
            problem: None,
        })
    }

    /// What there is to say when it has the new name.
    pub fn is_given(&self, beside: &[Beside]) -> String {
        let beside = beside.iter().map(|of| format!("; {of}"));
        let beside: String = beside.collect();
        format!("{}: {}{beside}", self.typed.trim(), self.stands())
    }

    /// In how many places of how many files the name stands.
    fn stands(&self) -> String {
        let count = |of: usize, one: &str| match of {
            1 => format!("1 {one}"),
            _ => format!("{of} {one}s"),
        };
        let (places, files) = self.stands;
        format!("{} in {}", count(places, "place"), count(files, "file"))
    }

    /// Where one has asked for it.
    pub fn from(&self) -> &Step {
        &self.from
    }

    /// Shows the line. `cursor` says where the cursor of a page stands.
    pub fn shows(
        &mut self,
        project: &Project,
        pages: &[Page],
        cursor: impl Fn(&Page) -> usize,
        ui: &mut Ui,
    ) -> Option<Named> {
        let asked = ui.horizontal_wrapped(|ui| {
            ui.label(&self.name);
            let field = TextEdit::singleline(&mut self.typed).id(Self::field());
            let field = field.hint_text(NEW_NAME).code_editor();
            let field = ui.add(field.lock_focus(false).desired_width(WIDTH));
            if field.changed() {
                self.problem = None;
            }
            ui.weak(self.stands());
            let left = |key: Key| field.lost_focus() && ui.input(|input| input.key_pressed(key));
            let is_left = left(Key::Escape);
            let is_entered = left(Key::Enter);
            let is_given = ui.button(GIVES).clicked() || is_entered;
            if let Some(problem) = &self.problem {
                ui.colored_label(ui.visuals().warn_fg_color, problem);
            }
            if ui.button("x").clicked() || is_left {
                return Some(false);
            }
            is_given.then_some(true)
        });
        if !asked.inner? {
            return Some(Named::Leaves);
        }
        match self.given(project, pages, cursor) {
            Ok((texts, beside)) => Some(Named::Everywhere(texts, beside)),
            Err(problem) => {
                self.problem = Some(problem);
                // One has it under the hand to type another one.
                ui.memory_mut(|of| of.request_focus(Self::field()));
                None
            }
        }
    }

    /// The texts of the files in which it has the new name, and what else is another one by that.
    fn given(
        &self,
        project: &Project,
        pages: &[Page],
        cursor: impl Fn(&Page) -> usize,
    ) -> Result<(Vec<Written>, Vec<Beside>), String> {
        let unread = || Refusal::Unread.to_string();
        let (k, at) = self.from.by_now(pages).ok_or_else(unread)?;
        let of = as_typed(project, pages).ok_or_else(unread)?;
        let place = of.written_at(&pages[k].name, at).ok_or_else(unread)?;
        // Somebody else can have written another name there since the line was opened.
        let there = places(of.written(), place).unwrap_or_default();
        if there.first().map(|of_it| &of.written()[of_it.clone()]) != Some(&self.name) {
            return Err(format!("{}: {GONE}", self.name));
        }
        let given = everywhere(of.written(), place, self.typed.trim());
        let given = given.map_err(|refusal| refusal.to_string())?;
        let splices = in_files(&of, pages, given.splices).ok_or_else(unread)?;
        let mut texts = Vec::new();
        for file in splices.chunk_by(|a, b| a.0 == b.0) {
            let k = file[0].0;
            let (mut text, mut hunks) = (String::new(), Vec::new());
            let (before, mut at) = (&pages[k].text, 0);
            for (_, splice) in file {
                let was = splice.range.clone();
                text += &before[at..was.start];
                at = was.end;
                let is = text.len()..text.len() + splice.text.len();
                text += &splice.text;
                hunks.push(Hunk { was, is });
            }
            text += &before[at..];
            let at = moved(&hunks, cursor(&pages[k]));
            texts.push((k, text, at));
        }
        Ok((texts, given.beside))
    }
}
