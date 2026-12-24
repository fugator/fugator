//! What the text shows of a raster before the program runs (`66-gpu`, "Was der Text über einen Wert
//! auf der GPU zeigt"): its dimensions, the size it comes from (RASTER-04, RASTER-22) and the kind
//! of its texels (GPU-40).
//!
//! The findings on rasters rest on this and not on types, as the rules say what the text shows.

use std::collections::{HashMap, HashSet};

use super::{Kinds, Role, Scoped};
use crate::collection::Operation;
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::read::{Item, Tree};

/// The dimensions of a size or a raster. Of two that are computed with each other the larger one
/// says what comes out (RASTER-26, RASTER-34).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Dimensions {
    /// None: a value on the GPU (RASTER-33).
    Zero,
    /// Two or three; which of the two, is not known.
    Unknown,
    /// Two (RASTER-04).
    Two,
    /// Three (RASTER-04).
    Three,
}

impl Dimensions {
    /// All of them, in the order of their numbers.
    const ALL: [Dimensions; 4] = [
        Dimensions::Zero,
        Dimensions::Unknown,
        Dimensions::Two,
        Dimensions::Three,
    ];

    /// Whether a size of these has sides of its own: not so a value on the GPU, which fits every
    /// raster (RASTER-26).
    pub(crate) fn has_sides(self) -> bool {
        self != Dimensions::Zero
    }
}

/// What the texels of a raster are, as the text shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Texel {
    Int,
    Float,
    Bool,
}

impl Texel {
    /// Every kind, in the order of their numbers.
    const ALL: [Texel; 3] = [Texel::Int, Texel::Float, Texel::Bool];
}

/// What the text shows at each node.
#[derive(Debug, Default)]
pub(super) struct Shown {
    /// The dimensions of the raster or of the value on the GPU that stands here, none for anything
    /// else and where the text does not show it: behind a `do`, where the branches of an `if` show
    /// two things, and where the size of a `generate` does not show. A `|>` shows nothing as a
    /// whole; each of its stages sees what the one before it shows.
    dimensions: Vec<Option<Dimensions>>,
    /// The `(rel k)` or the `(vox x y z)` that is the size here, or the size of the raster here, where
    /// names, `size-of`, `generate` and what lifts a raster alone lead there.
    sizes: Vec<Option<usize>>,
    /// What the texels of the raster here are, or the value: the first place in reading order that
    /// shows it says so.
    texels: Vec<Option<Texel>>,
    /// The same as the finding on a `sample` with a filter has it (GPU-40): it follows no name to a
    /// delegate, and of the fields of a name it knows `px` and `size`, whatever the name is.
    sampled: HashMap<usize, Texel>,
    /// Whether it is a pool on the GPU, where the same leads to one.
    pools: Vec<bool>,
}

/// The answer to a question on the dimensions at a pool on the GPU, which has none.
const POOL: usize = Dimensions::ALL.len();

/// What is asked of a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Question {
    /// The dimensions of the raster here.
    Dimensions(usize),
    /// Where its size stands, or that of the raster here.
    Size(usize),
    /// What its texels are, or the value here.
    Texel(usize),
    /// The same, as `sample` asks it (GPU-40).
    Sampled(usize),
}

/// What a node says to a question, by the answers to those it has asked before.
enum Reply {
    /// The dimensions, the node of the size, or what the texels are as a number.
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
    /// What the text of the program shows; nothing where the engine would look too often. These
    /// nodes are the delegates as they are written in a `generate`.
    pub(super) fn of(
        tree: &Tree<'_>,
        scoped: &Scoped,
        delegates: &HashSet<usize>,
    ) -> Option<Shown> {
        let mut loops = HashMap::new();
        for role in &scoped.roles {
            if let Role::Operation { of, args, .. } = role {
                let delegates = of.delegates().iter().filter_map(|&k| args.get(k));
                loops.extend(delegates.map(|&delegate| (delegate, args[0])));
            }
        }
        let text = Text {
            tree,
            scoped,
            delegates,
            loops,
        };
        let mut known = HashMap::new();
        let mut asked = 0;
        for node in 0..scoped.roles.len() {
            for question in [
                Question::Dimensions(node),
                Question::Size(node),
                Question::Texel(node),
            ] {
                if !known.contains_key(&question) {
                    text.answer(question, &mut known, &mut asked)?;
                }
            }
        }
        let mut sampled = HashMap::new();
        for role in &scoped.roles {
            if let Role::Texel { raster, .. } = *role {
                let question = Question::Sampled(raster);
                if !known.contains_key(&question) {
                    text.answer(question, &mut known, &mut asked)?;
                }
                sampled.extend(known[&question].map(|of| (raster, Texel::ALL[of])));
            }
        }
        let nodes = 0..scoped.roles.len();
        let dimensions = nodes.clone().map(|node| {
            let of = known[&Question::Dimensions(node)];
            of.and_then(|of| Dimensions::ALL.get(of).copied())
        });
        let pools = nodes
            .clone()
            .map(|node| known[&Question::Dimensions(node)] == Some(POOL));
        let texels = nodes.clone().map(|node| {
            let of = known[&Question::Texel(node)];
            of.map(|of| Texel::ALL[of])
        });
        Some(Shown {
            dimensions: dimensions.collect(),
            pools: pools.collect(),
            texels: texels.collect(),
            sampled,
            sizes: nodes.map(|node| known[&Question::Size(node)]).collect(),
        })
    }
}

/// The text of a program, as far as the questions need it.
struct Text<'t, 'a> {
    tree: &'t Tree<'a>,
    scoped: &'t Scoped,
    /// The delegates as they are written in a `generate`.
    delegates: &'t HashSet<usize>,
    /// For each delegate of a loop the start value of that.
    loops: HashMap<usize, usize>,
}

impl Text<'_, '_> {
    /// What shows the value of this name: the expression that a `let` binds, or the start value of
    /// the loop whose delegate is written there and gets the value so far under this name.
    fn behind(&self, node: usize) -> Option<usize> {
        let Text { tree, scoped, .. } = *self;
        if let Some(expression) = scoped.expression_of(tree, node) {
            return Some(expression);
        }
        let (Role::Name(used), Item::Leaf(text)) = (&scoped.roles[node], &tree.nodes()[node].item)
        else {
            return None;
        };
        let binding = &scoped.bindings[scoped.uses[*used].binding];
        let Role::Fn { params, .. } = &scoped.roles[binding.form] else {
            return None;
        };
        let so_far = params.first() == Some(&binding.name) && leaf::kind(text) == Kind::Name;
        self.loops.get(&binding.form).copied().filter(|_| so_far)
    }

    /// Finds the answer to this question and to all it needs. Nothing where that takes too long.
    fn answer(
        &self,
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
                _ => self.reply(of.question, &of.got),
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
    fn reply(&self, question: Question, got: &[Option<usize>]) -> Reply {
        let Text { tree, scoped, .. } = *self;
        let (Question::Dimensions(node)
        | Question::Size(node)
        | Question::Texel(node)
        | Question::Sampled(node)) = question;
        if tree.is_a_chain(node) {
            return Reply::Is(None);
        }
        // The same question at another node.
        let at = |node: usize| match question {
            Question::Dimensions(_) => Question::Dimensions(node),
            Question::Size(_) => Question::Size(node),
            Question::Texel(_) => Question::Texel(node),
            Question::Sampled(_) => Question::Sampled(node),
        };
        let of_size = matches!(question, Question::Size(_));
        if matches!(question, Question::Texel(_) | Question::Sampled(_)) {
            return self.reply_on_the_texels(node, got, at);
        }
        let is = |of: Dimensions| Reply::Is(Some(of as usize));
        let has_sides = |of: usize| Dimensions::ALL.get(of).is_some_and(|of| of.has_sides());
        match &scoped.roles[node] {
            // Of a collection only that it lies there (GPU-03).
            Role::Pool { .. }
            | Role::ForEach { .. }
            | Role::Operation {
                of: Operation::Filter | Operation::Append,
                ..
            } => {
                let of = scoped.kinds.get(node).and_then(|of| of.if_any());
                let on_the_gpu = of == Some(Kinds::GPU_POOL);
                Reply::Is((on_the_gpu && !of_size).then_some(POOL))
            }
            Role::Rel(_) | Role::Vox(_) if of_size => Reply::Is(Some(node)),
            Role::SizeOf(raster) if of_size => Reply::As(at(*raster)),
            Role::Generate { size, .. } if of_size => Reply::As(at(*size)),
            Role::Generate { size, .. } => match got {
                [] => Reply::Ask(Question::Size(*size)),
                [size, ..] => match size.map(|size| &scoped.roles[size]) {
                    None => Reply::Is(None),
                    Some(Role::Rel(_)) => is(Dimensions::Two),
                    Some(_) => is(Dimensions::Three),
                },
            },
            // What it reads is a value on the GPU (RASTER-33).
            Role::Texel { .. } if !of_size => is(Dimensions::Zero),
            // So is what an aggregate gives over what lies there (RASTER-33).
            Role::Operation { of, args, .. } if of.is_aggregate() && !of_size => {
                match (got, args.first()) {
                    ([], Some(&first)) => Reply::Ask(at(first)),
                    ([Some(_), ..], _) => is(Dimensions::Zero),
                    _ => Reply::Is(None),
                }
            }
            // What a name of the library gives, the model does not look at.
            Role::Operator(Op::Library(_)) => Reply::Is(None),
            // A raster gives its size to what is computed with it (RASTER-22, RASTER-30).
            Role::Operator(_) | Role::Select(_) | Role::Call { .. } => {
                let args = arguments(tree, node);
                match (got, args.get(got.len())) {
                    ([.., Some(of)], _) if of_size && has_sides(*of) => {
                        Reply::As(at(args[got.len() - 1]))
                    }
                    (_, Some(&arg)) => Reply::Ask(Question::Dimensions(arg)),
                    _ if of_size => Reply::Is(None),
                    // A pool is not lifted.
                    _ => Reply::Is(got.iter().copied().flatten().filter(|&of| of != POOL).max()),
                }
            }
            // The size of the value so far of a loop shows nothing (RASTER-22).
            Role::Name(_) if of_size => match scoped.expression_of(tree, node) {
                Some(expression) => Reply::As(at(expression)),
                None => Reply::Is(None),
            },
            Role::Name(_) => match self.behind(node) {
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
                start: Some(start),
                delay: None,
                ..
            } => Reply::As(at(*start)),
            _ => Reply::Is(None),
        }
    }

    /// What a node says to what its texels are, or to what it is itself; `at` asks the same of
    /// another node.
    fn reply_on_the_texels(
        &self,
        node: usize,
        got: &[Option<usize>],
        at: impl Fn(usize) -> Question,
    ) -> Reply {
        let Text { tree, scoped, .. } = *self;
        let sampled = matches!(at(node), Question::Sampled(_));
        let is = |texel: Texel| Reply::Is(Some(texel as usize));
        // The last expression of a body.
        let last = |body: &[usize]| match body.last() {
            Some(&last) => Reply::As(at(last)),
            None => Reply::Is(None),
        };
        // The first of these that shows it.
        let first = |of: &[usize]| match (got, of.get(got.len())) {
            ([.., Some(texel)], _) => Reply::Is(Some(*texel)),
            (_, Some(&next)) => Reply::Ask(at(next)),
            _ => Reply::Is(None),
        };
        match &scoped.roles[node] {
            Role::Literal => {
                let Item::Leaf(text) = tree.nodes()[node].item else {
                    return Reply::Is(None);
                };
                match leaf::kind(text) {
                    Kind::Number if text.contains('.') => is(Texel::Float),
                    Kind::Number => is(Texel::Int),
                    Kind::Bool => is(Texel::Bool),
                    _ => Reply::Is(None),
                }
            }
            Role::Operator(Op::Library(_)) => Reply::Is(None),
            Role::Operator(op) if op.gives_a_bool() => is(Texel::Bool),
            Role::Operator(_) => first(arguments(tree, node)),
            Role::Select([_, then, otherwise])
            | Role::If {
                then, otherwise, ..
            } => first(&[*then, *otherwise]),
            Role::Generate { delegate, .. } => {
                let named = scoped.expression_of(tree, *delegate).filter(|_| !sampled);
                let of = named.unwrap_or(*delegate);
                match &scoped.roles[of] {
                    Role::Fn { body, .. } => last(body),
                    _ => Reply::Is(None),
                }
            }
            Role::Body { body, .. } if tree.head(node) == Some("let") => last(body),
            Role::Prev {
                start: Some(start),
                delay: None,
                ..
            } => Reply::As(at(*start)),
            Role::Name(used) => match if sampled {
                scoped.expression_of(tree, node)
            } else {
                self.behind(node)
            } {
                Some(expression) => Reply::As(at(expression)),
                None if sampled => match tree.nodes()[node].item {
                    Item::Leaf(text) if matches!(text.split('.').nth(1), Some("px" | "size")) => {
                        is(Texel::Int)
                    }
                    _ => Reply::Is(None),
                },
                None => Reply::Is(self.field_of_a_place(node, *used).map(|t| t as usize)),
            },
            _ => Reply::Is(None),
        }
    }

    /// What a field of the place is that a delegate gets which is written in its `generate`
    /// (RASTER-10, RASTER-11).
    fn field_of_a_place(&self, node: usize, used: usize) -> Option<Texel> {
        let Text { tree, scoped, .. } = *self;
        let binding = &scoped.bindings[scoped.uses[used].binding];
        let Role::Fn { params, .. } = &scoped.roles[binding.form] else {
            return None;
        };
        if !self.delegates.contains(&binding.form) || params.first() != Some(&binding.name) {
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

/// What stands behind the head of a call.
pub(super) fn arguments<'t>(tree: &'t Tree<'_>, node: usize) -> &'t [usize] {
    match &tree.nodes()[node].item {
        Item::Seq { children, .. } => &children[1..],
        Item::Leaf(_) => unreachable!("a call is a bracket"),
    }
}

impl Scoped {
    /// The dimensions of the raster or of the value on the GPU that this expression is, where the
    /// text shows it one.
    pub(crate) fn shown_on_the_gpu(&self, node: usize) -> Option<Dimensions> {
        self.shown.dimensions.get(node).copied().flatten()
    }

    /// The dimensions of the raster that this expression is, where the text shows it one of two or
    /// three.
    pub(crate) fn shown_raster(&self, node: usize) -> Option<Dimensions> {
        self.shown_on_the_gpu(node).filter(|of| of.has_sides())
    }

    /// Whether the text shows a pool on the GPU here.
    pub(crate) fn shows_a_gpu_pool(&self, node: usize) -> bool {
        self.shown.pools.get(node) == Some(&true)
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

    /// Whether the value here is that of a `select`, or an operator over one: its type is that of a
    /// raster to the model, also where it is a value on the GPU.
    pub(crate) fn comes_from_a_select(&self, tree: &Tree<'_>, node: usize) -> bool {
        self.comes_from(tree, node, |role| matches!(role, Role::Select(_)))
    }

    /// Whether the value here is that of a call of a `defop`, or an operator over one: the model has
    /// the type for it that the signature says, also where it is a raster (RASTER-31).
    pub(crate) fn comes_from_a_defop(&self, tree: &Tree<'_>, node: usize) -> bool {
        self.comes_from(tree, node, |role| matches!(role, Role::Call { .. }))
    }

    /// Whether the value here lies on the GPU whichever branch it comes from, as far as the text shows
    /// it.
    pub(crate) fn is_surely_on_the_gpu(&self, node: usize) -> bool {
        let (mut left, mut seen) = (vec![node], HashSet::new());
        while let Some(node) = left.pop() {
            if !seen.insert(node) {
                continue;
            }
            match &self.roles[node] {
                Role::Body { body, .. } => left.extend(body.last()),
                Role::If {
                    then, otherwise, ..
                } => left.extend([*then, *otherwise]),
                Role::Match { branches, .. } => left.extend(branches),
                Role::Branch { expression, .. } => left.push(*expression),
                Role::Name(used) => {
                    left.push(self.bindings[self.uses[*used].binding].expression);
                }
                _ if self.shown_on_the_gpu(node).is_none() => return false,
                _ => {}
            }
        }
        true
    }

    /// Whether the value here can be that of such a call, behind names, bodies, branches, calls of a
    /// `fn`, operators, cells, loops and lists.
    fn comes_from(&self, tree: &Tree<'_>, node: usize, wanted: impl Fn(&Role) -> bool) -> bool {
        let (mut left, mut seen) = (vec![node], HashSet::new());
        while let Some(node) = left.pop() {
            if !seen.insert(node) {
                continue;
            }
            match &self.roles[node] {
                role if wanted(role) => return true,
                Role::Operator(_) => left.extend(arguments(tree, node)),
                Role::Body { body, .. }
                | Role::ResetWhen { body, .. }
                | Role::EveryWhen { body, .. }
                | Role::Fn { body, .. } => left.extend(body.last()),
                Role::If {
                    then, otherwise, ..
                } => left.extend([*then, *otherwise]),
                Role::Match { branches, .. } => left.extend(branches),
                Role::Branch { expression, .. } => left.push(*expression),
                Role::Name(used) | Role::Apply(used) => {
                    left.push(self.bindings[self.uses[*used].binding].expression);
                }
                Role::Prev { start, .. } => left.extend(start),
                // An element of a list, and the value so far of a loop, which begins with the first
                // argument.
                Role::Element(Some(list)) => left.push(*list),
                Role::List(parts) => left.extend(parts),
                Role::ForEach { body, .. } => left.extend(body.last()),
                Role::Operation { of, args, .. } => match of {
                    Operation::Append => left.extend(args),
                    _ => left.extend(args.first()),
                },
                _ => {}
            }
        }
        false
    }

    /// The dimensions of the size, or of the raster, that this expression is, as far as the text
    /// shows them (RASTER-04).
    pub(super) fn dimensions(&self, tree: &Tree<'_>, node: usize, size: bool) -> Dimensions {
        let (mut node, mut size) = (node, size);
        let mut seen = HashSet::new();
        while seen.insert((node, size)) {
            node = match &self.roles[node] {
                Role::Rel(_) if size => return Dimensions::Two,
                Role::Vox(_) if size => return Dimensions::Three,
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
                    start: Some(start),
                    delay: None,
                    ..
                } => *start,
                Role::Operator(_) | Role::Select(_) | Role::Call { .. } if !size => {
                    return self.shown_raster(node).unwrap_or(Dimensions::Unknown);
                }
                _ => match self.expression_of(tree, node) {
                    Some(expression) => expression,
                    None => return Dimensions::Unknown,
                },
            };
        }
        Dimensions::Unknown
    }

    /// What the texels of the raster here are, as far as the text shows it. Where it shows two rasters
    /// of texels alike beside each other, the model computes on, and nowhere else (box
    /// `raster-signatures` of `67-rasters`).
    pub(crate) fn shown_texel(&self, node: usize) -> Option<Texel> {
        self.shown.texels.get(node).copied().flatten()
    }

    /// What the texels are of the raster that a `sample` or a `texel` reads, where the text shows it
    /// as the finding on a `sample` with a filter asks it (GPU-40).
    pub(crate) fn shown_to_a_reading(&self, raster: usize) -> Option<Texel> {
        self.shown.sampled.get(&raster).copied()
    }
}
