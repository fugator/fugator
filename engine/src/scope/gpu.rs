//! What computes on the GPU (`66-gpu`): the bodies there with those that their calls reach (GPU-05, GPU-25),
//! and what is wrong in one, or with a value of the GPU outside of them, as far as the text shows it: that
//! needs no types. What needs them, the checker finds (`check/gpu.rs`). What the text shows of a value on the
//! GPU says [`super::shown`].

use std::collections::{BTreeSet, HashMap, HashSet};

use super::raster::SIGNATURES;
use super::shown::{Dimensions, arguments};
use super::{Kinds, MANY_FINDINGS, Role, Scoped, Target, Walk};
use crate::collection::Operation;
use crate::leaf::{self, Kind};
use crate::module;
use crate::part::{self, FAULT};
use crate::read::Tree;
use crate::reading::Filter;

/// How many nodes the engine looks at to find what the GPU bodies reach: bodies can lie in one another and be
/// reached from many lines.
const MOST_LOOKED_AT: usize = 1 << 22;

/// How many bodies, each from each line, the GPU bodies may reach before the engine stops.
const MOST_REACHED: usize = 10_000;

/// The heads of the forms with a condition, or with a value that says which branch computes (GPU-30).
const CONDITIONS: [&str; 5] = ["if", "when", "every-when", "reset-when", "match"];

/// A body that computes on the GPU, or one that such a body reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct GpuBody {
    /// The `fn` or the `defop`, or an expression in the body of a `for-each`.
    pub(crate) node: usize,
    /// The line of the call in the GPU body through which it is reached: there stands what is
    /// wrong in it (GPU-23, GPU-25). None for the GPU body itself.
    pub(crate) line: Option<u32>,
}

impl Walk<'_, '_> {
    /// The bodies that compute on the GPU, and those their calls reach (GPU-05, GPU-25).
    pub(super) fn gpu_bodies(&mut self) {
        let mut found: Vec<GpuBody> = Vec::new();
        let mut places = HashSet::new();
        for (id, role) in self.out.roles.iter().enumerate() {
            match role {
                Role::Generate { delegate, .. } => {
                    let node = self.out.behind_names(*delegate);
                    found.push(GpuBody { node, line: None });
                    places.insert(*delegate);
                    self.out.delegates.insert(node);
                }
                Role::ForEach { pairs, body, .. } if self.out.is_a_gpu_pool(pairs[0].1) => {
                    found.extend(body.iter().map(|&node| GpuBody { node, line: None }));
                    places.extend(body);
                }
                // A call that gets a value on the GPU lifts the operator (RASTER-31).
                Role::Call { defop, .. } if self.lifts(id, *defop) => {
                    let node = self.out.defops[*defop].node;
                    let line = Some(self.line(id));
                    found.push(GpuBody { node, line });
                    places.insert(id);
                }
                _ => {}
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
                looked_at += self.out.ends[node] - node;
                self.called_from(node)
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
        self.out.gpu_bodies = found;
        self.out.goes_to_the_gpu = places;
    }

    /// Whether this call computes the operator for each texel: one of its arguments shows a value on the GPU,
    /// and it has no parameter that takes a raster (RASTER-31).
    fn lifts(&self, call: usize, defop: usize) -> bool {
        let mut args = arguments(self.tree, call).iter();
        self.out.defops[defop].method.is_none()
            && args.any(|&arg| self.out.shown_on_the_gpu(arg).is_some())
            && !self.takes_a_raster(self.out.defops[defop].node)
    }

    /// Whether the type of a parameter of a `defop` is written as that of a raster.
    fn takes_a_raster(&self, defop: usize) -> bool {
        let mut parts = self.tree.children(defop).iter();
        let params = parts.find_map(|&part| self.tree.square(part));
        params.into_iter().flatten().any(|&param| {
            let of = self.call_of(param).and_then(|parts| parts.get(1));
            of.is_some_and(|&of| matches!(self.tree.head(of), Some("Texture" | "Volume")))
        })
    }

    /// The bodies that what stands here calls, each with the line of the call: a `defop`, and a function that a
    /// name here stands for, which is a `fn` or the bare name of a `defop` (FN-05).
    fn called_from(&self, node: usize) -> Vec<GpuBody> {
        let mut found = Vec::new();
        let mut reaches = |defop: usize, line| {
            let of = &self.out.defops[defop];
            // Which method it is, only the types say.
            if of.method.is_none() {
                found.push(GpuBody {
                    node: of.node,
                    line,
                });
            }
        };
        let mut functions = Vec::new();
        for id in node..self.out.ends[node] {
            let line = Some(self.line(id));
            match self.out.roles[id] {
                Role::Call { defop, .. } | Role::Bare { defop, .. } => reaches(defop, line),
                Role::Name(used) | Role::Apply(used) => {
                    let line = Some(self.line(self.out.uses[used].node));
                    let of = self.out.behind_a_use(used);
                    match self.out.roles[of] {
                        Role::Fn { .. } => functions.push(GpuBody { node: of, line }),
                        Role::Bare { defop, .. } => reaches(defop, line),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        found.extend(functions);
        found
    }

    /// These places, and the bodies that something in them calls, also through others.
    pub(super) fn reached(&self, places: Vec<usize>) -> Vec<usize> {
        let mut found = places;
        let mut seen: HashSet<usize> = found.iter().copied().collect();
        let mut next = 0;
        while let Some(&place) = found.get(next) {
            next += 1;
            let callees = self.called_from(place).into_iter().map(|body| body.node);
            found.extend(callees.filter(|&callee| seen.insert(callee)));
        }
        found
    }

    /// The head of a call that the checker reads as a form of the language, where it is written as one.
    fn form_at(&self, node: usize) -> Option<&str> {
        let is_none = matches!(
            self.out.roles[node],
            Role::Other
                | Role::Apart(_)
                | Role::Hole { .. }
                | Role::Apply(_)
                | Role::Call { .. }
                | Role::Record { .. }
                | Role::Case { .. }
                | Role::Defop(_)
        );
        self.tree.head(node).filter(|_| !is_none)
    }

    /// What the text shows to be wrong on the GPU, or with a value of it.
    pub(super) fn findings_on_the_gpu(&mut self) {
        let nodes = self.out.roles.len();
        if self.out.gpu_bodies.len().saturating_mul(nodes) > MOST_LOOKED_AT {
            return self.unstated(MANY_FINDINGS);
        }
        if !self.out.gpu_bodies.is_empty() && self.a_bracket_reads_as_a_form() {
            self.unstated(FAULT);
        }
        self.forms_on_the_gpu();
        self.counts_on_the_gpu();
        self.conditions_on_the_gpu();
        self.state_in_the_lifted();
        self.readings_with_a_filter();
        self.loops_over_rasters();
        self.readbacks();
        self.rasters_of_elements();
    }

    /// Whether a word of Fuga stands at the head of a branch, or of a bracket in its pattern, or of a parameter.
    /// The model takes these brackets for calls, and finds in a GPU body what such a call must not do there
    /// (GPU-29, GPU-36), although nothing calls it.
    fn a_bracket_reads_as_a_form(&self) -> bool {
        let is_form = |node: usize| {
            let head = self.tree.head(node);
            head.is_some_and(|word| word.starts_with(char::is_lowercase) && module::is_given(word))
        };
        let mut roles = self.out.roles.iter().enumerate();
        roles.any(|(id, role)| match role {
            Role::Branch { pattern, .. } => {
                is_form(id) || (*pattern..self.out.ends[*pattern]).any(is_form)
            }
            Role::Param => self.tree.parent(id).is_some_and(is_form),
            _ => false,
        })
    }

    /// What no GPU body does, by its form alone: nothing fails in it (GPU-18), it makes no collection (GPU-29),
    /// sends nothing for each element (GPU-36), calls nothing that calls itself (GPU-37), and the text gives
    /// each of its loops a number of steps or a `:max` (GPU-43).
    fn forms_on_the_gpu(&mut self) {
        // Of these forms the engine has none, so they are like holes.
        let fails = |id: usize, _: &Role| {
            let head = self
                .tree
                .head(id)
                .filter(|_| matches!(self.out.roles[id], Role::Apart(_)));
            head.is_some_and(|head| {
                matches!(head, "raise" | "catch" | "try") || head.ends_with('!')
            })
        };
        let recursive = |_: usize, role: &Role| match role {
            Role::Defop(defop) => {
                let of = &self.out.defops[*defop];
                of.circle.is_some() && of.method.is_none() && !of.free
            }
            _ => false,
        };
        let sends = |id: usize, _: &Role| matches!(self.form_at(id), Some("send" | "emit"));
        let endless = |id: usize, _: &Role| self.is_an_endless_loop(id);
        let found: [(&str, Vec<u32>); 5] = [
            ("E-GPU-05", self.lines_of(fails)),
            (
                "E-GPU-04",
                self.lines_of(|_, role| makes_a_collection(role)),
            ),
            ("E-GPU-12", self.lines_of(sends)),
            ("E-GPU-06", self.lines_of(recursive)),
            ("E-SCHLEIFE-02", self.lines_of(endless)),
        ];
        for (code, lines) in found {
            self.found_in_each(code, &lines);
        }
    }

    /// The lines in which such nodes are found in a GPU body.
    fn lines_of(&self, wanted: impl Fn(usize, &Role) -> bool) -> Vec<u32> {
        let roles = self.out.roles.iter().enumerate();
        let nodes = roles
            .filter(|&(id, role)| wanted(id, role))
            .map(|(id, _)| id);
        let nodes: Vec<usize> = nodes.collect();
        self.out
            .lines_on_the_gpu(self.tree, &nodes)
            .into_iter()
            .collect()
    }

    /// GPU-27: how often something is done on the top level, or whether it ends, by a value on the GPU,
    /// where the text shows one.
    fn counts_on_the_gpu(&mut self) {
        let is_on_the_gpu = |&k: &usize| self.out.shows_a_value_of_the_gpu(k);
        let mut each = Vec::new();
        for (id, role) in self.out.roles.iter().enumerate() {
            let Role::Operation { of, args, options } = role else {
                continue;
            };
            let count = of.count().and_then(|k| args.get(k));
            let ends = match (of, &args[..]) {
                (Operation::IterateUntil, &[_, _, ends]) => match &self.out.roles[ends] {
                    Role::Fn { body, .. } => body.last(),
                    _ => None,
                },
                _ => None,
            };
            let most = self.most(options);
            let mut counts = count.into_iter().chain(ends).chain(most);
            if counts.any(is_on_the_gpu) && self.out.is_on_top(id) {
                each.push(id);
            }
        }
        self.found_at_each("E-GPU-02", &each);
    }

    /// The value after `:max`.
    fn most<'o>(&self, options: &'o [(usize, usize)]) -> Option<&'o usize> {
        let most = options
            .iter()
            .find(|&&(word, _)| self.leaf(word) == Some(":max"));
        most.map(|(_, value)| value)
    }

    /// GPU-30: a raster as the condition of a form, or a value on the GPU as that of one on the top level.
    fn conditions_on_the_gpu(&mut self) {
        let is_wrong = |id: usize| {
            let is_one = self
                .form_at(id)
                .is_some_and(|head| CONDITIONS.contains(&head));
            let condition = self.tree.children(id).get(1).filter(|_| is_one);
            match condition.and_then(|&k| self.out.shown_on_the_gpu(k)) {
                Some(Dimensions::Zero) => self.out.is_on_top(id),
                shown => shown.is_some(),
            }
        };
        let each: Vec<usize> = (0..self.out.roles.len())
            .filter(|&id| is_wrong(id))
            .collect();
        self.found_at_each("E-LIFT-01", &each);
    }

    /// GPU-31: an operator with state is not lifted, whether the state arises in it or in one it calls or names.
    /// What it does with a value of the GPU without a dimension, the model does not say.
    fn state_in_the_lifted(&mut self) {
        let has_state = self.out.reaching(|_, role| {
            let is_one = matches!(
                role,
                Role::Prev { .. } | Role::EveryWhen { .. } | Role::Entered { .. }
            );
            is_one || role.cells() > 0
        });
        let (mut each, mut is_open) = (Vec::new(), false);
        for (id, role) in self.out.roles.iter().enumerate() {
            let Role::Call { defop, .. } = *role else {
                continue;
            };
            if !has_state[defop] || self.out.defops[defop].method.is_some() {
                continue;
            }
            let args = arguments(self.tree, id).iter();
            match args.filter_map(|&arg| self.out.shown_on_the_gpu(arg)).max() {
                Some(Dimensions::Zero) => is_open = true,
                Some(_) => each.push(id),
                None => {}
            }
        }
        if is_open {
            self.open(SIGNATURES);
        }
        self.found_at_each("E-LIFT-02", &each);
    }

    /// GPU-40: a `sample` with a filter over texels that are no `Float`.
    fn readings_with_a_filter(&mut self) {
        let is_wrong = |role: &Role| match role {
            Role::Texel { raster, how, .. } => {
                let texel = self.out.shown_to_a_reading(*raster);
                how.filter == Filter::Linear && texel.is_some_and(|of| of != super::Texel::Float)
            }
            _ => false,
        };
        let each = self.out.all(is_wrong);
        self.found_at_each("E-GPU-14", &each);
    }

    /// GPU-46: a loop on the top level that starts with a raster, where the text gives no number for
    /// how often it computes.
    fn loops_over_rasters(&mut self) {
        let is_wrong = |id: usize| {
            let Role::Operation { of, args, .. } = &self.out.roles[id] else {
                return false;
            };
            let is_a_loop = !of.delegates().is_empty() && *of != Operation::Fold;
            let start = args.first().filter(|_| is_a_loop);
            start.is_some_and(|&start| self.out.shown_raster(start).is_some())
                && self.is_an_endless_loop(id)
                && self.out.is_on_top(id)
        };
        let each: Vec<usize> = (0..self.out.roles.len())
            .filter(|&id| is_wrong(id))
            .collect();
        self.found_at_each("E-SCHLEIFE-02", &each);
    }

    /// Whether something is done here as often as a value says, or until one holds, and the text gives
    /// neither that number nor a `:max` as a number. That it is an `Int`, the types say (GPU-69).
    fn is_an_endless_loop(&self, id: usize) -> bool {
        let Role::Operation { of, args, options } = &self.out.roles[id] else {
            return false;
        };
        if of.count().is_none() && *of != Operation::IterateUntil {
            return false;
        }
        let steps = of.count().and_then(|k| args.get(k));
        let mut bounds = steps.into_iter().chain(self.most(options));
        !bounds.any(|&k| {
            self.leaf(k)
                .is_some_and(|text| leaf::kind(text) == Kind::Number)
        })
    }

    /// What a `readback` is and costs: it has a start value and stands outside every GPU body (GPU-49), and the
    /// number after its `:delay` stands in the text (GPU-56). What the text shows of what it reads: a texture and
    /// a pool cost a hint (GPU-60, GPU-72), and a volume does not come back (GPU-73). What comes of a texture is
    /// of a type of the library (GPU-51), and `:scale` reads nothing else (RASTER-80).
    fn readbacks(&mut self) {
        let is_one = |role: &Role| matches!(role, Role::Prev { delay: Some(_), .. });
        for id in self.out.all(is_one) {
            let Role::Prev {
                target,
                start,
                delay,
            } = self.out.roles[id]
            else {
                unreachable!("a readback")
            };
            let line = self.line(id);
            let mut wrong = self.out.lines_on_the_gpu(self.tree, &[id]);
            if start.is_none() {
                wrong.insert(line);
            }
            let mut wrong: Vec<u32> = wrong.into_iter().collect();
            wrong.extend((delay == Some(0)).then_some(line));
            self.found_in_each("E-GPU-13", &wrong);
            let read = match target {
                Target::Name(used) => self.out.uses[used].node,
                Target::Expression(k) | Target::Unsaid(k) => k,
            };
            let shown = self.out.shown_on_the_gpu(read);
            let is_a_pool = self.out.shows_a_gpu_pool(read);
            match shown {
                Some(Dimensions::Two) => {
                    self.found("W-HINWEIS-11", line);
                    self.open(part::LIBRARY);
                }
                Some(Dimensions::Three) => self.found("E-GPU-18", line),
                _ if is_a_pool => self.found("W-HINWEIS-11", line),
                _ => {}
            }
            let is_no_texture = is_a_pool || shown.is_some_and(|of| of != Dimensions::Two);
            if is_no_texture && self.out.scales.contains_key(&id) {
                self.open(SIGNATURES);
            }
        }
    }

    /// GPU-68: a raster that the body of a `for-each` makes for each element, at every call that gives one.
    fn rasters_of_elements(&mut self) {
        let mut inside = vec![false; self.out.roles.len()];
        for role in &self.out.roles {
            if let Role::ForEach { pairs, body, .. } = role
                && !pairs.iter().any(|&(_, k)| self.out.is_a_gpu_pool(k))
            {
                for &k in body.iter() {
                    if !inside[k] {
                        inside[k..self.out.ends[k]].fill(true);
                    }
                }
            }
        }
        let is_one = |&id: &usize| {
            inside[id] && self.tree.head(id).is_some() && self.out.shown_raster(id).is_some()
        };
        let calls = (0..inside.len()).filter(is_one);
        let lines: BTreeSet<u32> = calls.map(|id| self.line(id)).collect();
        for line in lines {
            self.found("W-KOSTEN-01", line);
        }
    }

    /// The same finding at each of these forms, also where two begin in one line.
    pub(super) fn found_at_each(&mut self, code: &str, forms: &[usize]) {
        let lines: Vec<u32> = forms.iter().map(|&id| self.line(id)).collect();
        self.found_in_each(code, &lines);
    }

    /// The same finding in each of these lines, as often as it stands among them.
    fn found_in_each(&mut self, code: &str, each: &[u32]) {
        for &line in each {
            self.found(code, line);
        }
    }
}

/// Whether this makes a collection, and does not only go over one.
pub(crate) fn makes_a_collection(role: &Role) -> bool {
    match role {
        Role::Operation { of, .. }
        | Role::Miscalled {
            gives: super::Given::Of(of),
            ..
        } => matches!(of, Operation::Append | Operation::IterateAll),
        Role::Miscalled { gives, .. } => matches!(gives, super::Given::Pool { .. }),
        _ => matches!(role, Role::List(_) | Role::Empty(_) | Role::Pool { .. }),
    }
}

impl Scoped {
    /// Whether the text shows that the collection here is a pool on the GPU. That of a `for-each` counts as if
    /// its body gave a value.
    pub(crate) fn is_a_gpu_pool(&self, node: usize) -> bool {
        let kinds = self.kinds.get(node);
        kinds.and_then(|kinds| kinds.if_any()) == Some(Kinds::GPU_POOL)
    }

    /// Whether the text shows a value of the GPU here, a pool among them.
    pub(super) fn shows_a_value_of_the_gpu(&self, node: usize) -> bool {
        self.shown_on_the_gpu(node).is_some() || self.shows_a_gpu_pool(node)
    }

    /// Whether the node stands outside every GPU body: on the top level in the sense of the rules on the GPU
    /// (GPU-07).
    pub(crate) fn is_on_top(&self, node: usize) -> bool {
        let mut bodies = self.gpu_bodies.iter().filter(|body| body.line.is_none());
        !bodies.any(|body| (body.node..self.ends[body.node]).contains(&node))
    }

    /// The lines in which something at these nodes, in reading order, is found that no GPU body does:
    /// its own in a GPU body, or that of the call there which reaches it (GPU-23, GPU-25).
    pub(crate) fn lines_on_the_gpu(&self, tree: &Tree<'_>, nodes: &[usize]) -> BTreeSet<u32> {
        let mut lines = BTreeSet::new();
        for body in &self.gpu_bodies {
            let first = nodes.partition_point(|&id| id < body.node);
            let after = nodes.partition_point(|&id| id < self.ends[body.node]);
            let inside = &nodes[first..after];
            match body.line {
                Some(line) if !inside.is_empty() => _ = lines.insert(line),
                Some(_) => {}
                None => lines.extend(inside.iter().map(|&id| tree.nodes()[id].line)),
            }
        }
        lines
    }
}
