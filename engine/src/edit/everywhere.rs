//! Gives a name of a program another one, together with every place that means it, in all of its modules.
//!
//! Which places those are the text says ([`links`]). What is only called the same, as in a string, in a comment or by
//! another binding, stays. Afterwards every word has to mean what it meant, and the checker has to find what it found: where
//! that is not so, as where the new name is taken or hides another one, nothing is written and the reason is given.

use std::collections::BTreeMap;
use std::ops::Range;

use super::gestures::{name, name_of_a_definition, one};
use super::{Refusal, Splice};
use crate::block;
use crate::leaf::{self, Kind};
use crate::lexed::{Sort, pieces};
use crate::links::{Link, link_at, links};
use crate::meaning::defines_an_operator;
use crate::project::replaced;
use crate::read::{self, Tree};
use crate::{Program, findings_of};

/// The places at which a program names what the name here means, in the order of the text, the one that gives it among them;
/// none where no place in it gives the name.
pub fn places(text: &str, at: usize) -> Option<Vec<Range<usize>>> {
    let links = links(text)?;
    let own = link_at(&links, at)?;
    let of = Roots::of(&links);
    let root = of.root(own);
    let same = links.iter().filter(|link| of.root(link) == root);
    Some(same.map(|link| link.at.clone()).collect())
}

/// The name at this place of a program becomes another one, wherever it is meant.
pub fn everywhere(text: &str, at: usize, to: &str) -> Result<Vec<Splice>, Refusal> {
    if !matches!(block::versions(text), Ok(None)) {
        return Err(Refusal::Several);
    }
    let tree = read::read(text).map_err(|_| Refusal::Unread)?;
    let before = links(text).ok_or(Refusal::Unread)?;
    let own = link_at(&before, at).ok_or(Refusal::Place)?;
    let of = Roots::of(&before);
    let root = of.root(own);
    let is_meant = |link: &&Link| of.root(link) == root;
    let was = &text[own.at.clone()];
    fits(&tree, root, was, to)?;
    if was == to {
        return Ok(Vec::new());
    }
    let meant: Vec<&Link> = before.iter().filter(is_meant).collect();
    let splices = meant.iter().map(|link| Splice {
        range: link.at.clone(),
        text: to.to_string(),
    });
    let splices: Vec<Splice> = splices.collect();
    let after = replaced(text, &splices);
    let taken = || Refusal::Taken(to.to_string());
    let read = || Refusal::Read(was.to_string());
    let is_left = is_left(text, was, &before, is_a_field(&tree, root));
    if is_left == Left::AsAField {
        return Err(read());
    }

    // Each word leads to where it led.
    let found = links(&after).ok_or_else(taken)?;
    let now = |place: usize| {
        let ones = splices.partition_point(|of| of.range.start < place);
        place + ones * to.len() - ones * was.len()
    };
    let ways = |links: &[Link], now: &dyn Fn(usize) -> usize| {
        let ways = links.iter().map(|of| [of.at.start, of.to.start].map(now));
        ways.collect::<Vec<_>>()
    };
    if ways(&before, &now) != ways(&found, &|place| place) {
        return Err(taken());
    }
    // Some words only the checker knows, as it knows the types.
    let found = |text: &str| {
        let findings = findings_of(&Program::new(text))?;
        Some(findings)
    };
    match (found(text), found(&after)) {
        (Some(before), Some(after)) if before == after => Ok(splices),
        (None, None) if is_left == Left::Nothing => Ok(splices),
        _ if is_left != Left::Nothing => Err(read()),
        _ => Err(taken()),
    }
}

/// Where the links of a text end, each by the place where its name begins.
struct Roots<'l>(BTreeMap<usize, &'l Link>);

impl<'l> Roots<'l> {
    fn of(links: &'l [Link]) -> Roots<'l> {
        Roots(links.iter().map(|of| (of.at.start, of)).collect())
    }

    /// Where the name stands that is given there and is not that of something else again.
    fn root(&self, link: &'l Link) -> usize {
        let mut link = link;
        for _ in 0..self.0.len() {
            match self.0.get(&link.to.start) {
                Some(next) if next.at != link.at => link = next,
                _ => break,
            }
        }
        link.to.start
    }
}

/// Whether this can be the name of what has its name here: of the same kind as before, as a capital begins a type.
fn fits(tree: &Tree<'_>, root: usize, was: &str, to: &str) -> Result<(), Refusal> {
    let no = || Refusal::Name(to.to_string());
    let around = named_in(tree, root);
    let is_one = one(to).is_ok_and(|tree| tree.leaf(0) == Some(to));
    match around.and_then(|form| tree.head(form)) {
        Some("Cue") if is_one && leaf::kind(to) == Kind::Number => return Ok(()),
        Some("module") if is_one && leaf::kind(to) == Kind::FieldPath => return Ok(()),
        Some(head) if defines_an_operator(head) => name_of_a_definition(to)?,
        _ => name(to)?,
    };
    let is_a_number = leaf::kind(was) == Kind::Number;
    (is_a_number || leaf::initial(was) == leaf::initial(to))
        .then_some(())
        .ok_or_else(no)
}

/// The bracket in which the name stands that is given at this place.
fn named_in(tree: &Tree<'_>, root: usize) -> Option<usize> {
    let mut nodes = 0..tree.size();
    let is_it =
        |&node: &usize| tree.leaf(node).is_some() && tree.nodes()[node].range().start == root;
    tree.around(nodes.find(is_it)?)
}

/// Whether it is the field of a record: where that is read only types say.
fn is_a_field(tree: &Tree<'_>, root: usize) -> bool {
    let around = named_in(tree, root).and_then(|part| tree.around(part));
    around.is_some_and(|form| tree.head(form) == Some("defrecord"))
}

/// What else in a text has the name, in a word of which no place says what it means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Left {
    Nothing,
    /// A word.
    AWord,
    /// A field behind a point.
    AsAField,
}

fn is_left(text: &str, name: &str, links: &[Link], is_a_field: bool) -> Left {
    let is_known = |at: usize| links.binary_search_by_key(&at, |of| of.at.start).is_ok();
    let mut left = Left::Nothing;
    for (piece, sort) in pieces(text) {
        if matches!(sort, Sort::Comment | Sort::String) {
            continue;
        }
        let word = &text[piece.clone()];
        let mut at = piece.start;
        for part in word.split(['.', '/', ':']) {
            if part == name && !is_known(at) {
                let is_behind = at > piece.start && text[..at].ends_with('.');
                match is_a_field && is_behind {
                    true => return Left::AsAField,
                    false => left = Left::AWord,
                }
            }
            at += part.len() + 1;
        }
    }
    left
}
