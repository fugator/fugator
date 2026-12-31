//! Takes forms on the top level out of a program.

use std::collections::BTreeSet;
use std::ops::Range;

use super::everywhere::{Given, What};
use super::gestures::declares;
use super::{Change, Refusal, Splice};
use crate::block;
use crate::lexed::{Sort, pieces};
use crate::links::{Link, links};
use crate::meaning::defines_an_operator;
use crate::module::without_fields;
use crate::op::Op;
use crate::read::{self, Tree};
use crate::{Finding, Named, Program, named};

/// The forms of which no name says who would miss them, and of which nobody needs another one of the same words.
pub(super) const STAY: [&str; 3] = ["module", "use", "instance"];

/// The one of which only the checker says it.
const DERIVE: &str = "derive";

/// Takes the forms that stand at these bytes out of a program, all at once: definitions, islands and declarations of which
/// nothing that stays reads a name. What only types know, as which `defop` of `+` a call takes, the checker is asked for: it
/// has to find no error that it did not find before. What is said beside a form goes with it: a comment behind it, and those
/// in the lines directly above, unless the file begins with them.
pub fn without(text: &str, forms: &[Range<usize>]) -> Result<Change, Refusal> {
    if !matches!(block::versions(text), Ok(None)) {
        return Err(Refusal::Several);
    }
    let tree = read::read(text).map_err(|_| Refusal::Unread)?;
    let mut tops = Vec::new();
    for form in forms {
        let is_it = |&top: &usize| tree.nodes()[top].range() == *form;
        let top = tree.tops().iter().copied().find(is_it);
        let top = top.filter(|&top| tree.head(top).is_some());
        tops.push(top.ok_or(Refusal::Place)?);
    }
    tops.sort_unstable();
    tops.dedup();
    let heads: Vec<&str> = tops.iter().filter_map(|&top| tree.head(top)).collect();
    if let Some(head) = heads.iter().find(|head| STAY.contains(head)) {
        return Err(Refusal::Stays(head.to_string()));
    }
    let links = links(text).ok_or(Refusal::Unread)?;
    let gone = Gone {
        text,
        tree: &tree,
        links: &links,
        tops,
    };
    gone.is_not_read()?;
    let comments = read::comments(text, &tree);
    let comments = comments.into_iter().map(|of| of.start).collect();
    let mut splices: Vec<Splice> = Vec::new();
    for &top in &gone.tops {
        let range = with_what_is_said(text, &tree.nodes()[top].range(), &comments);
        // What stands between two of them goes with the first.
        let start = splices.last().map_or(0, |of| of.range.end).max(range.start);
        splices.push(Splice {
            range: start..range.end.max(start),
            text: String::new(),
        });
    }
    let change = Change::replacing(text, splices);
    let known = |text: &str| named(&Program::new(text));
    let (before, after) = (known(text), known(&change.text));
    if let (Some(before), Some(after)) = (&before, &after) {
        if let Some(of) = new_error(before.errors(), after) {
            return Err(Refusal::Finds(of.code.clone()));
        }
        // Without one of them a call can take another own sign, as a number beside a value fits several types (SIGN-06).
        let now = |at: usize| change.place_of(&(at..at + 1)).map(|of| of.start);
        let staying = before.signs.iter();
        let staying = staying.filter_map(|&(call, sign)| Some((now(call)?, now(sign))));
        let signs = after.signs.iter();
        if !staying.eq(signs.map(|&(call, sign)| (call, Some(sign)))) {
            let names = gone.tops.iter().filter_map(|&top| gone.definition(top));
            let sign = names
                .map(|(_, name)| name)
                .find(|name| Op::of_a_sign(name).is_some());
            return Err(Refusal::Read(sign.unwrap_or_default().to_string()));
        }
    }
    // An error that stands there, a hole or what the engine does not know can hide one.
    let is_sure = |of: &Named| of.open.is_none() && of.errors().next().is_none();
    if !before.as_ref().is_some_and(is_sure) || !after.as_ref().is_some_and(is_sure) {
        if heads.contains(&DERIVE) {
            return Err(Refusal::Stays(DERIVE.to_string()));
        }
        gone.is_the_only_one()?;
        gone.is_nowhere_named()?;
    }
    Ok(change)
}

/// The head of a form on the top level that declares something as a chain, `(|> name (Control …))`, where these bytes are its
/// last stage or all of it. Nothing says who reads that name.
pub(crate) fn declared_by_a_chain(text: &str, at: &Range<usize>) -> Option<String> {
    let tree = read::read(text).ok()?;
    let range = |node: usize| tree.nodes()[node].range();
    let mut tops = tree.tops().iter();
    let top = *tops.find(|&&top| tree.head(top) == Some("|>") && range(top).contains(&at.start))?;
    let &[_, first, .., last] = tree.children(top) else {
        return None;
    };
    let is_it = [range(last), range(top)].contains(at) && tree.name(first).is_some();
    let &head = tree.children(last).first().filter(|_| is_it)?;
    let word = tree.leaf(head).filter(|word| declares(word))?;
    // A record and a case of an enum have a capital letter, too.
    let mut links = links(text)?.into_iter();
    let is_given = links.any(|link| link.at.start == range(head).start);
    (!is_given).then(|| word.to_string())
}

/// The first error that a program has beyond these.
pub(crate) fn new_error<'f>(
    before: impl Iterator<Item = &'f Finding>,
    after: &'f Named,
) -> Option<&'f Finding> {
    let mut known: Vec<&str> = before.map(|of| &*of.code).collect();
    after.errors().find(|of| {
        let at = known.iter().position(|code| *code == of.code);
        at.map(|at| known.swap_remove(at)).is_none()
    })
}

/// Forms that are to go, and the program in which they stand.
struct Gone<'g, 't> {
    text: &'t str,
    tree: &'g Tree<'t>,
    links: &'g [Link],
    /// In the order of the text.
    tops: Vec<usize>,
}

impl<'t> Gone<'_, 't> {
    fn holds(&self, of: &Range<usize>) -> bool {
        let mut tops = self.tops.iter();
        tops.any(|&top| self.tree.nodes()[top].range().contains(&of.start))
    }

    /// Refuses where a word that stays means a name that one of them gives, or where a line of a script says one.
    fn is_not_read(&self) -> Result<(), Refusal> {
        let given = self.links.iter().filter(|link| self.holds(&link.to));
        if let Some(link) = given.clone().find(|link| !self.holds(&link.at)) {
            return Err(Refusal::Read(self.text[link.at.clone()].to_string()));
        }
        let names: BTreeSet<&str> = given.map(|link| &self.text[link.to.clone()]).collect();
        for (_, said) in block::said_in_a_script(self.text) {
            for (piece, sort) in pieces(said) {
                let word = without_fields(&said[piece]);
                if !matches!(sort, Sort::Comment | Sort::String) && names.contains(word) {
                    return Err(Refusal::Read(word.to_string()));
                }
            }
        }
        Ok(())
    }

    /// Refuses where a word that stays has the name of a definition of which another one stays: only types say which of
    /// them a call takes, and without one of them it can take the other. An own sign holds in every module (SIGN-04).
    fn is_the_only_one(&self) -> Result<(), Refusal> {
        for &top in &self.tops {
            let Some((_, name)) = self.definition(top) else {
                continue;
            };
            let is_a_sign = Op::of_a_sign(name).is_some();
            let mut others = self.tree.tops().iter();
            let has_another = others.any(|&other| {
                !self.tops.contains(&other)
                    && (is_a_sign || self.module(other) == self.module(top))
                    && self.definition(other).is_some_and(|(_, of)| of == name)
            });
            if has_another && self.is_named(name) {
                return Err(Refusal::Read(name.to_string()));
            }
        }
        Ok(())
    }

    /// The name of a definition, and its node.
    fn definition(&self, top: usize) -> Option<(usize, &'t str)> {
        self.tree
            .head(top)
            .filter(|head| defines_an_operator(head))?;
        let node = *self.tree.children(top).get(1)?;
        Some((node, self.tree.leaf(node)?))
    }

    /// Which of the forms with the head `module` stands before a form.
    fn module(&self, top: usize) -> Option<usize> {
        let tops = self.tree.tops().iter().copied();
        let before = tops.take_while(|&of| of <= top);
        before
            .filter(|&of| self.tree.head(of) == Some("module"))
            .last()
    }

    /// Whether a word that stays can mean a definition of this name: one that leads to another one of them, or nowhere.
    fn is_named(&self, name: &str) -> bool {
        let tops = self.tree.tops().iter();
        let given = tops.filter_map(|&top| self.definition(top));
        let given: BTreeSet<usize> = given
            .map(|(node, _)| self.tree.nodes()[node].range().start)
            .collect();
        let mut words = self.words(name).filter(|at| !given.contains(at));
        words.any(|at| {
            let link = self.links.iter().find(|link| link.at.start == at);
            link.is_none_or(|link| given.contains(&link.to.start))
        })
    }

    /// Refuses where a word that stays has a name that one of them gives, and nothing says what it means.
    fn is_nowhere_named(&self) -> Result<(), Refusal> {
        let given = self.links.iter().filter(|link| link.at == link.to);
        let given = given.filter(|link| self.holds(&link.at));
        let given = given.filter(|link| {
            let of = Given::of(self.text, self.tree, self.links, link.at.start);
            of.is_some_and(|of| matches!(of.what(), What::Whole | What::Entry(_) | What::Cue(_)))
        });
        let mut names: BTreeSet<&str> = given.map(|link| &self.text[link.at.clone()]).collect();
        let tops = self.tops.iter();
        names.extend(tops.filter_map(|&top| Some(self.definition(top)?.1)));
        let links: BTreeSet<usize> = self.links.iter().map(|link| link.at.start).collect();
        let is_open = |name: &&str| self.words(name).any(|at| !links.contains(&at));
        match names.into_iter().find(is_open) {
            Some(name) => Err(Refusal::Read(name.to_string())),
            None => Ok(()),
        }
    }

    /// Where this name begins in the words that stay.
    fn words<'n>(&'n self, name: &'n str) -> impl Iterator<Item = usize> + 'n {
        let pieces = pieces(self.text).into_iter();
        let words = pieces
            .filter(|(of, sort)| !matches!(sort, Sort::Comment | Sort::String) && !self.holds(of));
        words.filter_map(move |(of, _)| {
            let word = &self.text[of.clone()];
            if word == name {
                return Some(of.start);
            }
            let mut at = of.start;
            word.split(['.', '/', ':']).find_map(|part| {
                let begins = at;
                at += part.len() + 1;
                (part == name).then_some(begins)
            })
        })
    }
}

/// The bytes of a form with its comments, of which it says where they begin, and with the end of its line, and with the
/// empty lines behind it, if one stands before it.
fn with_what_is_said(text: &str, form: &Range<usize>, comments: &BTreeSet<usize>) -> Range<usize> {
    let line = |at: usize| text[..at].rfind('\n').map_or(0, |end| end + 1);
    let is_blank = |of: &str| of.trim().is_empty();
    let begins = line(form.start);
    let rest = text[form.end..].split('\n').next().unwrap_or_default();
    let is_said = is_blank(rest) || rest.trim_start().starts_with(';');
    let mut end = form.end;
    if is_said {
        end += rest.len();
    } else {
        end += rest.len() - rest.trim_start().len();
    }
    if !is_blank(&text[begins..form.start]) || !is_said {
        // Something else stands in its line.
        return form.start..end;
    }
    end = (end + 1).min(text.len());
    let mut start = begins;
    while start > 0 {
        let above = line(start - 1);
        let said = &text[above..start];
        let is_of_it = comments.contains(&(above + said.len() - said.trim_start().len()));
        // The place in an empty line is that where the next one begins.
        if is_blank(said) || !is_of_it || block::divides(said) || block::is_of_a_script(said) {
            break;
        }
        start = above;
    }
    if start == 0
        || text[..start].ends_with('\n') && block::divides(&text[line(start - 1)..start - 1])
    {
        start = begins;
    }
    let is_after_a_blank = start == 0 || is_blank(&text[line(start - 1)..start]);
    while is_after_a_blank && end < text.len() {
        let next = text[end..].split_inclusive('\n').next().unwrap_or_default();
        if !is_blank(next) {
            break;
        }
        end += next.len();
    }
    start..end
}
