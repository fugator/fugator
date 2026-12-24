//! Which bodies compute on the GPU, once the types are known (GPU-05, GPU-25), and what computes on the top
//! level, outside of them (GPU-07, GPU-80). There a value on the GPU and one of the CPU have two types, and
//! where both have met, that is a finding (GPU-81, GPU-82); in a GPU body they have one (GPU-79).

use std::collections::{BTreeSet, HashMap, HashSet};

use super::types::{Shape, Type, UNIT};
use super::{Checker, MISFIT, raster};
use crate::calls::{LARGE, Runs};
use crate::part::FAULT;
use crate::scope::{self, Dimensions, GpuBody, MANY_FINDINGS, Role};

/// How many nodes the engine looks at to find what the GPU bodies reach: bodies can lie in one another and be
/// reached from many lines.
const MOST_LOOKED_AT: usize = 1 << 22;

/// How many bodies, each from each line, the GPU bodies may reach before the engine stops.
const MOST_REACHED: usize = 10_000;

/// Where the parts of a program compute that has values on the GPU.
#[derive(Default)]
pub(super) struct Places<'t, 'a> {
    /// The GPU bodies, and those that their calls reach.
    pub(super) bodies: Vec<GpuBody>,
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

    /// Finds where the parts of the program compute, unless it has nothing on the GPU.
    pub(super) fn find_places(&mut self) {
        if self.sides.is_empty() && !raster::computes_on_the_gpu(self.scoped) {
            return;
        }
        self.find_kinds();
        let scoped = self.scoped;
        let written = scoped.written_bodies(&self.kinds);
        let lifted = self.lifts.iter().copied().filter(|&call| {
            let is_one = matches!(scoped.roles[call], Role::Call { defop, .. }
                if scoped.defops[defop].method.is_none());
            is_one && matches!(self.types.shape(self.typ(call)), Shape::Raster(_))
        });
        let lifted: HashSet<usize> = lifted.collect();
        let bodies = self.gpu_bodies(&written, &lifted);
        let own = bodies.iter().filter(|body| body.line.is_none());
        let own: Vec<usize> = own.map(|body| body.node).collect();
        self.places = Places {
            bodies,
            there: scoped.inside(&own),
            runs: match Runs::new(self.tree, scoped, lifted, scoped.inside(&written)) {
                Ok(runs) => Some(runs),
                Err(reason) => {
                    self.unstated.get_or_insert(reason);
                    None
                }
            },
        };
    }

    /// The bodies that compute on the GPU, and those their calls reach: also the body of an operator that a call
    /// lifts.
    fn gpu_bodies(&mut self, written: &[usize], lifted: &HashSet<usize>) -> Vec<GpuBody> {
        let scoped = self.scoped;
        let mut found: Vec<GpuBody> = Vec::new();
        for &node in written {
            let behind = scoped.behind_names(node);
            let is_a_fn = matches!(scoped.roles[behind], Role::Fn { .. });
            let node = if is_a_fn { behind } else { node };
            found.push(GpuBody { node, line: None });
        }
        for &call in lifted {
            if let Role::Call { defop, .. } = scoped.roles[call] {
                let line = Some(self.line(call));
                let node = scoped.defops[defop].node;
                found.push(GpuBody { node, line });
            }
        }
        found.sort_unstable_by_key(|body| (body.node, body.line));
        found.dedup();
        let mut seen: HashSet<GpuBody> = found.iter().copied().collect();
        let mut calls: HashMap<usize, Vec<GpuBody>> = HashMap::new();
        let (mut looked_at, mut next) = (0, 0);
        while let Some(&GpuBody { node, line }) = found.get(next) {
            next += 1;
            let callees = calls.entry(node).or_insert_with(|| {
                looked_at += scoped.ends[node] - node;
                scoped.called_from(self.tree, node)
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
                self.unstated.get_or_insert(MANY_FINDINGS);
                break;
            }
        }
        if found.len().saturating_mul(scoped.roles.len()) > MOST_LOOKED_AT {
            self.unstated.get_or_insert(MANY_FINDINGS);
            found.clear();
        }
        found
    }

    /// The type of this value where one of the CPU stands: of a value on the GPU that of its texel, and there the
    /// two have met (GPU-79, GPU-82).
    pub(super) fn one_texel(&mut self, of: Type, node: usize) -> Type {
        match self.types.shape(of) {
            Shape::Raster(Dimensions::Zero) => {
                self.sides.push((node, MISFIT));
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
        for (node, code) in std::mem::take(&mut self.sides) {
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
            let is_large = runs.is_large();
            let count = places.len();
            let on_top = places.into_iter().filter(|&place| runs.is_on_top(place));
            let on_top: Vec<usize> = on_top.collect();
            // There it is the hole alone (GPU-79), which fits everything (TYPE-07); the model lacks an instance.
            if on_top.len() < count && self.holes_there.contains(&node) {
                self.unstated.get_or_insert(FAULT);
            }
            self.places.runs = Some(runs);
            if is_large {
                self.unstated.get_or_insert(LARGE);
                return;
            }
            if given.is_some() {
                for call in on_top {
                    self.report(MISFIT, self.line(call));
                }
            } else if !on_top.is_empty() {
                let (line, code) = match code {
                    "E-TYP-10" => (self.line(node), code),
                    _ => self.blamed(node, code),
                };
                self.report(code, line);
            }
        }
    }

    /// The lines in which something at these nodes, in reading order, is found that no GPU body does:
    /// its own in a GPU body, or that of the call there which reaches it (GPU-23, GPU-25).
    pub(super) fn lines_on_the_gpu(&self, nodes: &[usize]) -> BTreeSet<u32> {
        let mut lines = BTreeSet::new();
        for body in &self.places.bodies {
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
