//! What the text shows of a raster before the program runs (`66-gpu`, "Was der Text über einen Wert
//! auf der GPU zeigt"): its dimensions, the size it comes from (RASTER-04, RASTER-22) and the kind
//! of its texels (GPU-40).
//!
//! The findings on rasters rest on this and not on types, as the rules say what the text shows.

use std::collections::{HashMap, HashSet};

use super::{Declared, Given, Kinds, Role, Scoped, name_before};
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
    /// Two (RASTER-04, RASTER-65).
    Two,
    /// Three (RASTER-04).
    Three,
}

impl Dimensions {
    /// All of them, in the order of their numbers.
    const ALL: [Dimensions; 3] = [Dimensions::Zero, Dimensions::Two, Dimensions::Three];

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
    /// two things, and where the size of a `generate` does not show.
    dimensions: Vec<Option<Dimensions>>,
    /// The `(rel k)`, `(vox x y z)` or `(pixels x y)` that is the size here, or the size of the raster here,
    /// where names, `size-of`, `generate` and what lifts a raster alone lead there.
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
            }
            | Role::Miscalled {
                gives: Given::Pool { .. } | Given::Of(Operation::Filter | Operation::Append),
                ..
            } => {
                let of = scoped.kinds.get(node).and_then(|of| of.if_any());
                let on_the_gpu = of == Some(Kinds::GPU_POOL);
                Reply::Is((on_the_gpu && !of_size).then_some(POOL))
            }
            Role::Rel(_) | Role::Sides(_) if of_size => Reply::Is(Some(node)),
            Role::SizeOf(raster) if of_size => Reply::As(at(*raster)),
            Role::Generate { size, .. } if of_size => Reply::As(at(*size)),
            Role::Generate { size, .. } => match got {
                [] => Reply::Ask(Question::Size(*size)),
                [size, ..] => match size.map(|size| &scoped.roles[size]) {
                    None => Reply::Is(None),
                    Some(Role::Sides(sides)) if sides.len() == 3 => is(Dimensions::Three),
                    Some(_) => is(Dimensions::Two),
                },
            },
            // What it reads is a value on the GPU (RASTER-33).
            Role::Texel { .. } if !of_size => is(Dimensions::Zero),
            // So is what an aggregate gives over what lies there (RASTER-33).
            Role::Operation { of, .. }
            | Role::Miscalled {
                gives: Given::Of(of),
                ..
            } if of.is_aggregate() && !of_size => match (got, arguments(tree, node).first()) {
                ([], Some(&first)) => Reply::Ask(at(first)),
                ([Some(_), ..], _) => is(Dimensions::Zero),
                _ => Reply::Is(None),
            },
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
            } if tree.head(node) == Some("if") => match got {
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
        if let Some(field) = tree.leaf(node).and_then(field_of) {
            return Reply::Is(match (&scoped.roles[node], field) {
                (_, "px" | "size") if sampled => Some(Texel::Int as usize),
                (Role::Name(used), _) if !sampled => self
                    .field_of_a_place(*used, field)
                    .map(|texel| texel as usize),
                _ => None,
            });
        }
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
            Role::Select([_, then, otherwise]) => first(&[*then, *otherwise]),
            Role::If {
                then, otherwise, ..
            } if tree.head(node) == Some("if") => first(&[*then, *otherwise]),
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
            Role::Name(_) => {
                let expression = match sampled {
                    true => scoped.expression_of(tree, node),
                    false => self.behind(node),
                };
                expression.map_or(Reply::Is(None), |expression| Reply::As(at(expression)))
            }
            _ if sampled => Reply::Is(None),
            // An aggregate gives what the texels are, but for a count; what a collection holds, and what is
            // read of a raster, is the same as in what stands there first.
            Role::Operation {
                of: Operation::Count,
                ..
            }
            | Role::Miscalled {
                gives: Given::Of(Operation::Count),
                ..
            } => is(Texel::Int),
            Role::Pool { of: Some(of), .. }
            | Role::Miscalled {
                gives: Given::Pool { of, .. },
                ..
            } => match of {
                Declared::Int => is(Texel::Int),
                Declared::Float => is(Texel::Float),
                Declared::Bool => is(Texel::Bool),
                _ => Reply::Is(None),
            },
            Role::Operation { of, .. }
            | Role::Miscalled {
                gives: Given::Of(of),
                ..
            } if of.is_aggregate() || matches!(of, Operation::Append | Operation::Filter) => {
                match arguments(tree, node).first() {
                    Some(&first) => Reply::As(at(first)),
                    None => Reply::Is(None),
                }
            }
            Role::Texel { raster, .. } => Reply::As(at(*raster)),
            _ => Reply::Is(None),
        }
    }

    /// What a field of the place is that a delegate gets which is written in its `generate`
    /// (RASTER-10, RASTER-11).
    fn field_of_a_place(&self, used: usize, field: &str) -> Option<Texel> {
        let Text { scoped, .. } = *self;
        let binding = &scoped.bindings[scoped.uses[used].binding];
        let Role::Fn { params, .. } = &scoped.roles[binding.form] else {
            return None;
        };
        if !self.delegates.contains(&binding.form) || params.first() != Some(&binding.name) {
            return None;
        }
        match field {
            "px" | "size" => Some(Texel::Int),
            "uv" | "uvw" => Some(Texel::Float),
            _ => None,
        }
    }
}

/// What stands behind the first point of a field path that begins with a name.
fn field_of(text: &str) -> Option<&str> {
    let is_a_path = leaf::kind(text) == Kind::FieldPath && name_before(text).is_some();
    text.split('.').nth(1).filter(|_| is_a_path)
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

    /// The `(rel k)`, `(vox x y z)` or `(pixels x y)` that is the size of the raster here, where the text shows
    /// it.
    pub(super) fn shown_size(&self, node: usize) -> Option<usize> {
        self.shown.sizes.get(node).copied().flatten()
    }

    /// The expression of the binding that this name means, where a `let` binds it and the leaf is
    /// the name alone.
    pub(crate) fn expression_of(&self, tree: &Tree<'_>, node: usize) -> Option<usize> {
        let text = tree.leaf(node)?;
        self.let_by(node).filter(|_| leaf::kind(text) == Kind::Name)
    }

    /// The expression that a `let` binds to the name at this leaf, or to that before the first point of the
    /// field path there.
    fn let_by(&self, node: usize) -> Option<usize> {
        let Role::Name(used) = self.roles[node] else {
            return None;
        };
        let binding = &self.bindings[self.uses[used].binding];
        self.roles[binding.form]
            .is_let()
            .then_some(binding.expression)
    }

    /// The expression that a use of a name stands for, also through further names: the name itself where no `let`
    /// binds it.
    pub(super) fn behind_a_use(&self, used: usize) -> usize {
        let used = &self.uses[used];
        let binding = &self.bindings[used.binding];
        match self.roles[binding.form].is_let() {
            true => self.behind_names(binding.expression),
            false => used.node,
        }
    }

    /// The expression that the name here stands for, also through further names; anything else is itself.
    pub(crate) fn behind_names(&self, node: usize) -> usize {
        let mut seen = HashSet::new();
        let next = |&node: &usize| self.let_by(node).filter(|_| seen.insert(node));
        std::iter::successors(Some(node), next)
            .last()
            .expect("itself")
    }

    /// What the texels of the raster here are, or the value, as far as the text shows it. Where it shows two
    /// rasters of texels alike beside each other, the model computes on, and nowhere else (box
    /// `raster-signatures` of `67-rasters`).
    pub(crate) fn shown_texel(&self, node: usize) -> Option<Texel> {
        self.shown.texels.get(node).copied().flatten()
    }

    /// What the texels are of the raster that a `sample` or a `texel` reads, where the text shows it
    /// as the finding on a `sample` with a filter asks it (GPU-40).
    pub(super) fn shown_to_a_reading(&self, raster: usize) -> Option<Texel> {
        self.shown.sampled.get(&raster).copied()
    }
}
