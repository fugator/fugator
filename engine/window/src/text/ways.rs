//! The ways through the text: from a name to the place that gives it, and back to where one was.

use std::ops::Range;

use egui::{Key, KeyboardShortcut, Modifiers};
use fugator::links::{link_at, links};
use fugator::project::Project;

use super::lines::{hunks, moved};
use super::page::Page;

/// Go to the place that gives the name at the cursor. A click with the other key held does the same.
pub const DEFINES: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::F12);
/// Go back to where one was before that.
pub const RETURNS: KeyboardShortcut = KeyboardShortcut::new(Modifiers::ALT, Key::ArrowLeft);

/// The buttons that do the same.
pub const TO_IT: &str = "definition";
pub const BACK: &str = "back";

/// How many steps back it knows.
const STEPS: usize = 100;

/// Where one wants to go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    /// To the place that gives the name here.
    From(usize),
    Back,
}

/// A place in the text of a file, as that was when one left it.
struct Step {
    file: String,
    text: String,
    at: usize,
}

/// The places from which one has gone, the last one last.
#[derive(Default)]
pub(super) struct Ways(Vec<Step>);

impl Ways {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// One leaves this place.
    pub fn leaves(&mut self, page: &Page, at: usize) {
        if self.0.len() == STEPS {
            self.0.remove(0);
        }
        self.0.push(Step {
            file: page.name.clone(),
            text: page.text.clone(),
            at,
        });
    }

    /// The number of the file from which one has gone last, and where that place is by now. A file that is gone is passed
    /// over.
    pub fn back(&mut self, pages: &[Page]) -> Option<(usize, usize)> {
        while let Some(step) = self.0.pop() {
            if let Some(k) = pages.iter().position(|of| of.name == step.file) {
                let at = moved(&hunks(&step.text, &pages[k].text), step.at);
                return Some((k, at));
            }
        }
        None
    }
}

/// The number of the file that gives the name at this place of a page, and where in it. What one sees counts, sent or not;
/// where nobody can read that, it is what the program has.
pub(super) fn definition(
    project: &Project,
    pages: &[Page],
    page: &Page,
    at: usize,
) -> Option<(usize, usize)> {
    let number = |name: &str| pages.iter().position(|of| of.name == name);
    let typed = project.with_texts(|name| Some(&pages[number(name)?].text));
    if let Some((links, of)) = typed.and_then(|of| Some((links(of.written())?, of))) {
        let link = link_at(&links, of.written_at(&page.name, at)?)?;
        let (file, to) = of.placed(link.to.clone())?;
        return Some((number(&file.name)?, to.start));
    }
    let links = links(project.written())?;
    let from = page.marked(at).piece.start;
    let link = link_at(&links, project.written_at(&page.name, from)?)?;
    let there = |piece: &Range<usize>| {
        let (file, piece) = project.placed(piece.clone())?;
        let k = number(&file.name)?;
        Some((k, pages[k].places().piece(&file.text, piece)?))
    };
    // A word that somebody has typed since is none of the program.
    let (_, word) = there(&link.word)?;
    let is_it = word.start <= at && at <= word.end;
    let (k, to) = there(&link.to).filter(|_| is_it)?;
    Some((k, to.start))
}
