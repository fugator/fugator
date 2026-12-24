//! A pair taken apart: `[a b]` in place of a name in a `let`, a `fn` or a `for-each` (DATA-04 to DATA-06).
//!
//! It is written out here, behind the reader and before any name has a meaning: the vector becomes one name for
//! the whole pair, and its two names bind the fields of it. `(let [[k v] e] …)` is `(let [p e k p.first v p.second]
//! …)`, and the body of a `fn` or a `for-each` stands in a `let` of the two fields. So what checks and computes knows
//! only names; [`is_a_pair`] says which of them stand for such a vector.

use std::collections::{HashMap, HashSet};
use std::slice::Chunks;

use super::{Bracket, Item, Tree};
use crate::part;

/// The reason to stop where the name of a pair that is taken apart counts, which no rule gives: in a call site
/// (RAND-02) and in the place of a cell that a swap looks for (SWAP-08).
pub(crate) const UNNAMED: &str = "NR-120";

/// The names of the fields of each pair that a program takes apart, by the vector that does. The pair is called as
/// the vector is written, which no leaf of a text is (READ-01), and so is a second one alike in the same form with a
/// `#` behind it.
pub(crate) struct Names(HashMap<usize, [String; 2]>);

impl Names {
    /// Those of a tree as it is read.
    pub(crate) fn of(tree: &Tree<'_>) -> Self {
        let mut names = HashMap::new();
        for form in 0..tree.nodes.len() {
            let mut alike: HashMap<String, usize> = HashMap::new();
            for of in tree.bound_in(form).into_iter().flatten() {
                if tree.takes_apart(of[0]) {
                    // A `/` would name a module.
                    let text = tree.text(of[0]).replace('/', "(");
                    let marks = "#".repeat(*alike.get(&text).unwrap_or(&0));
                    let fields = ["first", "second"].map(|field| format!("{text}{marks}.{field}"));
                    names.insert(of[0], fields);
                    *alike.entry(text).or_default() += 1;
                }
            }
        }
        Names(names)
    }

    /// The name of the pair that this vector takes apart and those of its two fields.
    fn at(&self, vector: usize) -> Option<(&str, [&str; 2])> {
        let fields = self.0.get(&vector)?;
        let (pair, _) = fields[0].split_once('.').expect("it names a field");
        Some((pair, fields.each_ref().map(String::as_str)))
    }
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
    pub(crate) fn takes_apart(&self, node: usize) -> bool {
        let parts = self.square(node);
        parts.is_some_and(|parts| {
            parts.len() == 2 && parts.iter().all(|&part| self.is_name_or_blank(part))
        })
    }

    /// What stands in the vector of a `let`, a `fn` or a `for-each` with a body, each binder with what is behind it.
    fn bound_in(&self, form: usize) -> Option<Chunks<'_, usize>> {
        let &[head, vector, _, ..] = self.call_of(form)? else {
            return None;
        };
        let step = match self.leaf(head)? {
            "let" | "for-each" => 2,
            "fn" => 1,
            _ => return None,
        };
        Some(self.square(vector)?.chunks(step))
    }

    /// Whether this is a `for-each` in a chain that puts its value before other binders that take a pair apart, or
    /// before an expression of `:key` with one of the names of such a pair. The model takes the pairs apart before it
    /// writes the chain out, and so misses them there; by DEFOP-31 the chain says the same as the call.
    fn is_misread(&self, form: usize) -> bool {
        let is_a_stage = self.head(form) == Some("for-each")
            && self.bound_in(form).is_some()
            && (self.parent(form)).is_some_and(|chain| self.head(chain) == Some("|>"));
        if !is_a_stage {
            return false;
        }
        let vector = self.children(form)[1];
        let Some(free) = self.free_binder(vector) else {
            return false;
        };
        let (before, behind) = self.children(vector).split_at(free + 1);
        if behind.iter().any(|&binder| self.takes_apart(binder)) {
            return true;
        }
        let vectors = before.iter().step_by(2);
        let vectors = vectors.filter(|&&binder| self.takes_apart(binder));
        let names: HashSet<&str> = vectors
            .flat_map(|&vector| self.children(vector))
            .filter_map(|&name| self.name(name))
            .collect();
        let mut words = behind.iter();
        if words.all(|&word| self.leaf(word) != Some(":key")) {
            return false;
        }
        let mut todo: Vec<usize> = words.copied().collect();
        while let Some(node) = todo.pop() {
            match &self.nodes[node].item {
                Item::Leaf(text) if names.contains(text.split('.').next().unwrap_or(text)) => {
                    return true;
                }
                Item::Leaf(_) => {}
                Item::Seq { children, .. } => todo.extend(children),
            }
        }
        false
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
        if names.0.is_empty() {
            return Ok(self);
        }
        if (0..self.nodes.len()).any(|form| self.is_misread(form)) {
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
                Part::Old(form) => match self.bound_in(form) {
                    Some(bound) if bound.clone().any(|of| names.at(of[0]).is_some()) => {
                        self.written_apart(form, bound, names)
                    }
                    _ => part,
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
    /// in a `let` behind the pair, else in a `let` around the body and around the expression of `:key`. A second `:key`
    /// is written wrong (`E-FORM-03`), so it stays as it is.
    fn written_apart<'b>(&self, form: usize, bound: Chunks<'_, usize>, names: &'b Names) -> Part<'b>
    where
        'a: 'b,
    {
        let binders: Vec<usize> = bound.clone().map(|of| of[0]).collect();
        let name = |binder: usize| match names.at(binder) {
            Some((pair, _)) => Part::Word(pair, binder),
            None => Part::Old(binder),
        };
        // The names in the vector, each with its field; `_` binds nothing.
        let fields = |binder: usize| {
            let of = names.at(binder).into_iter().flat_map(|(_, fields)| {
                let parts = self.children(binder).iter().zip(fields);
                parts.filter(|(name, _)| self.name(**name).is_some())
            });
            of.flat_map(|(&name, field)| [Part::Old(name), Part::Word(field, name)])
                .collect::<Vec<_>>()
        };
        let under_let = |body: Vec<Part<'b>>| {
            binders.iter().rev().fold(body, |body, &binder| {
                let fields = fields(binder);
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
        let mut has_a_key = is_a_let;
        for of in bound {
            within.push(name(of[0]));
            let behind = olds(&of[1..]);
            match self.leaf(of[0]) {
                Some(":key") if !has_a_key => {
                    has_a_key = true;
                    within.extend(under_let(behind));
                }
                _ if is_a_let && !behind.is_empty() => {
                    within.extend(behind);
                    within.extend(fields(of[0]));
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
