//! Rasters and what computes on the GPU (`67-rasters`, `66-gpu`): the forms `rel`, `vox`, `size-of`
//! and `generate`, how many dimensions a raster has as far as the text shows it (RASTER-04), the
//! bodies that compute on the GPU (GPU-05), and the findings there that need no types: state in a
//! delegate (RASTER-14), a `(rel k)` without a size of reference (RASTER-17) and recursion
//! (GPU-37).
//!
//! The reasons to stop here:
//!
//! - [`RASTER_TYPES`]: no rule says which types the forms take and what the checker reports where an
//!   argument has another one (box `raster-signatures` of `67-rasters`; the package #361 asks it).
//! - [`GPU_BODIES`]: where the model reports something else than a rule on what computes on the GPU:
//!   state in a delegate that a name stands for (RASTER-14), and a `defop` that a GPU body names
//!   without calling it (GPU-37, GPU-41).

use std::collections::{BTreeSet, HashMap, HashSet};

use super::{MANY_FINDINGS, Role, Scoped, Target, Walk, finding};
use crate::Size;
use crate::leaf::{self, Kind};
use crate::read::{Item, Tree};

/// The reason to stop where no rule says which type a form of rasters takes or gives, or whether
/// a raster fits where another type may stand.
pub(crate) const RASTER_TYPES: &str = "types of rasters";

/// The reason to stop where the model reports something else than a rule on what computes on the
/// GPU.
const GPU_BODIES: &str = "findings on GPU bodies";

/// The box of the model for a `(rel k)` in a `defop` that no one calls, which the question NR-06
/// asks.
const UNCALLED: &str = "NR-06";

/// How many places the engine looks at to find what the GPU bodies reach: bodies can lie in one
/// another and be reached from many lines.
const MOST_LOOKED_AT: usize = 1 << 22;

/// How many bodies, each from each line, the GPU bodies may reach before the engine stops.
const MOST_REACHED: usize = 10_000;

/// The dimensions of a size or a raster: 2 or 3 (RASTER-04), or 0 where the text does not show them.
pub(crate) type Dimensions = u8;

/// What the texels of a raster are, as the text shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Texel {
    Int,
    Float,
    Bool,
}

/// A body that computes on the GPU, or one that such a body reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct GpuBody {
    /// The `fn` or the `defop`.
    pub(crate) node: usize,
    /// The line of the call in the GPU body through which it is reached: there stands what is
    /// wrong in it (GPU-23, GPU-25). None for the GPU body itself.
    pub(crate) line: Option<u32>,
}

impl<'t, 'a> Walk<'t, 'a> {
    /// `(rel k)`, `(vox x y z)`, `(size-of r)` and `(generate size delegate)`.
    pub(super) fn raster_form(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: super::Context,
    ) -> Result<(), &'static str> {
        let args = &children[1..];
        let option = |&k: &usize| {
            self.leaf(k)
                .is_some_and(|text| leaf::kind(text) == Kind::Keyword)
        };
        if args.iter().any(option) {
            return Err(RASTER_TYPES);
        }
        self.out.roles[node] = match (head, args) {
            ("rel", &[k]) => Role::Rel(k),
            ("vox", &[x, y, z]) => Role::Vox([x, y, z]),
            ("size-of", &[raster]) => Role::SizeOf(raster),
            ("generate", &[size, delegate]) => {
                self.delegates.insert(delegate);
                Role::Generate { size, delegate }
            }
            _ => return Err(RASTER_TYPES),
        };
        self.children(node, args, context);
        Ok(())
    }

    /// How many of the outermost `places` `fn` around the walk are delegates of a `generate`, as
    /// written there.
    pub(super) fn delegates_around(&self, places: usize) -> usize {
        let around = self.fns[..places].iter();
        around.filter(|f| self.delegates.contains(f)).count()
    }

    /// What the whole program says about its rasters, once the walk has seen it.
    pub(super) fn rasters(&mut self, size: Size) {
        let roles = 0..self.out.roles.len();
        let forms: Vec<usize> = roles
            .filter(|&id| matches!(self.out.roles[id], Role::Rel(_) | Role::Generate { .. }))
            .collect();
        if forms.is_empty() {
            return;
        }
        for &id in &forms {
            if let Role::Generate { size, delegate } = self.out.roles[id] {
                self.delegate(size, delegate);
            }
        }
        self.gpu_bodies();
        self.recursion_on_the_gpu();
        if !matches!(size, Size::Of(..)) {
            self.without_a_size(&forms);
        }
    }

    /// The `fn` a `generate` computes with: as it is written there, or the one a `let` binds to the
    /// name that is.
    fn delegate(&mut self, size: usize, delegate: usize) {
        let node = match self.out.roles[delegate] {
            Role::Fn { .. } => delegate,
            // It has its finding.
            Role::Broken => return,
            _ => match self.out.expression_of(self.tree, delegate) {
                Some(node) if matches!(self.out.roles[node], Role::Fn { .. }) => {
                    let mut inside = self.out.roles[node..self.out.ends[node]].iter();
                    if inside.any(|role| self.out.is_state(role)) {
                        self.unstated(GPU_BODIES);
                    }
                    node
                }
                // What the delegate computes, the text does not show.
                _ => return self.unstated(RASTER_TYPES),
            },
        };
        let dimensions = self.out.dimensions(self.tree, size, true);
        match self.out.delegates.insert(node, dimensions) {
            Some(other) if other != dimensions => self.unstated(RASTER_TYPES),
            _ => {}
        }
    }

    /// The bodies that compute on the GPU, and those their calls reach (GPU-05, GPU-25).
    fn gpu_bodies(&mut self) {
        let mut found: Vec<GpuBody> = Vec::new();
        for &node in self.out.delegates.keys() {
            found.push(GpuBody { node, line: None });
        }
        found.sort_unstable_by_key(|body| body.node);
        let mut seen: HashSet<GpuBody> = found.iter().copied().collect();
        let mut calls: HashMap<usize, Vec<GpuBody>> = HashMap::new();
        let mut looked_at = 0;
        let mut next = 0;
        while let Some(&GpuBody { node, line }) = found.get(next) {
            next += 1;
            let callees = calls.entry(node).or_insert_with(|| {
                looked_at += self.out.ends[node] - node;
                self.calls_in(node)
            });
            for callee in callees {
                let reached = GpuBody {
                    line: line.or(callee.line),
                    ..*callee
                };
                if seen.insert(reached) {
                    found.push(reached);
                }
            }
            if looked_at > MOST_LOOKED_AT || found.len() > MOST_REACHED {
                self.unstated(MANY_FINDINGS);
                break;
            }
        }
        let bare = |body: &GpuBody| {
            let mut inside = self.out.roles[body.node..self.out.ends[body.node]].iter();
            inside.any(|role| matches!(role, Role::Bare { .. }))
        };
        if self.names_a_defop() && found.iter().any(bare) {
            self.unstated(GPU_BODIES);
        }
        self.out.gpu_bodies = found;
    }

    fn names_a_defop(&self) -> bool {
        let mut roles = self.out.roles.iter();
        roles.any(|role| matches!(role, Role::Bare { .. }))
    }

    /// The bodies that what stands in this one calls, each with the line of the call: a `defop`, and
    /// a `fn` whose name a `let` binds.
    fn calls_in(&self, node: usize) -> Vec<GpuBody> {
        let mut found = Vec::new();
        for id in node..self.out.ends[node] {
            match self.out.roles[id] {
                Role::Call { defop, .. } => found.push(GpuBody {
                    node: self.out.defops[defop].node,
                    line: Some(self.line(id)),
                }),
                Role::Name(used)
                | Role::Apply(used)
                | Role::Prev {
                    target: Target::Name(used),
                    ..
                } => {
                    let used = &self.out.uses[used];
                    let node = self.out.bindings[used.binding].expression;
                    if matches!(self.out.roles[node], Role::Fn { .. }) {
                        let line = Some(self.line(used.node));
                        found.push(GpuBody { node, line });
                    }
                }
                _ => {}
            }
        }
        found
    }

    /// GPU-37: a recursive `defop` in a GPU body, at the call there that leads to it.
    fn recursion_on_the_gpu(&mut self) {
        let mut recursive = self.out.defops.iter();
        if recursive.all(|defop| defop.circle.is_none()) {
            return;
        }
        let circles: HashSet<usize> = self
            .out
            .defops
            .iter()
            .filter(|defop| defop.circle.is_some())
            .map(|defop| defop.node)
            .collect();
        let bodies = self.out.gpu_bodies.iter();
        let lines: BTreeSet<u32> = bodies
            .filter(|body| circles.contains(&body.node))
            .filter_map(|body| body.line)
            .collect();
        for line in lines {
            self.out.findings.push(finding("E-GPU-06", line));
        }
    }

    /// RASTER-17: without a size of reference each `(rel k)` that `main` computes with has a finding.
    /// An `output`, which would give `main` the size of its device (RASTER-16), stops the engine
    /// before.
    fn without_a_size(&mut self, forms: &[usize]) {
        let mut called = vec![false; self.out.defops.len()];
        let mut todo = self.out.main(self.tree);
        while let Some(node) = todo.pop() {
            for role in &self.out.roles[node..self.out.ends[node]] {
                if let Role::Call { defop, .. } = *role
                    && !std::mem::replace(&mut called[defop], true)
                {
                    todo.push(self.out.defops[defop].node);
                }
            }
        }
        let mut lines = HashSet::new();
        for &id in forms {
            if !matches!(self.out.roles[id], Role::Rel(_)) {
                continue;
            }
            if self.lies_in(id).is_some_and(|defop| !called[defop]) {
                self.out.boxed.get_or_insert(UNCALLED);
                continue;
            }
            let found = finding("E-GROESSE-02", self.line(id));
            if lines.insert(found.line) {
                self.out.findings.push(found);
            } else {
                self.out.repeated.push(found);
            }
        }
    }
}

impl Scoped {
    /// The expression of the binding that this name means, where a `let` binds it and the leaf is
    /// the name alone.
    fn expression_of(&self, tree: &Tree<'_>, node: usize) -> Option<usize> {
        let (Role::Name(used), Item::Leaf(text)) = (&self.roles[node], &tree.nodes()[node].item)
        else {
            return None;
        };
        let expression = self.bindings[self.uses[*used].binding].expression;
        let bound = !matches!(self.roles[expression], Role::Arg | Role::Param(_));
        (bound && leaf::kind(text) == Kind::Name).then_some(expression)
    }

    /// Whether state arises here (FN-02, FN-13).
    fn is_state(&self, role: &Role) -> bool {
        match *role {
            Role::Prev { .. } | Role::EveryWhen { .. } | Role::Pulse(_) => true,
            // Its bit can be that of a branch in the `fn`.
            Role::Entered { .. } => true,
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                let defop = &self.defops[defop];
                defop.stateful || defop.reads
            }
            _ => false,
        }
    }

    /// The dimensions of the size, or of the raster, that this expression is, as far as the text
    /// shows them (RASTER-04).
    fn dimensions(&self, tree: &Tree<'_>, node: usize, size: bool) -> Dimensions {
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
                _ => match self.expression_of(tree, node) {
                    Some(expression) => expression,
                    None => return 0,
                },
            };
        }
        0
    }

    /// Whether the text shows a raster here, whichever branch of an `if` gives it.
    pub(crate) fn shows_raster(&self, tree: &Tree<'_>, node: usize) -> bool {
        let mut todo = vec![node];
        let mut seen = HashSet::new();
        while let Some(node) = todo.pop() {
            if !seen.insert(node) {
                continue;
            }
            match &self.roles[node] {
                Role::Generate { .. } => {}
                Role::Body { body, .. } => todo.extend(body.last()),
                Role::If {
                    then, otherwise, ..
                } => todo.extend([then, otherwise]),
                Role::Prev {
                    start: Some(start), ..
                } => todo.push(*start),
                _ => match self.expression_of(tree, node) {
                    Some(expression) => todo.push(expression),
                    None => return false,
                },
            }
        }
        true
    }

    /// What the texels of the raster here are, as far as the text shows it: the first place in
    /// reading order that shows it says so. Where it shows two rasters of texels alike beside each
    /// other, the model computes on, and nowhere else (box `raster-signatures` of `67-rasters`).
    pub(crate) fn shown_texel(&self, tree: &Tree<'_>, node: usize) -> Option<Texel> {
        let mut todo = vec![node];
        let mut seen = HashSet::new();
        while let Some(node) = todo.pop() {
            if !seen.insert(node) {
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
                Role::Generate { delegate, .. } => {
                    let of = self.expression_of(tree, *delegate).unwrap_or(*delegate);
                    if let Role::Fn { body, .. } = &self.roles[of] {
                        todo.extend(body.last());
                    }
                }
                Role::Body { body, .. } => todo.extend(body.last()),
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
