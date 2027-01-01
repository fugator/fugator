//! A change of a text while it comes about: what is cut out of it and what is put in, and how the
//! new text is laid out.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;

use super::without::declared_by_a_chain;
use super::{Change, Kept, Own, Refusal, Splice, ways};
use crate::block::divides;
use crate::leaf::{self, Kind};
use crate::meaning::{Home, Meaning, Meanings, Slot, before_the_point, keeps_or_begins};
use crate::module::Brings;
use crate::read::{self, Item, Tree};

/// What a name is known by through the change: where the name that it means was bound in the old
/// text, or a number behind the end of it for a name that is new.
pub(super) type Key = usize;

/// Something that is put into the text.
#[derive(Clone, Debug)]
pub(super) enum Piece {
    /// New text.
    New(String),
    /// The beginning of a line, at this column of the old text.
    Line(usize),
    /// Text of the old one, with what is cut within it.
    Old(Range<usize>),
    /// The same, and it may itself be cut.
    Around(Range<usize>),
    /// Text of the old one that stays where it was, too, with other pieces for some of it.
    Copy(Range<usize>, Vec<(Range<usize>, Piece)>),
    /// A name, and what it is known by; where a field path is written, what it begins with.
    Name(String, Key),
    /// Several pieces, with nothing between them.
    Group(Vec<Piece>),
    /// The words of what was copied, with its number. The columns of its lines count from where it begins.
    Block(usize, Vec<Piece>),
}

impl Piece {
    pub(super) fn new(text: impl Into<String>) -> Piece {
        Piece::New(text.into())
    }
}

/// A piece of the old text that is replaced.
#[derive(Clone, Debug)]
struct Cut {
    range: Range<usize>,
    pieces: Vec<Piece>,
    /// It puts something around a body, which can be cut itself.
    around: bool,
}

/// A binding that a body gets.
struct Binding {
    home: Home,
    name: Piece,
    value: Vec<Piece>,
}

/// A piece of the old text that the new one holds.
#[derive(Clone, Copy, Debug)]
pub(super) struct Run {
    pub(super) old: usize,
    pub(super) new: usize,
    pub(super) length: usize,
    /// The old text holds it still where it was.
    pub(super) copied: bool,
}

/// The new text, and where its pieces come from.
#[derive(Default)]
pub(super) struct Drawn {
    pub(super) text: String,
    pub(super) runs: Vec<Run>,
    /// Where the names stand that were written, and what they are known by.
    names: HashMap<usize, Key>,
    /// The pieces of the old text that were replaced, and where in the new one stands what is there
    /// now.
    replaced: Vec<(Range<usize>, Range<usize>)>,
    /// Where the words stand of what was copied, by its number.
    put: Vec<(usize, Range<usize>)>,
}

/// Which cuts count within a range.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Within {
    /// All of them: the range is the text.
    All,
    /// Also one of the whole range, but none that puts something around it.
    Itself,
    /// Those of less than the range.
    Inside,
}

pub(super) struct Draft<'t, 'a> {
    pub(super) text: &'a str,
    pub(super) tree: &'t Tree<'a>,
    pub(super) meanings: &'t Meanings<'t, 'a>,
    /// The words that a `use` brings into this module, in what is new, too.
    pub(super) brought: &'t Brings,
    /// Every comment, without the end of its line.
    pub(super) comments: Vec<Range<usize>>,
    /// The comments that the gesture takes away.
    pub(super) dropped: Vec<usize>,
    /// The words that no new name may be.
    pub(super) words: HashSet<String>,
    /// The call that is dissolved: its state goes to the copy.
    pub(super) dissolved: Option<usize>,
    /// Whether a `let` goes with the only expression in it, where that is deleted beside others.
    pub(super) takes_along: bool,
    /// The `let` whose only binding goes.
    emptied: Option<usize>,
    cuts: Vec<Cut>,
    bindings: Vec<Binding>,
    named: HashMap<usize, Named>,
    /// The names that the tool chose.
    pub(super) chosen: Vec<String>,
    keys: Key,
}

/// A node that got a name.
struct Named {
    name: String,
    key: Key,
    /// The cut where it stood, if it stood in another one.
    left: Option<usize>,
}

/// The first part of every leaf of a text.
pub(super) fn words(tree: &Tree<'_>) -> impl Iterator<Item = String> {
    (0..tree.size()).filter_map(|node| Some(before_the_point(tree.leaf(node)?).to_string()))
}

impl<'t, 'a> Draft<'t, 'a> {
    pub(super) fn new(own: &'t Own<'a>, meanings: &'t Meanings<'t, 'a>) -> Self {
        let (text, tree) = (own.text, meanings.tree());
        Draft {
            text,
            tree,
            meanings,
            brought: &own.brought,
            comments: read::comments(text, tree),
            dropped: Vec::new(),
            words: words(tree).collect(),
            dissolved: None,
            takes_along: false,
            emptied: None,
            cuts: Vec::new(),
            bindings: Vec::new(),
            named: HashMap::new(),
            chosen: Vec::new(),
            keys: text.len(),
        }
    }

    /// What a new name is known by.
    pub(super) fn key(&mut self) -> Key {
        self.keys += 1;
        self.keys
    }

    pub(super) fn range(&self, node: usize) -> Range<usize> {
        self.tree.nodes()[node].range()
    }

    /// Replaces a piece of the text. An empty range is a place where something comes in.
    pub(super) fn cut(&mut self, range: Range<usize>, pieces: Vec<Piece>) {
        self.cuts.push(Cut {
            range,
            pieces,
            around: false,
        });
    }

    /// The column at a place, counted in characters from 0.
    pub(super) fn column(&self, at: usize) -> usize {
        column(&self.text[..at])
    }

    /// Whether a piece of the text goes over the end of a line.
    pub(super) fn is_broken(&self, range: Range<usize>) -> bool {
        self.text[range].contains('\n')
    }

    // Names.

    /// A name that stands nowhere in the text: this one with the first number from `from` on that
    /// is free. How the tool names a node is said here and in [`Draft::name_for`] alone.
    pub(super) fn free_name(&mut self, base: &str, from: usize) -> String {
        // `vec2` with a number would read as another name.
        let digit = base.ends_with(|c: char| c.is_ascii_digit());
        let joint = if digit { "-" } else { "" };
        let name = (from..)
            .map(|number| format!("{base}{joint}{number}"))
            .find(|name| !self.words.contains(name))
            .expect("there are more numbers than words");
        self.words.insert(name.clone());
        self.chosen.push(name.clone());
        name
    }

    /// The name the tool gives a node: its operator with a number.
    pub(super) fn name_for(&mut self, tree: &Tree<'_>, node: usize) -> String {
        let base = operator_of(tree, node);
        self.free_name(&base, 1)
    }

    // Wires.

    /// The bracket of the chain a node is a stage of, and its number there.
    pub(super) fn chain_of(&self, node: usize) -> Option<(usize, usize)> {
        let around = self.tree.around(node)?;
        let number = self.tree.number(node);
        (number > 0 && self.meanings.form(around) == Some("|>")).then_some((around, number))
    }

    /// The node that gives the same value and stands furthest outside: what the last stage of a
    /// chain gives is what the chain gives.
    pub(super) fn whole(&self, mut node: usize) -> usize {
        while let Some((chain, number)) = self.chain_of(node)
            && number > 1
            && number + 1 == self.tree.children(chain).len()
        {
            node = chain;
        }
        node
    }

    /// What gives the value of an expression to a reader that may stand in it. The name of a `let` is not seen within it
    /// (LET-06), but there its last expression, which gives the value (LET-05), can have one.
    pub(super) fn value_for(&self, mut node: usize, reader: Option<usize>) -> usize {
        let stands_in = |form: usize| {
            reader.is_some_and(|reader| form < reader && reader < self.tree.end(form))
        };
        let mut met = Vec::new();
        loop {
            node = match self.tree.children(node) {
                [] => {
                    let mut value = node;
                    // One that stands for itself has no value.
                    while let Some(next) = self.bound_to(value).filter(|of| !met.contains(of)) {
                        met.push(next);
                        value = next;
                    }
                    if !stands_in(value) {
                        return node;
                    }
                    value
                }
                &[_, .., last]
                    if stands_in(node)
                        && matches!(self.meanings.form(node), Some("let" | "do"))
                        && self.meanings.is_an_expression(last) =>
                {
                    last
                }
                _ => return node,
            };
        }
    }

    /// What a `let` binds to the name that stands there, if it is one.
    fn bound_to(&self, node: usize) -> Option<usize> {
        let is_a_name = self.tree.leaf(node).map(leaf::kind) == Some(Kind::Name);
        let Meaning::Bound(binder) = self.meanings.means(node) else {
            return None;
        };
        let (form, number) = self.binding_of(binder).filter(|_| is_a_name)?;
        Some(self.pairs(form)[number].1)
    }

    /// Whether a node is a stage of a chain that goes on behind it.
    pub(super) fn is_a_stage(&self, node: usize) -> bool {
        self.chain_of(node).is_some_and(|(_, number)| number > 1)
    }

    /// The text that gives the value of a node: of a stage, the chain up to it.
    pub(super) fn wire(&self, node: usize) -> Range<usize> {
        let own = self.range(node);
        match self.chain_of(node) {
            Some((chain, number)) if number > 1 => {
                self.range(self.tree.children(chain)[1]).start..own.end
            }
            _ => own,
        }
    }

    /// The value of a node, to stand somewhere else.
    pub(super) fn value(&self, node: usize) -> Vec<Piece> {
        let wire = Piece::Old(self.wire(node));
        match self.is_a_stage(node) {
            true => vec![Piece::new("(|> "), wire, Piece::new(")")],
            false => vec![wire],
        }
    }

    /// Whether something stands there that the graph shows as a node, and not a value or a name.
    pub(super) fn is_a_node(&self, node: usize) -> bool {
        self.tree.call_of(node).is_some()
    }

    /// Whether a node stands there or in a list that stands there.
    pub(super) fn holds_a_node(&self, node: usize) -> bool {
        (node..self.tree.end(node)).any(|within| self.is_a_node(within))
    }

    // Bindings.

    /// The names and the values of a `let`, in pairs.
    pub(super) fn pairs(&self, form: usize) -> Vec<(usize, usize)> {
        let items = self.tree.children(self.tree.children(form)[1]);
        let (pairs, _) = items.as_chunks();
        pairs.iter().map(|&[name, value]| (name, value)).collect()
    }

    /// The binding of a `let` that this node is the name or the value of.
    pub(super) fn binding_of(&self, node: usize) -> Option<(usize, usize)> {
        let vector = self.tree.around(node)?;
        let form = self.tree.around(vector)?;
        let in_let = match self.meanings.slot(node) {
            Slot::Bound => true,
            Slot::Binder => self.meanings.is_a_let(form),
            _ => false,
        };
        // The last name of a broken `let` can lack its value.
        let number = self.tree.number(node) / 2;
        (in_let && number < self.pairs(form).len()).then_some((form, number))
    }

    /// The binding of a `let` that binds this name, alone or in a vector that takes a pair apart.
    pub(super) fn binding_with(&self, binder: usize) -> Option<(usize, usize)> {
        let vector = self.tree.around(binder).filter(|&vector| {
            self.meanings.slot(vector) == Slot::Part && self.tree.takes_apart(vector)
        });
        let in_a_vector = vector.and_then(|vector| {
            let form = self.tree.around(self.tree.around(vector)?)?;
            let pairs = self.meanings.is_a_let(form).then(|| self.pairs(form))?;
            let number = pairs.iter().position(|&(name, _)| name == vector)?;
            Some((form, number))
        });
        in_a_vector.or_else(|| self.binding_of(binder))
    }

    /// Whether the bindings of a `let` stand in one line, or would.
    fn is_flat(&self, form: usize) -> bool {
        let vector = self.tree.children(form)[1];
        match self.pairs(form).len() {
            0 | 1 => !self.is_broken(self.range(form)),
            _ => !self.is_broken(self.range(vector)),
        }
    }

    /// The space between a new name and its value, so that the value stands under those of the
    /// other bindings where they stand under each other.
    pub(super) fn space(&self, form: usize, near: usize, name: &str) -> String {
        let width = |&(name, value): &(usize, usize)| {
            let (name, value) = (self.range(name), self.range(value));
            (!self.is_broken(name.start..value.start)).then(|| {
                let width = self.text[name.start..value.start].chars().count();
                let own = self.text[name].chars().count();
                (width, width > own + 1)
            })
        };
        let pairs = self.pairs(form);
        let aligned = pairs.iter().filter_map(width).any(|(_, wide)| wide);
        let width = pairs
            .get(near)
            .and_then(width)
            .filter(|_| aligned)
            .map_or(0, |(width, _)| width);
        " ".repeat(width.saturating_sub(name.chars().count()).max(1))
    }

    /// Where a statement begins with the comments that stand in lines of their own directly above
    /// it; the first of them may stand behind the `[` of its `let`.
    pub(super) fn above(&self, start: usize) -> usize {
        let mut at = start;
        loop {
            let line = self.text[..at].rfind('\n').map_or(0, |end| end + 1);
            if line == 0 || !self.text[line..at].trim_matches(' ').is_empty() {
                return at;
            }
            let above = self.text[..line - 1].rfind('\n').map_or(0, |end| end + 1);
            let own = self.text[above..].len() - self.text[above..].trim_start_matches(' ').len();
            if self.comments.iter().any(|c| c.start == above + own) {
                at = above + own;
                continue;
            }
            let opens = |c: &&Range<usize>| self.text[above..c.start].trim_end().ends_with('[');
            let first = self.comments.iter().find(|c| c.start >= above);
            return first.filter(opens).map_or(at, |c| c.start.min(at));
        }
    }

    /// Where a statement ends with the comment behind it in its last line.
    pub(super) fn behind(&self, end: usize) -> usize {
        let rest = &self.text[end..];
        let at = end + rest.len() - rest.trim_start_matches([' ', '\t']).len();
        let comment = self.comments.iter().find(|c| c.start == at);
        comment.map_or(end, |comment| comment.end)
    }

    /// Where the next thing stands, a comment or not.
    fn skipped(&self, at: usize) -> usize {
        let rest = &self.text[at..];
        at + rest.len() - rest.trim_start().len()
    }

    /// Whether nothing but spaces follows in this line.
    fn ends_its_line(&self, at: usize) -> bool {
        let line = self.text[at..].split('\n').next();
        line.is_none_or(|rest| rest.trim().is_empty())
    }

    /// Where a binding of a `let` stands, with its comments.
    fn extent(&self, (name, value): (usize, usize)) -> Range<usize> {
        self.above(self.range(name).start)..self.behind(self.range(value).end)
    }

    /// Gives a body a further binding.
    pub(super) fn bind(
        &mut self,
        home: Home,
        name: Piece,
        value: Vec<Piece>,
    ) -> Result<(), Refusal> {
        if let Piece::Name(text, _) = &name {
            let body = |home: Home| match home {
                Home::Let { form, .. } => (form, None),
                Home::Body { first, last } => (first, Some(last)),
            };
            let twice = |other: &Binding| {
                let same = matches!(&other.name, Piece::Name(other, _) if other == text);
                same && body(other.home) == body(home)
            };
            let bound = matches!(home, Home::Let { form, .. } if self.binds(form, text));
            if bound || self.bindings.iter().any(twice) {
                return Err(Refusal::Taken(text.clone()));
            }
        }
        self.bindings.push(Binding { home, name, value });
        Ok(())
    }

    /// Whether a `let` binds this name.
    pub(super) fn binds(&self, form: usize, text: &str) -> bool {
        let pairs = self.pairs(form);
        let mut names = pairs.iter().flat_map(|&(of, _)| self.meanings.names_in(of));
        names.any(|name| self.tree.leaf(name) == Some(text))
    }

    /// Takes a binding out of its `let` and leaves its comments.
    pub(super) fn unbind(&mut self, form: usize, number: usize) {
        let pairs = self.pairs(form);
        let own = |(name, value): (usize, usize)| self.range(name).start..self.range(value).end;
        let before = number.checked_sub(1).map(|k| own(pairs[k]).end);
        let next = pairs.get(number + 1).map(|&pair| own(pair).start);
        self.remove(own(pairs[number]), before, next);
        if next.is_none() {
            // What was nested in the last binding stands where it stood, which is at the end.
            for of in &mut self.bindings {
                if let Home::Let { form: own, binding } = &mut of.home
                    && (*own, *binding) == (form, number)
                {
                    *binding += 1;
                }
            }
            self.emptied = before.is_none().then_some(form);
        }
    }

    /// Takes a statement out from between the end of the one before and the beginning of the next,
    /// and leaves its comments.
    fn remove(&mut self, own: Range<usize>, before: Option<usize>, next: Option<usize>) {
        let (start, mut end) = (own.start, own.end);
        let mut from = start;
        let blank = |range: Range<usize>| self.text[range].trim().is_empty();
        if self.behind(end) > end {
            // The comment behind it moves up to where the binding began.
            end = self
                .comments
                .iter()
                .find(|c| c.start >= end)
                .map_or(end, |c| c.start);
        } else if next.is_some() {
            // Up to the next one, or to a comment that stands by itself.
            end = self.skipped(end);
        } else if let (None, Some(before)) = (next, before) {
            let within = self.comments.iter().any(|c| c.start > start && c.end < end);
            if blank(before..start) && !within {
                from = before;
            }
        }
        self.cut(from..end, Vec::new());
    }

    /// Takes these bindings with their comments out of their `let`, to put them somewhere else.
    pub(super) fn take(&mut self, form: usize, numbers: &[usize]) {
        let pairs = self.pairs(form);
        let extents: Vec<_> = pairs.iter().map(|&pair| self.extent(pair)).collect();
        // Those at the end go with the space before each of them, the others with that behind it.
        let is_taken = |number: &usize| numbers.contains(number);
        let at_the_end = (0..pairs.len()).rev().take_while(is_taken).count();
        let end = pairs.len() - at_the_end;
        for &number in numbers.iter().filter(|&&number| number < end) {
            let own = &extents[number];
            self.cut(own.start..self.skipped(own.end), Vec::new());
        }
        let mut is_behind_a_comment = false;
        for number in end..pairs.len() {
            let own = extents[number].clone();
            let mut start = own.start;
            if let Some(before) = number.checked_sub(1) {
                // A comment that stands by itself stays.
                let gone = match number == end {
                    true => self.range(pairs[before].1).end,
                    false => extents[before].end,
                };
                start = self.text[..own.start].trim_end().len().max(gone);
                is_behind_a_comment |= start > gone;
            }
            // Behind a comment the line ends, and the `let` closes in the next one.
            let is_last = number + 1 == pairs.len();
            let mut left = Vec::new();
            if is_last && is_behind_a_comment && !self.ends_its_line(own.end) {
                let first = pairs[end.saturating_sub(1)].0;
                left.push(Piece::Line(self.column(self.range(first).start)));
            }
            self.cut(start..own.end, left);
        }
    }

    /// Moves these bindings of a `let`, with their comments, before the one of a number.
    pub(super) fn pull(&mut self, form: usize, bindings: &[usize], before: usize) {
        let pairs = self.pairs(form);
        let flat = self.is_flat(form);
        let extents: Vec<_> = pairs.iter().map(|&pair| self.extent(pair)).collect();
        let at = extents[before].start;
        for &number in bindings {
            let own = extents[number].clone();
            let sep = match flat {
                true => Piece::new(" "),
                false => Piece::Line(self.column(at)),
            };
            self.cut(at..at, vec![Piece::Old(own), sep]);
        }
        self.take(form, bindings);
    }

    /// Gives a node a name, unless it has one, and says which. Where it stood stands `left`, or its
    /// name.
    pub(super) fn name(
        &mut self,
        node: usize,
        wanted: Option<&str>,
        left: Option<Vec<Piece>>,
    ) -> Result<(String, Key), Refusal> {
        let node = self.whole(node);
        if let Some(of) = self.named.get(&node) {
            let known = (of.name.clone(), of.key);
            if let (Some(cut), Some(left)) = (of.left, left) {
                self.cuts[cut].pieces = left;
            }
            return Ok(known);
        }
        if let Some((form, number)) = self.binding_of(node) {
            let (binder, _) = self.pairs(form)[number];
            let at = self.range(binder);
            if self.meanings.slot(binder) == Slot::Binder {
                return Ok((self.text[at.clone()].to_string(), at.start));
            }
            if self.tree.leaf(binder) != Some("_") {
                return Err(Refusal::Place);
            }
            let name = self.wanted(wanted, node);
            if self.binds(form, &name) {
                return Err(Refusal::Taken(name));
            }
            let key = self.key();
            self.cut(at, vec![Piece::Name(name.clone(), key)]);
            self.know(node, &name, key, None);
            return Ok((name, key));
        }
        let home = self.home(node).ok_or(Refusal::Fixed)?;
        self.name_at(home, node, wanted, left)
    }

    /// Gives a node a name that is bound at a place. It has none so far.
    pub(super) fn name_at(
        &mut self,
        home: Home,
        node: usize,
        wanted: Option<&str>,
        left: Option<Vec<Piece>>,
    ) -> Result<(String, Key), Refusal> {
        if self.is_an_effect(node) {
            return Err(Refusal::Effect);
        }
        let name = self.wanted(wanted, node);
        let key = self.key();
        let written = Piece::Name(name.clone(), key);
        self.bind(home, written.clone(), self.value(node))?;
        self.know(node, &name, key, Some(self.cuts.len()));
        self.cut(self.wire(node), left.unwrap_or_else(|| vec![written]));
        Ok((name, key))
    }

    fn know(&mut self, node: usize, name: &str, key: Key, left: Option<usize>) {
        let name = name.to_string();
        self.named.insert(node, Named { name, key, left });
    }

    /// Whether the gesture gave this node a name already.
    pub(super) fn got_a_name(&self, node: usize) -> bool {
        self.named.contains_key(&node)
    }

    fn wanted(&mut self, wanted: Option<&str>, node: usize) -> String {
        match wanted {
            Some(name) => name.to_string(),
            None => self.name_for(self.tree, node),
        }
    }

    /// Puts the bindings that the bodies got before another binding of the same `let`.
    pub(super) fn hoist_to(&mut self, form: usize, before: usize) {
        for of in &mut self.bindings {
            if let Home::Let { form: own, binding } = &mut of.home
                && *own == form
                && *binding > before
            {
                *binding = before;
            }
        }
    }

    // Effects.

    /// The expressions of the body in which a node is one of several, or could be: those of a `let`,
    /// of a body with a context of its own, or of the top level, where they are those of `main`
    /// (TICK-06).
    pub(super) fn body_of(&self, node: usize) -> Vec<usize> {
        let slot = self.meanings.slot(node);
        let around = match self.tree.around(node) {
            Some(around) => self.tree.children(around),
            None => self.tree.tops(),
        };
        // In a `sequence` one effect follows another.
        if self.is_a_step(node) && self.tree.around(node).is_some_and(|k| self.holds_steps(k)) {
            let steps = around[1..].iter().copied();
            return steps.filter(|&k| self.is_a_step(k)).collect();
        }
        match slot {
            Slot::Result | Slot::Top => {
                // MOD-25: a declaration can be written as a chain, too.
                let declares = |k: usize| {
                    let is_a_chain = slot == Slot::Top && self.tree.head(k) == Some("|>");
                    let is_one = || declared_by_a_chain(self.text, &self.range(k)).is_some();
                    k != node && is_a_chain && is_one()
                };
                let alike = |&&k: &&usize| self.meanings.slot(k) == slot && !declares(k);
                around.iter().filter(alike).copied().collect()
            }
            Slot::Body { first, last } => around[first..=last].to_vec(),
            // LET-14: `(do a …)` is a body.
            Slot::Value => match self.tree.around(node).and_then(|k| self.meanings.form(k)) {
                Some("do") => around[1..].to_vec(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    /// Whether what stands in this form are the steps of a `sequence`.
    pub(super) fn holds_steps(&self, form: usize) -> bool {
        let of = self.meanings.form(form);
        matches!(of, Some("sequence" | "repeat" | "together"))
    }

    /// Whether an expression is a step of a `sequence`, which can stand nowhere else.
    pub(super) fn is_a_step(&self, node: usize) -> bool {
        let waits = self.meanings.form(node);
        matches!(
            waits,
            Some("wait" | "wait-for" | "stay" | "repeat" | "together")
        ) || self.stands_among_steps(node)
    }

    /// Whether it is one of the steps of a form that has some.
    pub(super) fn stands_among_steps(&self, node: usize) -> bool {
        let Some(around) = self.tree.around(node).filter(|&k| self.holds_steps(k)) else {
            return false;
        };
        // Behind `:times` stands a value.
        let before = self.tree.children(around)[self.tree.number(node).max(1) - 1];
        self.tree.keyword(node).is_none() && self.tree.keyword(before).is_none()
    }

    /// The body in which a node gets its name: where what it gives is the same as where it stands.
    pub(super) fn home(&self, node: usize) -> Option<Home> {
        let home = self.meanings.home(node)?;
        let Some(apart) = self.apart(node) else {
            return Some(home);
        };
        let form = match home {
            Home::Let { form, .. } => form,
            Home::Body { first, .. } => first,
        };
        // STEP-22: a `sequence` computes the names of a `let` once, when it comes to that. Outside of all of them one is
        // computed in each tick, and is there what it is here, unless it keeps a value.
        let steps = std::iter::successors(Some(apart), |&of| self.tree.around(of));
        let mut steps = steps.filter(|&of| self.is_a_step(of));
        let is_in_a_sequence = steps.any(|step| {
            let sequence = self.tree.around(step);
            sequence.is_some_and(|of| (of..self.tree.end(of)).contains(&form))
        });
        // A stage of a chain gives what comes of all before it, too.
        let parts = match self.chain_of(node) {
            Some((chain, number)) => &self.tree.children(chain)[1..=number],
            None => &[node],
        };
        let mut seen = BTreeSet::new();
        let mut parts = parts.iter();
        match is_in_a_sequence || parts.any(|&part| self.hangs_on_its_context(part, &mut seen)) {
            true => Some(Home::Body {
                first: apart,
                last: apart,
            }),
            false => Some(home),
        }
    }

    /// The expression around a node, or the node itself, that is computed at other times than what stands beside it in the
    /// same body: a step of a `sequence`, when that comes to it (STEP-05, STEP-37), a condition of a `cond` behind the first
    /// one, when those before it do not hold (COND-04), and what a `prev` with a `:reset` holds, when that does not hold
    /// (PREV-15). None where a `let` or another body lies between.
    pub(super) fn apart(&self, mut node: usize) -> Option<usize> {
        loop {
            let is_one = self.gives_a_step(node) || self.is_a_later_condition(node);
            if is_one || self.is_held_over_a_reset(node) {
                return Some(node);
            }
            match self.meanings.slot(node) {
                Slot::Value | Slot::Head | Slot::Back | Slot::Part => {
                    node = self.tree.around(node)?
                }
                _ => return None,
            }
        }
    }

    fn is_a_later_condition(&self, node: usize) -> bool {
        let case = self
            .tree
            .around(node)
            .filter(|_| self.tree.number(node) == 0);
        let form = case.and_then(|case| self.tree.around(case));
        let Some(form) = form.filter(|&form| self.meanings.form(form) == Some("cond")) else {
            return false;
        };
        let parts = self.tree.parts_of_cond(form);
        let number = parts.iter().position(|part| part.first() == case.as_ref());
        number.is_some_and(|number| number > 0 && self.tree.is_a_case(parts[number]))
    }

    /// Whether a `prev` holds what this gives, but not in a tick in which its `:reset` holds (PREV-15).
    pub(super) fn is_held_over_a_reset(&self, node: usize) -> bool {
        let around = self
            .tree
            .around(node)
            .filter(|_| self.tree.number(node) == 1);
        around.is_some_and(|form| {
            let mut parts = self.tree.children(form).iter();
            self.meanings.form(form) == Some("prev")
                && self.meanings.slot(node) != Slot::Back
                && parts.any(|&k| self.tree.keyword(k) == Some(":reset"))
        })
    }

    /// Whether an `xfade` takes the weights that a cue gives from what stands here, if that reads them (CUE-29).
    pub(super) fn is_faded(&self, node: usize) -> bool {
        let Some(around) = self.tree.around(node) else {
            return false;
        };
        let items = self.tree.children(around);
        let number = self.tree.number(node);
        // The first argument of a stage is what stands before it.
        let by = match self.meanings.form(around) {
            Some("|>") => items.get(number + 1).copied().filter(|_| number > 0),
            _ if self.chain_of(around).is_some_and(|(_, stage)| stage > 1) => None,
            _ => (number == 1).then_some(around),
        };
        let has_its_time = |form: usize| {
            let mut parts = self.tree.children(form).iter();
            parts.any(|&k| self.tree.keyword(k) == Some(":time"))
        };
        by.is_some_and(|form| self.meanings.form(form) == Some("xfade") && !has_its_time(form))
    }

    /// Whether a node reads a Control, and so the weights of its cases where it stands in an `xfade`.
    pub(super) fn reads_weights(&self, node: usize) -> bool {
        match self.meanings.form(node) {
            Some("control") => true,
            Some("port") => {
                let of = self.tree.children(node).get(1);
                of.is_some_and(|&of| self.tree.leaf(of) == Some("show"))
            }
            _ => false,
        }
    }

    /// Whether something in it, or in a definition that it calls, keeps a value, reads whether its context begins or has an
    /// effect. Of a definition in another module nobody knows it here.
    pub(super) fn hangs_on_its_context(&self, node: usize, seen: &mut BTreeSet<usize>) -> bool {
        // What an `xfade` keeps of its time or of a branch that it does not show (FADE-25, FADE-30), a `try` of its value, and a
        // `port` between two of them.
        let keeps = |word: &str| matches!(word, ":time" | ":inactive" | ":hold" | ":interpolated");
        let is_one = |k: usize| match self.tree.name(k).map(|name| (name, self.meanings.means(k))) {
            Some((_, Meaning::Bound(of))) => {
                let definition = self.tree.around(of);
                let definition = definition.filter(|&form| self.tree.head(form) == Some("defop"));
                definition
                    .is_some_and(|form| seen.insert(form) && self.hangs_on_its_context(form, seen))
            }
            // MOD-11
            Some((name, _)) if self.meanings.is_hidden(k, name) => false,
            // The others are since the last time that it ran (EVERY-07).
            Some((name, _)) => {
                let name = self.meanings.of_the_library(k).unwrap_or(name);
                keeps_or_begins(name)
                    || matches!(name, "tick-dt" | "tick-rate")
                    || matches!(name, "send" | "emit" | "output" | "Save")
                    || name.len() > 1 && name.contains('/')
            }
            None => self.tree.keyword(k).is_some_and(keeps),
        };
        (node..self.tree.end(node)).any(is_one)
    }

    /// Whether a node of this text does something and gives no value where it comes in and sees what this node sees.
    pub(super) fn will_do_something(&self, text: &str, from: usize) -> bool {
        read::read(&in_a_let(text)).is_ok_and(|tree| {
            let meanings = self.meanings.coming_in(&tree, self.brought, Some(from));
            does_something(&meanings, 0)
        })
    }

    /// Whether a node is an effect and gives no value: a call of one of the forms that do nothing
    /// else, or an expression before the last of a body (LET-05).
    pub(super) fn is_an_effect(&self, node: usize) -> bool {
        let body = self.body_of(node);
        does_something(self.meanings, node) || body.last().is_some_and(|&last| last != node)
    }

    /// Whether the place of this body holds one expression and no more, such as a branch.
    fn holds_one(&self, node: usize) -> bool {
        let around = self.tree.around(node);
        matches!(self.meanings.slot(node), Slot::Body { .. })
            && around.is_some_and(|around| {
                let form = self.meanings.form(around);
                self.meanings.slot(around) == Slot::Part
                    || matches!(
                        form,
                        Some(
                            "if" | "when"
                                | "cond"
                                | "catch"
                                | "try"
                                | "prev"
                                | "readback"
                                | "hold-when"
                                | "wait"
                                | "wait-for"
                                | "stay"
                        )
                    )
            })
    }

    /// Puts an effect into the body of this node: behind the node, or at the end of the effects
    /// of the body, which is before its value.
    pub(super) fn act(
        &mut self,
        node: usize,
        behind: bool,
        pieces: Vec<Piece>,
    ) -> Result<(), Refusal> {
        let body = self.body_of(node);
        let (Some(&first), Some(&last)) = (body.first(), body.last()) else {
            return Err(Refusal::Effect);
        };
        let at = if behind { node } else { last };
        let before = !behind && !does_something(self.meanings, last);
        let own = self.range(at);
        let line = self.text[..own.start].rfind('\n').map_or(0, |end| end + 1);
        let lines = self.text[line..own.start].trim().is_empty()
            || self.is_broken(self.range(first).start..self.range(last).end);
        let next = |at: usize| match lines {
            true => Piece::Line(self.column(at)),
            false => Piece::new(" "),
        };
        if self.holds_one(at) {
            let mut around = vec![Piece::new("(do ")];
            let old = Piece::Around(own.clone());
            if before {
                around.extend(pieces);
                around.extend([Piece::new(" "), old]);
            } else {
                around.extend([old, Piece::new(" ")]);
                around.extend(pieces);
            }
            around.push(Piece::new(")"));
            self.cuts.push(Cut {
                range: own,
                pieces: around,
                around: true,
            });
        } else if before {
            let start = if lines {
                self.above(own.start)
            } else {
                own.start
            };
            let next = next(start);
            self.cut(start..start, [pieces, vec![next]].concat());
        } else {
            let end = if lines { self.behind(own.end) } else { own.end };
            let next = next(own.start);
            self.cut(end..end, [vec![next], pieces].concat());
        }
        Ok(())
    }

    /// Puts what stands in a form around one expression in it around another expression.
    pub(super) fn put_around(&mut self, node: usize, form: usize, inner: usize) {
        let [own, form, inner] = [node, form, inner].map(|of| self.range(of));
        let before = form.start..inner.start;
        let mut pieces = match self.is_broken(own.clone()) && !self.is_broken(before.clone()) {
            true => {
                let end = before.start + self.text[before.clone()].trim_end().len();
                let next = Piece::Line(self.column(own.start) + 2);
                vec![Piece::Old(before.start..end), next]
            }
            false => vec![Piece::Old(before)],
        };
        pieces.extend([Piece::Around(own.clone()), Piece::Old(inner.end..form.end)]);
        self.cuts.push(Cut {
            range: own,
            pieces,
            around: true,
        });
    }

    /// Takes an effect out of its body, where others stand beside it, and says whether it did.
    pub(super) fn stop(&mut self, node: usize) -> bool {
        let body = self.body_of(node);
        let number = body.iter().position(|&k| k == node);
        let Some(number) = number.filter(|_| body.len() > 1) else {
            return false;
        };
        let before = number.checked_sub(1).map(|k| self.range(body[k]).end);
        let next = body.get(number + 1).map(|&k| self.range(k).start);
        self.remove(self.range(node), before, next);
        true
    }

    // Layout.

    /// Writes the bindings that the bodies got.
    fn lay_out(&mut self) {
        let mut todo = std::mem::take(&mut self.bindings);
        while let Some(first) = todo.first() {
            let home = first.home;
            let (own, others): (Vec<_>, Vec<_>) = todo.into_iter().partition(|b| b.home == home);
            todo = others;
            match home {
                Home::Let { form, binding } => self.lay_out_in(form, binding, own),
                Home::Body { first, last } => self.lay_out_around(first, last, own),
            }
        }
    }

    fn lay_out_in(&mut self, form: usize, binding: usize, own: Vec<Binding>) {
        let pairs = self.pairs(form);
        let flat = self.is_flat(form);
        let vector = self.range(self.tree.children(form)[1]);
        for (k, Binding { name, value, .. }) in own.into_iter().enumerate() {
            let near = binding.min(pairs.len().saturating_sub(1));
            let space = match (&name, flat) {
                (Piece::Name(text, _), false) => self.space(form, near, text),
                _ => " ".to_string(),
            };
            let mut pieces = vec![name, Piece::New(space)];
            pieces.extend(value);
            let at = if let Some(&(before, _)) = pairs.get(binding) {
                let start = self.range(before).start;
                if flat {
                    pieces.push(Piece::new(" "));
                    start
                } else {
                    let at = self.above(start);
                    pieces.push(Piece::Line(self.column(at)));
                    at
                }
            } else if let Some(&(last, value)) = pairs.last() {
                let end = self.range(value).end;
                let is_first = k == 0 && self.emptied == Some(form) && self.behind(end) == end;
                if !is_first {
                    pieces.insert(
                        0,
                        match flat {
                            true => Piece::new(" "),
                            false => Piece::Line(self.column(self.range(last).start)),
                        },
                    );
                }
                if flat { end } else { self.behind(end) }
            } else {
                let column = self.column(vector.start) + 1;
                if k > 0 {
                    pieces.insert(0, Piece::Line(column));
                }
                vector.start + 1
            };
            self.cut(at..at, pieces);
        }
    }

    fn goes_over_a_line(&self, piece: &Piece) -> bool {
        match piece {
            Piece::New(text) => text.contains('\n'),
            Piece::Old(range) | Piece::Around(range) | Piece::Copy(range, _) => {
                self.is_broken(range.clone())
            }
            Piece::Line(_) => true,
            Piece::Name(..) => false,
            Piece::Group(pieces) | Piece::Block(_, pieces) => {
                pieces.iter().any(|piece| self.goes_over_a_line(piece))
            }
        }
    }

    /// Puts a `let` around a body that has none.
    fn lay_out_around(&mut self, first: usize, last: usize, own: Vec<Binding>) {
        let body = self.range(first).start..self.range(last).end;
        let broken = |piece: &Piece| self.goes_over_a_line(piece);
        let lines = self.is_broken(body.clone()) || own.iter().any(|b| b.value.iter().any(broken));
        let column = self.column(body.start);
        let next = |by: usize| match lines {
            true => Piece::Line(column + by),
            false => Piece::new(" "),
        };
        let mut pieces = vec![Piece::new("(let [")];
        for (k, Binding { name, value, .. }) in own.into_iter().enumerate() {
            if k > 0 {
                pieces.push(next(6));
            }
            pieces.extend([name, Piece::new(" ")]);
            pieces.extend(value);
        }
        pieces.extend([
            Piece::new("]"),
            next(2),
            Piece::Around(body.clone()),
            Piece::new(")"),
        ]);
        self.cuts.push(Cut {
            range: body,
            pieces,
            around: true,
        });
    }

    /// The new text: the old one with all that was cut and put in, and with every comment.
    pub(super) fn change(mut self) -> Result<Change, Refusal> {
        self.lay_out();
        let mut drawn = self.drawn();
        // A comment that stood within what is gone goes above the statement it stood in; where that
        // is gone too, above its form, and at last to the end of the text.
        for step in 0..3 {
            let kept = |c: &Range<usize>| {
                let run = drawn
                    .runs
                    .iter()
                    .find(|run| !run.copied && run.old <= c.start && c.end <= run.old + run.length);
                run.is_some() || self.dropped.contains(&c.start)
            };
            let lost: Vec<_> = self.comments.iter().filter(|c| !kept(c)).cloned().collect();
            if lost.is_empty() {
                break;
            }
            for comment in lost {
                let at = match step {
                    0 => self.statement(comment.start),
                    1 => self.above(self.form_around(comment.start)),
                    _ => self.text.len(),
                };
                let line = Piece::Line(self.column(at));
                let pieces = match step {
                    2 => vec![Piece::Line(0), Piece::Old(comment)],
                    _ => vec![Piece::Old(comment), line],
                };
                self.cut(at..at, pieces);
            }
            drawn = self.drawn();
        }
        let dividers = |text: &str| text.split('\n').filter(|line| divides(line)).count();
        if dividers(&drawn.text) != dividers(self.text) {
            return Err(Refusal::Divides);
        }
        let tree = read::read(&drawn.text).map_err(|_| Refusal::Unread)?;
        let meanings = Meanings::among(&tree, self.brought);
        self.names_hold(&drawn, &meanings)?;
        let moved = ways::moved(&self, &drawn, &meanings);
        let splices = drawn.replaced.iter().map(|(range, new)| Splice {
            range: range.clone(),
            text: drawn.text[new.clone()].to_string(),
        });
        let splices = splices.collect();
        let kept = drawn.runs.iter().filter(|run| !run.copied);
        let kept = kept.map(|run| Kept {
            from: run.old..run.old + run.length,
            to: run.new,
        });
        let kept = kept.filter(|of| !of.from.is_empty()).collect();
        let binder = |name: &String| {
            let is_it = |&k: &usize| tree.leaf(k) == Some(name) && meanings.slot(k) == Slot::Binder;
            let binder = (0..tree.size()).find(is_it)?;
            Some(tree.nodes()[binder].range())
        };
        let named = self.chosen.iter().filter_map(binder).collect();
        drop(meanings);
        drop(tree);
        Ok(Change {
            splices,
            kept,
            moved,
            named,
            put: drawn.put,
            text: drawn.text,
        })
    }

    /// Where the statement begins in which a comment stands.
    fn statement(&self, at: usize) -> usize {
        let holds = |&node: &usize| {
            let range = self.range(node);
            range.start < at && at < range.end
        };
        // The nodes are numbered in reading order, so the last that holds it is the innermost.
        let mut node = (0..self.tree.size()).rfind(holds);
        while let Some(inner) = node {
            let start = self.range(inner).start;
            match self.meanings.slot(inner) {
                Slot::Bound => {
                    let (form, number) = self.binding_of(inner).expect("a binding");
                    return self.range(self.pairs(form)[number].0).start;
                }
                Slot::Result | Slot::Body { .. } | Slot::Top | Slot::Form => return start,
                _ => node = self.tree.around(inner),
            }
        }
        at
    }

    /// Where the form on the top level begins in which something stands.
    fn form_around(&self, at: usize) -> usize {
        let starts = self.tree.tops().iter().map(|&top| self.range(top).start);
        starts.take_while(|&start| start <= at).last().unwrap_or(0)
    }

    /// Whether every name still means what it meant, and every new one what it should.
    fn names_hold(&self, drawn: &Drawn, now: &Meanings<'_, '_>) -> Result<(), Refusal> {
        let tree = now.tree();
        let old: HashMap<usize, usize> = (0..self.tree.size())
            .filter(|&node| self.tree.leaf(node).is_some())
            .map(|node| (self.range(node).start, node))
            .collect();
        let was = |node: usize| {
            let at = tree.nodes()[node].range();
            let from = drawn.origin(at.start)?;
            let leaf = *old.get(&from)?;
            (self.tree.leaf(leaf) == tree.leaf(node)).then_some(leaf)
        };
        let known_by = |node: usize| {
            let at = tree.nodes()[node].range().start;
            let written = drawn.names.get(&at).copied();
            written.or_else(|| was(node).map(|leaf| self.range(leaf).start))
        };
        let starts = (0..tree.size()).filter(|&node| tree.leaf(node).is_some());
        let stands = starts.filter(|&node| drawn.is_new(tree.nodes()[node].range().start));
        if stands.count() < drawn.names.len() {
            return Err(Refusal::Unread);
        }
        for node in 0..tree.size() {
            let Some(text) = tree.leaf(node) else {
                continue;
            };
            if !matches!(leaf::kind(text), Kind::Name | Kind::FieldPath)
                || now.slot(node) == Slot::Binder
            {
                continue;
            }
            let name = || before_the_point(text).to_string();
            let means = now.means(node);
            let key = match means {
                Meaning::Bound(binder) => known_by(binder),
                _ => None,
            };
            if let Some(wanted) = drawn.names.get(&tree.nodes()[node].range().start) {
                match means {
                    _ if key == Some(*wanted) => {}
                    Meaning::Free => return Err(Refusal::Reach(name())),
                    _ => return Err(Refusal::Taken(name())),
                }
            } else if let Some(leaf) = was(node) {
                let holds = match self.meanings.means(leaf) {
                    Meaning::Bound(binder) => key == Some(self.range(binder).start),
                    Meaning::Free => means == Meaning::Free,
                    Meaning::Doubt => true,
                };
                match means {
                    _ if holds => {}
                    Meaning::Free => return Err(Refusal::Reach(name())),
                    _ => return Err(Refusal::Taken(name())),
                }
            }
        }
        Ok(())
    }

    /// The old text with what was cut out of it and put into it.
    fn drawn(&self) -> Drawn {
        let mut order: Vec<&Cut> = self.cuts.iter().collect();
        // An insertion before what is replaced behind it, a larger piece before one within it.
        order.sort_by_key(|cut| {
            let empty = cut.range.is_empty();
            let end = std::cmp::Reverse(cut.range.end);
            (cut.range.start, !empty, end, !cut.around)
        });
        let leaves = (0..self.tree.size()).filter(|&node| self.tree.leaf(node).is_some());
        let strings = (0..self.tree.size()).filter_map(|node| match self.tree.nodes()[node].item {
            Item::Leaf(text) if text.contains('\n') => Some(self.range(node)),
            _ => None,
        });
        let mut pen = Pen {
            text: self.text,
            cuts: order,
            strings: strings.collect(),
            leaves: leaves.map(|node| self.range(node)).collect(),
            joint: false,
            drawn: Drawn::default(),
        };
        pen.range(0..self.text.len(), 0, Within::All);
        pen.drawn
    }
}

impl Drawn {
    /// Where a byte of the new text stood in the old one.
    pub(super) fn origin(&self, new: usize) -> Option<usize> {
        // They were written one after another.
        let before = self.runs.partition_point(|run| run.new <= new);
        let run = &self.runs[before.checked_sub(1)?];
        (new < run.new + run.length).then(|| run.old + new - run.new)
    }

    /// Whether the name that stands there was written by the gesture.
    pub(super) fn is_new(&self, at: usize) -> bool {
        self.names.contains_key(&at)
    }

    /// Where a byte of the old text stands in the new one, as itself or as a copy.
    pub(super) fn image(&self, old: usize, copied: bool) -> Option<usize> {
        let mut runs = self.runs.iter().filter(|run| run.copied == copied);
        let run = runs.find(|r| (r.old..r.old + r.length).contains(&old))?;
        Some(run.new + old - run.old)
    }
}

/// Writes the new text.
struct Pen<'d> {
    text: &'d str,
    cuts: Vec<&'d Cut>,
    /// The strings that go over the end of a line: nothing in them is moved.
    strings: Vec<Range<usize>>,
    /// The leaves, in the order of the text.
    leaves: Vec<Range<usize>>,
    /// Whether something new meets what stands before it.
    joint: bool,
    drawn: Drawn,
}

fn column(before: &str) -> usize {
    let line = before.rsplit('\n').next().unwrap_or("");
    line.chars().count()
}

impl Pen<'_> {
    /// Writes a range of the old text with its cuts, its lines moved by this many columns.
    fn range(&mut self, range: Range<usize>, by: isize, within: Within) {
        let mut at = range.start;
        for k in 0..self.cuts.len() {
            let cut = self.cuts[k];
            let (start, end) = (cut.range.start, cut.range.end);
            if start < at || end > range.end {
                continue;
            }
            let counts = match within {
                Within::All => true,
                _ if cut.range.is_empty() => start > range.start && end < range.end,
                Within::Itself => cut.range != range || !cut.around,
                Within::Inside => cut.range != range,
            };
            if !counts {
                continue;
            }
            self.keep(at..start, by, false);
            let from = self.drawn.text.len();
            self.joint = !self.splits_a_leaf(start);
            for piece in &cut.pieces {
                self.piece(piece, by);
            }
            // Where nothing was put in, the text before meets the text behind.
            self.joint = !self.splits_a_leaf(end);
            let mut others = self.cuts[k + 1..].iter().map(|next| next.range.start);
            let next = others.find(|&start| start >= end);
            if end < range.end && next != Some(end) {
                self.join(self.text[end..].chars().next());
            }
            if within == Within::All {
                let to = self.drawn.text.len();
                self.drawn.replaced.push((cut.range.clone(), from..to));
            }
            at = end;
        }
        self.keep(at..range.end, by, false);
    }

    fn splits_a_leaf(&self, at: usize) -> bool {
        let next = self.leaves.partition_point(|leaf| leaf.end <= at);
        self.leaves.get(next).is_some_and(|leaf| leaf.start < at)
    }

    /// Keeps two leaves apart that met only a bracket before: `(+ 1(f)2)`.
    fn join(&mut self, next: Option<char>) {
        let Some(next) = next.filter(|_| std::mem::take(&mut self.joint)) else {
            return;
        };
        let before = self.drawn.text.chars().next_back();
        if before.is_some_and(read::is_in_an_atom) && read::is_in_an_atom(next) {
            self.drawn.text.push(' ');
        }
    }

    fn piece(&mut self, piece: &Piece, by: isize) {
        let moved = |pen: &Self, range: &Range<usize>| {
            column(&pen.drawn.text) as isize - column(&pen.text[..range.start]) as isize
        };
        match piece {
            Piece::New(text) => {
                self.join(text.chars().next());
                self.drawn.text.push_str(text);
            }
            Piece::Line(column) => self.line(*column as isize + by),
            Piece::Old(range) => self.range(range.clone(), moved(self, range), Within::Inside),
            Piece::Around(range) => self.range(range.clone(), moved(self, range), Within::Itself),
            Piece::Copy(range, others) => {
                let by = moved(self, range);
                let mut at = range.start;
                for (own, other) in others {
                    if own.start >= at && own.end <= range.end {
                        self.keep(at..own.start, by, true);
                        self.piece(other, by);
                        at = own.end;
                    }
                }
                self.keep(at..range.end, by, true);
            }
            Piece::Name(name, key) => {
                self.join(name.chars().next());
                self.drawn.names.insert(self.drawn.text.len(), *key);
                self.drawn.text.push_str(name);
            }
            Piece::Group(pieces) => pieces.iter().for_each(|piece| self.piece(piece, by)),
            Piece::Block(number, pieces) => {
                // A bracket or a leaf that stands before it would else be one with it.
                let begins = column(&self.drawn.text) as isize;
                let from = self.drawn.text.len();
                pieces.iter().for_each(|piece| self.piece(piece, begins));
                self.drawn.put.push((*number, from..self.drawn.text.len()));
            }
        }
    }

    fn line(&mut self, column: isize) {
        let windows = self
            .text
            .split_once('\n')
            .is_some_and(|(line, _)| line.ends_with('\r'));
        self.drawn
            .text
            .push_str(if windows { "\r\n" } else { "\n" });
        self.joint = false;
        let spaces = usize::try_from(column).unwrap_or(0);
        self.drawn.text.extend(std::iter::repeat_n(' ', spaces));
    }

    /// Writes a piece of the old text as it is, but for the spaces at the beginning of its lines.
    fn keep(&mut self, range: Range<usize>, by: isize, copied: bool) {
        let mut at = range.start;
        if by != 0 {
            let text = &self.text[..range.end];
            while let Some(end) = text[at..].find('\n').map(|k| at + k + 1) {
                self.run(at..end, copied);
                at = end;
                if self.strings.iter().any(|s| s.start < end && end < s.end) {
                    continue;
                }
                let rest = &text[at..];
                let spaces = rest.len() - rest.trim_start_matches(' ').len();
                at += spaces;
                if !text[at..].starts_with(['\n', '\r']) {
                    let spaces = usize::try_from(spaces as isize + by).unwrap_or(0);
                    self.drawn.text.extend(std::iter::repeat_n(' ', spaces));
                }
            }
        }
        self.run(at..range.end, copied);
    }

    fn run(&mut self, range: Range<usize>, copied: bool) {
        if !range.is_empty() {
            self.join(self.text[range.start..].chars().next());
            self.drawn.runs.push(Run {
                old: range.start,
                new: self.drawn.text.len(),
                length: range.len(),
                copied,
            });
            self.drawn.text.push_str(&self.text[range]);
        }
    }
}

/// A node as the value of a `let`: on the top level a word that a capital leads declares something.
pub(super) fn in_a_let(node: &str) -> String {
    format!("(let [] {node}\n)")
}

/// Whether a call is of a form that has an effect and gives no value (62-effects, 91-sequences), or
/// of one whose value is that of its last expression, and that is one.
pub(super) fn does_something(of: &Meanings<'_, '_>, mut node: usize) -> bool {
    let tree = of.tree();
    loop {
        match of.form(node) {
            Some("send" | "emit" | "output" | "Save" | "nothing" | "when" | "wait") => return true,
            Some("sequence" | "repeat") => return !gives_a_value(of, node),
            Some(
                "let" | "do" | "if" | "cond" | "every-when" | "every" | "reset-when" | "for-each",
            ) => {
                let children = tree.children(node);
                node = children[children.len() - 1];
            }
            _ => return false,
        }
    }
}

/// Whether a `sequence` or a `repeat` gives the value of a `stay` in it (STEP-16). In a `together` it would be `()` (STEP-38).
fn gives_a_value(of: &Meanings<'_, '_>, node: usize) -> bool {
    let tree = of.tree();
    let mut stays = (node..tree.end(node)).filter(|&k| of.form(k) == Some("stay"));
    stays.any(|stay| {
        let mut around = std::iter::successors(tree.around(stay), |&k| tree.around(k));
        let ends = |k: usize| matches!(of.form(k), Some("sequence" | "together"));
        around.find(|&k| k == node || ends(k)) == Some(node)
    })
}

/// The word for what a node does, as a tool can name it.
fn operator_of(tree: &Tree<'_>, node: usize) -> String {
    let items = tree.children(node);
    let head = match (tree.head(node), tree.leaf(node)) {
        // What a chain gives, its last stage gives.
        (Some("|>"), _) if items.len() > 2 => return operator_of(tree, items[items.len() - 1]),
        (Some(head), _) => head,
        (_, Some(leaf)) => match leaf::kind(leaf) {
            Kind::FieldPath | Kind::Name => leaf.rsplit('.').next().unwrap_or(leaf),
            _ => "value",
        },
        _ if tree.square(node).is_some() => "list",
        _ => "node",
    };
    let word = match head {
        "+" => "add",
        "-" => "sub",
        "*" => "mul",
        "/" => "div",
        "<" => "less",
        ">" => "more",
        "<=" => "at-most",
        ">=" => "at-least",
        "=" => "equal",
        _ => head.rsplit('/').next().unwrap_or(head),
    };
    let word = word.trim_end_matches(['?', '!']);
    // DEFOP-12, TICK-05: a capital leads a type or a declaration.
    let mut letters = word.chars();
    let first = letters.next().map(|c| c.to_lowercase().to_string());
    let word = first.unwrap_or_default() + letters.as_str();
    match leaf::kind(&word) {
        Kind::Name => word,
        _ => "node".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two new names of one gesture can be written alike. Where one takes away what the other should mean there, the gesture
    /// comes to nothing.
    #[test]
    fn a_new_name_does_not_take_the_place_of_another() {
        let text = "(let [a 1] (let [b 2] (+ (* a 3) (* b 4))))";
        let tree = read::read(text).unwrap();
        let meanings = Meanings::of(&tree);
        let node = |of: &str| {
            let at = text.find(of).unwrap();
            let is_it = |&node: &usize| tree.nodes()[node].range() == (at..at + of.len());
            (0..tree.size()).find(is_it).unwrap()
        };
        let [first, second] = ["(* a 3)", "(* b 4)"].map(node);
        let outer = Home::Let {
            form: node(text),
            binding: 1,
        };
        let inner = Home::Let {
            form: node(&text["(let [a 1] ".len()..text.len() - 1]),
            binding: 1,
        };
        let changed = |names: [&str; 2]| {
            let own = Own::of(text, 0..text.len());
            let mut draft = Draft::new(&own, &meanings);
            draft.name_at(outer, first, Some(names[0]), None).unwrap();
            draft.name_at(inner, second, Some(names[1]), None).unwrap();
            draft.change().map(|_| ())
        };
        assert_eq!(changed(["x", "y"]), Ok(()));
        assert_eq!(changed(["x", "x"]), Err(Refusal::Taken("x".to_string())));
    }
}
