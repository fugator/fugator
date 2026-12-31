//! What one copies out of a text, to put it in again there, somewhere else or in another text.
//!
//! What was copied stands by itself: it holds the words of each node, and says of each name in them whether it is one of
//! another node that was copied, too, or comes from outside. So the text can become another one before one puts it in.

use std::collections::BTreeMap;
use std::ops::Range;

use super::draft::{Draft, Key, Piece, does_something, words};
use super::everywhere::{Given, Roots, What};
use super::gestures::{declared, one};
use super::without::STAY;
use super::{Change, Own, Place, Refusal, in_its_module};
use crate::leaf::{self, Kind};
use crate::links::links;
use crate::meaning::{Home, Meaning, Meanings, Slot, before_the_point};
use crate::module::Brings;
use crate::op::Op;
use crate::part::HOLES;
use crate::read::{self, Item};
use crate::{Finding, Program, named_or_stops};

/// Nodes, definitions and declarations that were copied, in the order of the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clip {
    copied: Vec<Copied>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Copied {
    /// Whether it stands on the top level: it holds its own names then.
    is_a_form: bool,
    /// Whether it does something when a `sequence` arrives there, and not in each tick.
    is_of_a_step: bool,
    /// What gives it its name: a name, or a vector that takes a pair apart; nothing where it has none.
    binder: Vec<Part>,
    /// What each of its names was called.
    names: Vec<String>,
    /// Its words.
    text: Vec<Part>,
}

/// A piece of the words.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Part {
    /// These, in one line but for a string that goes over several.
    Text(String),
    /// The beginning of a line, so many columns to the right of where the first one begins.
    Line(usize),
    /// A name that a node or a form gives that was copied, too: the number of that, and the one among its names.
    Own { node: usize, name: usize },
    /// A name that comes from outside, what is taken of it, such as `.x`, and whether a `prev` looks back at it.
    Outside {
        name: String,
        field: String,
        is_back: bool,
    },
}

/// The bytes of a node, and those of the names that its value gets.
type Named = (Range<usize>, Vec<Range<usize>>);

impl Clip {
    /// Copies what stands at these bytes of a text: nodes, each with the places where its value gets a name, and forms on
    /// the top level. Says for each that was copied which of these it is; what stands in the words of another one goes with
    /// that.
    pub fn of(text: &str, nodes: Vec<Named>) -> Result<(Clip, Vec<usize>), Refusal> {
        let given = given(text, &nodes)?;
        let mut nodes: Vec<(usize, Named)> = nodes.into_iter().enumerate().collect();
        nodes.sort_by_key(|(_, (of, _))| of.start);
        let mut order = Vec::new();
        let mut copied: Vec<Copied> = Vec::new();
        while let Some((_, (first, _))) = nodes.first() {
            let module = super::module_at(text, first.start)?;
            let count = nodes.partition_point(|(_, (of, _))| of.start < module.end);
            let within = |of: Range<usize>| of.start - module.start..of.end - module.start;
            let own = nodes.drain(..count).map(|(number, (of, named_at))| {
                let named_at = named_at.into_iter().map(within);
                (number, (within(of), named_at.collect()))
            });
            let own: Vec<(usize, Named)> = own.collect();
            for (number, of) in
                of_a_module(&Own::of(text, module.clone()), &own, &given.within(module))?
            {
                order.push(number);
                copied.push(of);
            }
        }
        // Until now each has the number under which one has asked for it.
        let now = |number: usize| order.iter().position(|&of| of == number);
        for of in &mut copied {
            for part in of.binder.iter_mut().chain(&mut of.text) {
                if let Part::Own { node, .. } = part {
                    *node = now(*node).ok_or(Refusal::Place)?;
                }
            }
        }
        Ok((Clip { copied }, order))
    }

    /// Its words, to put them somewhere where nobody knows what a node is: those of one node alone, and of several each in
    /// lines of its own behind its name.
    pub fn text(&self) -> String {
        let names: Vec<Vec<String>> = self.copied.iter().map(|of| of.names.clone()).collect();
        let is_one = self.copied.len() == 1;
        let words = self.copied.iter().map(|of| {
            let text = words_of(&of.text, &names, 0);
            match &of.binder[..] {
                binder if !is_one && !binder.is_empty() => {
                    let binder = words_of(binder, &names, 0);
                    let columns = binder.chars().count() + 1;
                    format!("{binder} {}", words_of(&of.text, &names, columns))
                }
                _ => text,
            }
        });
        words.collect::<Vec<_>>().join("\n")
    }

    /// Whether something in it goes only into a body.
    pub fn has_nodes(&self) -> bool {
        self.copied.iter().any(|of| !of.is_a_form)
    }

    /// Puts it into the module of a text in which this byte stands: the nodes into the body in which the expression at
    /// these bytes stands, and the forms on the top level. Each gets the names it had, or others where those stand there
    /// already, and the copies read each other under these. A name from outside stays where it is seen there, and is a hole
    /// else. The checker may find no error that was not there: some forms can stand only once, and in another program an
    /// operator can be missing.
    pub fn put(
        &self,
        text: &str,
        module: usize,
        inside: Option<&Range<usize>>,
    ) -> Result<Change, Refusal> {
        let mut change = Change::none(text);
        let mut names = self.names_in(text)?;
        let forms = || {
            let all = self.copied.iter().enumerate();
            all.filter(|(_, of)| of.is_a_form)
        };
        if forms().next().is_some() {
            // All at once: one can call another one behind it.
            let next = in_its_module(text, module, |own| {
                drafted(own, |draft| {
                    forms().try_for_each(|(k, of)| draft.puts_a_form(k, of, &names))
                })
            })?;
            change = change.then(next);
        }
        if self.has_nodes() {
            let inside = inside.ok_or(Refusal::Place)?;
            change = self.puts_nodes(change, inside, &mut names)?;
        }
        let known = |text: &str| named_or_stops(&Program::new(text));
        if let Ok(before) = known(text) {
            let after = known(&change.text).map_err(|why| Refusal::Stops(why.said()))?;
            // A hole that a copy leaves is one to fill.
            let why = after.open.as_ref().filter(|why| why.reason != HOLES);
            if let (None, Some(why)) = (&before.open, why) {
                return Err(Refusal::Stops(why.said()));
            }
            // An error that stands in what was copied stands in its copy, too.
            let was = |of: &&Finding| before.errors().any(|other| other.code == of.code);
            if let Some(of) = after.errors().find(|of| !was(of)) {
                return Err(Refusal::Finds(of.code.clone()));
            }
        }
        Ok(change)
    }

    /// The names of all that was copied, those of the forms as they can stand in this text.
    fn names_in(&self, text: &str) -> Result<Vec<Vec<String>>, Refusal> {
        let tree = read::read(text).map_err(|_| Refusal::Unread)?;
        let meanings = Meanings::of(&tree);
        // Of this draft only the names count that are there already.
        let own = Own {
            text,
            brought: Brings::default(),
        };
        let mut draft = Draft::new(&own, &meanings);
        let mut names: Vec<Vec<String>> = self.copied.iter().map(|of| of.names.clone()).collect();
        let forms = || self.copied.iter().zip(0..).filter(|(of, _)| of.is_a_form);
        // No new name may be one that stands in what comes in, unless that is this one.
        let owns = |word: &String| forms().any(|(of, _)| of.names.contains(word));
        for (of, _) in forms() {
            let text = words_of(&of.text, &names, 0);
            let read = read::read(&text).map_err(|_| Refusal::Unread)?;
            draft.words.extend(words(&read).filter(|word| !owns(word)));
        }
        for (of, k) in forms() {
            names[k] = of.names.iter().map(|name| draft.name_again(name)).collect();
        }
        Ok(names)
    }

    /// Puts the nodes into the body in which the expression at these bytes stands.
    fn puts_nodes(
        &self,
        mut change: Change,
        inside: &Range<usize>,
        names: &mut [Vec<String>],
    ) -> Result<Change, Refusal> {
        // First what gives a value, and then what does something, which can read that.
        let at = place(&change, inside)?;
        let module = super::module_at(&change.text, at.start)?;
        let begins = module.start;
        let own = Own::of(&change.text, module);
        let tree = super::gestures::alone(own.text)?;
        let meanings = Meanings::among(&tree, &own.brought);
        let draft = Draft::new(&own, &meanings);
        let at = draft.standing(&(at.start - begins..at.end - begins))?;
        let body = draft.in_the_body_of(draft.home_at(&at)?)?;
        let is_an_effect = |of: &Copied| {
            of.binder.is_empty() && draft.will_do_something(&of.without_names(), body)
        };
        let (effects, values): (Vec<usize>, Vec<usize>) = (0..self.copied.len())
            .filter(|&k| !self.copied[k].is_a_form)
            .partition(|&k| is_an_effect(&self.copied[k]));
        let steps = std::iter::once(values).chain(effects.into_iter().map(|k| vec![k]));
        for numbers in steps.filter(|of| !of.is_empty()) {
            let at = place(&change, inside)?;
            let mut given = Vec::new();
            let next = in_its_module(&change.text, at.start, |module| {
                let by = super::module_at(&change.text, at.start)?.start;
                let own = at.start - by..at.end - by;
                drafted(module, |draft| {
                    let at = draft.standing(&own)?;
                    given = draft.puts(&at, &self.copied, &numbers, names)?;
                    Ok(())
                })
            })?;
            for (k, of) in numbers.into_iter().zip(given) {
                names[k] = of;
            }
            change = change.then(next);
        }
        Ok(change)
    }
}

/// The names that the forms among those that are copied give a program, and the words that mean one of them.
struct Known {
    /// Under the number of the form, where each of its names stands.
    names: BTreeMap<usize, Vec<Range<usize>>>,
    /// Where a word names one, with the number of the form and that of the name.
    words: Vec<(Range<usize>, usize, usize)>,
}

impl Known {
    /// The same for a module of the text, by its own bytes.
    fn within(&self, module: Range<usize>) -> Known {
        let within = |of: &Range<usize>| {
            let is_in = module.start <= of.start && of.end <= module.end;
            is_in.then(|| of.start - module.start..of.end - module.start)
        };
        let names = self.names.iter();
        let names = names.map(|(&form, of)| (form, of.iter().filter_map(within).collect()));
        let words = self.words.iter();
        Known {
            names: names.collect(),
            words: words
                .filter_map(|(at, form, name)| Some((within(at)?, *form, *name)))
                .collect(),
        }
    }
}

/// What the forms give that stand at some of these bytes: a form can have more names than its own, such as those of the cases
/// of an enum. An own sign goes on to be called so (SIGN-01).
fn given(text: &str, nodes: &[Named]) -> Result<Known, Refusal> {
    let mut known = Known {
        names: BTreeMap::new(),
        words: Vec::new(),
    };
    let tree = read::read(text).map_err(|_| Refusal::Unread)?;
    let mut forms = Vec::new();
    for (number, (range, _)) in nodes.iter().enumerate() {
        let is_it = |&top: &usize| tree.nodes()[top].range() == *range;
        let top = tree.tops().iter().copied().find(is_it);
        match top.and_then(|top| Some((top, tree.head(top)?))) {
            Some((_, head)) if STAY.contains(&head) => {
                return Err(Refusal::Stays(head.to_string()));
            }
            Some((top, _)) if declared(&tree, top).is_some() => forms.push((number, top)),
            _ => {}
        }
    }
    if forms.is_empty() {
        return Ok(known);
    }
    let links = links(text).ok_or(Refusal::Unread)?;
    let roots = Roots::of(&links);
    for (number, top) in forms {
        let within = tree.nodes()[top].range();
        let own = links.iter().filter(|link| link.at == link.to);
        let own = own.filter(|link| within.contains(&link.at.start));
        let names = own.filter(|link| {
            let of = Given::of(text, &tree, &links, link.at.start);
            let is_a_sign = Op::of_a_sign(&text[link.at.clone()]).is_some();
            !is_a_sign && of.is_some_and(|of| of.what() == What::Whole)
        });
        let names: Vec<Range<usize>> = names.map(|link| link.at.clone()).collect();
        for link in &links {
            // An island takes a control in under its name, too, and reads that.
            let root = roots.root(link);
            if let Some(name) = names.iter().position(|of| of.start == root) {
                known.words.push((link.at.clone(), number, name));
            }
        }
        known.names.insert(number, names);
    }
    known.words.sort_by_key(|(at, ..)| at.start);
    Ok(known)
}

/// Where a piece of the text before a change stands behind it.
fn place(change: &Change, of: &Range<usize>) -> Result<Range<usize>, Refusal> {
    let there = change.place_of(of).or_else(|| change.instead_of(of));
    there.ok_or(Refusal::Place)
}

/// A change of the text of a module.
fn drafted(
    own: &Own<'_>,
    draws: impl FnOnce(&mut Draft<'_, '_>) -> Result<(), Refusal>,
) -> Result<Change, Refusal> {
    let tree = super::gestures::alone(own.text)?;
    let meanings = Meanings::among(&tree, &own.brought);
    let mut draft = Draft::new(own, &meanings);
    draws(&mut draft)?;
    draft.change()
}

/// Copies what stands at these bytes of a module, each under its number.
fn of_a_module(
    own: &Own<'_>,
    ranges: &[(usize, Named)],
    given: &Known,
) -> Result<Vec<(usize, Copied)>, Refusal> {
    let text = own.text;
    let tree = super::gestures::alone(text)?;
    let meanings = Meanings::among(&tree, &own.brought);
    let draft = Draft::new(own, &meanings);
    // What stands in the words of another one goes with that, as a stage does with one behind it.
    let mut whole = Vec::new();
    for (number, (range, named_at)) in ranges {
        let place = draft.standing(range)?;
        let node = tree.at(&place).ok_or(Refusal::Place)?;
        whole.push(match meanings.slot(node) {
            Slot::Form => (draft.range(node), node, named_at, *number),
            _ => {
                let node = draft.whole(draft.expression(&place)?);
                if draft.is_a_step(node) || draft.gives_a_step(node) {
                    return Err(Refusal::Step);
                }
                (draft.wire(node), node, named_at, *number)
            }
        });
    }
    whole.sort_by_key(|(of, ..)| (of.start, std::cmp::Reverse(of.end)));
    let mut nodes = Vec::new();
    let mut end = 0;
    let (mut others, mut numbers) = (Vec::new(), Vec::new());
    for (range, node, named_at, number) in whole {
        if range.end <= end {
            continue;
        }
        end = range.end;
        others.push(named_at);
        numbers.push(number);
        if meanings.slot(node) == Slot::Form {
            nodes.push((node, None, Vec::new()));
            continue;
        }
        let binder = draft.binding_of(node);
        let binder = binder.map(|(form, number)| draft.pairs(form)[number].0);
        let binder = binder.filter(|&binder| tree.leaf(binder) != Some("_"));
        let names = binder.iter().flat_map(|&binder| meanings.names_in(binder));
        // What a `let` gives has the name that this has.
        let is_a_name = |&k: &usize| meanings.slot(k) == Slot::Binder;
        let last = others.last().and_then(|of| of.last());
        let last = || {
            let of = (0..tree.size()).find(|&k| Some(&draft.range(k)) == last);
            of.filter(is_a_name)
        };
        let around = binder.map_or_else(last, |_| None);
        let names = names.chain(around);
        nodes.push((node, binder, names.collect::<Vec<_>>()));
    }
    // What a word means of all these.
    let own = |leaf: usize, means: Meaning| {
        let there = draft.range(leaf);
        let mut words = given.words.iter();
        if let Some((at, form, name)) = words.find(|(at, ..)| there.contains(&at.start)) {
            // The copies stand in one module, and need no name of another one.
            let before = &text[there.start..at.start];
            let start = if before.ends_with('/') {
                there.start
            } else {
                at.start
            };
            let (node, name) = (*form, *name);
            return Some((start..at.end, Part::Own { node, name }));
        }
        let Meaning::Bound(binder) = means else {
            return None;
        };
        let mut all = nodes.iter().zip(&others).zip(&numbers);
        all.find_map(|(((.., names), others), number)| {
            // A name that only stands for another one of the node: the copy has that one alone.
            let is_another = || others.contains(&draft.range(binder)).then_some(0);
            let name = names.iter().position(|&name| name == binder);
            let (node, name) = (*number, name.or_else(is_another)?);
            let end = there.start + before_the_point(tree.leaf(leaf)?).len();
            Some((there.start..end, Part::Own { node, name }))
        })
    };
    let copied = nodes
        .iter()
        .zip(&numbers)
        .map(|((node, binder, names), number)| {
            let is_a_form = meanings.slot(*node) == Slot::Form;
            let range = match is_a_form {
                true => draft.range(*node),
                false => draft.wire(*node),
            };
            let mut words = draft.parts(&range, &own);
            if !is_a_form && draft.is_a_stage(*node) {
                words.insert(0, Part::Text("(|> ".to_string()));
                words.push(Part::Text(")".to_string()));
            }
            let of_a_form = given.names.get(number).into_iter().flatten().cloned();
            let names = names.iter().map(|&name| draft.range(name));
            let names = names.chain(of_a_form.filter(|_| is_a_form));
            let copied = Copied {
                is_a_form,
                is_of_a_step: draft.is_in_a_sequence(*node) && does_something(&meanings, *node),
                binder: binder.map_or(Vec::new(), |of| draft.parts(&draft.range(of), &own)),
                names: names.map(|of| text[of].to_string()).collect(),
                text: words,
            };
            (*number, copied)
        });
    Ok(copied.collect())
}

/// Words in the lines that they had, which begin so many columns to the right.
fn words_of(parts: &[Part], names: &[Vec<String>], columns: usize) -> String {
    let mut out = String::new();
    for part in parts {
        match part {
            Part::Text(text) => out.push_str(text),
            Part::Line(own) => {
                out.push('\n');
                out.extend(std::iter::repeat_n(' ', own + columns));
            }
            Part::Own { node, name } => out.push_str(&names[*node][*name]),
            Part::Outside { name, field, .. } => out.extend([&name[..], &field[..]]),
        }
    }
    out
}

impl Copied {
    /// Its text with a hole for each name of what is copied, too, and of what it reads.
    fn without_names(&self) -> String {
        let part = |part: &Part| match part {
            Part::Text(text) => text.clone(),
            Part::Line(_) => "\n".to_string(),
            Part::Own { .. } | Part::Outside { .. } => "_".to_string(),
        };
        self.text.iter().map(part).collect()
    }
}

impl Part {
    /// A piece that is no name.
    fn as_it_is(&self) -> Piece {
        match self {
            Part::Text(text) => Piece::new(text.clone()),
            Part::Line(columns) => Piece::Line(*columns),
            Part::Own { .. } | Part::Outside { .. } => Piece::new("_"),
        }
    }
}

impl Draft<'_, '_> {
    /// The place of what stands at these bytes.
    fn standing(&self, at: &Range<usize>) -> Result<Place, Refusal> {
        let node = (0..self.tree.size()).find(|&node| self.range(node) == *at);
        node.map(|node| self.tree.place(node)).ok_or(Refusal::Place)
    }

    /// Whether a `sequence` comes to an expression, and does what stands there once.
    fn is_in_a_sequence(&self, node: usize) -> bool {
        let mut around = std::iter::successors(self.tree.around(node), |&of| self.tree.around(of));
        around.any(|of| self.meanings.form(of) == Some("sequence"))
    }

    /// The words of a range, where `own` says which of them name something that is copied, too, with the bytes of the name.
    fn parts(
        &self,
        range: &Range<usize>,
        own: &impl Fn(usize, Meaning) -> Option<(Range<usize>, Part)>,
    ) -> Vec<Part> {
        let mut out = Vec::new();
        let mut at = range.start;
        let is_in = |node: &usize| {
            let own = self.range(*node);
            range.start <= own.start && own.end <= range.end
        };
        for node in (0..self.tree.size()).filter(is_in) {
            let Some(text) = self.tree.leaf(node) else {
                continue;
            };
            let means = self.meanings.means(node);
            let (there, part) = match means {
                _ if let Some(own) = own(node, means) => own,
                _ if !matches!(leaf::kind(text), Kind::Name | Kind::FieldPath) => continue,
                Meaning::Bound(binder) if is_in(&binder) || self.meanings.gives_to_all(binder) => {
                    continue;
                }
                Meaning::Bound(_) | Meaning::Doubt => {
                    let (name, field) = text.split_at(before_the_point(text).len());
                    (self.range(node), self.outside(node, name, field))
                }
                Meaning::Free => continue,
            };
            self.lines(at..there.start, range.start, &mut out);
            out.push(part);
            at = there.end;
        }
        self.lines(at..range.end, range.start, &mut out);
        out.retain(|part| !matches!(part, Part::Text(text) if text.is_empty()));
        out
    }

    fn outside(&self, node: usize, name: &str, field: &str) -> Part {
        Part::Outside {
            name: name.to_string(),
            field: field.to_string(),
            is_back: self.meanings.slot(node) == Slot::Back,
        }
    }

    /// A piece of the words that begin at a byte, line by line. A string that goes over several stays as it is.
    fn lines(&self, range: Range<usize>, first: usize, out: &mut Vec<Part>) {
        let strings = self.tree.nodes().iter().filter_map(|node| match node.item {
            Item::Leaf(text) if text.contains('\n') => Some(node.range()),
            _ => None,
        });
        let strings: Vec<Range<usize>> = strings.collect();
        let text = &self.text[..range.end];
        let from = self.column(first);
        let mut at = range.start;
        let mut begins = at;
        while let Some(end) = text[at..].find('\n').map(|k| at + k) {
            at = end + 1;
            if strings.iter().any(|of| of.start < end && end < of.end) {
                continue;
            }
            let line = text[begins..end].trim_end_matches('\r');
            out.push(Part::Text(line.to_string()));
            let rest = &text[at..];
            let spaces = rest.len() - rest.trim_start_matches(' ').len();
            at += spaces;
            begins = at;
            let is_blank = text[at..].starts_with(['\n', '\r']);
            let columns = if is_blank { 0 } else { spaces };
            out.push(Part::Line(columns.saturating_sub(from)));
        }
        out.push(Part::Text(text[begins..].to_string()));
    }

    /// A name for a copy: the one it had if nothing here is called so, or else that with a number.
    fn name_again(&mut self, name: &str) -> String {
        if self.words.insert(name.to_string()) {
            self.chosen.push(name.to_string());
            return name.to_string();
        }
        let base = name.trim_end_matches(|c: char| c.is_ascii_digit());
        self.free_name(base.trim_end_matches('-'), 2)
    }

    /// Puts a form on the top level, where all that was copied has these names.
    fn puts_a_form(
        &mut self,
        number: usize,
        of: &Copied,
        names: &[Vec<String>],
    ) -> Result<(), Refusal> {
        let named = |part: &Part| match part {
            Part::Own { node, name } => Piece::new(names[*node][*name].clone()),
            Part::Outside { name, field, .. } => Piece::new(format!("{name}{field}")),
            part => part.as_it_is(),
        };
        let pieces = of.text.iter().map(named).collect();
        let text = words_of(&of.text, names, 0);
        self.declares(&text, |_| Piece::Block(number, pieces))
    }

    /// Puts these of what was copied into the body in which an expression stands, and says what their names are now. The
    /// others are called so already.
    fn puts(
        &mut self,
        at: &Place,
        copied: &[Copied],
        numbers: &[usize],
        names: &[Vec<String>],
    ) -> Result<Vec<Vec<String>>, Refusal> {
        let home = self.home_at(at)?;
        let body = self.in_the_body_of(home)?;
        if numbers.iter().any(|&k| copied[k].is_of_a_step) && !self.is_in_a_sequence(body) {
            return Err(Refusal::Step);
        }
        let mut trees = Vec::new();
        for &k in numbers {
            trees.push(words_of(&copied[k].text, names, 0));
        }
        // No new name may be one that stands in what comes in, unless that is this one.
        let owns = |word: &String| numbers.iter().any(|&k| copied[k].names.contains(word));
        for text in &trees {
            self.words
                .extend(words(&one(text)?).filter(|word| !owns(word)));
        }
        let mut given: Vec<Vec<(String, Key)>> = Vec::new();
        for (&k, text) in numbers.iter().zip(&trees) {
            let of = &copied[k];
            let mut own: Vec<String> = of.names.iter().map(|name| self.name_again(name)).collect();
            if own.is_empty() && !self.will_do_something(&of.without_names(), body) {
                own.push(self.name_for(&one(text)?, 0));
            }
            given.push(own.into_iter().map(|name| (name, self.key())).collect());
        }
        for (&k, own) in numbers.iter().zip(&given) {
            let of = &copied[k];
            let piece = |part: &Part| match part {
                Part::Own { node, name } => match numbers.iter().position(|k| k == node) {
                    Some(k) => {
                        let (name, key) = &given[k][*name];
                        Piece::Name(name.clone(), *key)
                    }
                    // A form that was copied, too, has its name in all of the program.
                    None if copied[*node].is_a_form => Piece::new(names[*node][*name].clone()),
                    None => self.seen(body, &names[*node][*name], "", false),
                },
                Part::Outside {
                    name,
                    field,
                    is_back,
                } => self.seen(body, name, field, *is_back),
                part => part.as_it_is(),
            };
            let value = Piece::Block(k, of.text.iter().map(piece).collect());
            let Some((name, key)) = own.first() else {
                self.act(body, false, vec![value])?;
                continue;
            };
            let name = match &of.binder[..] {
                [] | [_] => Piece::Name(name.clone(), *key),
                parts => Piece::Group(parts.iter().map(piece).collect()),
            };
            // One that nobody reads yet comes last: it can read all the others.
            let home = match home {
                Home::Let { form, .. } => Home::Let {
                    form,
                    binding: self.pairs(form).len(),
                },
                home => home,
            };
            self.bind(home, name, vec![value])?;
        }
        let names = given.into_iter();
        let names = names.map(|of| of.into_iter().map(|(name, _)| name).collect());
        Ok(names.collect())
    }

    /// A name that comes from outside, as it stands at the end of this body: itself where it is seen there, and else a hole.
    fn seen(&self, body: usize, name: &str, field: &str, is_back: bool) -> Piece {
        match self.meanings.seen_from(body, name, is_back) {
            Meaning::Bound(binder) => {
                Piece::Name(format!("{name}{field}"), self.range(binder).start)
            }
            Meaning::Doubt => Piece::new(format!("{name}{field}")),
            Meaning::Free => Piece::new("_"),
        }
    }
}
