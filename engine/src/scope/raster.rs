//! Rasters and what computes on the GPU (`67-rasters`, `66-gpu`): the forms `rel`, `vox`, `size-of`,
//! `generate` and `select`, the bodies that compute on the GPU (GPU-05), and the findings there that
//! need no types: state in a delegate (RASTER-14) or in a `defop` that is lifted (GPU-31), a
//! `(rel k)` without a size of reference (RASTER-17), two sizes that differ (RASTER-22) and
//! recursion (GPU-37). What the text shows of a raster says [`super::shown`].
//!
//! The reasons to stop here:
//!
//! - [`RASTER_TYPES`]: no rule says which types the forms take and what the checker reports where an
//!   argument has another one (box `raster-signatures` of `67-rasters`; the package #361 asks it).
//! - [`GPU_BODIES`]: where the model reports something else than a rule on what computes on the GPU:
//!   state in a delegate that a name stands for, or that is the bit of a branch which a `defop` reads
//!   there (RASTER-14), a `defop` that a GPU body names without calling it, and a `fn` it does not call
//!   in the expression of a name it reads (GPU-37, GPU-41).

use std::collections::{BTreeSet, HashMap, HashSet};

use super::shown::{Shown, arguments};
use super::{MANY_FINDINGS, Role, Scoped, Target, Use, Walk, finding};
use crate::Size;
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::read::{Item, Node};

/// The reason to stop where no rule says which type a form of rasters takes or gives, or whether
/// a raster fits where another type may stand.
pub(crate) const RASTER_TYPES: &str = "types of rasters";

/// The reason to stop where the model reports something else than a rule on what computes on the
/// GPU.
pub(crate) const GPU_BODIES: &str = "findings on GPU bodies";

/// The box of the model for a `(rel k)` in a `defop` that no one calls, which the question NR-06
/// asks.
const UNCALLED: &str = "NR-06";

/// How many places the engine looks at to find what the GPU bodies reach: bodies can lie in one
/// another and be reached from many lines.
const MOST_LOOKED_AT: usize = 1 << 22;

/// How many bodies, each from each line, the GPU bodies may reach before the engine stops.
const MOST_REACHED: usize = 10_000;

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
    /// `(rel k)`, `(vox x y z)`, `(size-of r)`, `(generate size delegate)` and `(select c a b)`.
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
            ("select", &[condition, then, otherwise]) => Role::Select([condition, then, otherwise]),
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
        self.out.not_lifted = self.not_lifted();
        let roles = 0..self.out.roles.len();
        let forms: Vec<usize> = roles
            .filter(|&id| matches!(self.out.roles[id], Role::Rel(_) | Role::Generate { .. }))
            .collect();
        if forms.is_empty() {
            return;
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
        self.sizes_on_the_gpu();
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

    /// The calls of a `defop` that get a raster, as far as the text shows it, each with the `defop`:
    /// they lift it (RASTER-31).
    fn lifted(&self) -> Vec<(usize, usize)> {
        let of_a_raster = |&arg: &usize| self.out.shown_raster(arg).is_some();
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
    fn state_in_the_lifted(&mut self, lifted: &[(usize, usize)]) {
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

    /// Which `defop` have a finding where they are lifted: state (GPU-31), recursion (GPU-37) or a
    /// `String` (GPU-41) in them or in what they call.
    fn not_lifted(&self) -> Vec<bool> {
        let recursive = |defop: usize| self.out.defops[defop].circle.is_some();
        self.reaching(|id, role| match *role {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => recursive(defop),
            Role::Literal => {
                let kind = self.leaf(id).map(leaf::kind);
                kind == Some(Kind::String)
            }
            _ => state_arises(role),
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
        let bodies = calls.keys().copied().collect();
        if self.reads_beside_a_fn(bodies) {
            self.unstated(GPU_BODIES);
        }
        self.out.gpu_bodies = found;
    }

    /// Whether one of these bodies reads a name in whose expression a `fn` stands that is not the
    /// value of the name, such as the delegate of a `generate`. The model takes that `fn` for one the
    /// body calls, and reports there what it finds in it: strings (GPU-41) and recursion (GPU-37).
    fn reads_beside_a_fn(&self, bodies: Vec<usize>) -> bool {
        let nodes = self.tree.nodes();
        let string = |node: &Node<'_>| matches!(node.item, Item::Leaf(text) if leaf::kind(text) == Kind::String);
        if !nodes.iter().any(string) && self.out.defops.iter().all(|defop| defop.circle.is_none()) {
            return false;
        }
        // The innermost binding around each `fn`, as the nodes are numbered in reading order.
        let mut starts: Vec<(usize, usize)> = Vec::new();
        for (binding, of) in self.out.bindings.iter().enumerate() {
            starts.push((of.expression, binding));
        }
        starts.sort_unstable();
        let mut starts = starts.into_iter().peekable();
        let mut around: Vec<(usize, usize)> = Vec::new();
        let mut beside = vec![false; self.out.bindings.len()];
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
                beside[binding] = true;
            }
        }
        let inside = |used: &Use| {
            bodies
                .iter()
                .any(|&b| (b..self.out.ends[b]).contains(&used.node))
        };
        let mut uses = self.out.uses.iter();
        uses.any(|used| beside[used.binding] && inside(used))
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
        let of_raster = |&side: &usize| self.out.shown_raster(side).is_some();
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

impl Scoped {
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
