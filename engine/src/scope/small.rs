//! What is small, and what stands from tick to tick (`71-incremental`): INCR-15 to INCR-21, as far
//! as a finding rests on it: whether something stands for each element of a `for-each` (COLL-56).

use std::collections::HashSet;

use super::{Kinds, Role, Walk};
use crate::collection::Operation;
use crate::leaf::{self, Kind};
use crate::read::{Bracket, Item};
use crate::{module, part};

/// The box of the model where only a call knows which function a value names (INCR-18).
const INSTANCES: &str = "small-instances";
/// The box of the model where the work of a form on the GPU may be fixed (INCR-15).
const GPU_WORK: &str = "gpu-work";

/// Where functions are named.
struct Places {
    /// For each `defop` the leaves of its name.
    defops: Vec<Vec<usize>>,
}

impl Walk<'_, '_> {
    /// For each `for-each` with a `:key` whose body has no state, whether something stands in it
    /// for each element.
    pub(super) fn standing(&mut self) -> Vec<bool> {
        let mut defops = vec![Vec::new(); self.out.defops.len()];
        for (id, role) in self.out.roles.iter().enumerate() {
            match role {
                Role::Call { defop, .. } => defops[*defop].push(self.tree.children(id)[0]),
                Role::Bare { defop, .. } => defops[*defop].push(id),
                _ => {}
            }
        }
        let places = Places { defops };
        let mut standing = vec![false; self.out.roles.len()];
        for id in 0..self.out.roles.len() {
            let Role::ForEach {
                key: Some(_), body, ..
            } = &self.out.roles[id]
            else {
                continue;
            };
            if self.out.state_of_elements[id] || self.out.is_incomplete(self.tree, id) {
                continue;
            }
            let stands = self.is_not_small(body).and_then(|more| match more {
                true => self.can_stand(id, &places),
                false => Ok(false),
            });
            standing[id] = stands.unwrap_or_else(|open| {
                self.open(open);
                true
            });
        }
        standing
    }

    /// Whether something computes there that is not small: a list that is written out, what goes over a
    /// collection, and a recursive call (INCR-17, INCR-18). What stands in a `fn` computes where the `fn` is
    /// called (INCR-20).
    fn is_not_small(&self, body: &[usize]) -> Result<bool, &'static str> {
        let ends = &self.out.ends;
        // What is still to be looked at, as ranges of nodes, and the functions looked at.
        let ranges = |nodes: &[usize]| -> Vec<(usize, usize)> {
            nodes.iter().rev().map(|&k| (k, ends[k])).collect()
        };
        let mut todo = ranges(body);
        let mut seen = HashSet::new();
        while let Some((id, end)) = todo.pop() {
            if id == end {
                continue;
            }
            let role = &self.out.roles[id];
            // The pattern of a branch computes nothing (MATCH-02, FADE-22).
            let inside: Option<Vec<usize>> = match role {
                Role::Fn { .. } => Some(Vec::new()),
                Role::Match { value, branches } => Some(
                    [*value]
                        .into_iter()
                        .chain(self.expressions_of(branches))
                        .collect(),
                ),
                Role::Fade {
                    value,
                    time,
                    branches,
                    ..
                } => {
                    let parts = [*value].into_iter().chain(*time);
                    Some(parts.chain(self.expressions_of(branches)).collect())
                }
                _ => None,
            };
            match inside {
                Some(parts) => {
                    todo.push((ends[id], end));
                    todo.extend(ranges(&parts));
                }
                None => todo.push((id + 1, end)),
            }
            let is_over_a_collection = role.is_over_a_collection()
                || matches!(role, Role::Generate { .. } | Role::Count(_))
                || matches!(role, Role::Miscalled { .. })
                    && self.tree.head(id).is_some_and(Self::is_of_collections);
            if is_over_a_collection {
                let Some(computed) = self.fixed_on_the_gpu(id)? else {
                    return Ok(true);
                };
                todo.extend(ranges(&computed));
                continue;
            }
            let function = match role {
                Role::Call { .. } | Role::Apply(_) => self.function_named(id).ok_or(INSTANCES)?,
                // Which function it is that is wrong, nobody says.
                Role::Hole(_) if self.leaf(id).is_none() => return Err(INSTANCES),
                // Whether what nobody knows is small, nobody knows either, also where the checker does not look.
                Role::Apart(_) | Role::Other
                    if self
                        .tree
                        .head(id)
                        .is_some_and(|head| !module::is_given(head)) =>
                {
                    return Err(part::LIBRARY);
                }
                _ => continue,
            };
            let body = match &self.out.roles[function] {
                Role::Fn { body, .. } => body,
                Role::Defop(defop) if self.out.defops[*defop].circle.is_none() => {
                    &self.out.defops[*defop].body
                }
                _ => return Ok(true),
            };
            if seen.insert(function) {
                todo.extend(ranges(body));
            }
        }
        Ok(false)
    }

    /// The expressions of the branches of a `match` or an `xfade`.
    fn expressions_of(&self, branches: &[usize]) -> Vec<usize> {
        let branches = branches.iter();
        branches
            .filter_map(|&branch| match self.out.roles[branch] {
                Role::Branch { expression, .. } => Some(expression),
                _ => None,
            })
            .collect()
    }

    /// What a form computes for each texel or element where its work on the GPU is fixed (INCR-15): it is
    /// small where that is.
    fn fixed_on_the_gpu(&self, id: usize) -> Result<Option<Vec<usize>>, &'static str> {
        let is_in_a_body = || {
            let mut bodies = self.out.gpu_bodies.iter();
            bodies.any(|body| (body.node..self.out.ends[body.node]).contains(&id))
        };
        let is_a_pool = |collection: usize| {
            let kind = self
                .out
                .kinds
                .get(collection)
                .and_then(|kinds| kinds.if_any());
            kind == Some(Kinds::GPU_POOL)
        };
        let is_a_number = |node: usize| {
            let text = self.leaf(node);
            text.is_some_and(|text| leaf::kind(text) == Kind::Number)
        };
        let delegate = match &self.out.roles[id] {
            Role::Generate { delegate, .. } => *delegate,
            Role::Operation {
                of: Operation::Filter,
                args,
                ..
            } if args.len() > 1 && is_a_pool(args[0]) => args[1],
            Role::ForEach { pairs, body, .. } if is_a_pool(pairs[0].1) => {
                return match self.out.state_of_elements[id] {
                    true => Err(GPU_WORK),
                    false => Ok(Some(body.clone())),
                };
            }
            Role::Operation {
                of: Operation::Iterate,
                args,
                ..
            } if args.len() > 2 && is_a_number(args[1]) && is_in_a_body() => args[2],
            _ if is_in_a_body() => return Err(GPU_WORK),
            _ => return Ok(None),
        };
        let body = |of: &Role| match of {
            Role::Fn { body, .. } => body.clone(),
            Role::Defop(defop) => self.out.defops[*defop].body.clone(),
            _ => Vec::new(),
        };
        let role = &self.out.roles[delegate];
        Ok(Some(match role {
            Role::Fn { .. } => body(role),
            Role::Bare { .. } | Role::Name(_) => {
                let function = self.function_named(delegate).ok_or(INSTANCES)?;
                body(&self.out.roles[function])
            }
            _ => Vec::new(),
        }))
    }

    /// The function that the name at the head of a call, or a name alone, means: a `defop`, or what a `let`
    /// binds to it, also through a name that a `let` binds to another; none where only a call knows it, as at a
    /// method.
    fn function_named(&self, node: usize) -> Option<usize> {
        let mut at = &self.out.roles[node];
        let mut seen = HashSet::new();
        loop {
            let used = match *at {
                Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                    let of = &self.out.defops[defop];
                    return of.method.is_none().then_some(of.node);
                }
                Role::Apply(used) | Role::Name(used) => used,
                _ => return None,
            };
            let binding = self.out.uses[used].binding;
            let of = &self.out.bindings[binding];
            if !self.out.roles[of.form].is_let() || !seen.insert(binding) {
                return None;
            }
            at = &self.out.roles[of.expression];
            if matches!(at, Role::Fn { .. }) {
                return Some(of.expression);
            }
        }
    }

    /// Whether something can stand where this node computes: in the body of a function where that
    /// is called (INCR-20), but not where an operation over a collection calls it (INCR-21).
    /// Where no one calls it, as it is written.
    fn can_stand(&self, node: usize, places: &Places) -> Result<bool, &'static str> {
        let mut todo = vec![node];
        let mut seen = HashSet::new();
        while let Some(node) = todo.pop() {
            let mut around =
                std::iter::successors(self.tree.parent(node), |&k| self.tree.parent(k));
            let is_a_function = |&k: &usize| match self.out.roles[k] {
                Role::Fn { .. } => true,
                // A method of an instance computes where it is written.
                Role::Defop(_) => self.tree.head(k) == Some("defop"),
                _ => false,
            };
            let Some(function) = around.find(is_a_function) else {
                return Ok(true);
            };
            if !seen.insert(function) {
                continue;
            }
            let named = self.names_of(function, places);
            if named.is_empty() {
                return Ok(true);
            }
            let mut called = Vec::new();
            for place in named {
                let holder = self.tree.parent(place);
                let is_the_head = holder.is_some_and(|holder| {
                    matches!(
                        &self.tree.nodes()[holder].item,
                        Item::Seq { bracket: Bracket::Round, children } if children[0] == place
                    )
                });
                let is_given_to_one = holder
                    .is_some_and(|holder| matches!(self.out.roles[holder], Role::Operation { .. }));
                match (is_the_head, is_given_to_one) {
                    (true, _) => called.push(place),
                    (false, true) => {}
                    (false, false) => return Err(INSTANCES),
                }
            }
            todo.extend(called.into_iter().rev());
        }
        Ok(false)
    }

    /// Where a function is named: a `defop` by its name, the `fn` that a `let` binds by the bound
    /// name, any other where it is written.
    fn names_of(&self, function: usize, places: &Places) -> Vec<usize> {
        if let Role::Defop(defop) = self.out.roles[function] {
            return places.defops[defop].clone();
        }
        let mut bindings = self.out.bindings.iter();
        let bound =
            bindings.position(|of| of.expression == function && self.out.roles[of.form].is_let());
        match bound {
            Some(binding) => {
                let uses = self.out.uses.iter().filter(|used| used.binding == binding);
                uses.map(|used| used.node).collect()
            }
            None => vec![function],
        }
    }
}
