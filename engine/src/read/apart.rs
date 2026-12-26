//! A pair taken apart: `[a b]` in place of a name in a `let`, a `fn` or a `for-each` (DATA-04 to DATA-06).
//!
//! It is written out here, behind the reader and before any name has a meaning: the vector becomes one name for
//! the whole pair, and its two names bind the fields of it. `(let [[k v] e] …)` is `(let [p e k p.first v p.second]
//! …)`, and the body of a `fn` or a `for-each` stands in a `let` of the two fields. So what checks and computes knows
//! only names; [`is_a_pair`] says which of them stand for such a vector.

use std::collections::{HashMap, HashSet};
use std::slice::Chunks;

use super::write::Part;
use super::{Bracket, Item, Tree};
use crate::scope::CORE_FORMS;

/// The names of the fields of each pair that a program takes apart, by the vector that does. The pair is called as
/// the vector is written, which no leaf of a text is (READ-01), and a second one alike in the same form with a `#`
/// and a number behind it.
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
                    let before = alike.entry(text.clone()).or_default();
                    let mark = match *before {
                        0 => String::new(),
                        k => format!("#{k}"),
                    };
                    let fields = ["first", "second"].map(|field| format!("{text}{mark}.{field}"));
                    names.insert(of[0], fields);
                    *before += 1;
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

/// A name without what tells two pairs apart that are taken apart alike: a call site names both as the vector is written
/// (DATA-45).
pub(crate) fn as_written(name: &str) -> &str {
    match name.rfind(']') {
        Some(end) if is_a_pair(name) => &name[..=end],
        _ => name,
    }
}

/// Whether this is the name of a pair that is taken apart.
pub(crate) fn is_a_pair(name: &str) -> bool {
    name.starts_with('[')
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

    /// Whether this stage of a chain is a `for-each` that puts the value before other binders that take a pair apart, or
    /// before a `:key` that shows whether it sees the names of such a pair. The model takes the pairs apart before it
    /// writes the chain out, and so misses them there; by DEFOP-31 the chain says the same as the call (#727).
    pub(crate) fn is_misread(&self, form: usize) -> bool {
        if self.head(form) != Some("for-each") || self.bound_in(form).is_none() {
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
        let vectors = before.iter().step_by(2).copied();
        let pairs: Vec<Vec<&str>> = vectors
            .filter(|&binder| self.takes_apart(binder))
            .map(|vector| {
                let leaves = self.children(vector).iter();
                let names = leaves.filter_map(|&name| self.leaf(name));
                names.filter(|&name| name != "_").collect()
            })
            .collect();
        let mut words = behind.iter();
        if words.all(|&word| self.leaf(word) != Some(":key")) {
            return false;
        }
        // There it also misses what is wrong with the names themselves (LET-02, LET-10, MOD-24).
        let is_wrong = |name: &str| CORE_FORMS.contains(&name) || name.contains('/');
        let is_twice = |names: &Vec<&str>| matches!(names[..], [a, b] if a == b);
        let names: HashSet<&str> = pairs.iter().flatten().copied().collect();
        if names.iter().any(|name| is_wrong(name)) || pairs.iter().any(is_twice) {
            return true;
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
                let &[_, vector, within, ..] = self.call_of(form)? else {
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
    /// The tree with each pair that is taken apart written out.
    pub(crate) fn with_pairs_apart<'b>(self, names: &'b Names) -> Tree<'b>
    where
        'a: 'b,
    {
        if names.0.is_empty() {
            return self;
        }
        self.written_out((), |form, ()| {
            let bound = self.bound_in(form)?;
            let mut vectors = bound.clone();
            let is_one = vectors.any(|of| names.at(of[0]).is_some());
            is_one.then(|| (self.written_apart(form, bound, names), ()))
        })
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
                Some(":key") if !has_a_key && !behind.is_empty() => {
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
