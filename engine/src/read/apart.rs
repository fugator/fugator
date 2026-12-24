//! A pair taken apart: `[a b]` in place of a name in a `let`, a `fn` or a `for-each` (DATA-04 to DATA-06).
//!
//! It is written out here, behind the reader and before any name has a meaning: the vector becomes one name for
//! the whole pair, and its two names bind the fields of it. `(let [[k v] e] …)` is `(let [p e k p.first v p.second]
//! …)`, and the body of a `fn` or a `for-each` stands in a `let` of the two fields. So everything behind it knows
//! only names.

use super::{Bracket, Item, Tree};
use crate::part;

/// What each name of a pair ends with, behind one or more `[`. No text has such a leaf (READ-01).
const PAIR: &str = "]";

/// The reason to stop where the name of a pair that is taken apart counts, which no rule gives: in a call site
/// (RAND-02) and in the place of a cell that a swap looks for (SWAP-08).
pub(crate) const UNNAMED: &str = "NR-120";

/// The names of the pairs that a program takes apart: `[]` for the first in a form, `[[]` for the second, and so
/// on. That those of another form are called alike does not matter, as nothing but the fields right behind it reads
/// such a name.
pub(crate) struct Names {
    first: String,
    second: String,
}

impl Names {
    /// As many as this text can need.
    pub(crate) fn of(text: &str) -> Self {
        let brackets = "[".repeat(text.matches('[').count());
        Names {
            first: format!("{brackets}{PAIR}.first"),
            second: format!("{brackets}{PAIR}.second"),
        }
    }

    /// The name of this pair of a form, counted from 1, and those of its two fields.
    fn at(&self, number: usize) -> Name<'_> {
        let end = self.first.len() - ".first".len();
        let begin = end - PAIR.len() - number;
        Name {
            pair: &self.first[begin..end],
            fields: [&self.first[begin..], &self.second[begin..]],
        }
    }
}

struct Name<'a> {
    pair: &'a str,
    fields: [&'a str; 2],
}

/// Whether this is the name of a pair that is taken apart.
pub(crate) fn is_a_pair(name: &str) -> bool {
    name.starts_with('[')
}

/// A node of the tree that is written out.
enum Part<'a> {
    /// One of the text, with what stands in it.
    Old(usize),
    /// A bracket of the text, with this in it.
    Within(usize, Vec<Part<'a>>),
    /// A leaf that comes in for this node.
    Word(&'a str, usize),
    /// A bracket that comes in for this node.
    New(Bracket, usize, Vec<Part<'a>>),
}

impl Tree<'_> {
    /// Whether a vector of two names, or `_`, stands in place of a name, which takes a pair apart (DATA-04).
    fn takes_apart(&self, node: usize) -> bool {
        let parts = self.square(node);
        parts.is_some_and(|parts| {
            parts.len() == 2 && parts.iter().all(|&part| self.is_name_or_blank(part))
        })
    }

    /// What stands in the vector of a `let`, a `fn` or a `for-each` with a body, each binder with what is behind it,
    /// if one of them takes a pair apart.
    fn apart_in(&self, form: usize) -> Option<std::slice::Chunks<'_, usize>> {
        let &[head, vector, _, ..] = self.call_of(form)? else {
            return None;
        };
        let step = match self.leaf(head)? {
            "let" | "for-each" => 2,
            "fn" => 1,
            _ => return None,
        };
        let bound = self.square(vector)?.chunks(step);
        let is_one = bound.clone().any(|of| self.takes_apart(of[0]));
        is_one.then_some(bound)
    }

    /// Whether this `for-each` with such binders is a stage of a chain that puts its value before others of them, or
    /// before the expression of `:key`. The model takes the pairs apart before it writes the chain out, and so
    /// misses them there; by DEFOP-31 the chain says the same as the call.
    fn is_misread(&self, form: usize) -> bool {
        let is_a_stage = self
            .parent(form)
            .is_some_and(|chain| self.head(chain) == Some("|>"))
            && self.head(form) == Some("for-each");
        let vector = self.children(form)[1];
        let Some(free) = self.free_binder(vector).filter(|_| is_a_stage) else {
            return false;
        };
        let (before, behind) = self.children(vector).split_at(free + 1);
        let is_apart = |&binder: &usize| self.takes_apart(binder);
        behind.iter().any(is_apart)
            || before.iter().step_by(2).any(is_apart)
                && behind.iter().any(|&word| self.leaf(word) == Some(":key"))
    }

    /// The names that each of these binders gives with the body that begins here: itself, or those in the vector
    /// that takes a pair apart. `_` gives none.
    pub(crate) fn names_given(&self, binders: &[usize], body: usize) -> Vec<Vec<&str>> {
        let mut body = body;
        let given = binders.iter().map(|&binder| {
            let name = self.leaf(binder).expect("a name or _");
            if !is_a_pair(name) {
                return Vec::from_iter((name != "_").then_some(name));
            }
            // Its `let` is the next one, unless both of its names are `_`.
            let of_it = |form: usize| {
                let &[_, vector, within] = self.call_of(form)? else {
                    return None;
                };
                let field = self.leaf(*self.square(vector)?.get(1)?)?;
                let is_its = field.split_once('.').is_some_and(|(pair, _)| pair == name);
                is_its.then_some((vector, within))
            };
            let Some((vector, within)) = of_it(body) else {
                return Vec::new();
            };
            body = within;
            let names = self.children(vector).iter().step_by(2);
            names.filter_map(|&name| self.leaf(name)).collect()
        });
        given.collect()
    }
}

impl<'a> Tree<'a> {
    /// The tree with each pair that is taken apart written out; or the reason to stop.
    pub(crate) fn with_pairs_apart<'b>(self, names: &'b Names) -> Result<Tree<'b>, &'static str>
    where
        'a: 'b,
    {
        let nodes = 0..self.nodes.len();
        let mut forms = nodes
            .filter(|&form| self.apart_in(form).is_some())
            .peekable();
        if forms.peek().is_none() {
            return Ok(self);
        }
        if forms.any(|form| self.is_misread(form)) {
            return Err(part::FAULT);
        }
        let mut out = Tree::default();
        let mut open = Vec::new();
        // The parts still to write, the next on top; none closes the bracket that is open.
        let mut todo: Vec<Option<Part<'b>>> =
            (self.tops.iter().rev().map(|&top| Some(Part::Old(top)))).collect();
        while let Some(next) = todo.pop() {
            let Some(part) = next else {
                open.pop();
                continue;
            };
            let part = match part {
                Part::Old(form) => match self.apart_in(form) {
                    Some(bound) => self.written_apart(form, bound, names),
                    None => part,
                },
                part => part,
            };
            let (node, bracket, parts) = match part {
                Part::Word(word, node) => {
                    let of = &self.nodes[node];
                    out.add(&open, of.line, of.from, Item::Leaf(word));
                    continue;
                }
                Part::Old(node) => match &self.nodes[node].item {
                    Item::Leaf(text) => {
                        let of = &self.nodes[node];
                        out.add(&open, of.line, of.from, Item::Leaf(text));
                        continue;
                    }
                    Item::Seq { bracket, children } => {
                        let parts = children.iter().map(|&k| Part::Old(k)).collect();
                        (node, *bracket, parts)
                    }
                },
                Part::Within(node, parts) => {
                    let Item::Seq { bracket, .. } = self.nodes[node].item else {
                        unreachable!("only a bracket has something in it")
                    };
                    (node, bracket, parts)
                }
                Part::New(bracket, node, parts) => (node, bracket, parts),
            };
            let of = &self.nodes[node];
            let children = Vec::new();
            let new = out.add(&open, of.line, of.from, Item::Seq { bracket, children });
            out.nodes[new].written = of.written;
            open.push(new);
            todo.push(None);
            todo.extend(parts.into_iter().rev().map(Some));
        }
        Ok(out)
    }

    /// A form with one name for each pair that it takes apart, and the names in the vectors as names for the fields:
    /// in a `let` behind the pair, else in a `let` around the body and around the expression of `:key`.
    fn written_apart<'b>(
        &self,
        form: usize,
        bound: std::slice::Chunks<'_, usize>,
        names: &'b Names,
    ) -> Part<'b>
    where
        'a: 'b,
    {
        let binders: Vec<usize> = bound.clone().map(|of| of[0]).collect();
        let mut count = 0;
        let ones: Vec<Option<Name<'b>>> = (binders.iter())
            .map(|&binder| {
                self.takes_apart(binder).then(|| {
                    count += 1;
                    names.at(count)
                })
            })
            .collect();
        let name = |k: usize| match &ones[k] {
            Some(one) => Part::Word(one.pair, binders[k]),
            None => Part::Old(binders[k]),
        };
        // The names in the vector, each with its field; `_` binds nothing.
        let fields = |k: usize| {
            let of = ones[k].iter().flat_map(|one| {
                let parts = self.children(binders[k]).iter().zip(one.fields);
                parts.filter(|(name, _)| self.name(**name).is_some())
            });
            of.flat_map(|(&name, field)| [Part::Old(name), Part::Word(field, name)])
                .collect::<Vec<_>>()
        };
        let under_let = |body: Vec<Part<'b>>| {
            (0..binders.len()).rev().fold(body, |body, k| {
                let (fields, binder) = (fields(k), binders[k]);
                if fields.is_empty() {
                    return body;
                }
                let bound = Part::New(Bracket::Square, binder, fields);
                let mut form = vec![Part::Word("let", binder), bound];
                form.extend(body);
                vec![Part::New(Bracket::Round, binder, form)]
            })
        };
        let olds = |of: &[usize]| -> Vec<Part<'b>> { of.iter().map(|&k| Part::Old(k)).collect() };
        let parts = self.children(form);
        let (head, vector, body) = (parts[0], parts[1], &parts[2..]);
        let is_a_let = self.leaf(head) == Some("let");
        let mut within = Vec::new();
        for (k, of) in bound.enumerate() {
            within.push(name(k));
            let behind = olds(&of[1..]);
            match self.leaf(binders[k]) {
                Some(":key") if !is_a_let => within.extend(under_let(behind)),
                _ if is_a_let && !behind.is_empty() => {
                    within.extend(behind);
                    within.extend(fields(k));
                }
                _ => within.extend(behind),
            }
        }
        let body = match is_a_let {
            true => olds(body),
            false => under_let(olds(body)),
        };
        let mut parts = vec![Part::Old(head), Part::Within(vector, within)];
        parts.extend(body);
        Part::Within(form, parts)
    }
}
