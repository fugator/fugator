//! What one has changed in several files at once, so that one step takes it back in all of them.

use super::page::Page;

/// What the area says where a step goes back in this file alone, before the names of the others.
pub const ALONE: &str = "One step went back only here, as this has another text since:";

/// How many of them it knows.
const STEPS: usize = 20;

/// A file before a change and behind it.
pub(super) struct Changed {
    pub file: String,
    pub before: String,
    pub after: String,
}

impl Changed {
    /// Whether the file has this one of its texts.
    fn stands(&self, pages: &[Page], text: fn(&Changed) -> &String) -> bool {
        let page = pages.iter().find(|page| page.name == self.file);
        page.is_some_and(|page| page.text == *text(self))
    }
}

/// The changes that hold, and those that were taken back, the last one last.
#[derive(Default)]
pub(super) struct Together {
    done: Vec<Vec<Changed>>,
    undone: Vec<Vec<Changed>>,
}

/// Which way a step goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Goes {
    Back,
    On,
}

impl Together {
    /// This was changed at once.
    pub fn has(&mut self, change: Vec<Changed>) {
        if change.len() < 2 {
            return;
        }
        if self.done.len() == STEPS {
            self.done.remove(0);
        }
        self.done.push(change);
        self.undone.clear();
    }

    /// Whoever types on behind a step back has nothing any more that would come again.
    pub fn looks(&mut self, pages: &[Page]) {
        let is_there = |of: &Changed| of.stands(pages, |of| &of.before);
        self.undone.retain(|of| of.iter().all(is_there));
    }

    /// The number of the change that a step of this file could take back, or bring again.
    pub fn next(&self, goes: Goes, own: &str) -> Option<usize> {
        let changes = match goes {
            Goes::Back => &self.done,
            Goes::On => &self.undone,
        };
        let is_in = |of: &Vec<Changed>| of.iter().any(|of| of.file == *own);
        changes.iter().rposition(is_in)
    }

    /// The text that this file had before the change, where it stands as that has left it, and the files of the change that do
    /// not any more.
    pub fn alone(&self, number: usize, own: &str, pages: &[Page]) -> Option<(&String, Vec<&str>)> {
        let change = &self.done[number];
        let stands = |of: &&Changed| of.stands(pages, |of| &of.after);
        let own = change.iter().find(|of| of.file == own).filter(stands)?;
        let others = change.iter().filter(|of| !stands(of));
        let others = others.map(|of| of.file.as_str()).collect();
        Some((&own.before, others))
    }

    /// This file has gone back alone, and the change is one of the other files from here on.
    pub fn is_without(&mut self, number: usize, own: &str) {
        self.done[number].retain(|of| of.file != own);
    }

    /// Goes this step: the files, each with the text that it gets.
    pub fn steps(&mut self, goes: Goes, number: usize, pages: &[Page]) -> Vec<(usize, String)> {
        let (from, to) = match goes {
            Goes::Back => (&mut self.done, &mut self.undone),
            Goes::On => (&mut self.undone, &mut self.done),
        };
        let change = from.remove(number);
        let texts = change.iter().filter_map(|of| {
            let k = pages.iter().position(|page| page.name == of.file)?;
            let there = if goes == Goes::Back {
                &of.before
            } else {
                &of.after
            };
            Some((k, there.clone()))
        });
        let texts = texts.collect();
        to.push(change);
        texts
    }
}
