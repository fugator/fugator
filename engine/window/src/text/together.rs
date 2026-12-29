//! What one has changed in several files at once, so that one step takes it back in all of them.

use super::page::Page;

/// How many of them it knows.
const STEPS: usize = 20;

/// A file before a change and behind it.
pub(super) struct Changed {
    pub file: String,
    pub before: String,
    pub after: String,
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

    /// The number of the change that a step of this file takes back, or brings again. All of its files have to stand as it
    /// has left them: what one has typed since in one of them goes back first, and there alone.
    pub fn next(&self, goes: Goes, pages: &[Page], own: usize) -> Option<usize> {
        let changes = match goes {
            Goes::Back => &self.done,
            Goes::On => &self.undone,
        };
        let stands = |of: &Changed| {
            let page = pages.iter().find(|page| page.name == of.file);
            let there = if goes == Goes::Back {
                &of.after
            } else {
                &of.before
            };
            page.is_some_and(|page| page.text == *there)
        };
        let own = &pages.get(own)?.name;
        changes
            .iter()
            .rposition(|of| of.iter().any(|of| of.file == *own) && of.iter().all(stands))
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
