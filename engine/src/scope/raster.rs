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
//!   state in a delegate that a name stands for (RASTER-14), a `defop` that a GPU body names without
//!   calling it, a `fn` it does not call in the expression of a name it reads (GPU-37, GPU-41), and a
//!   raster for each element of a `for-each` that stands in another line than the form around it
//!   that gives it (GPU-68).

use std::collections::{BTreeSet, HashMap, HashSet};

use super::port::Paths;
use super::{MANY_FINDINGS, Role, Scoped, Target, Use, Walk, finding};
use crate::Size;
use crate::effect::head_of;
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::read::{Item, Node, Tree};

/// The reason to stop where no rule says which type a form of rasters takes or gives, or whether
/// a raster fits where another type may stand.
pub(crate) const RASTER_TYPES: &str = "types of rasters";

/// The reason to stop where the model reports something else than a rule on what computes on the
/// GPU.
pub(crate) const GPU_BODIES: &str = "findings on GPU bodies";

/// The box of the model for a `(rel k)` in a `defop` that no one calls, which the question NR-06
/// asks.
const UNCALLED: &str = "NR-06";

/// The box of the model for rasters in another island than `main`, and in the `:default` of a Control.
const IN_ISLANDS: &str = "island-rasters";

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
    pub(super) fn rasters(&mut self) {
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
        self.sizes_on_the_gpu();
        self.rasters_of_elements();
        let elsewhere = self.in_other_islands(&forms);
        let without = match self.out.size {
            Size::Of(..) => false,
            Size::Without => true,
            // An output gives `main` the size of its device (RASTER-16).
            Size::Unknown => !self.has_an_output(),
        };
        if without {
            let forms: Vec<usize> = forms.into_iter().filter(|&id| !elsewhere[id]).collect();
            self.without_a_size(&forms);
        }
    }

    /// Where other islands than `main` and Controls compute: with a raster there the model stops (box
    /// `island-rasters` of `67-rasters`).
    fn in_other_islands(&mut self, forms: &[usize]) -> Vec<bool> {
        let roles = self.out.roles.iter().enumerate();
        let places: Vec<usize> = roles
            .filter(|(_, role)| matches!(role, Role::Island(_) | Role::Source(_)))
            .map(|(id, _)| id)
            .collect();
        let mut paths = Paths::new(self.tree, &self.out);
        let inside = paths.reached(&places);
        if paths.is_large() {
            self.unstated(MANY_FINDINGS);
        }
        if forms.iter().any(|&id| inside[id]) {
            self.open(IN_ISLANDS);
        }
        inside
    }

    fn has_an_output(&self) -> bool {
        let mut roles = self.out.roles.iter().enumerate();
        roles
            .any(|(id, role)| matches!(role, Role::Act) && head_of(self.tree, id) == Some("output"))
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
        let mut beside = self.beside(calls.into_keys().collect());
        let nodes = self.tree.nodes();
        let string = |node: &Node<'_>| matches!(node.item, Item::Leaf(text) if leaf::kind(text) == Kind::String);
        let mut defops = self.out.defops.iter();
        if !beside.is_empty()
            && (nodes.iter().any(string) || defops.any(|defop| defop.circle.is_some()))
        {
            self.unstated(GPU_BODIES);
        }
        // And those that they call.
        let mut seen: HashSet<usize> = beside.iter().copied().collect();
        let mut next = 0;
        while let Some(&node) = beside.get(next) {
            next += 1;
            let callees = self.calls_in(node).into_iter().map(|body| body.node);
            beside.extend(callees.filter(|&callee| seen.insert(callee)));
        }
        self.out.beside_gpu_bodies = beside;
        self.out.gpu_bodies = found;
    }

    /// Each `fn` that stands in the expression of a name which one of these bodies reads, and is not
    /// the value of the name, such as the delegate of a `generate`. The model takes that `fn` for one
    /// the body calls, and reports there what it finds in it: strings (GPU-41) and recursion (GPU-37).
    fn beside(&self, bodies: Vec<usize>) -> Vec<usize> {
        // The innermost binding around each `fn`, as the nodes are numbered in reading order.
        let mut starts: Vec<(usize, usize)> = Vec::new();
        for (binding, of) in self.out.bindings.iter().enumerate() {
            starts.push((of.expression, binding));
        }
        starts.sort_unstable();
        let mut starts = starts.into_iter().peekable();
        let mut around: Vec<(usize, usize)> = Vec::new();
        let mut beside = vec![Vec::new(); self.out.bindings.len()];
        for (id, role) in self.out.roles.iter().enumerate() {
            while around
                .pop_if(|&mut (at, _)| self.out.ends[at] <= id)
                .is_some()
            {}
            while let Some(start) = starts.next_if(|&(at, _)| at == id) {
                around.push(start);
            }
            if let (Role::Fn { .. }, Some(&(at, binding))) = (role, around.last())
                && at != id
            {
                beside[binding].push(id);
            }
        }
        let inside = |used: &Use| {
            bodies
                .iter()
                .any(|&b| (b..self.out.ends[b]).contains(&used.node))
        };
        let mut read = Vec::new();
        for used in &self.out.uses {
            if !beside[used.binding].is_empty() && inside(used) {
                read.append(&mut beside[used.binding]);
            }
        }
        read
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
        let mut each = Vec::new();
        for &id in forms {
            if !matches!(self.out.roles[id], Role::Rel(_)) {
                continue;
            }
            if self.lies_in(id).is_some_and(|defop| !called[defop]) {
                self.out.boxed.get_or_insert(UNCALLED);
                continue;
            }
            each.push(id);
        }
        self.found_at_each("E-GROESSE-02", &each);
    }

    /// RASTER-28: a raster as an argument of `rel` or `vox`, where the text shows one.
    fn sizes_on_the_gpu(&mut self) {
        let of_raster = |&side: &usize| self.out.shown_raster(self.tree, side).is_some();
        let roles = self.out.roles.iter().enumerate();
        let each: Vec<usize> = roles
            .filter(|(_, role)| match role {
                Role::Rel(side) => of_raster(side),
                Role::Vox(sides) => sides.iter().any(of_raster),
                _ => false,
            })
            .map(|(id, _)| id)
            .collect();
        self.found_at_each("E-GPU-02", &each);
    }

    /// GPU-68: a raster that the body of a `for-each` makes for each element, in the line of the
    /// `generate`. The model gives the hint at every call that shows a raster, such as a `let` around
    /// the `generate`, and at none that does not show its size.
    fn rasters_of_elements(&mut self) {
        let mut inside = vec![false; self.out.roles.len()];
        for role in &self.out.roles {
            if let Role::ForEach { body, .. } = role {
                for &k in body {
                    if !inside[k] {
                        inside[k..self.out.ends[k]].fill(true);
                    }
                }
            }
        }
        let (mut lines, mut others) = (BTreeSet::new(), Vec::new());
        for id in (0..inside.len()).filter(|&id| inside[id]) {
            let shown = || self.out.shown_raster(self.tree, id).is_some();
            match self.out.roles[id] {
                Role::Generate { .. } if shown() => {
                    lines.insert(self.line(id));
                }
                Role::Generate { .. } => return self.unstated(GPU_BODIES),
                Role::Body { .. } | Role::If { .. } | Role::Prev { .. } => others.push(id),
                _ => {}
            }
        }
        if others.len().saturating_mul(inside.len()) > MOST_LOOKED_AT {
            return self.unstated(MANY_FINDINGS);
        }
        let others = others.into_iter();
        let mut others = others.filter(|&id| self.out.shown_raster(self.tree, id).is_some());
        if others.any(|id| !lines.contains(&self.line(id))) {
            self.unstated(GPU_BODIES);
        }
        for line in lines {
            self.out.findings.push(finding("W-KOSTEN-01", line));
        }
    }

    /// The same finding at each of these forms, also where two begin in one line.
    fn found_at_each(&mut self, code: &str, forms: &[usize]) {
        let mut lines = HashSet::new();
        for &id in forms {
            let found = finding(code, self.line(id));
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

    /// The dimensions of the raster that this expression is, where the text shows it one: whichever
    /// branch of an `if` gives it, through a `let`, a `prev` and the names that a `let` binds. None
    /// for anything else, and where the text shows a raster less plainly: behind a `do` or a `|>`,
    /// where the size does not show, or on a way that comes back to itself. The model sees none there
    /// (box `raster-signatures` of `67-rasters`).
    pub(crate) fn shown_raster(&self, tree: &Tree<'_>, node: usize) -> Option<Dimensions> {
        let mut shown = None;
        let mut todo = vec![(node, true)];
        // The expressions the walk is in, or has left.
        let mut inside = HashMap::new();
        while let Some((node, enter)) = todo.pop() {
            if !enter {
                inside.insert(node, false);
                continue;
            }
            match inside.insert(node, true) {
                Some(true) => return None,
                Some(false) => {
                    inside.insert(node, false);
                    continue;
                }
                None => todo.push((node, false)),
            }
            if tree.is_a_stage(node) {
                return None;
            }
            match &self.roles[node] {
                Role::Generate { size, .. } => {
                    let of = self.shown_size(tree, *size)?;
                    if *shown.get_or_insert(of) != of {
                        return None;
                    }
                }
                Role::Body { body, .. } if tree.head(node) == Some("let") => {
                    todo.extend(body.last().map(|&last| (last, true)));
                }
                Role::If {
                    then, otherwise, ..
                } => todo.extend([(*then, true), (*otherwise, true)]),
                Role::Prev {
                    start: Some(start), ..
                } => todo.push((*start, true)),
                _ => todo.push((self.expression_of(tree, node)?, true)),
            }
        }
        shown
    }

    /// The dimensions of a size, where names, `size-of` and `generate` alone lead from here to the
    /// `(rel k)` or the `(vox x y z)` that it is.
    fn shown_size(&self, tree: &Tree<'_>, mut node: usize) -> Option<Dimensions> {
        let mut seen = HashSet::new();
        while seen.insert(node) && !tree.is_a_stage(node) {
            node = match &self.roles[node] {
                Role::Rel(_) => return Some(2),
                Role::Vox(_) => return Some(3),
                Role::SizeOf(of) | Role::Generate { size: of, .. } => *of,
                _ => self.expression_of(tree, node)?,
            };
        }
        None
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
                // What a name of the library gives, the model does not look at.
                Role::Operator(Op::Library(_)) => {}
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
