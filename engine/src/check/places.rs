//! Which bodies compute on the GPU, once the types are known (GPU-05, GPU-25), and what computes on the top
//! level, outside of them (GPU-07, GPU-80). There a value on the GPU and one of the CPU have two types, and
//! where both have met, that is a finding (GPU-81, GPU-82); in a GPU body they have one (GPU-79).

use std::collections::{BTreeSet, HashMap, HashSet};

use super::types::{Place, Shape, Type, UNIT};
use super::{Checker, MISFIT, raster};
use crate::calls::{LARGE, Runs};
use crate::part::FAULT;
use crate::scope::{self, Dimensions, GpuBody, Kinds, MANY_FINDINGS, Role, Scoped};

/// The box of the model where only the type at a call says which instance computes there (`59-interfaces`).
const SIGNATURES: &str = "signatures";

/// How many nodes the engine looks at to find what the GPU bodies reach: bodies can lie in one another and be
/// reached from many lines.
const MOST_LOOKED_AT: usize = 1 << 22;

/// How many bodies, each from each line, the GPU bodies may reach before the engine stops.
const MOST_REACHED: usize = 10_000;

/// Which bodies compute on the GPU: by the text, and because a call lifts what it calls.
#[derive(Default)]
pub(super) struct Written {
    /// The bodies that the text writes (GPU-05).
    pub(super) bodies: Vec<usize>,
    /// The calls that are lifted over a raster.
    lifted: Vec<usize>,
}

impl Written {
    /// Those of an operator or of a method.
    pub(super) fn lifted<'s>(&'s self, scoped: &'s Scoped) -> impl Iterator<Item = usize> + 's {
        let lifted = self.lifted.iter().copied();
        lifted.filter(|&call| matches!(scoped.roles[call], Role::Call { .. }))
    }
}

/// A place where a `(GpuValue T)` met a `T`.
#[derive(Clone, Copy)]
pub(super) struct Side {
    node: usize,
    /// The code of what does not fit there.
    code: &'static str,
    /// The use whose type was fixed there, or the place itself.
    used: usize,
}

impl Side {
    pub(super) fn new(node: usize, code: &'static str) -> Side {
        let used = node;
        Side { node, code, used }
    }

    /// The type of the elements of what stands here met what one of them is used for; `by` is where. The elements stand in
    /// the body that goes over them, not here.
    pub(super) fn of_an_element(collection: usize, by: Option<Place>) -> Side {
        let side = Side::of_a_use(collection, by);
        Side {
            used: side.node,
            ..side
        }
    }

    /// The type of this use met another; `by` is what fixed it, where something did.
    pub(super) fn of_a_use(used: usize, by: Option<Place>) -> Side {
        let (node, code) = by.map_or((used, MISFIT), |by| (by.node, by.code));
        Side { node, code, used }
    }
}

/// Where the parts of a program compute that has values on the GPU.
#[derive(Default)]
pub(super) struct Places<'t, 'a> {
    /// The GPU bodies, and those that their calls reach.
    pub(super) bodies: Vec<GpuBody>,
    /// Of these the operators whose calls lead back to them, also through others.
    pub(super) recursive: Vec<GpuBody>,
    pub(super) written: Written,
    /// The bodies without what the calls of this operator reach, once something asks for them.
    beside: HashMap<usize, Vec<GpuBody>>,
    /// For each node whether it lies in a GPU body itself.
    there: Vec<bool>,
    runs: Option<Runs<'t, 'a>>,
}

impl Places<'_, '_> {
    pub(super) fn is_there(&self, node: usize) -> bool {
        self.there.get(node) == Some(&true)
    }

    /// Whether what stands here computes outside every GPU body, also where it stands in a function that is
    /// called there.
    pub(super) fn is_on_top(&self, node: usize) -> bool {
        self.runs.as_ref().is_none_or(|runs| runs.is_on_top(node))
    }
}

impl Checker<'_, '_> {
    /// The kinds of the collections that the text shows, as far as each `for-each` gives a value.
    pub(super) fn find_kinds(&mut self) {
        let of = |node: usize| self.types.now(self.typ(node)) != UNIT;
        self.kinds = scope::kinds(self.tree, self.scoped, of);
    }

    /// The pools on the GPU over which a `for-each` runs first: its body computes there (GPU-05).
    pub(super) fn loops_over_pools_there(&mut self) -> HashSet<usize> {
        let mut out = HashSet::new();
        for role in &self.scoped.roles {
            if let Role::ForEach { pairs, .. } = role
                && self.kinds_of_the_pools(pairs)[0] == Some(Kinds::GPU_POOL)
            {
                out.insert(pairs[0].1);
            }
        }
        out
    }

    /// Finds where the parts of the program compute, unless it has nothing on the GPU.
    pub(super) fn find_places(&mut self) {
        if self.sides.is_empty() && !raster::computes_on_the_gpu(self.scoped) {
            return;
        }
        if self.ways.lead_elsewhere() {
            self.unstated.get_or_insert(FAULT);
        }
        self.find_kinds();
        let scoped = self.scoped;
        let mut lifted: Vec<usize> = self.lifts.iter().copied().collect();
        lifted.retain(|&call| self.is_lifted(call));
        lifted.sort_unstable();
        let pools = self.loops_over_pools_there();
        let written = Written {
            bodies: scoped.written_bodies(|pool| pools.contains(&pool)),
            lifted,
        };
        let (bodies, calls) = self.gpu_bodies(&written, None);
        let own = bodies.iter().filter(|body| body.line.is_none());
        let own: Vec<usize> = own.map(|body| body.node).collect();
        let lifted = written.lifted.iter().copied().collect();
        let inside = scoped.inside(&written.bodies);
        self.places = Places {
            recursive: self.recursive(&bodies, &calls),
            bodies,
            written,
            beside: HashMap::new(),
            there: scoped.inside(&own),
            runs: match Runs::new(
                self.tree,
                scoped,
                self.meant.clone(),
                self.ways.clone(),
                lifted,
                inside,
            ) {
                Ok(runs) => Some(runs),
                Err(reason) => {
                    self.unstated.get_or_insert(reason);
                    None
                }
            },
        };
    }

    /// The bodies that compute on the GPU, and those their calls reach: also the body of an operator or of a method
    /// that a call lifts, and of an instance of `Lerp` with which the library mixes texel by texel (GPU-05,
    /// FADE-52). Beside that what each of them calls. The calls of the operator `beside` are not followed.
    fn gpu_bodies(
        &mut self,
        written: &Written,
        beside: Option<usize>,
    ) -> (Vec<GpuBody>, HashMap<usize, Vec<GpuBody>>) {
        let scoped = self.scoped;
        let mut found = self.bodies_at(&written.bodies);
        for call in written.lifted(scoped) {
            self.leads_to(call, call, None, &mut found);
        }
        let mut mixing: Vec<usize> = self.ways.places().collect();
        mixing.retain(|&node| scoped.mixes(self.tree, node));
        for node in mixing {
            self.leads_to(node, node, Some(true), &mut found);
        }
        self.with_called(found, beside)
    }

    /// These as bodies that nothing had to call: of a name the `fn` that it stands for, else the node itself.
    pub(super) fn bodies_at(&self, nodes: &[usize]) -> Vec<GpuBody> {
        let nodes = nodes.iter().map(|&node| {
            let behind = self.scoped.behind_names(node);
            let is_a_fn = matches!(self.scoped.roles[behind], Role::Fn { .. });
            if is_a_fn { behind } else { node }
        });
        nodes.map(|node| GpuBody { node, line: None }).collect()
    }

    /// These bodies and those that the calls in them reach, beside that what each of them calls. The calls of the operator
    /// `beside` are not followed.
    pub(super) fn with_called(
        &mut self,
        mut found: Vec<GpuBody>,
        beside: Option<usize>,
    ) -> (Vec<GpuBody>, HashMap<usize, Vec<GpuBody>>) {
        let scoped = self.scoped;
        found.sort_unstable_by_key(|body| (body.node, body.line));
        found.dedup();
        let mut seen: HashSet<GpuBody> = found.iter().copied().collect();
        let mut calls: HashMap<usize, Vec<GpuBody>> = HashMap::new();
        let (mut looked_at, mut next) = (0, 0);
        while let Some(&GpuBody { node, line }) = found.get(next) {
            next += 1;
            let calls = calls.entry(node).or_insert_with(|| {
                looked_at += scoped.ends[node] - node;
                self.called_from(node)
            });
            for callee in calls.iter() {
                let reached = GpuBody {
                    line: line.or(callee.line),
                    ..*callee
                };
                if Some(reached.node) != beside && seen.insert(reached) {
                    found.push(reached);
                }
            }
            if looked_at > MOST_LOOKED_AT || found.len() > MOST_REACHED {
                self.unstated.get_or_insert(MANY_FINDINGS);
                break;
            }
        }
        if found.len().saturating_mul(scoped.roles.len()) > MOST_LOOKED_AT {
            self.unstated.get_or_insert(MANY_FINDINGS);
            found.clear();
        }
        (found, calls)
    }

    /// The body of what the call or the bare name at `of` leads to, reached at this node; where several instances may
    /// be meant, no rule says which one it is.
    fn leads_to(
        &mut self,
        of: usize,
        node: usize,
        by_texel: Option<bool>,
        found: &mut Vec<GpuBody>,
    ) {
        let Some(forms) = self.ways.one(self.scoped, of, by_texel) else {
            return self.leave_open_at(of, SIGNATURES);
        };
        let line = Some(self.line(node));
        found.extend(forms.into_iter().map(|node| GpuBody { node, line }));
    }

    /// The bodies that what stands here calls, each with the line of the call, also those of the methods.
    pub(super) fn called_from(&mut self, node: usize) -> Vec<GpuBody> {
        let scoped = self.scoped;
        let mut found = scoped.called_from(self.tree, node);
        if scoped.defops.iter().all(|defop| !defop.free) {
            return found;
        }
        let is_a_method = |defop: usize| scoped.defops[defop].method.is_some();
        for id in node..scoped.ends[node] {
            match scoped.roles[id] {
                Role::Call { defop, .. } | Role::Bare { defop, .. } if is_a_method(defop) => {
                    self.leads_to(id, id, None, &mut found);
                }
                Role::Name(used) | Role::Apply(used) => {
                    let of = scoped.behind_a_use(used);
                    if let Role::Bare { defop, .. } = scoped.roles[of]
                        && is_a_method(defop)
                    {
                        self.leads_to(of, scoped.uses[used].node, None, &mut found);
                    }
                }
                _ if scoped.mixes(self.tree, id) => self.leads_to(id, id, None, &mut found),
                _ => {}
            }
        }
        found
    }

    /// For each node whether it computes when these places do: they and the bodies that something in them calls, also
    /// through others, and those of the methods for each type that the calls there give. Call by call, since a name whose
    /// type no call has said yet may lead to each.
    pub(super) fn reached(&self, places: Vec<usize>) -> Vec<bool> {
        let (tree, scoped) = (self.tree, self.scoped);
        if self.ways.places().next().is_none() {
            return scoped.inside(&scoped.reached(tree, places));
        }
        let mut inside = scoped.inside(&places);
        let mut seen: HashSet<usize> = places.iter().copied().collect();
        let mut new = places;
        while !new.is_empty() {
            let called = new
                .iter()
                .flat_map(|&place| scoped.called_from(tree, place));
            let mut next: Vec<usize> = called.map(|body| body.node).collect();
            for node in self.ways.places().filter(|&node| inside[node]) {
                next.extend(self.ways.leads_within(scoped, node, &inside));
            }
            next.retain(|&place| seen.insert(place));
            for &place in &next {
                inside[place..scoped.ends[place]].fill(true);
            }
            new = next;
        }
        inside
    }

    /// Those of the bodies that a call reaches which lie in a circle of calls: no `fn`, as which nothing calls itself.
    fn recursive(&self, bodies: &[GpuBody], calls: &HashMap<usize, Vec<GpuBody>>) -> Vec<GpuBody> {
        let mut known: HashMap<usize, bool> = HashMap::new();
        let mut comes_back = |of: usize| {
            *known.entry(of).or_insert_with(|| {
                let (mut todo, mut seen) = (vec![of], HashSet::new());
                while let Some(node) = todo.pop() {
                    let callees = calls.get(&node).into_iter().flatten();
                    todo.extend(callees.map(|of| of.node).filter(|&of| seen.insert(of)));
                }
                seen.contains(&of)
            })
        };
        let mut found = bodies.to_vec();
        found.retain(|body| {
            let is_a_fn = matches!(self.scoped.roles[body.node], Role::Fn { .. });
            body.line.is_some() && !is_a_fn && comes_back(body.node)
        });
        found
    }

    /// The lines at which a GPU body has at this place a type of which this holds: that at the node, or one that the
    /// calls of the operator around it give for its type variables (GPU-80). The place is the node itself, or a call
    /// of the function that it names.
    pub(super) fn lines_where(
        &mut self,
        of: Type,
        node: usize,
        place: usize,
        holds: &dyn Fn(&mut Self, Type) -> bool,
    ) -> BTreeSet<u32> {
        let mut lines = match holds(self, of) {
            true => self.lines_on_the_gpu(&[place]),
            false => BTreeSet::new(),
        };
        lines.extend(self.lines_by_the_calls(of, node, place, holds));
        lines
    }

    /// Of these the ones of the types that the calls give.
    pub(super) fn lines_by_the_calls(
        &mut self,
        of: Type,
        node: usize,
        place: usize,
        holds: &dyn Fn(&mut Self, Type) -> bool,
    ) -> BTreeSet<u32> {
        let lines = BTreeSet::new();
        let Some(defop) = self.scoped.defop_around(node) else {
            return lines;
        };
        let there = self.at_calls(of, node);
        if !there.into_iter().any(|(of, _)| holds(self, of)) {
            return lines;
        }
        let beside = self.scoped.defops[defop].node;
        if !self.places.beside.contains_key(&beside) {
            let written = std::mem::take(&mut self.places.written);
            let (bodies, _) = self.gpu_bodies(&written, Some(beside));
            self.places.written = written;
            self.places.beside.insert(beside, bodies);
        }
        self.lines_in(&self.places.beside[&beside], &[place])
    }

    /// The type of this value where one of the CPU stands: of a value on the GPU that of its texel, and there the
    /// two have met (GPU-79, GPU-82).
    pub(super) fn one_texel(&mut self, of: Type, node: usize) -> Type {
        match self.types.shape(of) {
            Shape::Raster(Dimensions::Zero) => {
                self.sides.push(Side::new(node, MISFIT));
                self.types.args(of)[0]
            }
            _ => of,
        }
    }

    /// Where a value on the GPU met one of the CPU on the top level, that is a finding of the place (GPU-82); at
    /// what an operator gives, one of each call there (GPU-81).
    pub(super) fn two_types(&mut self) {
        let scoped = self.scoped;
        let ends: HashMap<usize, usize> = scoped
            .defops
            .iter()
            .filter(|defop| !defop.free)
            .filter_map(|defop| Some((*defop.body.last()?, defop.node)))
            .collect();
        for Side { node, code, used } in std::mem::take(&mut self.sides) {
            let Some(mut runs) = self.places.runs.take() else {
                return;
            };
            let given = ends.get(&node).filter(|_| code == MISFIT);
            let is_a_function = self.types.is_function(self.typ(node));
            let places = match given {
                Some(&defop) => runs.places_of(defop),
                None if is_a_function => runs.goes_to(node),
                None => vec![node],
            };
            let on_top = places.into_iter().filter(|&place| runs.is_on_top(place));
            let on_top: Vec<usize> = on_top.collect();
            let uses = match self.types.is_function(self.typ(used)) {
                true => runs.goes_to(used),
                false => vec![used],
            };
            let is_used_on_top = uses.iter().any(|&at| runs.is_on_top(at));
            let is_large = runs.is_large();
            self.places.runs = Some(runs);
            if is_large {
                self.unstated.get_or_insert(LARGE);
                return;
            }
            if given.is_some() {
                for call in on_top {
                    self.report(MISFIT, self.line(call));
                }
            } else if !is_used_on_top && !on_top.is_empty() && self.is_on_the_gpu_at(&uses) {
                // The use fits there (GPU-79), and the model does not know in time that it stands there (#1016).
                self.unstated.get_or_insert(FAULT);
            } else if !on_top.is_empty() {
                let (line, code) = match code {
                    "E-TYP-10" => (self.line(node), code),
                    _ => self.blamed(node, code),
                };
                self.report(code, line);
            } else if is_used_on_top {
                // The use is wrong (GPU-82), but the model asks only where the place is that fixed its type (#1016).
                self.unstated.get_or_insert(FAULT);
            } else if scoped.is_one_followed_by_the_model() && scoped.defop_around(node).is_some() {
                // The model may find a way there through a name with two definitions (TYPE-33).
                self.unstated.get_or_insert(FAULT);
            }
        }
    }

    /// The calls of the function that this value is.
    pub(super) fn calls_of_the_value(&mut self, node: usize) -> Vec<usize> {
        let Some(mut runs) = self.places.runs.take() else {
            return Vec::new();
        };
        let calls = runs.calls_of(node);
        if runs.is_large() {
            self.unstated.get_or_insert(LARGE);
        }
        self.places.runs = Some(runs);
        calls
    }

    /// The lines in which something at these nodes, in reading order, is found that no GPU body does:
    /// its own in a GPU body, or that of the call there which reaches it (GPU-23, GPU-25).
    pub(super) fn lines_on_the_gpu(&self, nodes: &[usize]) -> BTreeSet<u32> {
        self.lines_in(&self.places.bodies, nodes)
    }

    /// Whether one of these nodes stands in a GPU body, or is reached by one.
    fn is_on_the_gpu_at(&self, nodes: &[usize]) -> bool {
        nodes
            .iter()
            .any(|&node| !self.lines_on_the_gpu(&[node]).is_empty())
    }

    /// The same for these bodies.
    pub(super) fn lines_in(&self, bodies: &[GpuBody], nodes: &[usize]) -> BTreeSet<u32> {
        let mut lines = BTreeSet::new();
        for body in bodies {
            let first = nodes.partition_point(|&id| id < body.node);
            let after = nodes.partition_point(|&id| id < self.scoped.ends[body.node]);
            let inside = &nodes[first..after];
            match body.line {
                Some(line) if !inside.is_empty() => _ = lines.insert(line),
                Some(_) => {}
                None => lines.extend(inside.iter().map(|&id| self.line(id))),
            }
        }
        lines
    }

    /// The same for names, where a body reads one that is bound outside of it.
    pub(super) fn lines_of_what_is_captured(&self, names: &[usize]) -> BTreeSet<u32> {
        let mut lines = BTreeSet::new();
        for body in &self.places.bodies {
            let inside = body.node..self.scoped.ends[body.node];
            let captured = names.iter().filter(|id| inside.contains(id));
            let captured = captured.filter(|&&id| match self.scoped.roles[id] {
                Role::Name(used) => {
                    let binding = self.scoped.uses[used].binding;
                    !inside.contains(&self.scoped.bindings[binding].name)
                }
                _ => false,
            });
            lines.extend(captured.map(|&id| body.line.unwrap_or(self.line(id))));
        }
        lines
    }
}
