//! A file of the program in the area of the text: what stands in it, and what somebody has typed over that and not sent
//! yet. The file can change meanwhile, by a gesture in the graph or by another editor; neither the one nor the other gets
//! lost.

use std::ops::Range;
use std::path::PathBuf;
use std::time::SystemTime;

use fugator::files::{put_back, told};
use fugator::project::File;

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
}

/// Where a text is another one than before: there and there it is the same, and between them this stood and that stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Hunk {
    was: Range<usize>,
    is: Range<usize>,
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
        }
    }

    /// Whether somebody has typed here what is not sent yet.
    pub fn is_typed(&self) -> bool {
        self.text != self.from
    }

    /// Looks at the file when it is time to, and gives the text that one saw before, where one sees another one by that.
    pub fn looks(&mut self, now: f64) -> Option<String> {
        if now < self.next {
            return None;
        }
        self.next = now + PATIENCE;
        let look = std::fs::metadata(&self.name).ok();
        let look = look.map(|of| (of.len(), of.modified().ok()));
        if look != self.look {
            (self.look, self.settles) = (look, SETTLES);
        }
        self.settles = self.settles.checked_sub(1)?;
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
        self.comes()
    }

    /// The text that stands in the file by now takes the place of the one before, and what is typed goes into it.
    fn comes(&mut self) -> Option<String> {
        let other = seen(self.other.as_ref()?);
        let text = if self.is_typed() && self.text != other {
            let Some(both) = merged(&self.from, &self.text, &other) else {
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

    /// What stands in the file counts, and not what is typed.
    pub fn takes_the_file(&mut self) -> Option<String> {
        let other = seen(self.other.as_ref()?);
        self.has(other.clone());
        Some(std::mem::replace(&mut self.text, other))
    }

    /// What is typed counts, and not what stands in the file: it takes the place of that once one sends it.
    pub fn keeps_its_own(&mut self) {
        if let Some(other) = &self.other {
            let other = seen(other);
            self.has(other);
        }
    }

    /// Writes what is typed into the file, unless that has changed in the same place meanwhile. It gives the text that one saw
    /// before, where one sees another one by that.
    pub fn sends(&mut self) -> Option<String> {
        let path = PathBuf::from(&self.name);
        let read = match std::fs::read_to_string(&path) {
            Ok(read) => read,
            Err(problem) => {
                self.says = Some(told(&path, &problem));
                return None;
            }
        };
        self.says = None;
        let mut before = None;
        if read != self.raw {
            self.other = Some(read);
            before = self.comes();
        }
        if self.is_torn || !self.is_typed() {
            return before;
        }
        let to = self.written();
        match put_back(&path, &self.raw, &to) {
            Ok(()) => {
                (self.raw, self.other) = (to, None);
                self.from.clone_from(&self.text);
            }
            Err(problem) => self.says = Some(problem),
        }
        before
    }

    /// The text of the file with what is typed. What nobody has typed over stays as it is, to the byte.
    fn written(&self) -> String {
        let Some(typed) = self.typed() else {
            return self.raw.clone();
        };
        let is = match self.raw.contains(ENDS) {
            true => self.text[typed.is].replace('\n', ENDS),
            false => self.text[typed.is].to_string(),
        };
        let [start, end] = [typed.was.start, typed.was.end].map(|at| self.in_the_file(at));
        format!("{}{is}{}", &self.raw[..start], &self.raw[end..])
    }

    /// Where in the file a place of the text stands that one sees of it.
    fn in_the_file(&self, at: usize) -> usize {
        let ends = self.raw.match_indices(ENDS).zip(0..);
        at + ends
            .take_while(|((own, _), before)| own - before < at)
            .count()
    }

    /// Where somebody has typed.
    pub fn typed(&self) -> Option<Hunk> {
        Hunk::between(&self.from, &self.text)
    }

    /// Where in the text that one sees a line of the file stands, counted from 1; none where it is no longer there.
    pub fn line(&self, line: u32) -> Option<usize> {
        let line = usize::try_from(line).ok()?.checked_sub(1)?;
        let begins = std::iter::once(0).chain(self.from.match_indices('\n').map(|(at, _)| at + 1));
        let at = begins.into_iter().nth(line)?;
        let at = self.typed().map_or(at, |typed| typed.moved(at));
        Some(self.text[..at].matches('\n').count())
    }

    /// Where in the text that one sees a piece of this text stands, which is that of the file as the program has it; none
    /// where that is another one by now, or somebody has typed in there.
    pub fn piece(&self, text: &str, piece: Range<usize>) -> Option<Range<usize>> {
        // The program can have another sign in the place of a `;`, as a line that divides a block.
        let mut signs = text.bytes().zip(self.raw.bytes());
        let is_the_same = text.len() == self.raw.len() && signs.all(|(a, b)| a == b || b == b';');
        if !is_the_same || !text.is_char_boundary(piece.start) {
            return None;
        }
        let at = |at: usize| at - self.raw.get(..at).map_or(0, |of| of.matches(ENDS).count());
        let piece = at(piece.start)..at(piece.end);
        match self.typed() {
            None => Some(piece),
            Some(typed) if piece.end <= typed.was.start => Some(piece),
            Some(typed) if typed.was.end <= piece.start => {
                Some(typed.moved(piece.start)..typed.moved(piece.end))
            }
            Some(_) => None,
        }
    }
}

impl Hunk {
    /// None where the two are the same.
    pub fn between(before: &str, after: &str) -> Option<Hunk> {
        if before == after {
            return None;
        }
        let same = before
            .chars()
            .zip(after.chars())
            .take_while(|(a, b)| a == b);
        let start: usize = same.map(|(a, _)| a.len_utf8()).sum();
        let (old, new) = (&before[start..], &after[start..]);
        let same = old.chars().rev().zip(new.chars().rev());
        let same = same.take_while(|(a, b)| a == b);
        let end: usize = same.map(|(a, _)| a.len_utf8()).sum();
        Some(Hunk {
            was: start..before.len() - end,
            is: start..after.len() - end,
        })
    }

    /// Where a place of the text before stands by now; one that is gone stands where the other text ends that is there.
    pub fn moved(&self, at: usize) -> usize {
        if at >= self.was.end {
            at - self.was.end + self.is.end
        } else if at <= self.was.start {
            at
        } else {
            self.is.end
        }
    }

    /// Its lines in the text before, from the beginning of the first to the end of the last.
    fn lines(&self, before: &str) -> Range<usize> {
        let start = before[..self.was.start].rfind('\n').map_or(0, |at| at + 1);
        let end = before[self.was.end..].find('\n');
        start..end.map_or(before.len(), |at| self.was.end + at)
    }
}

/// A text as one sees it.
fn seen(raw: &str) -> String {
    raw.replace(ENDS, "\n")
}

/// The text with both of what two have made of it; none where they have changed the same line.
fn merged(from: &str, mine: &str, theirs: &str) -> Option<String> {
    let (a, b) = (Hunk::between(from, mine)?, Hunk::between(from, theirs)?);
    let (first, second) = (a.lines(from), b.lines(from));
    let is_first = first.end < second.start;
    if !is_first && second.end >= first.start {
        return None;
    }
    let (mine, theirs) = (
        (&a.was, &mine[a.is.clone()]),
        (&b.was, &theirs[b.is.clone()]),
    );
    let [(one, one_is), (two, two_is)] = if is_first {
        [mine, theirs]
    } else {
        [theirs, mine]
    };
    let mut both = from[..one.start].to_string();
    for of in [one_is, &from[one.end..two.start], two_is, &from[two.end..]] {
        both += of;
    }
    Some(both)
}
