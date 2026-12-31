//! The lines of a block that Fuga reads as comments and that say how the block is to be taken:
//! `;; ---` between modules (ADR-0075 sentence 1), `;; === restart k` and `;; === swap k` between
//! versions (ADR-0076) and `;; @ k` of a script (ADR-0091).

use std::collections::HashMap;

use crate::part::FAULT;
use crate::read::{self, is_space};

/// The words of a line, at white space.
fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(is_space).filter(|w| !w.is_empty())
}

/// The lines of the block, counted from 1, that divide two modules. A line with other white space at
/// its ends than the rule names counts too.
pub(crate) fn separators(text: &str) -> Vec<u32> {
    let lines = (1..).zip(text.split('\n'));
    let cuts = lines.filter(|(_, line)| line.trim_matches(is_space) == ";; ---");
    cuts.map(|(number, _)| number).collect()
}

pub(crate) fn is_of_a_script(line: &str) -> bool {
    words(line).take(2).eq([";;", "@"])
}

/// What the lines of a script in the block say behind the number of their tick, each with the place where that begins.
pub(crate) fn said_in_a_script(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut begin = 0;
    let lines = text.split('\n').map(move |line| {
        let at = begin;
        begin += line.len() + 1;
        (at, line)
    });
    let lines = lines.filter(|(_, line)| is_of_a_script(line));
    lines.filter_map(|(at, line)| {
        let tick = line[line.find('@')? + 1..].trim_start_matches(is_space);
        let said = &tick[tick.find(is_space)?..];
        Some((at + line.len() - said.len(), said))
    })
}

/// The lines of a script in the block, each with its number, counted from 1.
pub(crate) fn script(text: &str) -> impl Iterator<Item = (u32, &str)> {
    let lines = (1..).zip(text.split('\n'));
    lines.filter(|(_, line)| is_of_a_script(line))
}

/// The number of the module of a block in whose text a line stands (ADR-0075 sentence 1).
pub(crate) fn module(cuts: &[u32], line: u32) -> usize {
    cuts.partition_point(|&cut| cut < line)
}

/// The number of the last module of a block, behind which stands what a run takes.
pub(crate) fn last_module(text: &str) -> usize {
    separators(text).len()
}

/// The text with one more `;` before each line of a script, so that it is none.
pub(crate) fn without_script(text: &str) -> String {
    let lines = text.split('\n');
    let lines = lines.map(|line| match is_of_a_script(line) {
        true => format!(";{}", line.trim_start_matches(is_space)),
        false => line.to_string(),
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// How the run goes on at a line `;; ===` (ADR-0076 sentences 2 and 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// The host starts anew, and the program below runs.
    Restart,
    /// A swap to the program below.
    Swap,
}

/// A line `;; === restart k` or `;; === swap k`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stage {
    pub(crate) kind: Kind,
    /// The tick of `main`, counted through the whole block, after which it happens.
    pub(crate) after: usize,
    /// The line confirms every loss (ADR-0076 sentence 4).
    pub(crate) confirm: bool,
    /// The program below it: this one of [`Versions::texts`].
    pub(crate) version: usize,
}

/// The versions of a block with lines `;; ===`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Versions {
    /// The text of each, once where two have the same: the block with every line outside of it
    /// empty, so that each line keeps its number. The first begins the run.
    pub(crate) texts: Vec<String>,
    pub(crate) stages: Vec<Stage>,
}

/// The reason to stop at a line that begins as one that divides two versions and is not written as
/// ADR-0076 says.
const NO_STAGE: &str = "no line between versions";

/// Whether a line is meant to divide two versions. ADR-0076 rejects a line such as `;; ===x`, too,
/// which the model reads as a comment.
pub(crate) fn is_stage(line: &str) -> bool {
    let mut words = words(line);
    words.next() == Some(";;") && words.next().is_some_and(|w| w.starts_with("==="))
}

/// The kind, the tick and whether it is confirmed, of a line after one at tick `before`.
fn stage(line: &str, before: usize) -> Result<(Kind, usize, bool), &'static str> {
    let words: Vec<&str> = words(line).skip(1).collect();
    let (kind, tick, confirm) = match words[..] {
        ["===", kind, tick] => (kind, tick, false),
        ["===", kind, tick, "confirm"] => (kind, tick, true),
        ["===", ..] => return Err(NO_STAGE),
        _ => return Err(FAULT),
    };
    let kind = match kind {
        "restart" => Kind::Restart,
        "swap" => Kind::Swap,
        _ => return Err(NO_STAGE),
    };
    let digits = tick.bytes().all(|b| b.is_ascii_digit());
    match tick.parse() {
        Ok(k) if digits && k > before => Ok((kind, k, confirm)),
        _ => Err(NO_STAGE),
    }
}

/// Whether a line divides a block, between modules or between versions.
pub(crate) fn divides(line: &str) -> bool {
    line.trim_matches(is_space) == ";; ---" || is_stage(line)
}

/// The text without a comment that divides a block, or would do so in a line of its own: each of them stays the comment
/// that it is, but has another sign in the place of its second `;`. So all stands where it stood, wherever it goes from
/// there, and [`divided`] finds them again. A line of a string stays as it is, unless the text cannot be read.
pub(crate) fn undivided(text: &str) -> String {
    let own = format!(";{}", sign(text));
    let Ok(tree) = read::read(text) else {
        let lines = text.split('\n').map(|line| match divides(line) {
            true => line.replacen(";;", &own, 1),
            false => line.to_string(),
        });
        return lines.collect::<Vec<_>>().join("\n");
    };
    let mut out = String::new();
    let mut at = 0;
    let comments = read::comments(text, &tree).into_iter();
    for comment in comments.filter(|of| divides(&text[of.clone()])) {
        out += &text[at..comment.start];
        out += &own;
        at = comment.start + 2;
    }
    out + &text[at..]
}

/// A piece of what [`undivided`] has made of this text, with each comment as it stands in the text.
pub(crate) fn divided(piece: &str, text: &str) -> String {
    let own = format!(";{}", sign(text));
    let lines = piece.split('\n').map(|line| match divider(line, &own) {
        Some(at) => format!("{};;{}", &line[..at], &line[at + own.len()..]),
        None => line.to_string(),
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// The sign that stands in the lines of this text that would divide it; none of its own comments begins as such a line
/// does with it.
fn sign(text: &str) -> char {
    let is_free = |sign: &char| {
        let own = format!(";{sign}");
        !text.split('\n').any(|line| divider(line, &own).is_some())
    };
    let signs = ['~', ':', '.', '-', '+', '*', '#', '%'];
    signs.into_iter().find(is_free).unwrap_or('~')
}

/// Where in a line a comment begins with these signs that would divide a block with `;;`.
fn divider(line: &str, signs: &str) -> Option<usize> {
    let mut begins = line.match_indices(signs).map(|(at, _)| at);
    begins.find(|at| divides(&format!(";;{}", &line[at + signs.len()..])))
}

/// The versions of a block (ADR-0076), none where no line divides it; or the first line at which the engine
/// stops, counted from 1, and why.
pub(crate) fn versions(text: &str) -> Result<Option<Versions>, (u32, &'static str)> {
    let lines: Vec<&str> = text.split('\n').collect();
    let cuts: Vec<usize> = (0..lines.len()).filter(|&n| is_stage(lines[n])).collect();
    let Some(&first) = cuts.first() else {
        return Ok(None);
    };
    let part = |from: usize, to: usize| -> String {
        let of = |n: usize| {
            if (from..to).contains(&n) {
                lines[n]
            } else {
                ""
            }
        };
        (0..lines.len()).map(of).collect::<Vec<_>>().join("\n")
    };
    let mut texts = vec![part(0, first)];
    let mut numbers = HashMap::from([(texts[0].clone(), 0)]);
    let mut stages: Vec<Stage> = Vec::new();
    for (k, &cut) in cuts.iter().enumerate() {
        let before = stages.last().map_or(0, |stage| stage.after);
        let of = stage(lines[cut], before);
        let (kind, after, confirm) = of.map_err(|reason| (cut as u32 + 1, reason))?;
        let end = cuts.get(k + 1).copied().unwrap_or(lines.len());
        let below = &lines[cut + 1..end];
        let is_empty = below
            .iter()
            .all(|line| line.trim_matches(is_space).is_empty());
        let version = match kind {
            // Nothing below it: the same version starts again.
            Kind::Restart if is_empty => stages.last().map_or(0, |stage| stage.version),
            _ => {
                let text = part(cut + 1, end);
                *numbers.entry(text).or_insert_with_key(|text| {
                    texts.push(text.clone());
                    texts.len() - 1
                })
            }
        };
        stages.push(Stage {
            kind,
            after,
            confirm,
            version,
        });
    }
    Ok(Some(Versions { texts, stages }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A comment that would divide a block comes back as it was, whatever sign the other comments of the text have there.
    #[test]
    fn a_comment_that_would_divide_comes_back() {
        let signs = ['~', ':', '.', '-', '+', '*', '#', '%', '\0', 'x', 'y'];
        for known in 0..signs.len() {
            // One of the eight signs that the tool takes is always free.
            let own = signs.iter().enumerate().filter(|&(k, _)| k != known.min(7));
            let own: String = own.map(|(_, sign)| format!("1 ;{sign} ---\n")).collect();
            let text = format!("{own}2 ;; ---\n;; ---\n3");
            assert!(text.split('\n').any(divides));
            let without = undivided(&text);
            assert!(!without.split('\n').any(divides), "{without}");
            assert_eq!(divided(&without, &text), text);
        }
    }
}
