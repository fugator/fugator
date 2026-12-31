//! `prev` (`40-state`) and `readback` (`66-gpu`): what they look back at and their start value (PREV-01,
//! PREV-02, PREV-05, GPU-49 to GPU-57); and the edges written by hand with one (STATE-17, STATE-18).

use std::collections::HashMap;

use super::{Context, RASTER_SIGNATURES, Role, Step, Target, Walk, name_before};
use crate::calls::LARGE;
use crate::leaf::{self, Kind};
use crate::library::Head;
use crate::module;
use crate::op::Op;
use crate::read::Item;

/// The box of the model at a `prev` over a name that the language gives a value: where its cell is, the
/// model does not know (`60-islands`).
const TIME_VALUES: &str = "time-values";

/// A name of the program that a `prev` can look back at.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Named<'a> {
    Binding(usize),
    Definition(&'a str),
}

/// The start values with which several `prev` look back at one name, all of them alike.
#[derive(Default)]
struct Starts {
    /// One without a hole.
    whole: Option<usize>,
    /// Those with a hole.
    with_a_hole: Vec<usize>,
}

/// How many nodes the comparison of the start values looks at.
const MOST_LOOKED_AT: usize = 1 << 22;

impl<'t, 'a> Walk<'t, 'a> {
    /// `(prev e start)` (PREV-01), also with a `:resize` (RASTER-70) or a `:reset` (PREV-15) behind it.
    pub(super) fn state_form(&mut self, node: usize, children: &[usize], context: Context) {
        let (target, start) = match *children {
            [] | [_] => return self.broken(node, "E-FORM-03", &[], context),
            [_, target] => (target, None),
            [_, target, start] => (target, Some(start)),
            [_, target, start, word, how] if self.leaf(word) == Some(":resize") => {
                self.out.resizes.insert(node, how);
                (target, Some(start))
            }
            _ if self.tree.is_a_rewrite(node) => {
                return self.rewrite(node, &children[1..], context);
            }
            // PREV-16: it is like a hole, but what stands in it is read.
            [_, target, start, ..] => {
                self.found("E-FORM-03", self.line(node));
                self.out.miswritten.insert(node);
                self.is_not_read(node);
                (target, Some(start))
            }
        };
        if start.is_none() {
            // It is like a hole, but what it looks back at is read (FIND-12).
            self.found("E-ZUSTAND-02", self.line(node));
            self.is_not_read(node);
        }
        let looked = self.looks_back_at(target, context);
        match looked {
            Target::Name(used) => {
                let binding = self.out.uses[used].binding;
                self.out.bindings[binding].shows_its_cell = true;
            }
            Target::Expression(_) => self.found("W-ZUSTAND-03", self.line(node)),
            Target::Unsaid(_) => {}
        }
        if let Target::Unsaid(leaf) = looked
            && (self.is_a_hole(leaf) || self.leaf(leaf).and_then(name_before).is_some())
        {
            self.out.unbound.insert(node);
        }
        self.out.roles[node] = Role::Prev {
            target: looked,
            start,
            delay: None,
        };
        self.site(node, context);
        self.steps.push(Step::Leave(node));
        self.start_value(start, context);
        self.enter_target(looked, context);
        if self.out.miswritten.contains(&node) {
            let behind = children[3..].iter().rev();
            self.steps
                .extend(behind.map(|&part| Step::Enter(part, context)));
        }
        let how = self.out.resizes.get(&node).copied();
        if let Some(how) = how.filter(|&how| self.keyword(how).is_none()) {
            self.steps.push(Step::Enter(how, context));
        }
    }

    /// `(hold-when c k :init start)` (REWRITE-03); written otherwise its parts are read for themselves (REWRITE-04).
    pub(super) fn hold_form(&mut self, node: usize, children: &[usize], context: Context) {
        match self.tree.is_a_rewrite(node) {
            true => self.rewrite(node, &children[1..], context),
            false => self.broken(node, "E-FORM-03", &children[1..], context),
        }
    }

    /// Notes a form that stands for another tree, which takes its place before the walk begins anew. What stands in
    /// it, these parts, can hold another one.
    pub(super) fn rewrite(&mut self, node: usize, parts: &[usize], context: Context) {
        self.out.rewrites.insert(node);
        self.children(node, parts, context);
    }

    pub(super) fn is_in_a_pattern(&self, node: usize) -> bool {
        let mut around = std::iter::successors(Some(node), |&node| self.tree.parent(node));
        around.any(|node| {
            let form = self
                .tree
                .parent(node)
                .filter(|&form| self.tree.is_a_branch(form));
            form.is_some_and(|form| self.tree.children(form).first() == Some(&node))
        })
    }

    /// `(readback g start)` and what it says of its delay after that (GPU-49, GPU-50). To what it
    /// reads it looks back like a `prev`; for the rules on state it is one over an expression without a
    /// name (GPU-54, GPU-58).
    pub(super) fn readback_form(&mut self, node: usize, children: &[usize], context: Context) {
        let Some((&target, rest)) = children[1..].split_first() else {
            return self.broken(node, "E-FORM-03", &[], context);
        };
        let is_a_word = |&k: &usize| self.keyword(k).is_some();
        let (start, options) = match rest {
            [start, options @ ..] if !is_a_word(start) => (Some(*start), options),
            _ => (None, rest),
        };
        let delay = self.delay_of(node, options);
        // A word behind `:scale` is a value of a wrong type (TYPE-19).
        let scale = self.out.scales.get(&node).copied();
        let values = options.iter().copied();
        let values = values.filter(|&k| self.keyword(k).is_none() || Some(k) == scale);
        let values: Vec<usize> = values.collect();
        let looked = self.looks_back_at(target, context);
        self.out.roles[node] = Role::Prev {
            target: looked,
            start,
            delay: Some(delay),
        };
        self.site(node, context);
        self.steps.push(Step::Leave(node));
        for &value in values.iter().rev() {
            self.steps.push(Step::Enter(value, context));
        }
        self.start_value(start, context);
        self.enter_target(looked, context);
    }

    /// No state of its own arises in a start value (PREV-06), also in that of a reader (PORT-31).
    pub(super) fn start_value(&mut self, start: Option<usize>, context: Context) {
        if let Some(start) = start {
            self.steps.push(Step::Started);
            self.steps.push(Step::Enter(start, context));
            self.steps.push(Step::Start(start));
        }
    }

    /// W-HINWEIS-02 at each `prev` whose start value is written in another way than that of the first one that
    /// looks back at the same name (PREV-04, PREV-14), which may be that of a definition. Beside a hole two may still
    /// become the same; then the later one counts like the first, which is one of the two at most (FIND-17).
    pub(super) fn start_values(&mut self) {
        let holes = (0..self.out.roles.len()).filter(|&node| self.is_a_hole(node));
        let holes: Vec<usize> = holes.collect();
        let has_a_hole = |start: usize, end: usize| {
            let next = holes.partition_point(|&hole| hole < start);
            holes.get(next).is_some_and(|&hole| hole < end)
        };
        let mut same: HashMap<Named<'a>, Starts> = HashMap::new();
        let mut looked_at = 0;
        for node in 0..self.out.roles.len() {
            let Role::Prev {
                target,
                start: Some(start),
                delay: None,
            } = self.out.roles[node]
            else {
                continue;
            };
            let Some(named) = self.named(target) else {
                continue;
            };
            let earlier = same.entry(named).or_default();
            let end = self.out.ends[start];
            let has_a_hole = has_a_hole(start, end);
            let mut may_be_alike = |of: usize| self.may_be_alike(of, start, &mut looked_at);
            let is_alike = match earlier.whole {
                // Without a hole two are the same or not, and one that is the same as this one is like all the others.
                Some(of) if !has_a_hole => {
                    self.out.ends[of] - of == end - start && may_be_alike(of)
                }
                of => of
                    .iter()
                    .chain(&earlier.with_a_hole)
                    .all(|&of| may_be_alike(of)),
            };
            match is_alike {
                true if has_a_hole => earlier.with_a_hole.push(start),
                true => earlier.whole = Some(start),
                false => self.found("W-HINWEIS-02", self.line(node)),
            }
            if looked_at > MOST_LOOKED_AT {
                return self.unstated(LARGE);
            }
        }
    }

    /// W-HINWEIS-21 at each `and` over an edge that is written by hand (STATE-17), and at each `(not (= a b))` over
    /// a change (STATE-18).
    pub(super) fn edges_by_hand(&mut self) {
        for node in 0..self.out.roles.len() {
            let args = match self.out.roles[node] {
                Role::Operator(Op::Library(Head::And) | Op::Not) => &self.tree.children(node)[1..],
                _ => continue,
            };
            let is_one = match self.out.roles[node] {
                Role::Operator(Op::Not) => {
                    let &[compared] = args else { continue };
                    let parts = self.tree.children(compared);
                    // A program that defines `=` has an error (E-NAME-04).
                    self.tree.head(compared) == Some("=")
                        && matches!(*parts, [_, one, other] if self.is_an_edge(one, other))
                }
                _ => {
                    let negations = args
                        .iter()
                        .filter(|&&arg| matches!(self.out.roles[arg], Role::Operator(Op::Not)));
                    let mut negated = negations.filter_map(|&arg| match *self.tree.children(arg) {
                        [_, of] => Some(of),
                        _ => None,
                    });
                    negated.any(|of| args.iter().any(|&arg| self.is_an_edge(arg, of)))
                }
            };
            if !is_one {
                continue;
            }
            self.found("W-HINWEIS-21", self.line(node));
        }
    }

    /// Whether one of the two becomes the other where names `x` become `(prev x s)`.
    fn is_an_edge(&self, one: usize, other: usize) -> bool {
        self.looks_back(one, other) || self.looks_back(other, one)
    }

    /// Whether the second is the first but for names `x` for which it has `(prev x s)`, at least one, each with an
    /// `s` that is neither `x` nor a hole (FIND-17).
    fn looks_back(&self, one: usize, other: usize) -> bool {
        let (mut now, mut then) = (one, other);
        let mut is_back = false;
        while now < self.out.ends[one] {
            if self.leaf(now).map(leaf::kind) == Some(Kind::Name) && !self.is_alike_there(now, then)
            {
                let &[_, target, start] = self.tree.children(then) else {
                    return false;
                };
                let is_of_it = self.tree.head(then) == Some("prev")
                    && self.is_alike_there(now, target)
                    && !self.is_alike_there(now, start)
                    && !self.is_a_hole(start);
                if !is_of_it {
                    return false;
                }
                is_back = true;
                then = self.out.ends[then];
            } else if self.is_alike_there(now, then) {
                then += 1;
            } else {
                return false;
            }
            now += 1;
        }
        is_back
    }

    /// The name that a `prev` looks back at, where the program binds or defines it.
    fn named(&self, target: Target) -> Option<Named<'a>> {
        match target {
            Target::Name(used) => Some(Named::Binding(self.out.uses[used].binding)),
            Target::Unsaid(leaf) => {
                let name = self.leaf(leaf).and_then(name_before)?;
                let is_defined = self.defined(leaf, name).is_some();
                is_defined.then_some(Named::Definition(name))
            }
            Target::Expression(_) => None,
        }
    }

    /// Whether two expressions are the same but for blanks, line breaks and comments, or may be once the holes in them
    /// are filled. It counts what it looks at.
    fn may_be_alike(&self, one: usize, other: usize, looked_at: &mut usize) -> bool {
        let ends = &self.out.ends;
        let (mut here, mut there) = (one, other);
        while here < ends[one] && there < ends[other] {
            *looked_at += 1;
            if self.is_a_hole(here) || self.is_a_hole(there) {
                (here, there) = (ends[here], ends[there]);
            } else if self.is_alike_there(here, there) {
                (here, there) = (here + 1, there + 1);
            } else {
                return false;
            }
        }
        true
    }

    /// Whether two nodes are the same leaf, also a name behind a prefix only as another one (MOD-21), or the same bracket
    /// around as many parts.
    fn is_alike_there(&self, one: usize, other: usize) -> bool {
        let nodes = self.tree.nodes();
        match (&nodes[one].item, &nodes[other].item) {
            (Item::Leaf(a), Item::Leaf(b)) => {
                a == b && self.has_a_prefix(one) == self.has_a_prefix(other)
            }
            (
                Item::Seq { bracket, children },
                Item::Seq {
                    bracket: as_there,
                    children: of_that,
                },
            ) => bracket == as_there && children.len() == of_that.len(),
            _ => false,
        }
    }

    fn enter_target(&mut self, looked: Target, context: Context) {
        if let Target::Expression(target) | Target::Unsaid(target) = looked {
            self.steps.push(Step::Enter(target, context));
        }
    }

    /// What a `prev` or a `readback` looks back at: a name, as a bare one or as that of a field path, also a
    /// later one (LET-03); or an expression without a name (PREV-02).
    fn looks_back_at(&mut self, target: usize, context: Context) -> Target {
        let Some(text) = self.leaf(target) else {
            return Target::Expression(target);
        };
        let name = match leaf::kind(text) {
            Kind::Name | Kind::FieldPath => name_before(text),
            Kind::Blank => None,
            _ => return Target::Expression(target),
        };
        let Some(name) = name else {
            return Target::Unsaid(target);
        };
        let Some(used) = self.resolve(target, name, context, true) else {
            if self.defined(target, name).is_none() && !module::is_prefixed(name) {
                // The language gives it, and no rule says which form holds the cell (PREV-06).
                self.open_at(target, TIME_VALUES);
            }
            return Target::Unsaid(target);
        };
        self.out.roles[target] = Role::Name(used);
        self.out.bindings[self.out.uses[used].binding].looked = true;
        Target::Name(used)
    }

    /// How many ticks a `readback` looks back: `k` with `:delay k`, else 1 (GPU-55, GPU-57); 0 where
    /// `k` is no `Int` of at least 1 in the text (GPU-56). With other options, or with both, the model
    /// stops where the program has no error.
    fn delay_of(&mut self, node: usize, options: &[usize]) -> usize {
        let mut delay = None;
        let (mut latest, mut scale) = (false, None);
        let mut rest = options.iter();
        while let Some(&word) = rest.next() {
            let fits = match self.leaf(word) {
                Some(":latest") => !std::mem::replace(&mut latest, true),
                Some(":delay") => rest
                    .next()
                    .is_some_and(|&value| delay.replace(value).is_none()),
                Some(":scale") => rest
                    .next()
                    .is_some_and(|&value| scale.replace(value).is_none()),
                _ => false,
            };
            if !fits {
                self.open_at(node, RASTER_SIGNATURES);
                return 1;
            }
        }
        if latest && delay.is_some() {
            self.open_at(node, RASTER_SIGNATURES);
            return 1;
        }
        if let Some(scale) = scale {
            self.out.scales.insert(node, scale);
        }
        delay.map_or(1, |value| self.counted_or_to_come(value).unwrap_or(0))
    }

    /// An `Int` of at least 1 in the text: what a `pulse-every` and the `:delay` of a `readback` count to
    /// (EVERY-21, GPU-56). More than a program can have ticks is as much as that.
    pub(super) fn counted(&self, node: usize) -> Option<usize> {
        self.whole(node).filter(|&n| n > 0)
    }

    /// The same where such a number may still come: a hole there leaves the call unfinished and is no error (HOLE-05).
    pub(super) fn counted_or_to_come(&mut self, node: usize) -> Option<usize> {
        self.is_to_come(node)
            .then_some(1)
            .or_else(|| self.counted(node))
    }

    /// Whether a hole stands where a call wants something written in the text: then nothing in the call runs (HOLE-05).
    pub(super) fn is_to_come(&mut self, node: usize) -> bool {
        let is_a_hole = self.is_a_hole(node);
        if is_a_hole {
            self.out.blanks.insert(node);
            self.out.unfinished.extend(self.tree.parent(node));
        }
        is_a_hole
    }

    /// What stands behind an option that takes one of a few words, and is none of them (DATA-47). A hole may become one
    /// (HOLE-05).
    pub(super) fn no_word(&mut self, value: Option<usize>) {
        if let Some(value) = value
            && !self.is_to_come(value)
        {
            self.no_words.push(value);
        }
    }

    /// What [`Walk::counted`] gives, where 0 is one too.
    pub(super) fn whole(&self, node: usize) -> Option<usize> {
        let text = self.leaf(node)?;
        let is_whole = leaf::kind(text) == Kind::Number && !text.contains(['.', '-']);
        is_whole.then(|| text.parse().unwrap_or(usize::MAX))
    }
}
