//! What one copies out of a text, to put it in again there, somewhere else or in another text.
//!
//! What was copied stands by itself: it holds the words of each node, and says of each name in them whether it is one of
//! another node that was copied, too, or comes from outside. So the text can become another one before one puts it in.

use std::ops::Range;

use super::draft::{Draft, Key, Piece, does_something, words};
use super::gestures::{declared, one};
use super::{Change, Place, Refusal, in_its_module};
use crate::leaf::{self, Kind};
use crate::meaning::{Home, Meaning, Meanings, Slot, before_the_point};
use crate::read::{self, Item};

/// Nodes, definitions and declarations that were copied, in the order of the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clip {
    copied: Vec<Copied>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Copied {
    /// Whether it stands on the top level: it holds its own names then.
    is_a_form: bool,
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
    /// A name that a node gives that was copied, too: the number of the node, and that among its names.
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
            for (number, of) in of_a_module(&text[module], &own, copied.len())? {
                order.push(number);
                copied.push(of);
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
    /// already. A name from outside stays where it is seen there, and is a hole else.
    pub fn put(
        &self,
        text: &str,
        module: usize,
        inside: Option<&Range<usize>>,
    ) -> Result<Change, Refusal> {
        let mut change = Change::none(text);
        let mut names = Vec::new();
        for (k, of) in self
            .copied
            .iter()
            .enumerate()
            .filter(|(_, of)| of.is_a_form)
        {
            let at = place(&change, &(module..module + 1))?.start;
            let next = in_its_module(&change.text, at, |text| {
                drafted(text, |draft| draft.puts_a_form(k, of))
            })?;
            change = change.then(next);
        }
        for of in &self.copied {
            names.push(of.names.clone());
        }
        if !self.has_nodes() {
            return Ok(change);
        }
        let inside = inside.ok_or(Refusal::Place)?;
        // First what gives a value, and then what does something, which can read that.
        let is_an_effect = |of: &Copied| of.binder.is_empty() && of.does_something();
        let (effects, values): (Vec<usize>, Vec<usize>) = (0..self.copied.len())
            .filter(|&k| !self.copied[k].is_a_form)
            .partition(|&k| is_an_effect(&self.copied[k]));
        let steps = std::iter::once(values).chain(effects.into_iter().map(|k| vec![k]));
        for numbers in steps.filter(|of| !of.is_empty()) {
            let at = place(&change, inside)?;
            let mut given = Vec::new();
            let next = in_its_module(&change.text, at.start, |text| {
                let by = super::module_at(&change.text, at.start)?.start;
                let own = at.start - by..at.end - by;
                drafted(text, |draft| {
                    let at = draft.standing(&own)?;
                    given = draft.puts(&at, &self.copied, &numbers, &names)?;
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

/// Where a piece of the text before a change stands behind it.
fn place(change: &Change, of: &Range<usize>) -> Result<Range<usize>, Refusal> {
    let there = change.place_of(of).or_else(|| change.instead_of(of));
    there.ok_or(Refusal::Place)
}

/// A change of the text of a module.
fn drafted(
    text: &str,
    draws: impl FnOnce(&mut Draft<'_, '_>) -> Result<(), Refusal>,
) -> Result<Change, Refusal> {
    let tree = super::gestures::alone(text)?;
    let meanings = Meanings::of(&tree);
    let mut draft = Draft::new(text, &meanings);
    draws(&mut draft)?;
    draft.change()
}

/// Copies what stands at these bytes of a module, where so many were copied before.
fn of_a_module(
    text: &str,
    ranges: &[(usize, Named)],
    first: usize,
) -> Result<Vec<(usize, Copied)>, Refusal> {
    let tree = super::gestures::alone(text)?;
    let meanings = Meanings::of(&tree);
    let draft = Draft::new(text, &meanings);
    // What stands in the words of another one goes with that, as a stage does with one behind it.
    let mut whole = Vec::new();
    for (number, (range, named_at)) in ranges {
        let place = draft.standing(range)?;
        let node = tree.at(&place).ok_or(Refusal::Place)?;
        whole.push(match meanings.slot(node) {
            Slot::Form => (draft.range(node), node, named_at, *number),
            _ => {
                let node = draft.whole(draft.expression(&place)?);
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
            // A declaration has one name, and a definition can have others, such as those of its cases.
            let name = declared(&tree, node).and_then(|_| tree.children(node).get(1).copied());
            let others = (node..tree.end(node)).filter(|&k| meanings.gives_to_all(k));
            let others = others.filter(|&k| Some(k) != name);
            nodes.push((node, None, name.into_iter().chain(others).collect()));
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
    // What a name in this form or node means of all these. That of a declaration is known by its word alone.
    let own = |leaf: usize, means: Meaning| {
        let in_a_form = || {
            let (_, _, names) = nodes.iter().find(|(node, ..)| {
                meanings.slot(*node) == Slot::Form && (*node..tree.end(*node)).contains(&leaf)
            })?;
            let word = before_the_point(tree.leaf(leaf)?);
            let is_one = |name: &&usize| tree.leaf(**name) == Some(word);
            names.iter().find(is_one).copied()
        };
        let binder = match means {
            Meaning::Bound(binder) => binder,
            _ => in_a_form()?,
        };
        let mut all = nodes.iter().zip(&others).enumerate();
        let own = all.find_map(|(node, ((.., names), others))| {
            // A name that only stands for another one of the node: the copy has that one alone.
            let is_another = || others.contains(&draft.range(binder)).then_some(0);
            let name = names.iter().position(|&name| name == binder);
            let name = name.or_else(is_another)?;
            Some((node + first, name))
        });
        own.map(|(node, name)| Part::Own { node, name })
    };
    let copied = nodes.iter().map(|(node, binder, names)| {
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
        let called = |&name: &usize| tree.text(name).to_string();
        Copied {
            is_a_form,
            binder: binder.map_or(Vec::new(), |of| draft.parts(&draft.range(of), &own)),
            names: names.iter().map(called).collect(),
            text: words,
        }
    });
    Ok(numbers.into_iter().zip(copied).collect())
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
    /// Whether it gives no value.
    fn does_something(&self) -> bool {
        let part = |part: &Part| match part {
            Part::Text(text) => text.clone(),
            Part::Line(_) => "\n".to_string(),
            Part::Own { .. } | Part::Outside { .. } => "_".to_string(),
        };
        let text: String = self.text.iter().map(part).collect();
        one(&text).is_ok_and(|tree| does_something(&Meanings::of(&tree), 0))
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

    /// The words of a range, where `own` says which names are those of something that is copied, too.
    fn parts(
        &self,
        range: &Range<usize>,
        own: &impl Fn(usize, Meaning) -> Option<Part>,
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
            if !matches!(leaf::kind(text), Kind::Name | Kind::FieldPath) {
                continue;
            }
            let means = self.meanings.means(node);
            let (name, field) = text.split_at(before_the_point(text).len());
            let there = self.range(node);
            let part = match means {
                _ if let Some(own) = own(node, means) => {
                    vec![own, Part::Text(field.to_string())]
                }
                Meaning::Bound(binder) if is_in(&binder) || self.meanings.gives_to_all(binder) => {
                    continue;
                }
                Meaning::Bound(_) | Meaning::Doubt => vec![self.outside(node, name, field)],
                Meaning::Free => continue,
            };
            self.lines(at..there.start, range.start, &mut out);
            out.extend(part);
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

    /// Puts a form on the top level, under names of its own.
    fn puts_a_form(&mut self, number: usize, of: &Copied) -> Result<(), Refusal> {
        let tree = read::read(self.text).map_err(|_| Refusal::Unread)?;
        self.words.extend(words(&tree));
        let names: Vec<String> = of.names.iter().map(|name| self.name_again(name)).collect();
        let named = |part: &Part| match part {
            Part::Own { name, .. } => Piece::new(names[*name].clone()),
            Part::Outside { name, field, .. } => Piece::new(format!("{name}{field}")),
            part => part.as_it_is(),
        };
        let pieces = of.text.iter().map(named).collect();
        let mut all = vec![Vec::new(); number];
        all.push(names.clone());
        let text = words_of(&of.text, &all, 0);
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
            if own.is_empty() && !of.does_something() {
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
