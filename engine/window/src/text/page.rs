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

/// How many lines it goes ahead in two texts together to find where they are the same again. What is farther apart counts
/// as one piece.
const AHEAD: usize = 400;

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
        if other == self.from {
            // Only the ends of its lines are other ones.
            self.has(other);
            return None;
        }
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
                self.from = seen(&to);
                (self.raw, self.other) = (to, None);
                // An end of a line can have come together from two signs.
                if self.from != self.text {
                    let text = std::mem::replace(&mut self.text, self.from.clone());
                    before.get_or_insert(text);
                }
            }
            Err(problem) => self.says = Some(problem),
        }
        before
    }

    /// The text of the file with what is typed. What nobody has typed over stays as it is, to the byte.
    fn written(&self) -> String {
        let (mut out, mut at) = (String::new(), 0);
        for Hunk { was, is } in self.typed() {
            let [start, end] = [was.start, was.end].map(|at| self.in_the_file(at));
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

    /// Where in the file a place of the text stands that one sees of it.
    fn in_the_file(&self, at: usize) -> usize {
        let ends = self.raw.match_indices(ENDS).zip(0..);
        at + ends
            .take_while(|((own, _), before)| own - before < at)
            .count()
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
        let at = self.moved(*self.was.get(line)?);
        Some(self.is.partition_point(|begin| *begin <= at) - 1)
    }

    /// Where a piece of this text stands, which is that of the file as the program has it; none where that is another one by
    /// now, or somebody has typed in there.
    pub fn piece(&self, text: &str, piece: Range<usize>) -> Option<Range<usize>> {
        let raw = &self.page.raw;
        // The program can have another sign in the place of a `;`, as a line that divides a block.
        let mut signs = text.bytes().zip(raw.bytes());
        let is_the_same = text.len() == raw.len() && signs.all(|(a, b)| a == b || b == b';');
        if !is_the_same || !text.is_char_boundary(piece.start) {
            return None;
        }
        let at = |at: usize| at - raw.get(..at).map_or(0, |of| of.matches(ENDS).count());
        let piece = at(piece.start)..at(piece.end);
        let is_beside = |of: &Hunk| of.was.end <= piece.start || piece.end <= of.was.start;
        let start = self.moved(piece.start);
        let is_whole = self.typed.iter().all(is_beside);
        is_whole.then_some(start..start + piece.len())
    }

    /// Where a place of the file stands by now.
    fn moved(&self, at: usize) -> usize {
        let behind = |of: &&Hunk| of.was.start < at || of.was.end <= at;
        let last = self.typed.iter().take_while(behind).last();
        last.map_or(at, |of| of.moved(at))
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

/// Where each line of a text begins.
fn begins(text: &str) -> Vec<usize> {
    let behind = text.match_indices('\n').map(|(at, _)| at + 1);
    std::iter::once(0).chain(behind).collect()
}

/// Where a text is another one than before, one piece behind the other. Lines that are the same lie between them, and where
/// as many are new as are gone each one is a piece of its own.
fn hunks(before: &str, after: &str) -> Vec<Hunk> {
    let Some(whole) = Hunk::between(before, after) else {
        return Vec::new();
    };
    let lines = whole.lines(before);
    // With the end of the last line, where it has one.
    let behind = before.len() - (lines.end + 1).min(before.len());
    let old = &before[lines.start..before.len() - behind];
    let new = &after[lines.start..after.len() - behind];
    let [old, new] = [old, new].map(|of| of.split_inclusive('\n').collect::<Vec<&str>>());
    let (mut old, mut new) = (&old[..], &new[..]);
    let (mut was, mut is) = (lines.start, lines.start);
    let mut hunks = Vec::new();
    while !(old.is_empty() && new.is_empty()) {
        // The nearest line that both have, however many are gone and new before it.
        let farthest = AHEAD.min(old.len() + new.len());
        let mut ahead = (0..=farthest).flat_map(|far| (0..=far).map(move |k| (k, far - k)));
        let is_there =
            |&(a, b): &(usize, usize)| old.get(a).is_some_and(|of| new.get(b) == Some(of));
        let (gone, come) = ahead.find(is_there).unwrap_or((old.len(), new.len()));
        let mut parts = vec![(gone, come)];
        if gone == come {
            // With the line that is the same.
            parts = vec![(1, 1); (gone + 1).min(old.len())];
        }
        for (gone, come) in parts {
            let [a, b] = [&old[..gone], &new[..come]].map(|of| of.concat());
            if let Some(of) = Hunk::between(&a, &b) {
                hunks.push(Hunk {
                    was: was + of.was.start..was + of.was.end,
                    is: is + of.is.start..is + of.is.end,
                });
            }
            (was, is) = (was + a.len(), is + b.len());
            (old, new) = (&old[gone..], &new[come..]);
        }
    }
    hunks
}

/// The text with both of what two have made of it; none where they have changed the same line, each in another way.
fn merged(from: &str, mine: &str, theirs: &str) -> Option<String> {
    let own = hunks(from, mine);
    let mut pieces: Vec<(Range<usize>, &str)> = Vec::new();
    pieces.extend(own.iter().map(|of| (of.was.clone(), &mine[of.is.clone()])));
    for of in hunks(from, theirs) {
        let piece = (of.was.clone(), &theirs[of.is.clone()]);
        if pieces.contains(&piece) {
            continue;
        }
        let lines = of.lines(from);
        let meets = |other: Range<usize>| other.start <= lines.end && lines.start <= other.end;
        if own.iter().any(|other| meets(other.lines(from))) {
            return None;
        }
        pieces.push(piece);
    }
    pieces.sort_by_key(|(was, _)| was.start);
    let (mut both, mut at) = (String::new(), 0);
    for (was, is) in pieces {
        both += &from[at..was.start];
        both += is;
        at = was.end;
    }
    Some(both + &from[at..])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A text of a few short lines, some of them the same. The numbers come one from the other, always the same ones.
    fn text(of: &mut u64) -> String {
        let mut next = |below: u64| {
            *of = of.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(11);
            (*of >> 33) % below
        };
        let lines = (0..next(9)).map(|_| ["a", "b", "ä b", "", "(c"][next(5) as usize]);
        let lines: Vec<&str> = lines.collect();
        lines.join("\n") + ["", "\n"][next(2) as usize]
    }

    /// The pieces lie one behind the other, and the text before becomes the one of now by them. Where only one has changed
    /// a text, what both have made of it is what that one has.
    #[test]
    fn the_pieces_make_the_other_text() {
        let mut of = 1;
        for _ in 0..20_000 {
            let [before, after] = [text(&mut of), text(&mut of)];
            let (mut out, mut at) = (String::new(), 0);
            for Hunk { was, is } in hunks(&before, &after) {
                assert!(!was.is_empty() || !is.is_empty());
                out += &before[at..was.start];
                assert_eq!(out.len(), is.start, "{before:?} {after:?}");
                out += &after[is];
                at = was.end;
            }
            assert_eq!(out + &before[at..], after);
            for [mine, theirs] in [[&before, &after], [&after, &before], [&after, &after]] {
                let both = merged(&before, mine, theirs);
                assert_eq!(both.as_ref(), Some(&after), "{before:?} {mine:?}");
            }
        }
    }

    /// Whatever two have made of a text, both together is the same whoever comes first.
    #[test]
    fn it_is_the_same_whoever_comes_first() {
        let (mut of, mut both) = (1, 0);
        for _ in 0..20_000 {
            let [from, mine, theirs] = [text(&mut of), text(&mut of), text(&mut of)];
            let one = merged(&from, &mine, &theirs);
            assert_eq!(one, merged(&from, &theirs, &mine), "{from:?}");
            both += u32::from(one.is_some());
        }
        assert!(both > 500, "{both}");
    }
}
