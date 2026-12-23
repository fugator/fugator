//! Rasters and what computes on the GPU (`67-rasters`, `66-gpu`): the forms `rel`, `vox`,
//! `size-of`, `generate`, `select`, `texel` and `sample`, the bodies that compute on the GPU
//! (GPU-05), and the findings there that need no types: state in a delegate (RASTER-14) or in a
//! `defop` that is lifted (GPU-31), a `(rel k)` without a size of reference (RASTER-17), two sizes
//! that differ (RASTER-22), a size or a count that lies on the GPU (RASTER-28, GPU-27) and
//! recursion (GPU-37). What the text shows of a raster says [`super::shown`].
//!
//! The reasons to stop here:
//!
//! - [`RASTER_TYPES`]: no rule says which types the forms take and what the checker reports where an
//!   argument has another one (box `raster-signatures` of `67-rasters`; the package #361 asks it).
//! - [`GPU_BODIES`]: where the model reports something else than a rule on what computes on the GPU:
//!   state in a delegate that a name stands for, or that is the bit of a branch which a `defop` reads
//!   there (RASTER-14), a `defop` that a GPU body names without calling it, a `fn` it does not call in
//!   the expression of a name it reads (GPU-37, GPU-41), and a raster for each element of a `for-each`
//!   that stands in another line than the form around it that gives it (GPU-68). Also beside a part
//!   that nobody knows (`scope/unknown.rs`).

use std::collections::{BTreeSet, HashMap, HashSet};

use super::port::Paths;
use super::shown::{Dimensions, Shown, arguments};
use super::{Kinds, MANY_FINDINGS, Role, Scoped, Target, Use, Walk, finding};
use crate::Size;
use crate::collection::Operation;
use crate::effect::head_of;
use crate::identity::Maker;
use crate::leaf::{self, Kind};
use crate::module;
use crate::op::Op;
use crate::part;
use crate::read::{Item, Node, Tree};
use crate::reading::{Edge, Filter, Reading};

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
/// What a `readback` of a volume or of a pool on the GPU gives: the question NR-78 asks it.
const VOLUMES: &str = "NR-78";

/// How many places the engine looks at to find what the GPU bodies reach: bodies can lie in one
/// another and be reached from many lines.
const MOST_LOOKED_AT: usize = 1 << 22;

/// How many bodies, each from each line, the GPU bodies may reach before the engine stops.
const MOST_REACHED: usize = 10_000;

/// A body that computes on the GPU, or one that such a body reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct GpuBody {
    /// The `fn` or the `defop`, or an expression in the body of a `for-each`.
    pub(crate) node: usize,
    /// The line of the call in the GPU body through which it is reached: there stands what is
    /// wrong in it (GPU-23, GPU-25). None for the GPU body itself.
    pub(crate) line: Option<u32>,
}

impl<'t, 'a> Walk<'t, 'a> {
    /// `(rel k)`, `(vox x y z)`, `(size-of r)`, `(generate size delegate)`, `(select c a b)`,
    /// `(texel r place)` and `(sample r place)`.
    pub(super) fn raster_form(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: super::Context,
    ) -> Result<(), &'static str> {
        // Any other number of arguments, and any other option, the types say (box
        // `raster-signatures`).
        let (args, options, true) = self.options_apart(&children[1..]) else {
            return Err(RASTER_TYPES);
        };
        let first = options.first().map_or(usize::MAX, |&(word, _)| word);
        if let ("texel" | "sample", &[raster, place]) = (head, &args[..])
            && place < first
        {
            let how = self.reading(head, &options).ok_or(RASTER_TYPES)?;
            self.out.roles[node] = Role::Texel { raster, place, how };
            self.children(node, &args, context);
            return Ok(());
        }
        if !options.is_empty() {
            return Err(RASTER_TYPES);
        }
        self.out.roles[node] = match (head, &args[..]) {
            ("rel", &[k]) => Role::Rel(k),
            ("vox", &[x, y, z]) => Role::Vox([x, y, z]),
            ("size-of", &[raster]) => Role::SizeOf(raster),
            ("generate", &[size, delegate]) => {
                self.delegates.insert(delegate);
                Role::Generate { size, delegate }
            }
            ("select", &[condition, then, otherwise]) => Role::Select([condition, then, otherwise]),
            _ => return Err(RASTER_TYPES),
        };
        self.children(node, &args, context);
        Ok(())
    }

    /// The edge rule (RASTER-42) and the filter (RASTER-48) that a `texel` or a `sample` writes; none
    /// where it says something else.
    fn reading(&self, head: &str, options: &[(usize, usize)]) -> Option<Reading> {
        let mut how = Reading {
            edge: Edge::Clamp,
            filter: match head {
                "sample" => Filter::Linear,
                _ => Filter::None,
            },
        };
        for (k, &(word, value)) in options.iter().enumerate() {
            let twice = options[..k]
                .iter()
                .any(|&(other, _)| self.leaf(other) == self.leaf(word));
            match (self.leaf(word)?, self.leaf(value)?) {
                _ if twice => return None,
                (":edge", rule) => how.edge = Edge::of(rule)?,
                (":filter", ":nearest") if head == "sample" => how.filter = Filter::Nearest,
                _ => return None,
            }
        }
        Some(how)
    }

    /// How many of the outermost `places` `fn` around the walk are delegates of a `generate`, as
    /// written there.
    pub(super) fn delegates_around(&self, places: usize) -> usize {
        let around = self.fns[..places].iter();
        around.filter(|f| self.delegates.contains(f)).count()
    }

    /// What the whole program says about its rasters, once the walk has seen it.
    pub(super) fn rasters(&mut self) {
        self.out.not_lifted = self.not_lifted();
        self.beside_the_unknown();
        let roles = 0..self.out.roles.len();
        let forms: Vec<usize> = roles
            .filter(|&id| matches!(self.out.roles[id], Role::Rel(_) | Role::Generate { .. }))
            .collect();
        let readbacks: Vec<usize> = (0..self.out.roles.len())
            .filter(|&id| matches!(self.out.roles[id], Role::Prev { delay: Some(_), .. }))
            .collect();
        // What a `sample` reads the text shows also where nothing makes a raster (GPU-40).
        let reads = |role: &Role| matches!(role, Role::Texel { .. });
        let pools: Vec<usize> = (0..self.out.roles.len())
            .filter(|&id| matches!(self.out.roles[id], Role::Pool { kind, .. } if kind.on_the_gpu))
            .collect();
        if forms.is_empty()
            && readbacks.is_empty()
            && pools.is_empty()
            && !self.out.roles.iter().any(reads)
        {
            return;
        }
        if !pools.is_empty() {
            self.out.kinds = super::kinds(self.tree, &self.out, |_| None);
        }
        match Shown::of(self.tree, &self.out, &self.delegates) {
            Some(shown) => self.out.shown = shown,
            None => return self.unstated(MANY_FINDINGS),
        }
        for &id in &forms {
            if let Role::Generate { size, delegate } = self.out.roles[id] {
                self.delegate(size, delegate);
            }
        }
        let lifted = self.lifted();
        self.state_in_the_lifted(&lifted);
        self.gpu_bodies(&lifted);
        self.sizes_that_differ();
        self.recursion_on_the_gpu();
        self.forms_on_the_gpu();
        self.sizes_on_the_gpu();
        self.counts_on_the_gpu();
        self.loops_over_rasters();
        self.rasters_of_elements();
        self.readbacks(&readbacks);
        let elsewhere = self.in_other_islands(&[&forms[..], &readbacks, &pools].concat());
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

    /// GPU-49, GPU-56: a `readback` has a start value and stands outside every GPU body, and the number
    /// after its `:delay` stands in the text. What the text shows of what it reads: a texture costs a
    /// hint (GPU-60), and what comes of it is of a type of the library (GPU-51); of a volume, NR-78
    /// asks it.
    fn readbacks(&mut self, readbacks: &[usize]) {
        if readbacks.len().saturating_mul(self.out.gpu_bodies.len()) > MOST_LOOKED_AT {
            return self.unstated(MANY_FINDINGS);
        }
        let (mut wrong, mut costly) = (Vec::new(), Vec::new());
        for &id in readbacks {
            let Role::Prev {
                target,
                start,
                delay,
            } = self.out.roles[id]
            else {
                unreachable!("a readback")
            };
            let line = self.line(id);
            let bodies = self.out.gpu_bodies.iter();
            let around = bodies.filter(|body| (body.node..self.out.ends[body.node]).contains(&id));
            let mut lines: BTreeSet<u32> = around.map(|body| body.line.unwrap_or(line)).collect();
            if start.is_none() {
                lines.insert(line);
            }
            wrong.extend(lines);
            if delay == Some(0) {
                wrong.push(line);
            }
            let read = match target {
                Target::Name(used) => self.out.uses[used].node,
                Target::Expression(k) | Target::Given(k) => k,
            };
            match self.out.shown_raster(read) {
                Some(Dimensions::Two) => {
                    costly.push(line);
                    self.open(part::LIBRARY);
                }
                Some(Dimensions::Three) => self.open(VOLUMES),
                _ if self.out.shows_a_gpu_pool(read) => self.open(VOLUMES),
                _ => {}
            }
        }
        self.found_in_each("E-GPU-13", &wrong);
        self.found_in_each("W-HINWEIS-11", &costly);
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

    /// The calls of a `defop` that get a raster or a value on the GPU, as far as the text shows it,
    /// each with the `defop`: they lift it (RASTER-31).
    fn lifted(&self) -> Vec<(usize, usize)> {
        let of_a_raster = |&arg: &usize| self.out.shown_on_the_gpu(arg).is_some();
        let roles = self.out.roles.iter().enumerate();
        roles
            .filter_map(|(id, role)| match role {
                Role::Call { defop, .. } if arguments(self.tree, id).iter().any(of_a_raster) => {
                    Some((id, *defop))
                }
                _ => None,
            })
            .collect()
    }

    /// GPU-31: a `defop` with state is not lifted, whether the state arises in it or in one it calls.
    /// Which methods of an instance it calls, only the types say. Over a value on the GPU it computes
    /// once and has its state as ever.
    fn state_in_the_lifted(&mut self, lifted: &[(usize, usize)]) {
        let of_a_raster = |&arg: &usize| self.out.shown_raster(arg).is_some();
        let lifted = lifted.iter().copied();
        let lifted: Vec<(usize, usize)> = lifted
            .filter(|&(call, _)| arguments(self.tree, call).iter().any(of_a_raster))
            .collect();
        let methods = self.reaching(|_, role| self.calls_a_method(role));
        if lifted.iter().any(|&(_, defop)| methods[defop]) {
            self.unstated(GPU_BODIES);
        }
        let stateful = self.reaching(|_, role| state_arises(role));
        let calls = lifted.iter().filter(|&&(_, defop)| stateful[defop]);
        let each: Vec<usize> = calls.map(|&(call, _)| call).collect();
        self.found_at_each("E-LIFT-02", &each);
    }

    /// Each `defop` in which something of this kind stands, or in one that it calls or names.
    fn reaching(&self, what: impl Fn(usize, &Role) -> bool) -> Vec<bool> {
        let mut callers = vec![Vec::new(); self.out.defops.len()];
        let mut reaching = vec![false; self.out.defops.len()];
        let mut todo = Vec::new();
        for (at, defop) in self.out.defops.iter().enumerate() {
            let inside = &self.out.roles[defop.node..self.out.ends[defop.node]];
            for (id, role) in (defop.node..).zip(inside) {
                if let Role::Call { defop, .. } | Role::Bare { defop, .. } = *role {
                    callers[defop].push(at);
                }
                if what(id, role) {
                    todo.push(at);
                }
            }
        }
        while let Some(at) = todo.pop() {
            if !std::mem::replace(&mut reaching[at], true) {
                todo.append(&mut callers[at]);
            }
        }
        reaching
    }

    fn calls_a_method(&self, role: &Role) -> bool {
        matches!(*role, Role::Call { defop, .. } | Role::Bare { defop, .. }
            if self.out.defops[defop].method.is_some())
    }

    /// Which `defop` have a finding where they are lifted, as far as the engine can tell: state
    /// (GPU-31), recursion (GPU-37) or a `String` (GPU-41) in them or in what they call, what it
    /// computes on the CPU alone, or a method.
    fn not_lifted(&self) -> Vec<bool> {
        let recursive = |defop: usize| self.out.defops[defop].circle.is_some();
        self.reaching(|id, role| match *role {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                recursive(defop) || self.calls_a_method(role)
            }
            Role::Literal => {
                let kind = self.leaf(id).map(leaf::kind);
                kind == Some(Kind::String)
            }
            Role::Send { .. } => true,
            _ => {
                let endless = self.out.is_an_endless_loop(self.tree, id);
                endless || state_arises(role) || makes_a_collection(role) || role.is_of_the_cpu()
            }
        })
    }

    /// RASTER-22, RASTER-26: rasters that are lifted together and whose sizes the text shows to
    /// differ, by their dimensions or by a number. A number that no `Float` holds is none (NUM-10):
    /// what differs from it no rule says, and the model looks no further, first at the operators,
    /// then at `select`, then at the calls of a `defop`.
    fn sizes_that_differ(&mut self) {
        let mut sites: Vec<(u8, usize)> = Vec::new();
        for (id, role) in self.out.roles.iter().enumerate() {
            match role {
                // A name of the library is not lifted.
                Role::Operator(Op::Library(_)) => {}
                Role::Operator(_) => sites.push((0, id)),
                Role::Select(_) => sites.push((1, id)),
                Role::Call { .. } => sites.push((2, id)),
                _ => {}
            }
        }
        sites.sort_by_key(|&(of, _)| of);
        let mut each = Vec::new();
        for (_, id) in sites {
            let args = arguments(self.tree, id).iter();
            let rasters = args.filter_map(|&arg| Some((arg, self.out.shown_raster(arg)?)));
            let mut dimensions = rasters.clone().map(|(_, of)| of);
            let first = dimensions.next();
            let sizes = rasters.filter_map(|(arg, _)| self.out.shown_size(arg));
            let differ = dimensions.any(|of| Some(of) != first)
                || match self.differ(sizes) {
                    Ok(differ) => differ,
                    Err(NoFloat) => break,
                };
            if differ {
                each.push(id);
            }
        }
        self.found_at_each("E-GROESSE-01", &each);
    }

    /// Whether two of these `(rel k)`, or two of these `(vox x y z)`, have different numbers at the
    /// same place in the text.
    fn differ(&self, sizes: impl Iterator<Item = usize>) -> Result<bool, NoFloat> {
        // The number at each place: that of a `rel`, then those of a `vox`.
        let mut numbers: [Option<String>; 4] = Default::default();
        for size in sizes {
            let (first, sides) = match &self.out.roles[size] {
                Role::Rel(k) => (0, std::slice::from_ref(k)),
                Role::Vox(sides) => (1, sides.as_slice()),
                _ => continue,
            };
            for (at, &side) in (first..).zip(sides) {
                let Some(number) = self.leaf(side).and_then(value_of) else {
                    continue;
                };
                let number = number?;
                if *numbers[at].get_or_insert_with(|| number.clone()) != number {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The bodies that compute on the GPU, and those their calls reach (GPU-05, GPU-25).
    fn gpu_bodies(&mut self, lifted: &[(usize, usize)]) {
        let mut found: Vec<GpuBody> = Vec::new();
        for &node in self.out.delegates.keys() {
            found.push(GpuBody { node, line: None });
        }
        for role in &self.out.roles {
            if let Role::ForEach { pairs, body, .. } = role
                && let Some(of) = self.out.kinds.get(pairs[0].1)
                && of.if_any() == Some(Kinds::GPU_POOL)
            {
                found.extend(body.iter().map(|&node| GpuBody { node, line: None }));
            }
        }
        found.sort_unstable_by_key(|body| body.node);
        let mut seen: HashSet<GpuBody> = found.iter().copied().collect();
        for &(call, defop) in lifted {
            let body = GpuBody {
                node: self.out.defops[defop].node,
                line: Some(self.line(call)),
            };
            if seen.insert(body) {
                found.push(body);
            }
        }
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
        let roles = self.out.roles.iter().enumerate();
        let readbacks = roles.filter(|(_, role)| matches!(role, Role::Prev { delay: Some(_), .. }));
        let readbacks: Vec<usize> = readbacks.map(|(id, _)| id).collect();
        let has_one = |&node: &usize| {
            let next = readbacks.partition_point(|&id| id < node);
            readbacks
                .get(next)
                .is_some_and(|&id| id < self.out.ends[node])
        };
        if beside.iter().any(has_one) {
            self.unstated(GPU_BODIES);
        }
        self.out.beside_gpu_bodies = beside;
        self.out.gpu_bodies = found;
        if !self.out.gpu_bodies.is_empty() && self.a_branch_reads_as_a_form() {
            self.unstated(GPU_BODIES);
        }
    }

    /// Whether a word of Fuga stands at the head of a branch, or of a bracket in its pattern. The model
    /// takes these brackets for calls, and finds in a GPU body what such a call must not do there
    /// (GPU-29, GPU-36), although nothing calls it.
    fn a_branch_reads_as_a_form(&self) -> bool {
        let is_form = |node: usize| {
            let head = self.tree.head(node);
            head.is_some_and(|word| word.starts_with(char::is_lowercase) && module::is_given(word))
        };
        let roles = self.out.roles.iter().enumerate();
        let mut branches = roles.filter(|(_, role)| matches!(role, Role::Branch { .. }));
        branches.any(|(id, _)| {
            let pattern = self.call_of(id).and_then(|parts| parts.first());
            is_form(id) || pattern.is_some_and(|&of| (of..self.out.ends[of]).any(is_form))
        })
    }

    /// Each `fn` that stands in the expression of a name which one of these bodies reads, and is not
    /// the value of the name, such as the delegate of a `generate`. The model takes that `fn` for one
    /// the body calls, and reports there what it finds in it: strings (GPU-41), recursion (GPU-37) and a
    /// `readback` (GPU-49).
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

    /// What no GPU body does, by its form alone: it makes no collection (GPU-29), sends nothing for each
    /// element (GPU-36), and the text gives each of its loops a number of steps or a `:max` (GPU-43).
    fn forms_on_the_gpu(&mut self) {
        let at = |of: &dyn Fn(usize, &Role) -> bool| -> Vec<usize> {
            let roles = self.out.roles.iter().enumerate();
            roles
                .filter(|&(id, role)| of(id, role))
                .map(|(id, _)| id)
                .collect()
        };
        let made = at(&|_, role| makes_a_collection(role));
        // Also one that is not written as its form is.
        let sent = at(&|id, role| match role {
            Role::Send { .. } => true,
            Role::Act => head_of(self.tree, id) == Some("send"),
            _ => false,
        });
        let endless = at(&|id, _| self.out.is_an_endless_loop(self.tree, id));
        for (code, nodes) in [
            ("E-GPU-04", made),
            ("E-GPU-12", sent),
            ("E-SCHLEIFE-02", endless),
        ] {
            if self.out.is_beside_the_gpu(&nodes) {
                self.unstated(GPU_BODIES);
            }
            let lines: Vec<u32> = self.out.lines_on_the_gpu(self.tree, &nodes).collect();
            self.found_in_each(code, &lines);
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

    /// RASTER-28: a value on the GPU as an argument of `rel` or `vox`, where the text shows one.
    fn sizes_on_the_gpu(&mut self) {
        let of_raster = |&side: &usize| self.out.shows_a_value_of_the_gpu(side);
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

    /// GPU-27: how often something is done on the top level, or whether it ends, by a value on the GPU,
    /// where the text shows one.
    fn counts_on_the_gpu(&mut self) {
        let mut each = Vec::new();
        for (id, role) in self.out.roles.iter().enumerate() {
            let Role::Operation { of, args, options } = role else {
                continue;
            };
            let count = of.count().and_then(|k| args.get(k)).copied();
            let ends = match (of, &args[..]) {
                (Operation::IterateUntil, &[_, _, ends]) => match &self.out.roles[ends] {
                    Role::Fn { body, .. } => body.last().copied(),
                    _ => None,
                },
                _ => None,
            };
            let most = options.iter().filter(|_| of.options().contains(&":max"));
            let most = most.filter(|&&(word, _)| self.leaf(word) == Some(":max"));
            let mut counts = count.into_iter().chain(ends);
            let counted = counts.any(|k| self.out.shows_a_value_of_the_gpu(k))
                || most
                    .into_iter()
                    .any(|&(_, k)| self.out.shows_a_value_of_the_gpu(k));
            if counted && self.out.is_on_top(id) {
                each.push(id);
            }
        }
        self.not_from_the_gpu(&each);
        self.found_at_each("E-GPU-02", &each);
    }

    /// Stops where one of these nodes stands in the body of a `defop` or a `fn` that a GPU body calls.
    /// What holds only on the top level is not found in a GPU body (GPU-07), and by its note such a
    /// body is one; the model takes only those that are written as one.
    fn not_from_the_gpu(&mut self, nodes: &[usize]) {
        if nodes
            .iter()
            .any(|&node| self.out.is_called_from_the_gpu(node))
        {
            self.unstated(GPU_BODIES);
        }
    }

    /// GPU-46: a loop on the top level that starts with a raster, where the text gives no number for
    /// how often it computes. Where only its type says that it is one, the checker stops
    /// (`loops_over_a_type`).
    fn loops_over_rasters(&mut self) {
        let ids = 0..self.out.roles.len();
        let each: Vec<usize> = ids
            .filter(|&id| {
                let start = self.out.start_of_a_loop(self.tree, id);
                start.is_some_and(|start| self.out.shown_raster(start).is_some())
            })
            .collect();
        self.not_from_the_gpu(&each);
        self.found_at_each("E-SCHLEIFE-02", &each);
    }

    /// GPU-68: a raster that the body of a `for-each` makes for each element, in the line of the
    /// `generate` or of what is lifted. The model gives the hint at every call that shows a raster,
    /// such as a `let` around the `generate`, and at none that does not show it.
    fn rasters_of_elements(&mut self) {
        let inside = self.out.in_a_for_each();
        let (mut lines, mut others) = (BTreeSet::new(), Vec::new());
        for id in (0..inside.len()).filter(|&id| inside[id]) {
            let shown = self.out.shown_raster(id).is_some();
            match self.out.roles[id] {
                Role::Generate { .. } if !shown => return self.unstated(GPU_BODIES),
                Role::Generate { .. } | Role::Operator(_) | Role::Select(_) | Role::Call { .. }
                    if shown =>
                {
                    lines.insert(self.line(id));
                }
                Role::Body { .. } | Role::If { .. } | Role::Prev { .. } => others.push(id),
                _ => {}
            }
        }
        if others.len().saturating_mul(inside.len()) > MOST_LOOKED_AT {
            return self.unstated(MANY_FINDINGS);
        }
        let others = others.into_iter();
        let mut others = others.filter(|&id| self.out.shown_raster(id).is_some());
        if others.any(|id| !lines.contains(&self.line(id))) {
            self.unstated(GPU_BODIES);
        }
        for line in lines {
            self.out.findings.push(finding("W-KOSTEN-01", line));
        }
    }

    /// Stops where a condition with a raster in it may stand in a form that nothing reads, as it is
    /// not written as its chapter says: the model reports it there too (GPU-30).
    pub(super) fn conditions_unread(&mut self, node: usize) {
        let heads = |of: &[&str]| {
            let mut inside = node..self.out.ends[node];
            inside.any(|k| self.tree.head(k).is_some_and(|head| of.contains(&head)))
        };
        if heads(&["if", "when", "reset-when", "every-when", "match"])
            && heads(&["generate", "select", "texel", "sample"])
        {
            self.unstated(GPU_BODIES);
        }
    }

    /// The same finding at each of these forms, also where two begin in one line.
    fn found_at_each(&mut self, code: &str, forms: &[usize]) {
        let lines: Vec<u32> = forms.iter().map(|&id| self.line(id)).collect();
        self.found_in_each(code, &lines);
    }

    /// The same finding in each of these lines, as often as it stands among them.
    fn found_in_each(&mut self, code: &str, each: &[u32]) {
        let mut lines = HashSet::new();
        for &line in each {
            let found = finding(code, line);
            if lines.insert(line) {
                self.out.findings.push(found);
            } else {
                self.out.repeated.push(found);
            }
        }
    }
}

/// Whether this makes a collection, and does not only go over one.
fn makes_a_collection(role: &Role) -> bool {
    let of = match role {
        Role::Operation { of, .. } => of,
        _ => return matches!(role, Role::List(_) | Role::Empty(_) | Role::Pool { .. }),
    };
    matches!(of, Operation::Append | Operation::IterateAll)
}

/// Whether state arises here itself, and not in what is called here.
fn state_arises(role: &Role) -> bool {
    matches!(
        role,
        Role::Prev { .. } | Role::EveryWhen { .. } | Role::Entered { .. } | Role::Pulse(_)
    )
}

/// A number with a point beyond the finite ones (NUM-10).
struct NoFloat;

/// The value of a number as it is written, in full: 1 and 1.0 are the same, and so are two numbers
/// with a point that are one Float (NUM-08 to NUM-10). None for anything else.
fn value_of(text: &str) -> Option<Result<String, NoFloat>> {
    if leaf::kind(text) != Kind::Number {
        return None;
    }
    let digits = text.strip_prefix('-').unwrap_or(text);
    let value = if text.contains('.') {
        let value: f32 = digits.parse().ok()?;
        if !value.is_finite() {
            return Some(Err(NoFloat));
        }
        if value.fract() == 0.0 {
            format!("{value:.0}")
        } else {
            value.to_string()
        }
    } else {
        digits.trim_start_matches('0').to_string()
    };
    Some(Ok(match value.as_str() {
        "" | "0" => "0".to_string(),
        _ if digits.len() < text.len() => format!("-{value}"),
        _ => value,
    }))
}

impl Role {
    /// Whether this is a form of ids, random numbers or events, which the engine computes on the CPU
    /// alone.
    pub(crate) fn is_of_the_cpu(&self) -> bool {
        match self {
            Role::Make(maker) => !matches!(maker, Maker::Hash | Maker::HashFloat),
            Role::Read(_) | Role::Count(_) | Role::Fired(_) => true,
            _ => false,
        }
    }
}

impl Scoped {
    /// Whether the text shows a value of the GPU here, a pool among them.
    fn shows_a_value_of_the_gpu(&self, node: usize) -> bool {
        self.shown_on_the_gpu(node).is_some() || self.shows_a_gpu_pool(node)
    }

    /// Whether the node stands outside every body that is written as one of the GPU: on the top level
    /// in the sense of the rules on the GPU (GPU-07), unless [`Self::is_called_from_the_gpu`].
    pub(crate) fn is_on_top(&self, node: usize) -> bool {
        !self.stands_in(node, |body| body.line.is_none())
    }

    /// Whether the node stands in a body that a GPU body calls.
    pub(crate) fn is_called_from_the_gpu(&self, node: usize) -> bool {
        self.stands_in(node, |body| body.line.is_some())
    }

    fn stands_in(&self, node: usize, of: impl Fn(&GpuBody) -> bool) -> bool {
        let mut bodies = self.gpu_bodies.iter().filter(|body| of(body));
        bodies.any(|body| (body.node..self.ends[body.node]).contains(&node))
    }

    /// The lines in which something at these nodes, in reading order, is found that no GPU body does:
    /// its own in a GPU body, or that of the call there which reaches it (GPU-23, GPU-25).
    pub(crate) fn lines_on_the_gpu(
        &self,
        tree: &Tree<'_>,
        nodes: &[usize],
    ) -> impl Iterator<Item = u32> + use<> {
        let mut lines = BTreeSet::new();
        for body in &self.gpu_bodies {
            let inside = self.of_those_in(nodes, body.node);
            match body.line {
                Some(line) if !inside.is_empty() => {
                    lines.insert(line);
                }
                Some(_) => {}
                None => lines.extend(inside.iter().map(|&id| tree.nodes()[id].line)),
            }
        }
        lines.into_iter()
    }

    /// Whether one of these nodes, in reading order, stands in a `fn` that only the model takes for one
    /// on the GPU.
    pub(crate) fn is_beside_the_gpu(&self, nodes: &[usize]) -> bool {
        let mut beside = self.beside_gpu_bodies.iter();
        beside.any(|&body| !self.of_those_in(nodes, body).is_empty())
    }

    /// Those of the nodes, in reading order, that stand in this body.
    pub(crate) fn of_those_in<'n>(&self, nodes: &'n [usize], body: usize) -> &'n [usize] {
        let first = nodes.partition_point(|&id| id < body);
        let after = nodes.partition_point(|&id| id < self.ends[body]);
        &nodes[first..after]
    }

    /// What a loop on the top level starts with, where the text gives neither its number of steps nor
    /// a `:max` as a number (GPU-46); none where this is no such loop.
    pub(crate) fn start_of_a_loop(&self, tree: &Tree<'_>, id: usize) -> Option<usize> {
        let Role::Operation { of, args, .. } = &self.roles[id] else {
            return None;
        };
        let loops = [
            Operation::Iterate,
            Operation::IterateAll,
            Operation::IterateUntil,
        ];
        if !loops.contains(of) || !self.is_an_endless_loop(tree, id) {
            return None;
        }
        args.first().copied().filter(|_| self.is_on_top(id))
    }

    /// Whether something is done here as often as a value says, or until one holds, and the text gives
    /// neither that number nor a `:max` as a number.
    fn is_an_endless_loop(&self, tree: &Tree<'_>, id: usize) -> bool {
        let Role::Operation { of, args, options } = &self.roles[id] else {
            return false;
        };
        if of.count().is_none() && *of != Operation::IterateUntil {
            return false;
        }
        let whole = |&node: &usize| match tree.nodes()[node].item {
            Item::Leaf(text) => leaf::kind(text) == Kind::Number && !text.contains('.'),
            Item::Seq { .. } => false,
        };
        let steps = of.count().and_then(|k| args.get(k));
        let most = options
            .iter()
            .filter(|(word, _)| tree.leaf(*word) == Some(":max"));
        let most = most.map(|(_, value)| value);
        !steps.into_iter().chain(most).any(whole)
    }

    /// For each node, whether it stands in the body of a `for-each` on the CPU.
    pub(crate) fn in_a_for_each(&self) -> Vec<bool> {
        let mut inside = vec![false; self.roles.len()];
        for role in &self.roles {
            if let Role::ForEach { pairs, body, .. } = role
                && !pairs.iter().any(|&(_, k)| self.shows_a_gpu_pool(k))
            {
                for &k in body {
                    if !inside[k] {
                        inside[k..self.ends[k]].fill(true);
                    }
                }
            }
        }
        inside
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
}
