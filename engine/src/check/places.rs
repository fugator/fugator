//! Which bodies compute on the GPU, once the types are known (GPU-05, GPU-25), and what computes on the top
//! level, outside of them (GPU-07, GPU-80). There a value on the GPU and one of the CPU have two types, and
//! where both have met, that is a finding (GPU-81, GPU-82); in a GPU body they have one (GPU-79).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use super::elements::Computed;
use super::types::{Place, Shape, Type, UNIT};
use super::{Checker, MISFIT};
use crate::calls::{LARGE, Runs};
use crate::part::{FAULT, LIBRARY};
use crate::scope::{self, Common, Dimensions, GpuBody, Kinds, MANY_FINDINGS, Role, Scoped};

/// The box of the model where only the type at a call says which instance computes there (`59-interfaces`).
const SIGNATURES: &str = "signatures";

/// How many nodes the engine looks at in what the GPU bodies reach: bodies can lie in one another and be reached from many
/// lines.
const MOST_LOOKED_AT: usize = 1 << 22;

/// Which bodies compute on the GPU: by the text, and because a call lifts what it calls.
#[derive(Default)]
pub(super) struct Written {
    /// The bodies that the text writes (GPU-05).
    pub(super) bodies: Vec<usize>,
    /// The calls that are lifted over a raster.
    pub(super) lifted: Vec<usize>,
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
    /// What computes on the GPU: the values of the functions that come to the GPU bodies, whoever gives them, and what their
    /// calls reach. Each once for its line.
    pub(super) bodies: Vec<GpuBody>,
    /// The same, each once also for the types that the type variables stand for in it.
    computed: Rc<[Computed]>,
    pub(super) written: Written,
    /// For each node whether it lies in a GPU body itself.
    there: Vec<bool>,
    /// The places at which a call gets something that it may compute there ([`super::unchosen`]).
    undecided: Rc<HashSet<usize>>,
    runs: Option<Runs<'t, 'a>>,
}

impl Places<'_, '_> {
    /// Whether nothing in the program computes on the GPU.
    pub(super) fn is_all_on_the_cpu(&self) -> bool {
        self.bodies.is_empty() && self.written.bodies.is_empty() && self.written.lifted.is_empty()
    }

    pub(super) fn is_there(&self, node: usize) -> bool {
        self.there.get(node) == Some(&true)
    }

    /// Whether a hole may make a GPU body of the function that stands here (FIND-17).
    pub(super) fn may_compute_there(&self, function: usize) -> bool {
        self.undecided.contains(&function)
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
        if self.sides.is_empty() && !self.has_a_gpu {
            return;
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
        let computed = self.on_the_gpu_there(&written);
        let mut seen = HashSet::new();
        let bodies = computed.iter().map(|of| of.body);
        let bodies: Vec<GpuBody> = bodies.filter(|&body| seen.insert(body)).collect();
        let own = bodies.iter().filter(|body| body.line.is_none());
        let own: Vec<usize> = own.map(|body| body.node).collect();
        let lifted = written.lifted.iter().copied().collect();
        let inside = scoped.inside(&written.bodies);
        let undecided = Rc::new(self.places_that_may_compute_there(&inside));
        self.places = Places {
            bodies,
            computed,
            written,
            there: scoped.inside(&own),
            undecided: Rc::clone(&undecided),
            runs: match Runs::new(
                self.tree,
                scoped,
                self.meant.clone(),
                self.ways.clone(),
                lifted,
                inside,
                undecided,
            ) {
                Ok(runs) => Some(runs),
                Err(reason) => {
                    self.unstated.get_or_insert(reason);
                    None
                }
            },
        };
    }

    /// What computes on the GPU: the bodies that the text writes, those of an operator or of a method that a call lifts, and
    /// those of an instance of `Lerp` with which the library mixes texel by texel (GPU-05, FADE-52), and what their calls
    /// reach.
    fn on_the_gpu_there(&mut self, written: &Written) -> Rc<[Computed]> {
        let found = self.per_element(&written.bodies, true);
        if found.len().saturating_mul(self.scoped.roles.len()) > MOST_LOOKED_AT {
            self.unstated.get_or_insert(MANY_FINDINGS);
            return Rc::default();
        }
        found.into()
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

    /// The lines at which a call in a GPU body reaches an operator or a method that calls itself, also through others; no
    /// `fn`, as which nothing calls itself (GPU-37).
    pub(super) fn lines_of_what_calls_itself(&mut self) -> BTreeSet<u32> {
        let scoped = self.scoped;
        let mut calls: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut known: HashMap<usize, bool> = HashMap::new();
        let mut lines = BTreeSet::new();
        for GpuBody { node, line } in self.places.bodies.clone() {
            let around = self.tree.parent(node).map(|form| &scoped.roles[form]);
            let Some(line) = line.filter(|_| !matches!(around, Some(Role::Fn { .. }))) else {
                continue;
            };
            let comes_back = *known.entry(node).or_insert_with(|| {
                let (mut todo, mut seen) = (vec![node], HashSet::new());
                while let Some(at) = todo.pop() {
                    let called = calls.entry(at).or_insert_with(|| {
                        let called = self.called_from(at).into_iter();
                        called.map(|body| body.node).collect()
                    });
                    todo.extend(called.iter().copied().filter(|&form| seen.insert(form)));
                }
                let mut reached = seen.into_iter();
                reached.any(|form| (form..scoped.ends[form]).contains(&node))
            });
            if comes_back {
                lines.insert(line);
            }
        }
        lines
    }

    /// The lines at which a GPU body has at this node a type of which this holds: the type there, with what the call that the
    /// body computes gives for its type variables (GPU-80).
    pub(super) fn lines_where(
        &mut self,
        of: Type,
        node: usize,
        holds: &dyn Fn(&mut Self, Type) -> bool,
    ) -> BTreeSet<u32> {
        if !self.types.has_variable(of) {
            return match holds(self, of) {
                true => self.lines_on_the_gpu(&[node]),
                false => BTreeSet::new(),
            };
        }
        let mut lines = BTreeSet::new();
        for Computed { body, types } in self.places.computed.clone().iter() {
            let line = body.line.unwrap_or(self.line(node));
            if self.is_in(node, body.node) && !lines.contains(&line) {
                let there = self.types.substituted(of, types);
                if holds(self, there) {
                    lines.insert(line);
                }
            }
        }
        lines
    }

    /// The lines at which a GPU body calls an operator whose `:where` asks a type of which this holds for an interface, or for
    /// this one: what the operator is called with there, whoever gives it (FN-05).
    pub(super) fn lines_where_asked(
        &mut self,
        interface: Option<Common>,
        holds: &dyn Fn(&mut Self, Type) -> bool,
    ) -> BTreeSet<u32> {
        let scoped = self.scoped;
        let mut lines = BTreeSet::new();
        for Computed { body, types } in self.places.computed.clone().iter() {
            let form = self.tree.parent(body.node).map(|form| &scoped.roles[form]);
            let (Some(Role::Defop(defop)), Some(line)) = (form, body.line) else {
                continue;
            };
            for variable in scoped.defops[*defop].variables.clone() {
                let needs = scoped.variables[variable].needs.iter();
                let needs = needs.filter_map(|&of| scoped.interfaces[of].common);
                let mut needs = needs.filter(|&of| of != Common::Lerp);
                let is_asked = needs.any(|of| interface.is_none_or(|wanted| wanted == of));
                if let Some(&there) = types.get(&variable)
                    && is_asked
                    && holds(self, there)
                {
                    lines.insert(line);
                }
            }
        }
        lines
    }

    /// Whether this node stands in this body.
    pub(super) fn is_in(&self, node: usize, body: usize) -> bool {
        (body..self.scoped.ends[body]).contains(&node)
    }

    /// Whether what stands here, which binds a name or holds a state, belongs to this body: it stands in it, or it is the form
    /// whose body it is, for its parameters.
    pub(super) fn belongs_to(&self, form: usize, body: usize) -> bool {
        self.is_in(form, body) || self.tree.parent(body) == Some(form)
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
            let of_all = places.len();
            let on_top = places.into_iter().filter(|&place| runs.is_on_top(place));
            let on_top: Vec<usize> = on_top.collect();
            let is_all_on_top = on_top.len() == of_all;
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
            if code == LIBRARY {
                // Only the library knows what holds there in a GPU body; on the top level it is wrong all the same.
                if !is_all_on_top {
                    self.leave_open_at(node, LIBRARY);
                }
            } else if given.is_some() {
                for call in on_top {
                    self.report(MISFIT, self.line(call));
                }
            } else if !is_used_on_top && !on_top.is_empty() && self.is_on_the_gpu_at(&uses) {
                // The use fits there (GPU-79), and the model does not know in time that it stands there (#1332).
                self.unstated.get_or_insert(FAULT);
            } else if !on_top.is_empty() {
                let (line, code) = match code {
                    "E-TYP-10" => (self.line(node), code),
                    _ => self.blamed(node, code),
                };
                self.report(code, line);
            } else if is_used_on_top {
                // The use is wrong (GPU-82), but the model asks only where the place is that fixed its type (#1332).
                self.unstated.get_or_insert(FAULT);
            }
        }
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
                    let binding = &self.scoped.bindings[self.scoped.uses[used].binding];
                    !self.belongs_to(binding.form(), body.node)
                }
                _ => false,
            });
            lines.extend(captured.map(|&id| body.line.unwrap_or(self.line(id))));
        }
        lines
    }
}
