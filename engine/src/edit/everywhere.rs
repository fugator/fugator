//! Gives a name of a program another one, together with every place that means it, in all of its modules.
//!
//! Which places those are the text says ([`links`]). What is only called the same, as in a string, in a comment or by
//! another binding, stays. Afterwards every word has to mean what it meant, and the checker has to find what it found: where
//! that is not so, as where the new name is taken or hides another one, nothing is written and the reason is given. The same
//! holds where the name itself says something to whoever is outside of the program. What else hangs on a name, as the
//! numbers of `random` do, stands beside the change ([`Beside`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::ops::Range;

use super::gestures::{name, name_of_a_definition, one};
use super::{Refusal, Splice};
use crate::block;
use crate::device::{Kind as Device, Ports};
use crate::leaf::{self, Kind};
use crate::lexed::{Sort, pieces};
use crate::links::{Link, link_at, links};
use crate::meaning::{defines, defines_an_operator};
use crate::module::{
    behind_a_prefix, is_a_declaration, is_given, without_a_prefix, without_fields,
};
use crate::project::replaced;
use crate::read::{self, Tree};
use crate::unfinished::Expected;
use crate::{Named, Program, findings_and_types, named};

/// The operators of the library that write a value as a text.
const WRITES: [&str; 2] = ["str", "format"];

/// What a new name changes, although every word means what it meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beside {
    /// `random` mixes the names around it into its numbers (RAND-02, RAND-04).
    Random,
    /// The text of a value says the name of its case (TEXT-08).
    Text,
    /// What several islands and devices send at the same time counts in the order of their names (ISLAND-25, SRC-07).
    Order,
    /// A name that a `prev` looks back at holds its last value where the new one is not finite (FINITE-16), and now another
    /// one does.
    Finite,
    /// A call is not computed where one of the values is missing that go into it (FAIL-03), also where its definition would
    /// not need it.
    Missing,
    /// What the program sends or saves in a tick comes in the order of its text (EFFECT-14), and now in another one.
    Effects,
    /// The engine does not know all that the program has, so it cannot look for any of these.
    Unknown,
}

impl fmt::Display for Beside {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Beside::Random => "random gives other numbers by it",
            Beside::Text => "a text of the program can have the new name",
            Beside::Order => "what islands and devices send at once can come in another order by it",
            Beside::Finite => "a number that is not finite is held at another place by it",
            Beside::Missing => "where a value that goes into the definition is missing, all of it rests",
            Beside::Effects => "what a tick sends or saves comes in another order by it",
            Beside::Unknown => "the engine does not know all of this program and cannot say what else changes by it",
        })
    }
}

/// A name that becomes another one everywhere.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Renamed {
    /// In the order of the text.
    pub splices: Vec<Splice>,
    pub beside: Vec<Beside>,
}

/// The places at which a program names what the name here means, in the order of the text, the one that gives it among them;
/// none where no place in it gives the name.
pub fn places(text: &str, at: usize) -> Option<Vec<Range<usize>>> {
    let tree = read::read(text).ok()?;
    let links = links(text)?;
    let given = Given::of(text, &tree, &links, at)?;
    let in_a_script = given.in_a_script().unwrap_or_default();
    Some(given.places(in_a_script))
}

/// The name at this place of a program becomes another one, wherever it is meant.
pub fn everywhere(text: &str, at: usize, to: &str) -> Result<Renamed, Refusal> {
    if !matches!(block::versions(text), Ok(None)) {
        return Err(Refusal::Several);
    }
    let tree = read::read(text).map_err(|_| Refusal::Unread)?;
    let before = links(text).ok_or(Refusal::Unread)?;
    let given = Given::of(text, &tree, &before, at).ok_or(Refusal::Place)?;
    let was = given.name();
    given.fits(to)?;
    if was == to {
        return Ok(Renamed::default());
    }
    if given.is_known_outside() {
        return Err(Refusal::Outside(was.to_string()));
    }
    let read = || Refusal::Read(was.to_string());
    let places = given.places(given.in_a_script().ok_or_else(read)?);
    let splices = places.into_iter().map(|range| Splice {
        range,
        text: to.to_string(),
    });
    let splices: Vec<Splice> = splices.collect();
    let after = replaced(text, &splices);
    let taken = || Refusal::Taken(to.to_string());
    let Left::Words(words) = given.left() else {
        return Err(read());
    };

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
    let known = |text: &str| named(&Program::new(text));
    let mut beside = Vec::new();
    match (known(text), known(&after)) {
        (Some(before), Some(after))
            if before.findings == after.findings && !given.hides(&words, &before) =>
        {
            beside.extend((before.places != after.places).then_some(Beside::Random));
            beside.extend(given.is_written_as_a_text().then_some(Beside::Text));
            beside.extend((before.senders != after.senders).then_some(Beside::Order));
        }
        (None, None) if words.is_empty() => beside.push(Beside::Unknown),
        _ if words.is_empty() && is_there(text, to) => return Err(taken()),
        _ => return Err(read()),
    }
    Ok(Renamed { splices, beside })
}

/// Whether a text or the library has something of this name.
fn is_there(text: &str, name: &str) -> bool {
    let pieces = pieces(text);
    let mut words = pieces.iter().map(|(of, _)| &text[of.clone()]);
    is_given(name) || words.any(|word| word.split(['.', '/', ':']).any(|of| of == name))
}

/// Where the links of a text end, each by the place where its name begins.
pub(super) struct Roots<'l>(BTreeMap<usize, &'l Link>);

impl<'l> Roots<'l> {
    pub(super) fn of(links: &'l [Link]) -> Roots<'l> {
        Roots(links.iter().map(|of| (of.at.start, of)).collect())
    }

    /// Where the name stands that is given there and is not that of something else again.
    pub(super) fn root(&self, link: &'l Link) -> usize {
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

/// What a place of a program gives its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What<'t> {
    /// A definition or a declaration on the top level, a case, a method, a preset or an output of a `Venue`.
    Whole,
    /// An input or an output of the island or the declaration of this name.
    Entry(&'t str),
    /// A cue of the list of this name.
    Cue(&'t str),
    /// A field of a record.
    Field,
    /// Something else, which only the form around it knows.
    Within,
}

/// What else in a text has the name.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Left {
    /// Words of which no place says what they mean, by where the name begins in them.
    Words(Vec<usize>),
    /// The program reads by it what has the name, or may do so.
    Read,
}

/// A name that a program gives at a place, and the program.
pub(super) struct Given<'g, 't> {
    text: &'t str,
    tree: &'g Tree<'t>,
    links: &'g [Link],
    roots: Roots<'g>,
    /// Where the name begins, and its leaf.
    root: usize,
    node: usize,
}

impl<'g, 't> Given<'g, 't> {
    /// What the name at this place of the text means.
    pub(super) fn of(
        text: &'t str,
        tree: &'g Tree<'t>,
        links: &'g [Link],
        at: usize,
    ) -> Option<Given<'g, 't>> {
        let roots = Roots::of(links);
        let root = roots.root(link_at(links, at)?);
        let is_it =
            |&node: &usize| tree.leaf(node).is_some() && tree.nodes()[node].range().start == root;
        Some(Given {
            node: (0..tree.size()).find(is_it)?,
            text,
            tree,
            links,
            roots,
            root,
        })
    }

    fn name(&self) -> &'t str {
        self.tree.leaf(self.node).unwrap_or_default()
    }

    /// The form on the top level in which the name is given.
    fn form(&self) -> usize {
        self.top(self.node)
    }

    fn top(&self, node: usize) -> usize {
        let tops = self.tree.tops();
        tops[tops.partition_point(|&top| top <= node) - 1]
    }

    /// The name of a form on the top level.
    fn name_of(&self, form: usize) -> &'t str {
        let name = self.tree.children(form).get(1);
        name.and_then(|&name| self.tree.leaf(name))
            .unwrap_or_default()
    }

    pub(super) fn what(&self) -> What<'t> {
        let (tree, form) = (self.tree, self.form());
        let Some(around) = tree.around(self.node) else {
            return What::Within;
        };
        let is_first = tree.number(self.node) == 0;
        let is_in = tree.around(around) == Some(form);
        match (tree.head(form), tree.head(around)) {
            (Some("module" | "use"), _) => What::Within,
            _ if around == form => What::Whole,
            (Some("defenum" | "definterface"), _) if is_in && is_first => What::Whole,
            (Some("defrecord"), _) if is_in && is_first => What::Field,
            (_, Some("Preset" | "Output")) => What::Whole,
            (_, Some("Cue")) => What::Cue(self.name_of(form)),
            (Some(head), _)
                if is_first && (head == "defisland" || is_a_declaration(tree, form)) =>
            {
                What::Entry(self.name_of(form))
            }
            _ => What::Within,
        }
    }

    /// Whether it is a case of an enum.
    fn is_a_case(&self) -> bool {
        let is_the_enum =
            self.tree.number(self.node) == 1 && self.tree.around(self.node) == Some(self.form());
        self.tree.head(self.form()) == Some("defenum") && self.what() == What::Whole && !is_the_enum
    }

    /// Whether this can be the name of what has its name here: of the same kind as before, as a capital begins a type.
    fn fits(&self, to: &str) -> Result<(), Refusal> {
        let (tree, was) = (self.tree, self.name());
        let is_one = one(to).is_ok_and(|tree| tree.leaf(0) == Some(to));
        match tree.around(self.node).and_then(|form| tree.head(form)) {
            Some("Cue") if is_one && leaf::kind(to) == Kind::Number => return Ok(()),
            Some("module") if is_one && leaf::kind(to) == Kind::FieldPath => return Ok(()),
            Some(head) if defines_an_operator(head) => name_of_a_definition(to)?,
            _ => name(to)?,
        };
        let is_a_number = leaf::kind(was) == Kind::Number;
        (is_a_number || leaf::initial(was) == leaf::initial(to))
            .then_some(())
            .ok_or_else(|| Refusal::Name(to.to_string()))
    }

    /// The places that mean it: those that the text says, and these in the lines of a script.
    fn places(&self, in_a_script: Vec<Range<usize>>) -> Vec<Range<usize>> {
        let same = self.links.iter();
        let same = same.filter(|link| self.roots.root(link) == self.root);
        let mut places: Vec<Range<usize>> = same.map(|link| link.at.clone()).collect();
        places.extend(in_a_script);
        places.sort_unstable_by_key(|of| of.start);
        places
    }

    /// Where the lines of a script name it (ADR-0091); none where one cannot say whether they do.
    fn in_a_script(&self) -> Option<Vec<Range<usize>>> {
        let (what, name) = (self.what(), self.name());
        // Each with whether it begins its line.
        let mut found: Vec<(Range<usize>, bool)> = Vec::new();
        let mut behind_one = Vec::new();
        for (begin, said) in block::said_in_a_script(self.text) {
            let (mut depth, mut number) = (0, 0);
            // The word before, and the one before that.
            let mut before = ["", ""];
            let mut first = "";
            for (piece, sort) in pieces(said) {
                let word = &said[piece.clone()];
                let is_alone = depth == 0;
                if sort == Sort::Bracket {
                    let opens = "([{".contains(word);
                    depth = if opens {
                        depth + 1
                    } else {
                        usize::saturating_sub(depth, 1)
                    };
                    number += usize::from(is_alone && opens);
                    continue;
                }
                if sort == Sort::Comment {
                    break;
                }
                let is_a_port = is_alone && number == 1 && self.has_ports(first);
                let own = without_fields(word);
                let behind = behind_a_prefix(own);
                let is_it = sort != Sort::String
                    && match what {
                        What::Whole if behind == Some(name) => {
                            // Behind a prefix no other module means it.
                            let prefix = &own[..own.len() - name.len() - 1];
                            let start = begin + piece.start + prefix.len() + 1;
                            let is_it = self.is_behind(prefix)?;
                            behind_one.extend(is_it.then_some(start..start + name.len()));
                            false
                        }
                        What::Whole => {
                            !is_a_port && own == name && self.is_said(is_alone && number == 0)
                        }
                        What::Entry(of) => is_a_port && of == first && own == name,
                        What::Cue(of) => before == [of, ":cue"] && word == name,
                        // Which record has it only types say.
                        What::Field if word.strip_prefix(':') == Some(name) => return None,
                        What::Field | What::Within => false,
                    };
                if is_it {
                    let start = begin + piece.start;
                    found.push((start..start + name.len(), is_alone && number == 0));
                }
                if is_alone {
                    first = if number == 0 { word } else { first };
                    number += 1;
                }
                before = [before[1], word];
            }
        }
        // Which of several modules a line means is not said here.
        let is_another = |link: &&Link| {
            link.at == link.to && link.at.start != self.root && &self.text[link.at.clone()] == name
        };
        let mut others = self.links.iter().filter(is_another);
        let is_sure = found.is_empty()
            || what != What::Whole
            || !others.any(|link| {
                let other = Given::of(self.text, self.tree, self.links, link.at.start);
                other.is_some_and(|of| {
                    let is_one = |&(_, begins): &(_, bool)| of.is_said(begins);
                    of.what() == What::Whole && found.iter().any(is_one)
                })
            });
        let found = found.into_iter().map(|(at, _)| at).chain(behind_one);
        is_sure.then(|| found.collect())
    }

    /// Whether a line of a script can name it where it begins, or in what stands behind that. At the beginning it names what
    /// is declared, and an output of a `Venue` only there (LAG-28); a definition is named in a value.
    fn is_said(&self, at_the_beginning: bool) -> bool {
        let around = self.tree.around(self.node);
        if around.and_then(|form| self.tree.head(form)) == Some("Output") {
            return at_the_beginning;
        }
        let head = self.tree.head(self.form());
        !at_the_beginning || head == Some("defisland") || !head.is_some_and(defines)
    }

    /// Whether this prefix leads to the module in which the name is given (MOD-21); none where it does so in one module and
    /// leads elsewhere in another one, as only the place of a line says which of them reads it (ADR-0186).
    fn is_behind(&self, prefix: &str) -> Option<bool> {
        let tree = self.tree;
        let word = |form: usize, number: usize| {
            let part = tree.children(form).get(number);
            part.and_then(|&part| tree.leaf(part))
        };
        let tops = tree.tops();
        let before = tops.partition_point(|&top| top <= self.node);
        let mut modules = tops[..before].iter().rev();
        let own = modules.find(|&&form| tree.head(form) == Some("module"));
        let own = own.and_then(|&form| word(form, 1));
        let uses = tops.iter().filter(|&&form| {
            let mut words = tree.children(form).windows(2);
            tree.head(form) == Some("use")
                && words
                    .any(|of| tree.leaf(of[0]) == Some(":as") && tree.leaf(of[1]) == Some(prefix))
        });
        let mut leads: Vec<bool> = uses.map(|&form| word(form, 1) == own).collect();
        leads.dedup();
        match leads[..] {
            [leads_there] => Some(leads_there && own.is_some()),
            [] => Some(false),
            _ => None,
        }
    }

    /// Whether this is the name of an island or of a device, behind which a line of a script names one of its entries.
    fn has_ports(&self, name: &str) -> bool {
        let mut tops = self.tree.tops().iter();
        tops.any(|&form| {
            self.name_of(form) == name
                && (self.tree.head(form) == Some("defisland") || self.device(form).is_some())
        })
    }

    /// The kind of the device that a form declares.
    fn device(&self, form: usize) -> Option<&'static Device> {
        Device::of(without_a_prefix(self.tree.head(form)?))
    }

    /// Whether something that comes into the program or leaves it says the name: an output of an `OscIn` that has no address
    /// of its own (DEVICE-02), and a case or a field of what a device or a file brings or takes (DEVICE-04, FILE-53).
    fn is_known_outside(&self) -> bool {
        let tree = self.tree;
        match self.what() {
            What::Entry(_) => {
                let takes = self.device(self.form()).map(|of| of.ports);
                let entry = tree
                    .around(self.node)
                    .map_or(&[][..], |of| tree.children(of));
                takes == Some(Ports::Outputs)
                    && !entry.iter().any(|&of| tree.leaf(of) == Some(":at"))
            }
            What::Field => self.is_of_a_device(),
            What::Whole => self.is_a_case() && self.is_of_a_device(),
            What::Cue(_) | What::Within => false,
        }
    }

    /// Whether a device names the type that is defined here, or one in which it stands.
    fn is_of_a_device(&self) -> bool {
        let tops = self.tree.tops().iter().copied();
        let mut todo: Vec<usize> = tops.filter(|&form| self.device(form).is_some()).collect();
        let mut seen = BTreeSet::new();
        while let Some(form) = todo.pop() {
            if !seen.insert(form) {
                continue;
            }
            for (_, to) in self.links_in(form) {
                let is_a_type = matches!(self.tree.head(to), Some("defrecord" | "defenum"));
                todo.extend(is_a_type.then_some(to));
            }
        }
        seen.contains(&self.form())
    }

    /// The links of the words in a form, each with the form on the top level to which it leads.
    fn links_in(&self, form: usize) -> impl Iterator<Item = (&'g Link, usize)> {
        let of = self.tree.nodes()[form].range();
        let links = self.links.iter();
        let links = links.filter(move |link| of.start <= link.at.start && link.at.start < of.end);
        links.map(|link| {
            let (to, tops) = (self.roots.root(link), self.tree.tops());
            let behind = tops.partition_point(|&top| self.tree.nodes()[top].range().start <= to);
            (link, tops[behind - 1])
        })
    }

    /// Whether the program may write the name of the case as a text.
    fn is_written_as_a_text(&self) -> bool {
        if !self.is_a_case() {
            return false;
        }
        let tree = self.tree;
        let is_one = |&node: &usize| {
            let word = tree.leaf(node).map(without_a_prefix);
            let start = tree.nodes()[node].range().start;
            word.is_some_and(|word| WRITES.contains(&word)) && !self.roots.0.contains_key(&start)
        };
        let mut values = Vec::new();
        for node in (0..tree.size()).filter(is_one) {
            match tree.headed_by(node) {
                // What a chain gives it stands before it.
                Some(call) if tree.around(call).and_then(|of| tree.head(of)) == Some("|>") => {
                    return true;
                }
                Some(call) => {
                    let of = tree.children(call)[1..].iter();
                    values.extend(of.map(|&of| tree.nodes()[of].range()));
                }
                // Something else calls it.
                None => return true,
            }
        }
        let own = self.name_of(self.form());
        let is_own = |of: Expected| match of {
            Expected::Type(of) => {
                let mut names = of.split(|c: char| "()[] ".contains(c));
                names.any(|name| without_a_prefix(name) == own)
            }
            _ => false,
        };
        let mut types = Vec::new();
        let program = Program::new(self.text);
        findings_and_types(&program, |_| (values, &mut types));
        types.into_iter().flatten().any(|of| is_own(of.taken))
    }

    /// What else has the name.
    fn left(&self) -> Left {
        let (text, name) = (self.text, self.name());
        let is_a_field = self.what() == What::Field;
        let moved = self.tree.tops().iter();
        let moved = moved.filter(|&&form| self.tree.head(form) == Some("Moved"));
        let moved: Vec<Range<usize>> = moved.map(|&form| self.tree.nodes()[form].range()).collect();
        let mut left = Vec::new();
        for (piece, sort) in pieces(text) {
            if matches!(sort, Sort::Comment | Sort::String) {
                continue;
            }
            let word = &text[piece.clone()];
            let mut at = piece.start;
            for part in word.split(['.', '/', ':']) {
                if part == name && !self.roots.0.contains_key(&at) {
                    // Where a field is read only types say, and what a `Moved` names it finds by the name (SWAP-39).
                    let is_behind = at > piece.start && text[..at].ends_with('.');
                    let is_moved = moved.iter().any(|of| of.contains(&at));
                    match is_a_field && is_behind || is_moved {
                        true => return Left::Read,
                        false => left.push(at),
                    }
                }
                at += part.len() + 1;
            }
        }
        Left::Words(left)
    }

    /// Whether an error that was there before can hide that one of these words has nothing to mean any more: one in the same
    /// form on the top level, as an error says only its line, or one that the engine cannot name.
    fn hides(&self, words: &[usize], before: &Named) -> bool {
        let line = |at: usize| self.text[..at].matches('\n').count() + 1;
        let tops = self.tree.tops().iter();
        let forms = tops.map(|&form| self.tree.nodes()[form].range());
        let mut forms = forms.filter(|of| words.iter().any(|at| of.contains(at)));
        let is_in = |of: Range<usize>| {
            let lines = line(of.start)..=line(of.end);
            let mut errors = before.findings.iter().filter(|of| of.is_error());
            errors.any(|error| lines.contains(&(error.line as usize)))
        };
        !words.is_empty() && before.open.is_some() || forms.any(is_in)
    }
}
