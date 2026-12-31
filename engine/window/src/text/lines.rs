//! Where a text is another one than before, line by line, and what comes of a text that two have changed.

use std::collections::HashMap;
use std::ops::Range;

/// How many lines may be gone or new so that it finds the shortest way from one text to the other. Where more are, as
/// behind a large piece that somebody has put in, it first holds on to the lines that each text has once.
const MOST: usize = 400;

/// Where a text is another one than before: there and there it is the same, and between them this stood and that stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Hunk {
    pub was: Range<usize>,
    pub is: Range<usize>,
}

/// Whose change counts where two have changed the same line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Counts {
    Mine,
    Theirs,
}

impl Hunk {
    /// None where the two are the same.
    fn between(before: &str, after: &str) -> Option<Hunk> {
        if before == after {
            return None;
        }
        let same = before.chars().zip(after.chars());
        let same = same.take_while(|(a, b)| a == b);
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

    /// Whether only whole lines are gone or new, so that those beside them are the same.
    fn has_whole_lines(&self, before: &str, after: &str) -> bool {
        let begins = |text: &str, at: usize| at == 0 || text[..at].ends_with('\n');
        let is_before = begins(before, self.was.start) && begins(before, self.was.end);
        is_before && begins(after, self.is.end)
    }

    /// What it touches of the text before: its lines, or nothing but a place between two of them where whole ones are new.
    fn touches(&self, before: &str, after: &str) -> Range<usize> {
        if self.has_whole_lines(before, after) {
            return self.was.clone();
        }
        let start = before[..self.was.start].rfind('\n').map_or(0, |at| at + 1);
        let end = before[self.was.end..].find('\n');
        // Where there is no line behind it, it touches also what somebody writes there.
        start..end.map_or(before.len(), |at| self.was.end + at) + 1
    }
}

/// Whether two that touch this cannot both be: what they have made of it is one behind the other in no order.
fn meet(a: &Range<usize>, b: &Range<usize>) -> bool {
    match (a.is_empty(), b.is_empty()) {
        (true, true) => a.start == b.start,
        // Between two lines both can be, also where one of these is another one by now.
        _ => a.start < b.end && b.start < a.end,
    }
}

/// Where a place of the text before stands by now; one that is gone stands where the other text ends that is there.
pub(super) fn moved(hunks: &[Hunk], at: usize) -> usize {
    let before = |of: &&Hunk| of.was.start < at || of.was.end <= at;
    let Some(Hunk { was, is }) = hunks.iter().take_while(before).last() else {
        return at;
    };
    is.end + at.saturating_sub(was.end)
}

/// Where a text is another one than before, one piece behind the other. Lines that are the same lie between them, and where
/// as many are new as are gone each one is a piece of its own.
pub(super) fn hunks(before: &str, after: &str) -> Vec<Hunk> {
    let [old, new] = [before, after].map(|of| of.split_inclusive('\n').collect::<Vec<&str>>());
    let ends = [(old.len(), new.len())];
    let (mut was, mut is) = (0, 0);
    let mut last = (0, 0);
    let mut hunks = Vec::new();
    for (a, b) in kept(&old, &new).into_iter().chain(ends) {
        let (gone, come) = (&old[last.0..a], &new[last.1..b]);
        let parts: Vec<[&[&str]; 2]> = match gone.len() == come.len() {
            true => gone
                .chunks(1)
                .zip(come.chunks(1))
                .map(<[_; 2]>::from)
                .collect(),
            false => vec![[gone, come]],
        };
        for part in parts {
            let [gone, come] = part.map(<[&str]>::concat);
            if let Some(of) = Hunk::between(&gone, &come) {
                hunks.push(Hunk {
                    was: was + of.was.start..was + of.was.end,
                    is: is + of.is.start..is + of.is.end,
                });
            }
            (was, is) = (was + gone.len(), is + come.len());
        }
        if let Some(same) = old.get(a) {
            (was, is) = (was + same.len(), is + same.len());
        }
        last = (a + 1, b + 1);
    }
    hunks
}

/// A line that stands only in one of two texts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Other {
    /// It goes with the text before.
    Gone(String),
    /// It comes with the other one.
    New(String),
}

/// The lines that are other ones in a text than in the one before, from above, those that go before those that come.
pub fn others(before: &str, after: &str) -> Vec<Other> {
    let [old, new] = [before, after].map(|of| of.lines().collect::<Vec<&str>>());
    let ends = [(old.len(), new.len())];
    let (mut others, mut last) = (Vec::new(), (0, 0));
    for (a, b) in kept(&old, &new).into_iter().chain(ends) {
        let of = |line: &&str| line.to_string();
        others.extend(old[last.0..a].iter().map(of).map(Other::Gone));
        others.extend(new[last.1..b].iter().map(of).map(Other::New));
        last = (a + 1, b + 1);
    }
    others
}

/// What one has made of a piece of a text.
struct Piece<'t> {
    was: Range<usize>,
    is: &'t str,
    touches: Range<usize>,
}

impl<'t> Piece<'t> {
    /// All of them, one behind the other.
    fn all(before: &str, after: &'t str) -> Vec<Piece<'t>> {
        let piece = |of: Hunk| Piece {
            touches: of.touches(before, after),
            is: &after[of.is],
            was: of.was,
        };
        hunks(before, after).into_iter().map(piece).collect()
    }

    /// Those of what another one has made of it that touch what this one touches, or lie beside that.
    fn near<'p>(&self, all: &'p [Piece<'t>]) -> impl Iterator<Item = &'p Piece<'t>> {
        let first = all.partition_point(|of| of.touches.end < self.touches.start);
        let end = self.touches.end;
        let there = all[first..].iter();
        there.take_while(move |of| of.touches.start <= end)
    }

    /// Whether it can be beside all of these.
    fn is_apart(&self, all: &[Piece<'t>]) -> bool {
        self.near(all).all(|of| !meet(&of.touches, &self.touches))
    }
}

/// The text with both of what two have made of it. Where they have changed the same line, each in another way, one has to
/// say whose change counts there, or there is none.
pub(super) fn merged(
    from: &str,
    mine: &str,
    theirs: &str,
    counts: Option<Counts>,
) -> Option<String> {
    let [mut own, mut other] = [mine, theirs].map(|after| Piece::all(from, after));
    // What both have done alike counts once.
    let is_alike = |a: &Piece<'_>, b: &Piece<'_>| a.was == b.was && a.is == b.is;
    other.retain(|of| !of.near(&own).any(|one| is_alike(one, of)));
    match counts {
        None if !other.iter().all(|of| of.is_apart(&own)) => return None,
        None => {}
        Some(Counts::Mine) => other.retain(|of| of.is_apart(&own)),
        Some(Counts::Theirs) => own.retain(|of| of.is_apart(&other)),
    }
    own.append(&mut other);
    // New lines come before the one that begins there.
    own.sort_by_key(|of| (of.was.start, !of.touches.is_empty(), of.was.end));
    let (mut both, mut at) = (String::new(), 0);
    for of in own {
        both += &from[at..of.was.start];
        both += of.is;
        at = of.was.end;
    }
    Some(both + &from[at..])
}

/// The lines that are the same in both, by their numbers in the one and the other: as many as can be of those in which
/// something stands, and between them of the empty ones, which all look alike.
fn kept<'t>(old: &[&'t str], new: &[&'t str]) -> Vec<(usize, usize)> {
    let start = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let rest = old[start..].iter().rev().zip(new[start..].iter().rev());
    let end = rest.take_while(|(a, b)| a == b).count();
    let [old_end, new_end] = [old.len() - end, new.len() - end];
    // The same number for the same line.
    let mut numbers = HashMap::new();
    let [all, full] = [false, true].map(|is_full| {
        [&old[start..old_end], &new[start..new_end]].map(|of| {
            let of = of.iter().enumerate();
            let of = of.filter(|(_, line)| !(is_full && line.trim().is_empty()));
            let number = |(k, line): (usize, &&'t str)| {
                let next = numbers.len();
                (k, *numbers.entry(*line).or_insert(next))
            };
            of.map(number)
                .unzip::<usize, usize, Vec<usize>, Vec<usize>>()
        })
    });
    let [old, new] = [&full[0].1, &full[1].1];
    let held = shortest(old, new).unwrap_or_else(|| between(&single(old, new), old, new));
    let held = held.into_iter().map(|(a, b)| (full[0].0[a], full[1].0[b]));
    let within = between(&Vec::from_iter(held), &all[0].1, &all[1].1);
    let mut kept: Vec<(usize, usize)> = (0..start).map(|k| (k, k)).collect();
    kept.extend(within.into_iter().map(|(a, b)| (start + a, start + b)));
    kept.extend((0..end).map(|k| (old_end + k, new_end + k)));
    kept
}

/// These lines, which are the same in both, and those that stay on the shortest way from each of them to the next.
fn between(held: &[(usize, usize)], old: &[usize], new: &[usize]) -> Vec<(usize, usize)> {
    let mut kept = Vec::new();
    let mut from = (0, 0);
    for &(a, b) in held.iter().chain([&(old.len(), new.len())]) {
        let within = shortest(&old[from.0..a], &new[from.1..b]).unwrap_or_default();
        kept.extend(within.into_iter().map(|(x, y)| (from.0 + x, from.1 + y)));
        kept.extend((a < old.len()).then_some((a, b)));
        from = (a + 1, b + 1);
    }
    kept
}

/// The lines that stay on the shortest way from one text to the other, on which as few as can be are gone or new (Myers,
/// "An O(ND) difference algorithm and its variations", 1986); none where more are than [`MOST`].
fn shortest(old: &[usize], new: &[usize]) -> Option<Vec<(usize, usize)>> {
    let (m, n) = (old.len(), new.len());
    // How many lines of the old text lie behind one at the farthest, for each difference `x + n + 1 - y` between the `x`
    // of these and the `y` of the new text. One line gone or new leads from there to the next difference.
    let mut far: Vec<Option<usize>> = vec![None; m + n + 3];
    // From the difference before, where one more is gone, or from the one behind, where one more is new.
    let reached = |before: Option<usize>, behind: Option<usize>, at: usize| {
        let gone = before.filter(|x| *x < m).map(|x| x + 1);
        let come = behind.filter(|x| *x < at);
        (gone.max(come), gone >= come)
    };
    let mut steps = Vec::new();
    for step in 0..=MOST.min(m + n) {
        let low = (n + 1).saturating_sub(step).max(1);
        let high = (n + 1 + step).min(m + n + 1);
        for at in (low..=high).filter(|at| (at + n + 1 + step) % 2 == 0) {
            far[at] = match step {
                0 => Some(0),
                _ => reached(far[at - 1], far[at + 1], at).0,
            };
            if let Some(x) = &mut far[at] {
                let same = old[*x..].iter().zip(&new[*x + n + 1 - at..]);
                *x += same.take_while(|(a, b)| a == b).count();
            }
        }
        steps.push((low, far[low - 1..=high + 1].to_vec()));
        if far[m + 1] == Some(m) {
            break;
        }
    }
    if far[m + 1] != Some(m) {
        return None;
    }
    // The same way back.
    let (mut x, mut at) = (m, m + 1);
    let mut kept = Vec::new();
    for (step, (low, far)) in steps.iter().enumerate().rev() {
        let of = |at: usize| far[at + 1 - low];
        let (from, is_gone) = match step {
            0 => (Some(0), false),
            _ => reached(of(at - 1), of(at + 1), at),
        };
        let from = from?;
        kept.extend((from..x).rev().map(|x| (x, x + n + 1 - at)));
        (x, at) = match is_gone {
            true => (from - 1, at - 1),
            false => (from, at + 1),
        };
    }
    kept.reverse();
    Some(kept)
}

/// The lines that each of the two has once, as many of them as come in the same order in both.
fn single(old: &[usize], new: &[usize]) -> Vec<(usize, usize)> {
    let once = |of: &[usize]| {
        let mut found: HashMap<usize, Option<usize>> = HashMap::new();
        for (k, line) in of.iter().enumerate() {
            let there = found.entry(*line);
            there.and_modify(|of| *of = None).or_insert(Some(k));
        }
        found
    };
    let there = once(new);
    let is_once = once(old);
    let mut both: Vec<(usize, usize)> = Vec::new();
    for (k, line) in old.iter().enumerate() {
        let other = there.get(line).copied().flatten();
        let is_one = is_once.get(line).is_some_and(Option::is_some);
        both.extend(other.filter(|_| is_one).map(|other| (k, other)));
    }
    // Of each length the row that ends the earliest, by its last pair; and for each pair the one before it.
    let mut rows: Vec<usize> = Vec::new();
    let mut before: Vec<Option<usize>> = Vec::new();
    for (k, pair) in both.iter().enumerate() {
        let length = rows.partition_point(|of| both[*of].1 < pair.1);
        before.push(length.checked_sub(1).map(|of| rows[of]));
        match rows.get_mut(length) {
            Some(of) => *of = k,
            None => rows.push(k),
        }
    }
    let last = rows.last().copied();
    let mut row: Vec<(usize, usize)> = std::iter::successors(last, |k| before[*k])
        .map(|k| both[k])
        .collect();
    row.reverse();
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers that come one from the other, always the same ones.
    struct Numbers(u64);

    impl Numbers {
        fn below(&mut self, below: usize) -> usize {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005);
            self.0 = self.0.wrapping_add(11);
            (self.0 >> 33) as usize % below
        }

        /// A text of a few short lines, some of them the same.
        fn text(&mut self) -> String {
            let words = ["a", "b", "ä b", "", "(c"];
            let lines = (0..self.below(9)).map(|_| words[self.below(5)]);
            let lines: Vec<&str> = lines.collect();
            lines.join("\n") + ["", "\n"][self.below(2)]
        }

        /// The lines of a program with an empty one between its forms, all others of which are there once.
        fn program(&mut self) -> Vec<String> {
            let mut lines = Vec::new();
            for form in 0..2 + self.below(4) {
                let within = (0..self.below(3)).map(|k| format!("  (g{form} {k})"));
                let within: Vec<String> = within.collect();
                lines.push(format!("(defop f{form}"));
                lines.extend(within);
                lines.push(String::new());
            }
            lines.pop();
            lines
        }
    }

    /// The pieces lie one behind the other, and the text before becomes the one of now by them.
    fn pieces(before: &str, after: &str) -> Vec<Hunk> {
        let (mut out, mut at) = (String::new(), 0);
        let hunks = hunks(before, after);
        for Hunk { was, is } in &hunks {
            assert!(!was.is_empty() || !is.is_empty());
            out += &before[at..was.start];
            assert_eq!(out.len(), is.start, "{before:?} {after:?}");
            out += &after[is.clone()];
            at = was.end;
        }
        assert_eq!(out + &before[at..], after);
        hunks
    }

    /// Where only one has changed a text, what both have made of it is what that one has, and so it is where both have made
    /// the same of it.
    #[test]
    fn the_pieces_make_the_other_text() {
        let mut of = Numbers(1);
        for _ in 0..20_000 {
            let [before, after] = [of.text(), of.text()];
            pieces(&before, &after);
            for [mine, theirs] in [[&before, &after], [&after, &before], [&after, &after]] {
                let both = merged(&before, mine, theirs, None);
                assert_eq!(both.as_ref(), Some(&after), "{before:?} {mine:?}");
            }
        }
    }

    /// Whatever two have made of a text, both together is the same whoever comes first, and also where one says whose change
    /// counts in the same line.
    #[test]
    fn it_is_the_same_whoever_comes_first() {
        let (mut of, mut both) = (Numbers(1), 0);
        for _ in 0..20_000 {
            let [from, mine, theirs] = [of.text(), of.text(), of.text()];
            let one = merged(&from, &mine, &theirs, None);
            assert_eq!(one, merged(&from, &theirs, &mine, None), "{from:?}");
            let counts = |counts| merged(&from, &mine, &theirs, Some(counts));
            let [own, other] = [Counts::Mine, Counts::Theirs].map(counts);
            assert_eq!(own, merged(&from, &theirs, &mine, Some(Counts::Theirs)));
            match one {
                Some(_) => assert!(one == own && one == other, "{from:?}"),
                None => assert!(own.is_some() && other.is_some(), "{from:?}"),
            }
            both += u32::from(one.is_some());
        }
        assert!(both > 500, "{both}");
    }

    /// What somebody does with a line: it is another one, or gone, or a new one stands before it.
    #[derive(Clone, PartialEq)]
    enum Does {
        Changes(String),
        Removes,
        Adds(String),
    }

    /// The text once that has been done with these lines; the last one stands for the place behind all.
    fn done(lines: &[String], does: &[Vec<Does>]) -> String {
        let mut out = String::new();
        let ends = std::iter::once(None);
        for (line, does) in lines.iter().map(Some).chain(ends).zip(does) {
            let mut line = line.cloned();
            for of in does {
                match of {
                    Does::Changes(to) => line = Some(to.clone()),
                    Does::Removes => line = None,
                    Does::Adds(new) => out += &format!("{new}\n"),
                }
            }
            out.extend(line.map(|line| line + "\n"));
        }
        out
    }

    /// Two change a program in a few places, some of them alike and none beside one of the other: each line of it, and each
    /// new one, is then where it belongs. Which of the empty lines is gone nobody can tell.
    #[test]
    fn each_line_stands_in_its_place() {
        let mut of = Numbers(5);
        let (mut all, mut both) = (0, 0);
        for round in 0..20_000 {
            let lines = of.program();
            let none = vec![Vec::new(); lines.len() + 1];
            let [mut mine, mut theirs, mut all_of_it] = [none.clone(), none.clone(), none];
            let mut taken = vec![false; lines.len() + 3];
            for new in 0..2 + of.below(4) {
                let at = of.below(lines.len() + 1);
                if taken[at..at + 3].contains(&true) {
                    continue;
                }
                taken[at + 1] = true;
                let does = match (of.below(4), lines.get(at)) {
                    (0, Some(line)) => Does::Changes(format!("{line} ;{new}")),
                    (1, Some(_)) => Does::Removes,
                    (2, _) => Does::Adds(String::new()),
                    _ => Does::Adds(format!("(new {new})")),
                };
                let who = of.below(3);
                for (k, one) in [&mut mine, &mut theirs, &mut all_of_it]
                    .into_iter()
                    .enumerate()
                {
                    if k == 2 || who != k {
                        one[at].push(does.clone());
                    }
                }
            }
            let before = lines.join("\n") + "\n";
            let [mine, theirs, right] = [mine, theirs, all_of_it].map(|does| done(&lines, &does));
            for after in [&mine, &theirs] {
                pieces(&before, after);
            }
            let full = |text: &str| -> Vec<String> {
                let lines = text.lines().filter(|of| !of.is_empty());
                lines.map(str::to_string).collect()
            };
            all += 1;
            if let Some(found) = merged(&before, &mine, &theirs, None) {
                both += 1;
                assert_eq!(
                    full(&found),
                    full(&right),
                    "{round}: {before:?}\n{mine:?}\n{theirs:?}"
                );
            }
        }
        // Where two empty lines could be the one that is gone, both can be in the same place.
        assert!(both * 100 > all * 95, "{both} of {all}");
    }

    /// Two that stand one behind the other are different lines, and so are a line that is gone or new and the one behind it.
    #[test]
    fn lines_beside_each_other_are_not_the_same() {
        let before = "a\nb\nc\nd\n";
        for (mine, theirs, right) in [
            ("a\nB\nc\nd\n", "a\nb\nC\nd\n", "a\nB\nC\nd\n"),
            ("a\nc\nd\n", "a\nb\nC\nd\n", "a\nC\nd\n"),
            ("a\nc\nd\n", "A\nb\nc\nd\n", "A\nc\nd\n"),
            ("a\nn\nb\nc\nd\n", "a\nxb\nc\nd\n", "a\nn\nxb\nc\nd\n"),
            ("a\nb\nc\n", "a\nb\nc\nd\ne\n", "a\nb\nc\ne\n"),
            ("a\nb\nc\nd\ne", "a\nb\nc\nd\nn\n", "a\nb\nc\nd\nn\ne"),
        ] {
            let both = merged(before, mine, theirs, None);
            assert_eq!(both.as_deref(), Some(right), "{mine:?} {theirs:?}");
        }
        for (mine, theirs) in [
            // A new line of each in the same place, one that is gone with what is new in it, two that are one by now, and
            // a last line without an end, behind which something is written.
            ("a\nm\nb\nc\nd\n", "a\nn\nb\nc\nd\n"),
            ("a\nd\n", "a\nb\nn\nc\nd\n"),
            ("a\nbc\nd\n", "a\nb\nC\nd\n"),
            ("a\nb\nc\nx", "a\nb\nc\nd\nn\n"),
        ] {
            assert_eq!(
                merged(before, mine, theirs, None),
                None,
                "{mine:?} {theirs:?}"
            );
        }
    }

    /// Where more is new than it looks at, it still finds what lies behind that, and it takes no longer than one waits.
    #[test]
    fn what_is_far_from_each_other_is_found() {
        let line = |k: usize| format!("(def name{k} {k})\n");
        let before: String = (0..3000).map(line).collect();
        let new: String = (0..3 * MOST).map(|k| format!("(new {k})\n\n")).collect();
        let after = new
            + &before
                .replace("name2000 ", "other ")
                .replace("name7 7)\n", "name7 7)\n\n");
        assert_eq!(pieces(&before, &after).len(), 3);
        let theirs = before.replace("name1000 ", "elsewhere ");
        let both = merged(&before, &after, &theirs, None).unwrap();
        assert_eq!(both, after.replace("name1000 ", "elsewhere "));
        // Of two that have nothing in common, one is all new.
        let other: String = (0..5000).map(|k| format!("(set {k})\n")).collect();
        assert_eq!(pieces(&before, &other).len(), 1);
    }
}
