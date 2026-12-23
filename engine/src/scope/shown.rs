//! What the text shows of a raster before the program runs (`66-gpu`, "Was der Text über einen Wert
//! auf der GPU zeigt"): its dimensions, the size it comes from (RASTER-04, RASTER-22) and the kind
//! of its texels (GPU-40).
//!
//! The findings on rasters rest on this and not on types, as the rules say what the text shows.

use std::collections::{HashMap, HashSet};

use super::{Role, Scoped};
use crate::leaf::{self, Kind};
use crate::read::{Item, Tree};

/// The dimensions of a size or a raster: 2 or 3 (RASTER-04), or 0 where the text does not show them.
pub(crate) type Dimensions = u8;

/// What the texels of a raster are, as the text shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Texel {
    Int,
    Float,
    Bool,
}

/// What the text shows at each node.
#[derive(Debug, Default)]
pub(super) struct Shown {
    /// The dimensions of the raster that stands here, none for anything else and where the text does
    /// not show it: behind a `do` or a `|>`, where the branches of an `if` show two things, and where
    /// the size of a `generate` does not show.
    dimensions: Vec<Option<Dimensions>>,
    /// The `(rel k)` or the `(vox x y z)` that is the size here, or the size of the raster here, where
    /// names, `size-of`, `generate` and what lifts a raster alone lead there.
    sizes: Vec<Option<usize>>,
}

/// What is asked of a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Question {
    /// The dimensions of the raster here.
    Dimensions(usize),
    /// Where its size stands, or that of the raster here.
    Size(usize),
}

/// What a node says to a question, by the answers to those it has asked before.
enum Reply {
    /// The dimensions, or the node of the size.
    Is(Option<usize>),
    /// The answer to this question.
    As(Question),
    /// This must be known first.
    Ask(Question),
}

/// How often one program may ask before the engine stops: where a name leads back to itself, an
/// answer holds only for the way that led there.
const MOST_ASKED: usize = 1 << 22;

/// A question that has no answer yet.
struct Asked {
    question: Question,
    /// The answers to what it has asked.
    got: Vec<Option<usize>>,
    /// The next answer is its own too.
    last: bool,
    /// The outermost question that it has met on its way while that had no answer: how many were
    /// asked before that one.
    met: usize,
}

impl Shown {
    /// What the text of the program shows; nothing where the engine would look too often.
    pub(super) fn of(tree: &Tree<'_>, scoped: &Scoped) -> Option<Shown> {
        let mut known = HashMap::new();
        let mut asked = 0;
        for node in 0..scoped.roles.len() {
            for question in [Question::Dimensions(node), Question::Size(node)] {
                if !known.contains_key(&question) {
                    answer(tree, scoped, question, &mut known, &mut asked)?;
                }
            }
        }
        let nodes = 0..scoped.roles.len();
        let dimensions = nodes.clone().map(|node| {
            let of = known[&Question::Dimensions(node)];
            of.map(|of| Dimensions::try_from(of).expect("2 or 3"))
        });
        Some(Shown {
            dimensions: dimensions.collect(),
            sizes: nodes.map(|node| known[&Question::Size(node)]).collect(),
        })
    }
}

/// Finds the answer to this question and to all it needs. Nothing where that takes too long.
fn answer(
    tree: &Tree<'_>,
    scoped: &Scoped,
    first: Question,
    known: &mut HashMap<Question, Option<usize>>,
    asked: &mut usize,
) -> Option<()> {
    let begun = |question| Asked {
        question,
        got: Vec::new(),
        last: false,
        met: usize::MAX,
    };
    let mut way = vec![begun(first)];
    let mut on_the_way = HashMap::from([(first, 0)]);
    while let Some(of) = way.last_mut() {
        let reply = match of.got.last() {
            Some(&answer) if of.last => Reply::Is(answer),
            _ => reply(tree, scoped, of.question, &of.got),
        };
        let next = match reply {
            Reply::Is(answer) => {
                let of = way.pop().expect("it is there");
                on_the_way.remove(&of.question);
                // An answer that lacks what a question further out would say holds only here.
                let met = if of.met < way.len() {
                    of.met
                } else {
                    usize::MAX
                };
                if met == usize::MAX {
                    known.insert(of.question, answer);
                }
                if let Some(before) = way.last_mut() {
                    before.got.push(answer);
                    before.met = before.met.min(met);
                }
                continue;
            }
            Reply::As(question) => {
                of.last = true;
                question
            }
            Reply::Ask(question) => question,
        };
        *asked += 1;
        if *asked > MOST_ASKED {
            return None;
        }
        if let Some(&answer) = known.get(&next) {
            of.got.push(answer);
        } else if let Some(&at) = on_the_way.get(&next) {
            // A way that comes back to itself shows nothing.
            of.got.push(None);
            of.met = of.met.min(at);
        } else {
            on_the_way.insert(next, way.len());
            way.push(begun(next));
        }
    }
    Some(())
}

/// What a node says to a question.
fn reply(tree: &Tree<'_>, scoped: &Scoped, question: Question, got: &[Option<usize>]) -> Reply {
    let (Question::Dimensions(node) | Question::Size(node)) = question;
    // The same question at another node.
    let at = |node: usize| match question {
        Question::Dimensions(_) => Question::Dimensions(node),
        Question::Size(_) => Question::Size(node),
    };
    let of_size = matches!(question, Question::Size(_));
    if tree.is_a_stage(node) {
        return Reply::Is(None);
    }
    match &scoped.roles[node] {
        Role::Rel(_) | Role::Vox(_) if of_size => Reply::Is(Some(node)),
        Role::SizeOf(raster) if of_size => Reply::As(at(*raster)),
        Role::Generate { size, .. } if of_size => Reply::As(at(*size)),
        Role::Generate { size, .. } => match got {
            [] => Reply::Ask(Question::Size(*size)),
            [size, ..] => Reply::Is(size.map(|size| match scoped.roles[size] {
                Role::Rel(_) => 2,
                _ => 3,
            })),
        },
        // A raster gives its size to what is computed with it (RASTER-22, RASTER-30).
        Role::Operator(_) | Role::Select(_) | Role::Call { .. } => {
            let args = arguments(tree, node);
            match (got, args.get(got.len())) {
                ([.., Some(_)], _) if of_size => Reply::As(at(args[got.len() - 1])),
                (_, Some(&arg)) => Reply::Ask(Question::Dimensions(arg)),
                _ if of_size => Reply::Is(None),
                _ => Reply::Is(got.iter().copied().flatten().max()),
            }
        }
        Role::Name(_) => match scoped.expression_of(tree, node) {
            Some(expression) => Reply::As(at(expression)),
            None => Reply::Is(None),
        },
        _ if of_size => Reply::Is(None),
        Role::Body { body, .. } if tree.head(node) == Some("let") => match body.last() {
            Some(&last) => Reply::As(at(last)),
            None => Reply::Is(None),
        },
        Role::If {
            then, otherwise, ..
        } => match got {
            [] => Reply::Ask(at(*then)),
            [_] => Reply::Ask(at(*otherwise)),
            [then, otherwise, ..] => Reply::Is(then.filter(|_| then == otherwise)),
        },
        Role::Prev {
            start: Some(start), ..
        } => Reply::As(at(*start)),
        _ => Reply::Is(None),
    }
}

/// What stands behind the head of a call.
pub(super) fn arguments<'t>(tree: &'t Tree<'_>, node: usize) -> &'t [usize] {
    match &tree.nodes()[node].item {
        Item::Seq { children, .. } => &children[1..],
        Item::Leaf(_) => unreachable!("a call is a bracket"),
    }
}

impl Scoped {
    /// The dimensions of the raster that this expression is, where the text shows it one.
    pub(crate) fn shown_raster(&self, node: usize) -> Option<Dimensions> {
        self.shown.dimensions.get(node).copied().flatten()
    }

    /// The `(rel k)` or the `(vox x y z)` that is the size of the raster here, where the text shows it.
    pub(super) fn shown_size(&self, node: usize) -> Option<usize> {
        self.shown.sizes.get(node).copied().flatten()
    }

    /// The expression of the binding that this name means, where a `let` binds it and the leaf is
    /// the name alone.
    pub(super) fn expression_of(&self, tree: &Tree<'_>, node: usize) -> Option<usize> {
        let (Role::Name(used), Item::Leaf(text)) = (&self.roles[node], &tree.nodes()[node].item)
        else {
            return None;
        };
        let expression = self.bindings[self.uses[*used].binding].expression;
        let bound = !matches!(self.roles[expression], Role::Arg | Role::Param(_));
        (bound && leaf::kind(text) == Kind::Name).then_some(expression)
    }

    /// The dimensions of the size, or of the raster, that this expression is, as far as the text
    /// shows them (RASTER-04).
    pub(super) fn dimensions(&self, tree: &Tree<'_>, node: usize, size: bool) -> Dimensions {
        let (mut node, mut size) = (node, size);
        let mut seen = HashSet::new();
        while seen.insert((node, size)) {
            node = match &self.roles[node] {
                Role::Rel(_) if size => return 2,
                Role::Vox(_) if size => return 3,
                Role::SizeOf(raster) if size => {
                    size = false;
                    *raster
                }
                Role::Generate { size: of, .. } if !size => {
                    size = true;
                    *of
                }
                Role::Body { body, .. } => *body.last().expect("a body has an expression"),
                Role::If { then, .. } => *then,
                Role::Prev {
                    start: Some(start), ..
                } => *start,
                Role::Operator(_) | Role::Select(_) | Role::Call { .. } if !size => {
                    return self.shown_raster(node).unwrap_or(0);
                }
                _ => match self.expression_of(tree, node) {
                    Some(expression) => expression,
                    None => return 0,
                },
            };
        }
        0
    }

    /// What the texels of the raster here are, as far as the text shows it: the first place in
    /// reading order that shows it says so. Where it shows two rasters of texels alike beside each
    /// other, the model computes on, and nowhere else (box `raster-signatures` of `67-rasters`).
    pub(crate) fn shown_texel(&self, tree: &Tree<'_>, node: usize) -> Option<Texel> {
        let mut todo = vec![node];
        let mut seen = HashSet::new();
        while let Some(node) = todo.pop() {
            if !seen.insert(node) || tree.is_a_stage(node) {
                continue;
            }
            // What is looked at next comes last.
            match &self.roles[node] {
                Role::Literal => {
                    let Item::Leaf(text) = tree.nodes()[node].item else {
                        continue;
                    };
                    match leaf::kind(text) {
                        Kind::Number if text.contains('.') => return Some(Texel::Float),
                        Kind::Number => return Some(Texel::Int),
                        Kind::Bool => return Some(Texel::Bool),
                        _ => {}
                    }
                }
                Role::Operator(op) if op.gives_a_bool() => return Some(Texel::Bool),
                Role::Operator(_) => {
                    if let Item::Seq { children, .. } = &tree.nodes()[node].item {
                        todo.extend(children[1..].iter().rev());
                    }
                }
                Role::Select([_, then, otherwise]) => todo.extend([otherwise, then]),
                Role::Generate { delegate, .. } => {
                    let of = self.expression_of(tree, *delegate).unwrap_or(*delegate);
                    if let Role::Fn { body, .. } = &self.roles[of] {
                        todo.extend(body.last());
                    }
                }
                Role::Body { body, .. } if tree.head(node) == Some("let") => {
                    todo.extend(body.last());
                }
                Role::If {
                    then, otherwise, ..
                } => todo.extend([otherwise, then]),
                Role::Prev {
                    start: Some(start), ..
                } => todo.push(*start),
                Role::Name(used) => match self.expression_of(tree, node) {
                    Some(expression) => todo.push(expression),
                    None => {
                        if let Some(texel) = self.field_of_a_place(tree, node, *used) {
                            return Some(texel);
                        }
                    }
                },
                _ => {}
            }
        }
        None
    }

    /// What a field of the place is that a delegate gets which is written in its `generate`
    /// (RASTER-10, RASTER-11).
    fn field_of_a_place(&self, tree: &Tree<'_>, node: usize, used: usize) -> Option<Texel> {
        let binding = &self.bindings[self.uses[used].binding];
        let Role::Fn { params, .. } = &self.roles[binding.form] else {
            return None;
        };
        let bound = self.bindings.iter().any(|b| b.expression == binding.form);
        let place = self.delegates.contains_key(&binding.form) && !bound;
        if !place || params.first() != Some(&binding.name) {
            return None;
        }
        let Item::Leaf(text) = tree.nodes()[node].item else {
            return None;
        };
        match text.split('.').nth(1)? {
            "px" | "size" => Some(Texel::Int),
            "uv" | "uvw" => Some(Texel::Float),
            _ => None,
        }
    }
}
