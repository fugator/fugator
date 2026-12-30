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
pub(super) enum Way {
    /// To the place that gives the name here.
    From(Step),
    Back,
}

/// A place in the text of a file, as that was when one was there.
pub(super) struct Step {
    file: String,
    text: String,
    at: usize,
}

impl Step {
    pub fn at(page: &Page, at: usize) -> Step {
        Step {
            file: page.name.clone(),
            text: page.text.clone(),
            at,
        }
    }

    /// The number of that file, and where the place is by now, as lines come and go. None where the file is gone.
    pub fn by_now(&self, pages: &[Page]) -> Option<(usize, usize)> {
        let k = pages.iter().position(|of| of.name == self.file)?;
        Some((k, moved(&hunks(&self.text, &pages[k].text), self.at)))
    }
}

/// The places from which one has gone, the last one last.
#[derive(Default)]
pub(super) struct Ways(Vec<Step>);

impl Ways {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// One leaves this place.
    pub fn leaves(&mut self, step: Step) {
        if self.0.len() == STEPS {
            self.0.remove(0);
        }
        self.0.push(step);
    }

    /// The number of the file from which one has gone last, and where that place is by now. A file that is gone is passed
    /// over.
    pub fn back(&mut self, pages: &[Page]) -> Option<(usize, usize)> {
        while let Some(step) = self.0.pop() {
            if let Some(there) = step.by_now(pages) {
                return Some(there);
            }
        }
        None
    }
}

/// The program as one sees it in its files, sent or not.
pub(super) fn as_typed(project: &Project, pages: &[Page]) -> Option<Project> {
    let page = |name: &str| pages.iter().find(|of| of.name == name);
    project.with_texts(|name| Some(&page(name)?.text))
}

/// The number of the file that gives the name at this place of a page, and where in it. What one sees counts, sent or not;
/// where nobody can read that, it is what the program has.
pub(super) fn definition(
    project: &Project,
    pages: &[Page],
    page: &Page,
    at: usize,
) -> Option<(usize, Range<usize>)> {
    let number = |name: &str| pages.iter().position(|of| of.name == name);
    if let Some((links, of)) =
        as_typed(project, pages).and_then(|of| Some((links(of.written())?, of)))
    {
        let link = link_at(&links, of.written_at(&page.name, at)?)?;
        let (file, to) = of.placed(link.to.clone())?;
        return Some((number(&file.name)?, to));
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
    there(&link.to).filter(|_| is_it)
}
