//! A file of the program in the area of the text: what stands in it, and what somebody has typed over that and not sent
//! yet. The file can change meanwhile, by a gesture in the graph or by another editor; neither the one nor the other gets
//! lost.

use std::ops::Range;
use std::path::PathBuf;
use std::time::SystemTime;

use fugator::files::{Rewritten, told};
use fugator::project::File;

use super::Marked;
use super::lines::{Counts, Hunk, hunks, merged, moved};

/// How a line can end in a file, beside `\n`.
const ENDS: &str = "\r\n";

/// How long it waits between two looks at the file, in seconds.
pub(super) const PATIENCE: f64 = 0.1;
/// How many looks behind a change read the file, although it looks the same: a file can change twice within what a clock
/// tells apart.
const SETTLES: u32 = 25;

/// What the area says when the file has changed elsewhere, and what one has typed stands in the new text.
pub const BOTH: &str = "The file has changed meanwhile; what is typed here stands in its new text.";
/// What it says when the file has changed where one types.
pub const TORN: &str = "The file has changed meanwhile in the same place, so nothing is sent.";

pub(super) struct Page {
    pub name: String,
    /// What stands in the file, as far as it is known here.
    raw: String,
    /// The same as one sees it: each line ends with one sign.
    from: String,
    /// What one sees, and types.
    pub text: String,
    /// What stands in the file by now, where that is another text.
    other: Option<String>,
    /// Whether that has changed where one has typed, so that one has to say which of the two counts.
    pub is_torn: bool,
    /// What there is to say about the file.
    pub says: Option<String>,
    /// How the file looked from outside, and how many looks to come still read it.
    look: Option<(u64, Option<SystemTime>)>,
    settles: u32,
    /// When it is looked at again.
    next: f64,
    /// Whether what the field still knows of a file with this name is from before.
    pub is_new: bool,
    /// Whether somebody was told that this is not sent, and has not typed since.
    pub is_told: bool,
}

impl Page {
    /// The file as it is there, or else as the program has it.
    pub fn of(file: &File) -> Page {
        let raw = std::fs::read_to_string(&file.name).unwrap_or_else(|_| file.text.clone());
        let from = seen(&raw);
        Page {
            name: file.name.clone(),
            raw,
            text: from.clone(),
            from,
            other: None,
            is_torn: false,
            says: None,
            look: None,
            settles: SETTLES,
            next: 0.0,
            is_new: true,
            is_told: false,
        }
    }

    /// Whether somebody has typed here what is not sent yet.
    pub fn is_typed(&self) -> bool {
        self.text != self.from
    }

    /// Looks at the file when it is time to, and gives the text that one saw before, where one sees another one by that.
    pub fn looks(&mut self, now: f64) -> Option<String> {
        // Behind a lost graphics card the time begins anew.
        if now < self.next && self.next < now + 2.0 * PATIENCE {
            return None;
        }
        self.next = now + PATIENCE;
        let look = std::fs::metadata(&self.name).ok();
        let look = look.map(|of| (of.len(), of.modified().ok()));
        if look != self.look {
            (self.look, self.settles) = (look, SETTLES);
        }
        if self.settles == 0 {
            // What one types meanwhile can make room for what has changed.
            return if self.is_torn { self.comes(None) } else { None };
        }
        self.settles -= 1;
        // Where nobody can read it one is told so when one sends.
        let read = std::fs::read_to_string(&self.name).ok()?;
        if read == self.raw {
            (self.other, self.is_torn) = (None, false);
            return None;
        }
        // Whoever writes a file does not always do so at once, so it has to stand still for a while.
        if self.other.as_ref() != Some(&read) {
            self.other = Some(read);
            return None;
        }
        self.comes(None)
    }

    /// The text that stands in the file by now takes the place of the one before, and what is typed goes into it. Where both
    /// have changed the same one has to say what counts there. It gives the text that one saw before, where one sees another
    /// one by that.
    pub fn comes(&mut self, counts: Option<Counts>) -> Option<String> {
        let other = seen(self.other.as_ref()?);
        if other == self.from {
            // Only the ends of its lines are other ones.
            self.has(other);
            return None;
        }
        let text = if self.is_typed() && self.text != other {
            let Some(both) = merged(&self.from, &self.text, &other, counts) else {
                self.is_torn = true;
                return None;
            };
            self.says = Some(BOTH.to_string());
            both
        } else {
            other.clone()
        };
        self.has(other);
        Some(std::mem::replace(&mut self.text, text))
    }

    /// What stands in the file by now is what everything here goes by.
    fn has(&mut self, from: String) {
        self.raw = self.other.take().unwrap_or_default();
        self.from = from;
        self.is_torn = false;
    }

    /// Looks at the file before what is typed is written into it, and says whether that can be: not where the file has changed
    /// in the same place meanwhile. It gives the text that one saw before, too, where one sees another one by that.
    pub fn is_ready(&mut self) -> (bool, Option<String>) {
        let path = PathBuf::from(&self.name);
        let read = match std::fs::read_to_string(&path) {
            Ok(read) => read,
            Err(problem) => {
                self.says = Some(told(&path, &problem));
                return (false, None);
            }
        };
        self.says = None;
        let mut before = None;
        if read != self.raw {
            self.other = Some(read);
            before = self.comes(None);
        }
        (!self.is_torn, before)
    }

    /// What is typed, as it goes into the file; none where nothing is.
    pub fn typed_over(&self) -> Option<Rewritten> {
        self.is_typed().then(|| Rewritten {
            path: PathBuf::from(&self.name),
            from: self.raw.clone(),
            to: self.written(),
        })
    }

    /// This stands in the file now. It gives the text that one saw before, where one sees another one by that.
    pub fn is_sent(&mut self, written: String) -> Option<String> {
        self.from = seen(&written);
        (self.raw, self.other) = (written, None);
        // An end of a line can have come together from two signs.
        let is_another = self.from != self.text;
        is_another.then(|| std::mem::replace(&mut self.text, self.from.clone()))
    }

    /// The text of the file with what is typed. What nobody has typed over stays as it is, to the byte.
    fn written(&self) -> String {
        let ends = self.ends();
        let in_the_file = |at: usize| at + ends.partition_point(|end| *end < at);
        let (mut out, mut at) = (String::new(), 0);
        for Hunk { was, is } in self.typed() {
            let [start, end] = [was.start, was.end].map(in_the_file);
            out += &self.raw[at..start];
            // A new line ends as the one does in which it stands, or as the one before that.
            let line = self.raw[start..].find('\n').map(|k| start + k);
            let line = line.or(self.raw[..start].rfind('\n'));
            match line.is_some_and(|at| self.raw[..at].ends_with('\r')) {
                true => out += &self.text[is].replace('\n', ENDS),
                false => out += &self.text[is],
            }
            at = end;
        }
        out + &self.raw[at..]
    }

    /// Where the lines end behind which the file has one sign more than the text that one sees of it.
    fn ends(&self) -> Vec<usize> {
        let ends = self.raw.match_indices(ENDS).zip(0..);
        ends.map(|((at, _), before)| at - before).collect()
    }

    /// This place of the text that one sees, as it is in the file: where one has typed there, right behind that.
    pub fn marked(&self, at: usize) -> Marked {
        let back = |Hunk { was, is }| Hunk { was: is, is: was };
        let typed: Vec<Hunk> = self.typed().into_iter().map(back).collect();
        let at = moved(&typed, at);
        let at = at + self.ends().partition_point(|end| *end < at);
        Marked {
            file: self.name.clone(),
            text: self.raw.clone(),
            piece: at..at,
        }
    }

    /// Where somebody has typed.
    fn typed(&self) -> Vec<Hunk> {
        hunks(&self.from, &self.text)
    }

    /// Where the lines of the file stand by now, and all else in it.
    pub fn places(&self) -> Places<'_> {
        Places {
            page: self,
            typed: self.typed(),
            was: begins(&self.from),
            is: begins(&self.text),
        }
    }
}

/// Where in the text that one sees everything stands that stands in the file.
pub(super) struct Places<'p> {
    page: &'p Page,
    typed: Vec<Hunk>,
    /// Where each line begins, in the file and in what one sees.
    was: Vec<usize>,
    is: Vec<usize>,
}

impl Places<'_> {
    /// The line that this one of the file is by now, counted from 0; that of the file is counted from 1. None where the file
    /// has no such line.
    pub fn line(&self, line: u32) -> Option<usize> {
        let line = usize::try_from(line).ok()?.checked_sub(1)?;
        let at = moved(&self.typed, *self.was.get(line)?);
        Some(self.is.partition_point(|begin| *begin <= at) - 1)
    }

    /// Where a piece of this text stands, which is that of the file as the program has it; none where that is another one by
    /// now, or somebody has typed in there.
    pub fn piece(&self, text: &str, piece: Range<usize>) -> Option<Range<usize>> {
        let raw = &self.page.raw;
        if !is_the_same(text, raw) || !text.is_char_boundary(piece.start) {
            return None;
        }
        let at = |at: usize| at - raw.get(..at).map_or(0, |of| of.matches(ENDS).count());
        let piece = at(piece.start)..at(piece.end);
        let is_beside = |of: &Hunk| of.was.end <= piece.start || piece.end <= of.was.start;
        let start = moved(&self.typed, piece.start);
        let is_whole = self.typed.iter().all(is_beside);
        is_whole.then_some(start..start + piece.len())
    }
}

/// Whether the text of a file as the program has it is that which stands there. The program can have another sign in the
/// place of a `;`, as a line that divides a block.
pub fn is_the_same(of_the_program: &str, there: &str) -> bool {
    let mut signs = of_the_program.bytes().zip(there.bytes());
    of_the_program.len() == there.len() && signs.all(|(a, b)| a == b || b == b';')
}

/// A text as one sees it.
fn seen(raw: &str) -> String {
    raw.replace(ENDS, "\n")
}

/// Where each line of a text begins.
pub(super) fn begins(text: &str) -> Vec<usize> {
    let behind = text.match_indices('\n').map(|(at, _)| at + 1);
    std::iter::once(0).chain(behind).collect()
}
